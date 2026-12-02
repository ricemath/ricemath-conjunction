"""Generate independent RTN encounter references at 50 digits and NumPy mirrors."""
import argparse
import importlib
import math
import pathlib
import sys
from functools import partial

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
gen = importlib.import_module("gen_fixtures")
FIELDS = {"encounter_plane_rtn": ["xm", "zm", "sxx", "sxz", "szz"],
          "relative_state_rtn": ["r_x", "r_y", "r_z", "v_x", "v_y", "v_z"],
          "miss_vector_rtn": ["x", "y", "z"]}


def frame(r: tuple, v: tuple, dtype: type[np.float32 | np.float64] | None) -> np.ndarray:
    """RTN axes from existing scalar helpers or the NumPy mirror."""
    if dtype is None:
        fm = gen.fm
        n = fm.cross(r, v)
        rn, nn = fm.norm(r), fm.norm(n)
        if 0 in (rn, nn):
            raise fm.NoValueError
        x, z = [a/rn for a in r], [a/nn for a in n]
        return np.array([x, fm.cross(z, x), z], dtype=object)
    r_array = np.array(r, dtype=dtype)
    n = np.cross(r_array, np.array(v, dtype=dtype))
    rn, nn = np.linalg.norm(r_array), np.linalg.norm(n)
    if 0 in (rn, nn):
        raise gen.fm.NoValueError
    x, z = r_array/rn, n/nn
    return np.array([x, np.cross(z, x), z], dtype=dtype)


def evaluate(*args: float, name: str,
             dtype: type[np.float32 | np.float64] | None = None) -> dict:
    """Reuse scalar oracle relations; keep a NumPy mirror for each float type."""
    f1 = frame(args[:3], args[3:6], dtype)
    if dtype is None:
        fm = gen.fm
        dr, dv = fm.relative(args)
        if name == "encounter_plane_rtn":
            inertial = []
            for start, f in ((12, f1), (18, frame(args[6:9], args[9:12], dtype))):
                rotation = gen.mp.matrix(f.tolist())
                c = rotation.T * fm.cov_matrix(args[start:start+6]) * rotation
                inertial.extend(c[i, j] for i, j in ((0, 0), (0, 1), (0, 2),
                                                    (1, 1), (1, 2), (2, 2)))
            return fm.o_encounter_plane(*args[:12], *inertial)
        if name == "miss_vector_rtn":
            t = fm.o_closest_approach(*args[:12])["t"]
            out = f1 @ [r+t*v for r, v in zip(dr, dv, strict=True)]
        else:
            out = [*(f1 @ dr), *(f1 @ dv)]
    else:
        return mirror(*args, name=name, dtype=dtype)
    return dict(zip(FIELDS[name], out, strict=True))


def mirror(*args: float, name: str, dtype: type[np.float32 | np.float64]) -> dict:
    """NumPy mirror, including f32 intermediate rounding for bound calibration."""
    f1 = frame(args[:3], args[3:6], dtype)
    a = np.array(args, dtype=dtype)
    dr, dv = a[6:9]-a[:3], a[9:12]-a[3:6]
    if name == "relative_state_rtn":
        out = [*(f1 @ dr), *(f1 @ dv)]
    else:
        speed = np.linalg.norm(dv)
        if speed == 0:
            raise gen.fm.NoValueError
        y = dv/speed
        if name == "miss_vector_rtn":
            t = -np.dot(dr, y)/speed
            out = f1 @ (dr+t*dv)
        else:
            n = np.cross(dr, y)
            miss = np.linalg.norm(n)
            if miss == 0:
                k = int(np.argmin(np.abs(y)))
                e = np.eye(3, dtype=dtype)[k]
                x = e-y[k]*y
                x /= np.linalg.norm(x)
                z = np.cross(x, y)
            else:
                z = n/miss
                x = np.cross(y, z)
            covs = []
            for start, f in ((12, f1), (18, frame(args[6:9], args[9:12], dtype))):
                xx, xy, xz, yy, yz, zz = a[start:start+6]
                c = np.array([[xx, xy, xz], [xy, yy, yz], [xz, yz, zz]], dtype=dtype)
                covs.append(f.T @ c @ f)
            c = covs[0]+covs[1]
            out = [miss, 0, x @ c @ x, x @ c @ z, z @ c @ z]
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
    gen.__dict__.update(DPS=50)
    for f32 in (False, True):
        rows, dropped, left_out = [], 0, 0
        dtype: type[np.float32 | np.float64] = np.float32 if f32 else np.float64
        eps = 2.0**(-23 if f32 else -52)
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
                    rows.append(row)
                dropped += result["dropped"]
                left_out += result["left_out"]
        g = gen.Gen(rows=rows, x_dropped=dropped, left_out=left_out)
        lines = [s.replace("gen_fixtures.py", "gen_encounter_rtn.py")
                 for s in gen.header(g, date, f32=f32)]
        lines += ["# k: power of two >= 16 and >= 4 times NumPy mirror error / (eps scale)"]
        lines += ["\t".join(gen.COLUMNS)]+["\t".join(row) for row in g.rows]
        dest = gen.ROOT/"tests"/"data"/("encounter_rtn_f32.tsv" if f32 else "encounter_rtn.tsv")
        dest.write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
