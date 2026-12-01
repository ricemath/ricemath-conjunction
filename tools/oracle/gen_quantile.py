"""Generate normal tail/inverse references without calling the Rust implementation."""
import argparse
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy import special


def oracle(name: str, a: mp.mpf) -> mp.mpf:
    """Route O: erfc or erfinv; extend working precision for tiny inverse tails."""
    if name == "normal_upper_tail":
        return mp.erfc(a / mp.sqrt(2)) / 2
    q = min(a, 1-a)
    # erfinv(1-2q) needs guard digits beyond the requested 60 result digits.
    with mp.workdps(max(60, int(-mp.log10(q)) + 65)):
        x = mp.sqrt(2) * mp.erfinv(1-2*q)
        x = -x if a > mp.mpf("0.5") else x
        return +x if name == "normal_upper_quantile" else -x


def secondary(name: str, a: mp.mpf) -> mp.mpf:
    """Route S: findroot of the log CDF, retaining tiny tails at 60 digits."""
    q = min(a, 1-a)
    start = mp.sqrt(-2*mp.log(q))
    x = mp.findroot(lambda z: mp.log(mp.erfc(z/mp.sqrt(2))/2)-mp.log(q),
                    (start, start+1))
    x = -x if a > mp.mpf("0.5") else x
    return x if name == "normal_upper_quantile" else -x


def cases(dtype: type) -> list[float]:
    """Tail probabilities, midpoint neighbors and upper endpoint neighbors."""
    tiny = [1e-38, 1e-35, 1e-30, 1e-25] if dtype == np.float32 else [
        1e-300, 1e-250, 1e-200, 1e-150, 1e-100, 1e-50]
    return [*tiny, 1e-20, 1e-16, 1e-12, 1e-9, 1e-6, 0.001, 0.01, 0.05,
                   0.1, 0.2, 0.249999, 0.25, 0.250001, 0.3, 0.4, 0.4999,
                   float(np.nextafter(dtype(0.5), dtype(0))), 0.5,
                   float(np.nextafter(dtype(0.5), dtype(1))), 0.5001, 0.6,
                   0.75, 0.9, 0.99, 1-1e-6, 1-1e-12, 1-1e-16,
                   float(np.nextafter(dtype(1), dtype(0)))]


def rows(dtype: type) -> tuple[list[str], mp.mpf]:
    """Round inputs independently, check O/S, and compute condition scales."""
    result, largest = [], mp.mpf(0)
    for name in ["normal_upper_tail", "normal_upper_quantile", "normal_quantile"]:
        tail = name == "normal_upper_tail"
        args = [-40, -38, -30, -20, -12, -10, -8, -6, -4, -3, -2, -1,
                -0.5, -1e-8, -0.0, 0, 1e-8, 0.5, 1, 2, 3, 4, 6, 8, 10,
                12, 20, 30, 38, 40, -np.inf, np.inf] if tail else cases(dtype)
        args += [np.nan] if tail else [0, -0.0, 1, -1, 2, np.nan, -np.inf, np.inf]
        for arg in dict.fromkeys(float(dtype(a)) for a in args):
            text = repr(arg)
            a = mp.mpf(arg)
            if mp.isnan(a) or (not tail and not 0 < a < 1):
                field = "x" if tail else "q" if name == "normal_upper_quantile" else "p"
                result.append(f"{name}\t-\t{text}\tInvalidInput:{field}\t-\t-\t-\t-")
                continue
            o = oracle(name, a)
            if mp.isinf(a):
                scale = abs(o)
            else:
                with mp.workdps(40):
                    h = (abs(a) if tail else min(a, 1-a)) * mp.mpf("1e-12")
                    derivative = (oracle(name, a+h)-oracle(name, a-h))/(2*h) if h else 0
                    scale = abs(o) + abs(a*derivative)
            if not tail:
                discrepancy = abs(o-secondary(name, a))/scale
                largest = max(largest, discrepancy)
                if discrepancy > mp.mpf("1e-50"):
                    message = "O/S disagree"
                    raise ValueError(message)
            x = special.ndtr(-arg) if tail else special.ndtri(arg)
            x = -x if name == "normal_upper_quantile" else x
            xtext = repr(float(x)) if abs(mp.mpf(float(x))-o) <= mp.mpf("1e-6")*scale else "-"
            # Round references to the target type, including gradual underflow.
            rounded = float(dtype(float(o)))
            result.append(f"{name}\t-\t{text}\t-\t{rounded!r}\t{float(scale)!r}"
                          f"\t{32 if tail else 64}\t{xtext}")
    return result, largest


def main() -> None:
    """Write the generated pair with provenance and the replay bounds."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    root = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    for dtype, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        data, largest = rows(dtype)
        versions = (f"python {platform.python_version()}, mpmath {mp.__version__}, "
                    f"numpy {np.__version__}, scipy {scipy.__version__}")
        header = [f"# generator: tools/oracle/gen_quantile.py 1.0; {versions}; date {date}",
                  f"# type: {dtype.__name__}; O/S at 60 digits; inputs and O rounded to type",
                  ("# O: |y-o| <= k*eps*scale; scale=|O|+|a*dO/da|; "
                   "central differences at 40 digits, relative step 1e-12 "
                   "(smaller endpoint distance for inverses); k=32 tail, 64 inverse"),
                  ("# scale zero requires exact O; underflow bounds evaluated in f64; "
                   "infinite inputs use scale=|O|"),
                  "# f32/f64 comparison also allows half the smallest subnormal of the type",
                  "# X: |y-x| <= k*eps*scale+|x-o|; omit X farther than 1e-6*scale from O",
                  f"# S: inverse log-CDF findroot; largest |O-S|/scale = {float(largest):.3g}",
                  "# errors: InvalidInput:<argument>; eps=2^-52 (f64), 2^-23 (f32)",
                  "function\tvariant\targs\terror\to\tscale\tk\tx"]
        (root / f"quantile{suffix}.tsv").write_text("\n".join(header+data)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
