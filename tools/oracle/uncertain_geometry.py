"""Generate reference rows for the uncertainty forms of the geometry functions.

Run: python3 -I tools/oracle/uncertain_geometry.py > tests/data/uncertain_geometry.tsv
No Rust code is called. The values come from the oracle formulas (mpmath, 50 digits); the Jacobian
is a central difference at 50 digits with a step of 1e-20 of the input scale (error below 1e-35).
The output covariance is J S J^T with S = D R D; R is 1 on the diagonal
and rho^|i-j| elsewhere.
"""

import importlib
import pathlib
import sys
from collections.abc import Callable
from typing import Any

import mpmath as mp

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")
rtn = importlib.import_module("gen_rtn")
enc = importlib.import_module("gen_encounter_rtn")
ell = importlib.import_module("gen_ellipsoid")

S2 = ["7000", "0", "0", "0", "7.5", "0", "7001", "2", "0.5", "0", "7", "0.1"]
S1 = ["7000", "0", "0", "0", "7.5", "0"]
COV = ["1", "0.1", "0", "2", "0", "3"]
COV2 = ["2", "0", "0.1", "1", "0", "1.5"]
ELL = ["-300", "10", "0", "10", "0", "0", "200", "150", "100"]


def flat(d: dict) -> list:
    """Return the outputs of an oracle dict in field order."""
    return list(d.values())


def rtn_call(name: str) -> Callable[..., list]:
    """Route O of the RTN rotation functions."""
    return lambda *a: flat(rtn.evaluate(*a, name=name, route="O"))


def enc_call(name: str) -> Callable[..., list]:
    """Route O of the RTN encounter functions."""
    return lambda *a: flat(enc.evaluate(*a, name=name))


def ellipsoid(which: str) -> Callable[..., list]:
    """Route O of the ellipsoid passage."""
    def call(*a: Any) -> list:
        r = ell.results(list(a))
        return [r["0"], r["1"]] if which == "entry_exit" else [r["-"]]
    return call


PLANE = [3, 3, 3, 3, 6, 6]
FUNCTIONS = {
    "closest_approach": (lambda *a: flat(fm.o_closest_approach(*a)), S2, [3, 3, 3, 3]),
    "encounter_frame": (lambda *a: flat(fm.o_encounter_frame(*a)), S2, [3, 3, 3, 3]),
    "rtn_frame": (rtn_call("rtn_frame"), S1, [3, 3]),
    "cov_rtn_to_inertial": (rtn_call("cov_rtn_to_inertial"), S1 + COV, [3, 3, 6]),
    "cov_inertial_to_rtn": (rtn_call("cov_inertial_to_rtn"), S1 + COV, [3, 3, 6]),
    "encounter_plane_rtn": (enc_call("encounter_plane_rtn"), S2 + COV + COV2, PLANE),
    "encounter_plane": (lambda *a: flat(fm.o_encounter_plane(*a)), S2 + COV + COV2, PLANE),
    "relative_state_rtn": (enc_call("relative_state_rtn"), S2, [3, 3, 3, 3]),
    "miss_vector_rtn": (enc_call("miss_vector_rtn"), S2, [3, 3, 3, 3]),
    "mahalanobis_2d": (lambda *a: [fm.o_mahalanobis_2d(*a)], ["3", "1", "2", "0.5", "2"], [1] * 5),
    "ellipsoid_entry_exit": (ellipsoid("entry_exit"), ELL, [3, 3, 3]),
    "ellipsoid_duration": (ellipsoid("duration"), ELL, [3, 3, 3]),
}


def scale_of(x: list, chunks: list) -> list:
    """Largest absolute value of the group of each input, or 1."""
    out, start = [], 0
    for n in chunks:
        m = max(abs(v) for v in x[start:start + n])
        out += [m if m > 0 else mp.mpf(1)] * n
        start += n
    return out


def jacobian(f: Callable[..., list], x: list, chunks: list) -> list:
    """Central-difference Jacobian at 50 digits: a row per output."""
    scale = scale_of(x, chunks)
    cols = []
    for i, s in enumerate(scale):
        h = s * mp.mpf(10) ** -20
        up = f(*[v + (h if j == i else 0) for j, v in enumerate(x)])
        dn = f(*[v - (h if j == i else 0) for j, v in enumerate(x)])
        cols.append([(a - b) / (2 * h) for a, b in zip(up, dn, strict=True)])
    return [[cols[i][m] for i in range(len(x))] for m in range(len(cols[0]))]


def fmt(v: Any) -> str:
    """Twenty-five significant digits."""
    return str(mp.nstr(v, 25))


def rows() -> None:
    """Print the rows of the reference file."""
    print("# generator: tools/oracle/uncertain_geometry.py; mpmath", mp.__version__, "dps 50")
    print("# name\trho\tvalues\tstd_dev\tvalue\tjacobian(M x N)\tcovariance(M x M)\tstd_dev_out")
    for name, (f, text, chunks) in FUNCTIONS.items():
        x = [mp.mpf(t) for t in text]
        n = len(x)
        sd = [mp.mpf("1e-3") * max(abs(v), 1) for v in x]
        jac = jacobian(f, x, chunks)
        value = f(*x)
        for rho in ("0", "0.5"):
            r = mp.mpf(rho)
            s = [[sd[i] * sd[j] * (r ** abs(i - j) if i != j else 1) for j in range(n)]
                 for i in range(n)]
            m = len(value)
            cov = [[sum(jac[a][i] * s[i][j] * jac[b][j] for i in range(n) for j in range(n))
                    for b in range(m)] for a in range(m)]
            row = [name, rho, " ".join(text), " ".join(fmt(v) for v in sd),
                   " ".join(fmt(v) for v in value),
                   " ".join(fmt(v) for r_ in jac for v in r_),
                   " ".join(fmt(v) for r_ in cov for v in r_),
                   " ".join(fmt(mp.sqrt(cov[a][a])) for a in range(m))]
            print("\t".join(row))


def main() -> None:
    """Run at 50 digits."""
    with mp.workdps(50):
        rows()


if __name__ == "__main__":
    main()
