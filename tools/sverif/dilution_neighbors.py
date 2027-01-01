"""Exact-input O/S dilution roots beside the caller-type maximum (D3.13).

O uses Lambert W. S bisects log density in log scale, with no Lambert W.
Only the below-maximum neighbor has two mathematical roots. The at/above
rows test the API's documented comparison with its computed maximum.
No code under test is called; all inputs are dyadic and rounded per type.
"""
import platform
from pathlib import Path

import mpmath as mp
import numpy as np

ROOT = Path(__file__).resolve().parents[2]


def roots(a: list, branch: int) -> mp.mpf:
    """Invert the defining small-radius density on the selected real branch."""
    xm, zm, xx, xz, zz, r, threshold = a
    det = xx * zz - xz * xz
    d2 = (zz*xm*xm - 2*xz*xm*zm + xx*zm*zm) / det
    u = -mp.lambertw(-threshold * d2 * mp.sqrt(det) / (r*r), branch)
    return mp.sqrt(d2 / (2*u))


def main() -> None:
    """Generate both precisions, independent roots and analytic condition bounds."""
    lines = [(f"# tools/sverif/dilution_neighbors.py; Python {platform.python_version()}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; O/S 100 digits"),
             "# type args relation O-low O-high condition-low condition-high; k=64",
             "# scale=|k|+sum |a_i dk/da_i|; S log-density bisection agrees to 1e-80 scale"]
    with mp.workdps(100):
        for dtype, tag in ((np.float64, "f64"), (np.float32, "f32")):
            for miss, radius in ((1, 0.125), (2, 0.5), (0.5, 0.25)):
                q = dtype(radius) / dtype(miss)
                maximum = dtype(dtype(q*q) / dtype(mp.e))
                for relation, threshold in (
                    ("below", np.nextafter(maximum, dtype(0))),
                    ("at", maximum), ("above", np.nextafter(maximum, dtype(np.inf))),
                ):
                    a = [mp.mpf(float(dtype(v))) for v in
                         (miss, 0, 1, 0, 1, radius, threshold)]
                    values = ["-"] * 4
                    if relation == "below":
                        result, scales = [], []
                        peak = mp.log(mp.mpf(miss) / mp.sqrt(2))
                        def residual(z: mp.mpf, radius: int = radius, miss: int = miss,
                                     a: list = a) -> mp.mpf:
                            return (2*mp.log(radius) - mp.log(2) - 2*z
                                    - mp.mpf(miss)**2/(2*mp.exp(2*z)) - mp.log(a[-1]))
                        for branch, bracket in ((-1, (peak-1, peak)), (0, (peak, peak+1))):
                            o = roots(a, branch)
                            s = mp.exp(mp.findroot(residual, bracket, solver="bisect",
                                                  maxsteps=400))
                            scale = abs(o) + sum(abs(v * mp.diff(
                                lambda t, i=i, a=a, branch=branch:
                                    roots([*a[:i], t, *a[i+1:]], branch), v))
                                for i, v in enumerate(a))
                            assert abs(s-o) <= mp.mpf("1e-80") * scale
                            result.append(mp.nstr(o, 60))
                            scales.append(mp.nstr(scale, 30))
                        values = result + scales
                    text = " ".join(repr(float(v)) for v in a)
                    lines.append("\t".join([tag, text, relation, *values]))
    (ROOT / "tests/sverif/generated/dilution_neighbors.tsv").write_text("\n".join(lines)+"\n")


if __name__ == "__main__":
    main()
