"""Generate RTN O/S/X references: python -I tools/oracle/gen_rtn.py --date YYYY-MM-DD."""
from __future__ import annotations

import argparse
import importlib
import pathlib
import sys
from functools import partial

import mpmath as mp
import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
gen = importlib.import_module("gen_fixtures")
FRAME = [f"{a}_{b}" for a in "xyz" for b in "xyz"]
COV = ["xx", "xy", "xz", "yy", "yz", "zz"]


def evaluate(*args: mp.mpf, name: str, route: str) -> dict:
    """Evaluate O by scalar cross products, S by Gram-Schmidt, X with numpy."""
    r, v = list(args[:3]), list(args[3:6])
    def cross(a: list, b: list) -> list:
        return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
    def unit(a: list) -> list:
        length = mp.sqrt(sum(t*t for t in a))
        if length == 0:
            raise gen.fm.NoValueError
        return [t / length for t in a]
    if route == "X":
        x, z = np.array(r, dtype=float), np.cross(r, v)
        x, z = x / np.linalg.norm(x), z / np.linalg.norm(z)
        f = np.array([x, np.cross(z, x), z])
    elif route == "S":
        x = unit(r)
        y = unit([b - sum(a*c for a, c in zip(x, v, strict=True))*d
                  for b, d in zip(v, x, strict=True)])
        f = mp.matrix([x, y, cross(x, y)])
    else:
        x, z = unit(r), unit(cross(r, v))
        f = mp.matrix([x, cross(z, x), z])
    if name == "rtn_frame":
        return dict(zip(FRAME, (f[i, j] for i in range(3) for j in range(3)), strict=True))
    xx, xy, xz, yy, yz, zz = args[6:]
    c = [[xx, xy, xz], [xy, yy, yz], [xz, yz, zz]]
    if route == "X":
        out = f.T @ np.array(c, dtype=float) @ f if name == "cov_rtn_to_inertial" else (
            f @ np.array(c, dtype=float) @ f.T)
    else:
        f = f.T if name == "cov_rtn_to_inertial" else f
        out = f * mp.matrix(c) * f.T if route == "S" else mp.matrix(
            [[sum(f[i, k]*c[k][q]*f[j, q] for k in range(3) for q in range(3))
              for j in range(3)] for i in range(3)])
    return dict(zip(COV, (out[i, j] for i, j in [(0, 0), (0, 1), (0, 2),
                                               (1, 1), (1, 2), (2, 2)]), strict=True))


def functions() -> list:
    """Twenty states per function, including LEO, GEO and ill-conditioned motion."""
    states = [[7000, 0, 0, 0, 7.5, 0], [42164, 0, 0, 0, 3.07, 0],
              [6778.137, 12.5, -3.25, 0.1, 7.6, 1.2],
              [1, 2, 3, 1, 2, 3+1e-12], [1, 0, 0, 1, 1e-12, 0]]
    states += [[7000+i*1700, (-1)**i*(30+i*113), 40-i*71,
                0.3+i/7, 7.5-i/4, -1+i/5] for i in range(15)]
    covs = [[4, 0.2, -0.1, 2, 0.3, 1], [1, 0, 0, 1e-11, 0, 1e-20], [0]*6]
    result = []
    for name in ["rtn_frame", "cov_rtn_to_inertial", "cov_inertial_to_rtn"]:
        frame = name == "rtn_frame"
        tail = [] if frame else covs[0]
        cases = [s + ([] if frame else covs[i % 3]) for i, s in enumerate(states)]
        cases += [s + tail for s in [[0]*6, [1, 2, 3, 1, 2, 3], [1, 0, 0, 0, 0, 0]]]
        if not frame:
            cases += [[1, 1, 1, -1, 2, 0] + [m]*6 for m in (1.7e38, 1e308)]
            cases += [[0]*6 + [-1, 0, 0, 1, 0, 1],
                      [float("nan")]*6 + [float("inf")]*6]
        rules = [("s", "finite")]*6 + ([] if frame else
                 [("c", "ge0" if i in (0, 3, 5) else "finite") for i in range(6)])
        result.append(gen.Fn(name, rules, FRAME if frame else COV,
                            partial(evaluate, name=name, route="O"),
                            partial(evaluate, name=name, route="S"),
                            partial(evaluate, name=name, route="X"), 64, cases, states[0]+tail))
    return result


def main() -> None:
    """Write the data pair without changing the seed fixtures or manifest."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    for f32 in (False, True):
        g = gen.Gen()
        for fn in functions():
            for case in fn.cases + gen.error_cases(fn):
                out = gen.case_rows(fn, case, f32=f32)
                g.rows.extend(out["rows"])
                g.x_dropped += out["dropped"]
                g.left_out += out["left_out"]
                g.s_rows += out["s"] is not None
                g.s_worst = max(g.s_worst, out["s"] or 0)
        lines = [s.replace("gen_fixtures.py", "gen_rtn.py") for s in gen.header(g, date, f32=f32)]
        lines += ["\t".join(gen.COLUMNS)] + ["\t".join(row) for row in g.rows]
        dest = gen.ROOT / "tests" / "data" / ("rtn_f32.tsv" if f32 else "rtn.tsv")
        dest.parent.mkdir(exist_ok=True)
        dest.write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
