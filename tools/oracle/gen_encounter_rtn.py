"""Generate independent RTN encounter references at 50 digits and NumPy mirrors."""
import argparse
import importlib
import math
import pathlib
import sys
from functools import partial

import mpmath as mp
import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
gen = importlib.import_module("gen_fixtures")
FIELDS = {"encounter_plane_rtn": ["xm", "zm", "sxx", "sxz", "szz"],
          "relative_state_rtn": ["r_x", "r_y", "r_z", "v_x", "v_y", "v_z"],
          "miss_vector_rtn": ["x", "y", "z"]}


def arithmetic(dtype: object) -> tuple:
    """Build the scalar operations for an independent numerical route."""
    numeric = dtype is not None
    def vector(a: object) -> object:
        return np.array(a, dtype=dtype) if numeric else mp.matrix(a)
    def dot(a: object, b: object) -> object:
        return np.dot(a, b) if numeric else sum(x*y for x, y in zip(a, b, strict=True))
    def cross(a: object, b: object) -> object:
        if numeric:
            return np.cross(a, b)
        return vector([a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]])
    def unit(a: object) -> object:
        length = np.linalg.norm(a) if numeric else mp.sqrt(dot(a, a))
        if length == 0:
            raise gen.fm.NoValueError
        return a/length
    def frame(r: object, v: object) -> object:
        x, z = unit(r), unit(cross(r, v))
        axes = [list(x), list(cross(z, x)), list(z)]
        return np.array(axes, dtype=dtype) if numeric else mp.matrix(axes)
    return vector, dot, cross, unit, frame


def evaluate(*args: mp.mpf, name: str, dtype: object = None) -> dict:
    """Evaluate projections in mpmath and NumPy without calling the Rust crate."""
    numeric = dtype is not None
    vector, dot, cross, unit, frame = arithmetic(dtype)
    r1, v1, r2, v2 = [vector(args[i:i+3]) for i in range(0, 12, 3)]
    f1 = frame(r1, v1)
    dr, dv = r2-r1, v2-v1
    if name == "relative_state_rtn":
        out = list(f1 @ dr) + list(f1 @ dv) if numeric else list(f1*dr)+list(f1*dv)
    else:
        y = unit(dv)
        t = -dot(dr, y)/(np.linalg.norm(dv) if numeric else mp.sqrt(dot(dv, dv)))
        if name == "miss_vector_rtn":
            out = list(f1 @ (dr+t*dv)) if numeric else list(f1*(dr+t*dv))
        else:
            n = cross(dr, y)
            miss = np.linalg.norm(n) if numeric else mp.sqrt(dot(n, n))
            if miss == 0:
                k = min(range(3), key=lambda i: abs(y[i]))
                e = vector([int(i == k) for i in range(3)])
                x = unit(e-y[k]*y)
                z = cross(x, y)
            else:
                z = unit(n)
                x = cross(y, z)
            covs = []
            for start, f in [(12, f1), (18, frame(r2, v2))]:
                xx, xy, xz, yy, yz, zz = args[start:start+6]
                c = [[xx, xy, xz], [xy, yy, yz], [xz, yz, zz]]
                c = np.array(c, dtype=dtype) if numeric else mp.matrix(c)
                covs.append(f.T @ c @ f if numeric else f.T*c*f)
            c = covs[0]+covs[1]
            def form(a: object, b: object) -> object:
                return dot(a, c @ b if numeric else c*b)
            out = [miss, 0, form(x, x), form(x, z), form(z, z)]
    return dict(zip(FIELDS[name], out, strict=True))


def functions() -> list:
    """LEO/GEO states, crossing angles 1e-3 to pi, and degenerate inputs."""
    cases = []
    for i in range(36):
        radius, speed = (7000, 7.5) if i % 2 == 0 else (42164, 3.07)
        angle = 1e-3 * (math.pi/1e-3)**(i/35)
        inclination = 0.1+i/50
        a = [radius, 12+i*3, -4-i, 0,
             speed*math.cos(inclination), speed*math.sin(inclination)]
        b = [radius+2+i/10, 15-i, 1+i/2, speed*math.sin(angle),
             speed*math.cos(angle)*math.cos(inclination),
             speed*math.cos(angle)*math.sin(inclination)]
        cases.append(a+b)
    a = [7000, 0, 0, 0, 7.5, 0]
    cases += [a+a, [*a, 7001, 0, 0, 0, 7.5, 0],
              [0]*6+a, [1, 0, 0, 1, 0, 0, *a],
              [*a, 7000, 0, 0, 0, 7, 0],
              [*a, 7000, 2, 0, 0, 7, 0]]
    c1, c2 = [4, 0.2, -0.1, 2, 0.3, 1], [2, -0.3, 0.1, 3, -0.2, 1]
    result = []
    for name, fields in FIELDS.items():
        tail = c1+c2 if name == "encounter_plane_rtn" else []
        rules = [("s1", "finite")]*6+[("s2", "finite")]*6
        if tail:
            rules += [("c", "ge0" if i % 6 in (0, 3, 5) else "finite") for i in range(12)]
        fn = gen.Fn(name, rules, fields, partial(evaluate, name=name), None,
                    partial(evaluate, name=name, dtype=np.float64), 16,
                    [s+tail for s in cases], cases[0]+tail)
        result.append(fn)
    return result


def main() -> None:
    """Write the assigned data pair; calibrate k without calling the Rust crate."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    gen.DPS = 50
    for f32 in (False, True):
        g = gen.Gen()
        dtype = np.float32 if f32 else np.float64
        eps = float(np.finfo(dtype).eps)
        for fn in functions():
            for case in fn.cases+gen.error_cases(fn):
                with np.errstate(all="ignore"):
                    result = gen.case_rows(fn, case, f32=f32)
                for row in result["rows"]:
                    if row[3] == "-":
                        args = [float(v) for v in row[2].split()]
                        mirror = float(evaluate(*args, name=fn.name, dtype=dtype)[row[1]])
                        oracle, scale = float(row[4]), float(row[5])
                        units = abs(mirror-oracle)/(eps*scale) if scale else 0
                        k = 2**max(4, math.ceil(math.log2(max(1, 4*units))))
                        row[6] = str(k)
                    g.rows.append(row)
                g.x_dropped += result["dropped"]
                g.left_out += result["left_out"]
        lines = [s.replace("gen_fixtures.py", "gen_encounter_rtn.py")
                 for s in gen.header(g, date, f32=f32)]
        lines += ["# k: power of two >= 16 and >= 4 times NumPy mirror error / (eps scale)"]
        lines += ["\t".join(gen.COLUMNS)]+["\t".join(row) for row in g.rows]
        dest = gen.ROOT/"tests"/"data"/("encounter_rtn_f32.tsv" if f32 else "encounter_rtn.tsv")
        dest.write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
