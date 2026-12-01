"""Generate independent ellipsoid fixtures; never calls the Rust implementation."""

import argparse
import pathlib
import platform
import sys
from importlib.metadata import version

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from formulas import dot, mp, np


def coefficients(args: list[mp.mpf]) -> list[mp.mpf]:
    """Quadratic coefficients shared by the independent root solvers."""
    p = [args[i] / args[i + 6] for i in range(3)]
    q = [args[i + 3] / args[i + 6] for i in range(3)]
    return [dot(q, q), 2 * dot(p, q), dot(p, p) - 1]


def roots(args: list[mp.mpf]) -> tuple[mp.mpf, mp.mpf] | None:
    """Route O: defining quadratic, without the Rust cross product."""
    a, twice_b, c = coefficients(args)
    b = twice_b / 2
    disc = b * b - a * c
    if a == 0 or disc < 0:
        return None
    return ((-b - mp.sqrt(disc)) / a, (-b + mp.sqrt(disc)) / a)


def result(args: list[mp.mpf], variant: str) -> mp.mpf:
    """Return one defining result, including the zero duration of a miss."""
    r = roots(args)
    return mp.mpf(0) if r is None else r[1] - r[0] if variant == "-" else r[int(variant)]


def cases() -> list[tuple[float, ...]]:
    """Centre, boundary, grazing, anisotropic, signed, slow, and fast trajectories."""
    rows = []
    for axes in ((1, 1, 1), (1, 10, 10000), (10000, 2, 1)):
        rows.extend(
            (-3 * axes[0], miss * axes[1], 0, axes[0], 0, 0, *axes)
            for miss in (0, 0.5, 1 - 2**-30, 1, 1.01)
        )
    rows.extend((0, 0.25, 0, speed, 0, 0, 1, 2, 3) for speed in (1e-20, 1e-9, 1e9, 1e20))
    rows += [
        (2, 3, 4, -1, -2, -3, 5, 6, 7),
        (0, 0, 0, 1, 2, 3, 1, 2, 3),
        (1, 0, 0, 1, 0, 0, 1, 2, 3),
        (1, 0, 0, -1, 0, 0, 1, 2, 3),
        (0, 0, 0, 0, 0, 0, 1, 2, 3),
        (2, 0, 0, 0, 0, 0, 1, 2, 3),
    ]
    for i in range(9):
        for bad in (float("nan"), float("inf"), -float("inf")):
            row = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 2.0, 3.0]
            row[i] = bad
            rows.append(tuple(row))
    for i in range(6, 9):
        for bad in (0.0, -1.0):
            row = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 2.0, 3.0]
            row[i] = bad
            rows.append(tuple(row))
    return rows


def scale(args: list[mp.mpf], variant: str) -> mp.mpf:
    """Condition scale from central differences at 40 digits, relative step 1e-12."""
    with mp.workdps(40):
        total = abs(result(args, variant))
        for i, x in enumerate(args):
            if x:
                h = abs(x) * mp.mpf("1e-12")
                lo, hi = args.copy(), args.copy()
                lo[i], hi[i] = x - h, x + h
                total += abs(x * (result(hi, variant) - result(lo, variant)) / (2 * h))
        return total


def generate(dtype: type[np.float32] | type[np.float64], date: str) -> None:
    """Write typed rows, checking route S and retaining trustworthy route X values."""
    output = {"ellipsoid_entry_exit": [], "ellipsoid_duration": []}
    for row in cases():
        args = [mp.mpf(float(dtype(x))) for x in row]
        error = "-"
        for name, xs in (("dr", args[:3]), ("dv", args[3:6]), ("axes", args[6:])):
            if any(not mp.isfinite(x) or (name == "axes" and x <= 0) for x in xs):
                error = f"InvalidInput:{name}"
                break
        r = roots(args) if error == "-" else None
        stationary = all(x == 0 for x in args[3:6])
        xroots = [0.0, 0.0]
        if r is not None:
            coeff = coefficients(args)
            raw = mp.polyroots(coeff, maxsteps=1000, extraprec=200)
            assert all(abs(mp.im(z)) <= mp.mpf("1e-25") * (1 + abs(z)) for z in raw)
            s = sorted(mp.re(z) for z in raw)
            assert all(abs(x-y) <= mp.mpf("1e-25") * (1+abs(x))
                       for x, y in zip(r, s, strict=True))
            xroots = sorted(np.roots([float(x) for x in coeff]))
        results = []
        for variant in ("0", "1", "-"):
            absent = stationary or (r is None and variant != "-")
            err = "NoValue" if error == "-" and absent else error
            o, condition, x = "-", "-", "-"
            if err == "-":
                value, bound = result(args, variant), scale(args, variant)
                o, condition = repr(float(value)), repr(float(bound))
                reference = 0
                if r is not None:
                    reference = xroots[1]-xroots[0] if variant == "-" else xroots[int(variant)]
                if (
                    np.isreal(reference)
                    and abs(mp.mpf(float(reference)) - value) <= mp.mpf("1e-6") * bound
                ):
                    x = repr(float(reference))
            results.append(f"{err} {o} {condition} {x}")
        text = " ".join(repr(float(v)) for v in args)
        output["ellipsoid_entry_exit"].append("|".join([text, *results[:2]]))
        output["ellipsoid_duration"].append(text + "|" + results[2])
    kind, bits = ("f32", 23) if dtype == np.float32 else ("f64", 52)
    header = [
        (f"# generator: tools/oracle/gen_ellipsoid.py 1.1; python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {version('scipy')}; date {date}"),
        f"# type: {kind}; eps = 2^-{bits}; route O at 60 digits; inputs rounded to type",
        ("# O: |y-o| <= 32 eps scale; scale = |o| + sum |a_i do/da_i|; "
        "central differences at 40 digits, relative step 1e-12; scale 0 requires exact equality"),
        "# X: |y-x| <= 32 eps scale + |x-o|; omit X farther than 1e-6 scale from O",
        ("# S: polyroots checked at 1e-25 relative; rows: function then tab-separated cases; "
         "cases: args|results; result: error o scale x; "
         "errors: InvalidInput:<name> (first invalid), NoValue"),
    ]
    name = "ellipsoid_f32.tsv" if bits == 23 else "ellipsoid.tsv"
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data" / name
    rows = ["\t".join([function, *cells]) for function, cells in output.items()]
    path.write_text("\n".join(header + rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    with mp.workdps(60):
        for precision in (np.float64, np.float32):
            generate(precision, options.date)
