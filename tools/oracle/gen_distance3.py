"""Generate independent fixtures for the three-dimensional miss distance; never calls Rust.

Run: python3 -I tools/oracle/gen_distance3.py --date YYYY-MM-DD
Route O: mpmath at 60 digits, d = sqrt(r^T C^-1 r) with the matrix inverse (the crate uses a
Cholesky factor); the tail from erfc and exp. Route X: numpy.linalg.solve in float64.
"""

import argparse
import pathlib
import platform
import sys
from collections.abc import Callable
from importlib.metadata import version
from typing import SupportsFloat

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from formulas import mp, np

# Covariances as xx xy xz yy yz zz.
COVS = [
    (1, 0, 0, 1, 0, 1),
    (4, 0, 0, 1, 0, 9),
    (2, 0.5, -0.25, 3, 0.75, 4),
    (1e-6, 2e-7, 0, 5e-6, -1e-6, 3e-6),
    (1e6, 3e5, 1e5, 2e6, -4e5, 5e5),
    (1, 0.999, 0.5, 1, 0.5, 1),
    (1, 0, 0, 1e-6, 0, 1e6),
]
POS = [
    ((0, 0, 0), (3, 4, 0)),
    ((1, 2, 3), (1, 2, 3)),
    ((7000, 0, 0), (7000.5, 0.3, -0.2)),
    ((0, 0, 0), (0, 0, 2)),
    ((-1e3, 2e3, 5e2), (1e3, -2e3, 7e2)),
    ((0, 0, 0), (1e-3, 2e-3, -3e-3)),
]
SECOND = [(0, 0, 0, 0, 0, 0), (1, 0.1, 0, 2, 0, 3), (0.5, 0, 0.1, 0.5, 0, 0.5)]


def matrix(c: list) -> object:
    """Build the symmetric matrix of the parts xx xy xz yy yz zz."""
    return mp.matrix([[c[0], c[1], c[2]], [c[1], c[3], c[4]], [c[2], c[4], c[5]]])


def distance(args: list) -> tuple[SupportsFloat, SupportsFloat] | None:
    """Route O: (d, condition number of C) or None when C is not positive definite."""
    r = mp.matrix([args[3 + i] - args[i] for i in range(3)])
    cm = matrix([args[6 + i] + args[12 + i] for i in range(6)])
    minors = [cm[0, 0], cm[0, 0] * cm[1, 1] - cm[0, 1] ** 2, mp.det(cm)]
    if not all(m > 0 for m in minors):
        return None
    d2 = (r.T * mp.inverse(cm) * r)[0]
    eig = mp.eigsy(cm, eigvals_only=True)
    return mp.sqrt(d2), max(eig) / min(eig)


def tail(d: SupportsFloat) -> SupportsFloat:
    """Route O: erfc(d / sqrt 2) + sqrt(2 / pi) d exp(-d^2 / 2)."""
    return mp.erfc(d / mp.sqrt(2)) + mp.sqrt(2 / mp.pi) * d * mp.exp(-(d**2) / 2)


def cases() -> list[list[float]]:
    """List valid, singular, indefinite and non-finite inputs."""
    rows = []
    for a, b in POS:
        rows.extend([*a, *b, *c1, *c2] for c1 in COVS for c2 in SECOND)
    zero = (0, 0, 0, 0, 0, 0)
    base = [0, 0, 0, 1, 2, 3, 1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 0, 1]
    rows.extend(
        [
            [0, 0, 0, 1, 2, 3, *zero, *zero],
            [0, 0, 0, 1, 2, 3, 1, 1, 0, 1, 0, 1, *zero],
            [0, 0, 0, 1, 2, 3, 1, 0, 0, 1, 0, 0, *zero],
            [0, 0, 0, 1, 2, 3, 1, 2, 0, 1, 0, 1, *zero],
            [0, 0, 0, 1, 2, 3, 1, 0, 0, 1, 0, 1, -2, 0, 0, -2, 0, -2],
        ]
    )
    for i in range(18):
        for bad in (float("nan"), float("inf"), -float("inf")):
            row = list(map(float, base))
            row[i] = bad
            rows.append(row)
    return rows


def fmt(x: SupportsFloat) -> str:
    """Format a number as the shortest float64 text."""
    return repr(float(x))


def generate(dtype: Callable[[float], SupportsFloat], date: str) -> None:
    """Write typed rows; inputs are rounded to the type first."""
    out = []
    for row in cases():
        args = [mp.mpf(float(dtype(x))) for x in row]
        names = ["r1"] * 3 + ["r2"] * 3 + ["c1"] * 6 + ["c2"] * 6
        bad = next((n for n, x in zip(names, args, strict=True) if not mp.isfinite(x)), None)
        text = " ".join(fmt(x) for x in args)
        if bad:
            out.append(f"{text}|InvalidInput:{bad} - - -")
            continue
        res = distance(args)
        if res is None:
            out.append(f"{text}|InvalidInput:c2 - - -")
            continue
        d, cond = res
        x = "-"
        if dtype == np.float64:
            r = np.array([float(args[3 + i] - args[i]) for i in range(3)])
            idx = ((0, 1, 2), (1, 3, 4), (2, 4, 5))
            c = np.array([[float(args[6 + i] + args[12 + i]) for i in row_] for row_ in idx])
            if np.linalg.cond(c) < 1e8:
                x = fmt(np.sqrt(r @ np.linalg.solve(c, r)))
        out.append(f"{text}|- {fmt(d)} {fmt(max(1, cond))} {x}")
    tails = []
    for d in (0, 1e-6, 0.5, 1, 2, 3, 5, 10, 30, 1e3, float("nan"), float("inf"), -1.0, -0.0):
        dd = mp.mpf(float(dtype(d)))
        if not mp.isfinite(dd) or dd < 0:
            tails.append(f"{fmt(dd)}|InvalidInput:d - - -")
        else:
            tails.append(f"{fmt(dd)}|- {fmt(tail(dd))} 1.0 -")
    with mp.workdps(60):
        assert f"{float(tail(mp.mpf(2))):.15f}" == "0.261464129949111"
    kind, bits = ("f32", 23) if dtype == np.float32 else ("f64", 52)
    header = [
        (
            f"# generator: tools/oracle/gen_distance3.py 1.0; python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {version('scipy')}; date {date}"
        ),
        f"# type: {kind}; eps = 2^-{bits}; route O at 60 digits; inputs rounded to type",
        "# O: |y-o| <= 64 eps scale o; scale = condition number of C (at least 1); tail: 1",
        "# X: numpy.linalg.solve in float64, kept when cond(C) < 1e8; |y-x| <= bound + |x-o|",
        (
            "# rows: function then tab-separated cases; mahalanobis_3d, _combined and _batch "
            "(one lane) args: r1 r2 c1 c2 (3 3 6 6); result: error o scale x; "
            "errors: InvalidInput:<name> (first invalid)"
        ),
    ]
    rows = [
        "\t".join([name, *out])
        for name in ("mahalanobis_3d", "mahalanobis_3d_combined", "mahalanobis_3d_batch")
    ]
    rows.append("\t".join(["mahalanobis_3d_tail", *tails]))
    fname = "distance3_f32.tsv" if bits == 23 else "distance3.tsv"
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data" / fname
    path.write_text("\n".join(header + rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    with mp.workdps(60):
        for precision in (np.float64, np.float32):
            generate(precision, options.date)
