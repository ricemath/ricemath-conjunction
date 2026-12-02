"""Generate dilution O/X references; --date YYYY-MM-DD fixes header metadata."""
import argparse
import importlib
import math
import pathlib
import platform
import sys

import numpy as np

# Match the isolated-script loading used by gen_fixtures.py.
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
optimize = importlib.import_module("scipy.optimize")
special = importlib.import_module("scipy.special")
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent


def references(a: list, *, scaled: bool) -> tuple[list, list]:
    """Routes O/X: shared density or Lambert W, with independent bracketed X roots."""
    xm, zm, xx, xz, zz, r, t = a
    with mp.workdps(50):
        mx, mz, mxx, mxz, mzz, mr, mt = [mp.mpf(v) for v in a]
        if scaled:
            oo = [fm.o_pc_small_radius(mx, mz, mxx * mt * mt, mxz * mt * mt,
                                      mzz * mt * mt, mr)]
        else:
            d2 = fm.mahalanobis_sq(mx, mz, mxx, mxz, mzz)
            b = mt * d2 * mp.sqrt(mxx * mzz - mxz * mxz) / (mr * mr)
            oo = [mp.sqrt(d2 / (-2 * mp.lambertw(-b, branch))) for branch in (-1, 0)]
    if scaled:
        return oo, [fm.x_pc_small_radius(xm, zm, xx * t * t, xz * t * t, zz * t * t, r)]
    det = math.sqrt(xx * zz - xz * xz)
    miss = np.array([xm, zm])
    d2 = float(miss @ np.linalg.solve(np.array([[xx, xz], [xz, zz]]), miss))
    b = t * d2 * det / (r * r)
    roots = [math.sqrt(d2 / (-2 * special.lambertw(-b, branch).real))
             for branch in (-1, 0)]
    peak = math.log(math.sqrt(d2 / 2))
    for root, bounds in zip(roots, ((peak - 30, peak), (peak, peak + 30)), strict=True):
        bracketed = math.exp(optimize.brentq(
            lambda log_k: 2 * math.log(r) - math.log(2 * det) - 2 * log_k
            - d2 / 2 * math.exp(-2 * log_k) - math.log(t), *bounds, xtol=1e-14))
        if abs(root - bracketed) > 1e-10 * root:
            message = "Lambert W and brentq disagree"
            raise ValueError(message)
    return oo, roots


def mirror(a: list, typ: type, *, scaled: bool) -> list:
    """Numpy type arithmetic, with Halley refinement of u exp(-u) = b."""
    xm, zm, xx, xz, zz, r, t = [typ(v) for v in a]
    two, one = typ(2), typ(1)
    det = xx * zz - xz * xz
    d2 = (zz * xm * xm - two * xz * xm * zm + xx * zm * zm) / det
    det = np.sqrt(det)
    if scaled:
        return [r * r / (two * t * t * det) * np.exp(-d2 / (two * t * t))]
    b = t * d2 * det / (r * r)
    out = []
    for lower in (True, False):
        u = -np.log(b) if lower else b
        for _ in range(32):
            ex = np.exp(-u)
            f, df = u * ex - b, (one - u) * ex
            step = f / (df - f * (u - two) * ex / (two * df))
            u -= step
            if abs(step) <= typ(2) * np.finfo(typ).eps * u:
                break
        out.append(np.sqrt(d2 / (two * u)))
    return out


def cases() -> list:
    """Twenty dilution cases and ten fixed-scale cases, including correlated covariances."""
    out = []
    for i in range(20):
        a = [1.0 + i / 4, -0.5, 2.0 + i, 0.25, 1.0 + i / 10, 0.01, 0.0]
        xm, zm, xx, xz, zz, r, _ = a
        det = xx * zz - xz * xz
        d2 = (zz * xm * xm - 2 * xz * xm * zm + xx * zm * zm) / det
        det = math.sqrt(det)
        fraction = [1e-12, 1e-9, 1e-6, 0.001, 0.01, 0.1, 0.5, 0.9, 0.99, 0.999][i % 10]
        a[-1] = fraction * r * r / (math.e * d2 * det)
        out.append((False, a, "-"))
    out.extend((True, [1.0, 0.5, 4.0, 0.5, 2.0, 0.1, 0.2 + i / 3], "-")
               for i in range(10))
    for scaled, a, error in (
        (True, [float("nan"), 0, 1, 0, 1, 0, 0], "InvalidInput:xm"),
        (True, [1, 0, 1, 0, 1, 0, 0], "InvalidInput:r"),
        (True, [1, 0, 1, 0, 1, 1, 0], "InvalidInput:k"),
        (False, [1, 0, 1, 0, 1, 1, 0], "InvalidInput:threshold"),
        (False, [0, 0, 1, 0, 1, 1, 0.1], "NoValue"),
        (False, [1, 0, 1, 0, 1, 1, 1], "NoValue"),
    ):
        out.append((scaled, a, error))
    return out


def build(date: str, *, f32: bool) -> str:
    """Make one file, with bounds set only by the independent numpy mirror."""
    typ: type[np.float32 | np.float64] = np.float32 if f32 else np.float64
    eps = 2.0 ** (-23 if f32 else -52)
    rows = []
    for scaled, raw, error in cases():
        a = [float(typ(v)) for v in raw]
        name = "pc_small_radius_scaled" if scaled else "pc_dilution_scales"
        args = " ".join(repr(v) for v in a)
        if error != "-":
            rows.append([name, "-", args, error, "-", "-", "-", "-"])
            continue
        oo, xx = references(a, scaled=scaled)
        mm = mirror(a, typ, scaled=scaled)
        for i, (o, m, x) in enumerate(zip(oo, mm, xx, strict=True)):
            with mp.workdps(50):
                units = float(abs(mp.mpf(float(m)) - o) / abs(o)) / eps
            k = 16
            while k < 4 * units:
                k *= 2
            if not math.isfinite(units) or k > 2**20:
                message = "unusable mirror bound"
                raise ValueError(message)
            if abs(x - float(o)) > 1e-6 * abs(float(o)):
                message = "route X disagrees with O"
                raise ValueError(message)
            rows.append([name, "-" if scaled else ["low", "high"][i], args, "-",
                         repr(float(o)), repr(abs(float(o))), str(k), repr(x)])
    header = [
        (f"# generator: tools/oracle/gen_pc_dilution.py 1.0; python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {date}"),
        f"# type: {'f32' if f32 else 'f64'}; eps = {eps}; O precision 50 digits; typed inputs",
        ("# arguments: xm zm sxx sxz szz r k_or_threshold; 20 dilution cases (two endpoints), "
        "10 scaled cases, 6 error cases"),
        "# bound: |y-o| <= k eps scale; scale=|o|; k=2^j >= 4 times numpy mirror error, >=16",
        ("# X: scipy.special.lambertw branches -1 and 0, independently checked with brentq; "
        "|y-x| <= k eps scale + |x-o|; X agrees with O within 1e-6 scale"),
        "# errors: first invalid input in argument order; NoValue for zero miss or above maximum",
        "function\tvariant\targs\terror\to\tscale\tk\tx",
    ]
    return "\n".join(header + ["\t".join(row) for row in rows]) + "\n"


def main() -> None:
    """Write the generated reference pair."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for f32 in (False, True):
        path = ROOT / "tests/data" / ("pc_dilution_f32.tsv" if f32 else "pc_dilution.tsv")
        path.write_text(build(date, f32=f32), encoding="utf-8")


if __name__ == "__main__":
    main()
