"""Generate pc_shape O/X references: python -I tools/oracle/gen_pc_shape.py --date YYYY-MM-DD."""
import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np

mp.mp.dps = 50
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
COLUMNS = ["function", "variant", "args", "error", "o", "scale", "k", "x"]
VARIANTS = {"pc_orientation_bounds": ["min", "max"],
            "pc_max_major_axis": ["pc", "k"], "pc_max_orientation_scale": ["pc", "k"]}
TINY = {False: 1e-290, True: 1e-30}
KCAP = {False: 2**30, True: 2**12}


def reference(name: str, a: list, mirror: type | None = None) -> dict:
    """Evaluate the closed forms in mpmath (no mirror) or in a numpy type (mirror)."""
    xm, zm, sxx, sxz, szz, r = a
    if mirror is None:
        half, two, e = mp.mpf(1) / 2, mp.mpf(2), mp.e
        sqrt, exp, hyp = mp.sqrt, mp.exp, mp.hypot
    else:
        half, two, e = mirror(0.5), mirror(2), mirror(math.e)
        sqrt, exp, hyp = np.sqrt, np.exp, np.hypot
    h = sxx * half - szz * half
    l1 = sxx * half + szz * half + hyp(h, sxz)
    l2 = (sxx * szz - sxz * sxz) / l1
    s1, s2, rho = sqrt(l1), sqrt(l2), hyp(xm, zm)
    if name == "pc_orientation_bounds":
        def at(s: object) -> object:
            return (r / s1) * (r / s2) * half * exp(-(rho / s) ** 2 * half)
        return {"min": at(s2), "max": at(s1)}
    if rho == 0:
        return {}
    if name == "pc_max_major_axis":
        return {"pc": (r / rho) * (r / s2) * half / sqrt(e), "k": rho / s1}
    return {"pc": (r / rho) ** 2 * (s1 / s2) / e, "k": rho / s1 / sqrt(two)}


def eigh(name: str, a: list) -> dict:
    """Route X: numpy.linalg.eigh in float64 (coarse)."""
    xm, zm, sxx, sxz, szz, r = a
    vals = np.linalg.eigh(np.array([[sxx, sxz], [sxz, szz]], dtype=float))[0]
    return reference_from_eigen(name, (xm, zm), (float(vals[1]), float(vals[0])), r)


def reference_from_eigen(name: str, m: tuple, lam: tuple, r: float) -> dict:
    """Evaluate the closed forms from the miss vector and eigenvalues (float64)."""
    (xm, zm), (l1, l2) = m, lam
    s1, s2, rho = math.sqrt(l1), math.sqrt(l2), math.hypot(xm, zm)
    if name == "pc_orientation_bounds":
        def at(s: float) -> float:
            return (r / s1) * (r / s2) / 2 * math.exp(-(rho / s) ** 2 / 2)
        return {"min": at(s2), "max": at(s1)}
    if rho == 0:
        return {}
    if name == "pc_max_major_axis":
        return {"pc": (r / rho) * (r / s2) / 2 / math.sqrt(math.e), "k": rho / s1}
    return {"pc": (r / rho) ** 2 * (s1 / s2) / math.e, "k": rho / s1 / math.sqrt(2)}


def cases() -> list:
    """About 40 cases per function: aspect, angle, rho/s1, radius."""
    out = []
    aspects = [1, 1.5, 3, 10, 100, 1e3, 1e4, 1e6]
    angles = [0.0, 0.3, 0.7853981633974483, 1.2, 1.5707963267948966, 2.5]
    for i in range(40):
        aspect, angle = aspects[i % 8], angles[(i * 5 + i // 8) % 6]
        t = [1e-6, 1e-3, 0.1, 0.5, 1, 3, 6, 40][(i * 3 + i // 8) % 8]
        r = [1e-4, 1e-3, 1e-2, 0.1, 1][(i * 2 + i // 5) % 5]
        scale = [1.0, 7.0, 0.01][i % 3]
        s1, s2 = scale * math.sqrt(aspect), scale
        l1, l2 = s1 * s1, s2 * s2
        c, s = math.cos(angle), math.sin(angle)
        phi = [0.0, 0.4, 1.0, 2.2, 3.9][(i + i // 8) % 5]
        rho = t * s1 if i % 2 == 0 else t * s2
        out.append([rho * math.cos(phi), rho * math.sin(phi), l1 * c * c + l2 * s * s,
                    (l1 - l2) * s * c, l1 * s * s + l2 * c * c, r])
    out.append([0.0, 0.0, 4.0, 1.0, 2.0, 0.1])
    out.append([0.0, 0.0, 1.0, 0.0, 1.0, 0.5])
    out.append([1.0, 2.0, 2.0, 0.0, 2.0, 0.01])
    out.append([3.0, 0.0, 9.0, 0.0, 1.0, 0.1])
    out.append([0.0, 3.0, 9.0, 0.0, 1.0, 0.1])
    return out


def error_cases() -> list:
    """Input errors, the encounter before the radius."""
    ok = [1.0, 0.5, 4.0, 0.5, 2.0, 0.1]
    bad = [(0, float("nan")), (1, float("inf")), (2, 0.0), (2, -1.0), (3, float("nan")),
           (4, 0.0), (4, float("inf")), (3, 3.0), (5, 0.0), (5, -0.1), (5, float("nan"))]
    rows = []
    for i, v in bad:
        rows.append([v if j == i else x for j, x in enumerate(ok)])
    rows.append([float("nan"), 0, 1, 0, 1, 0.0])
    return rows


def text(v: float) -> str:
    """Shortest round-trip text."""
    return repr(float(v))


def build(date: str, *, f32: bool) -> list:
    """Return all lines of one data file."""
    typ = np.float32 if f32 else np.float64
    eps = 2.0 ** (-23 if f32 else -52)
    rows, dropped, worst = [], 0, 0.0
    for name, variants in VARIANTS.items():
        for case in cases() + error_cases():
            a = [float(typ(v)) for v in case]
            args = " ".join(text(v) for v in a)
            err = bad_input(a)
            if err:
                rows.append([name, "-", args, err, "-", "-", "-", "-"])
                continue
            o = reference(name, [mp.mpf(v) for v in a])
            if not o:
                rows.append([name, "-", args, "NoValue", "-", "-", "-", "-"])
                continue
            m = reference(name, [typ(v) for v in a], typ)
            x = eigh(name, a)
            for var in variants:
                ov = o[var]
                if abs(ov) < TINY[f32] or not np.isfinite(float(m[var])):
                    dropped += 1
                    continue
                rel = abs(mp.mpf(float(m[var])) - ov) / abs(ov) / eps
                j = 4
                while 2**j < 4 * float(rel):
                    j += 1
                if 2**j > KCAP[f32]:
                    dropped += 1
                    continue
                worst = max(worst, float(rel))
                xv = x[var]
                xs = text(xv) if abs(xv - float(ov)) <= 1e-6 * abs(float(ov)) else "-"
                rows.append([name, var, args, "-", text(ov), text(abs(ov)), str(2**j), xs])
    kind = "f32" if f32 else "f64"
    exp = -23 if f32 else -52
    head = [
        (f"# generator: tools/oracle/gen_pc_shape.py 1.0; python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}"),
        (f"# type: {kind}; eps = 2^{exp}; route O at 50 digits; inputs rounded to the type; "
        "arguments xm zm sxx sxz szz r"),
        ("# bound rule: |y - o| <= k * eps * scale, scale = |o|; k = 2^j >= 4 x the error of a "
        "numpy mirror of the closed form in the type (in eps scale), at least 16; "
        f"worst mirror error {worst:.3g}; rows dropped (o tiny or k too large): {dropped}"),
        ("# route X: numpy.linalg.eigh in float64: |y - x| <= k * eps * scale + |x - o|; "
        "x kept only within 1e-6 scale of o"),
        ("# errors: InvalidInput:<name> (first invalid, encounter before r) or NoValue "
        "(zero miss distance has no maximum)"),
        "\t".join(COLUMNS),
    ]
    return head + ["\t".join(r) for r in rows]


def bad_input(a: list) -> str:
    """Return the first invalid input, as check_encounter then check_positive."""
    xm, zm, sxx, sxz, szz, r = a
    for n, v in (("xm", xm), ("zm", zm)):
        if not math.isfinite(v):
            return f"InvalidInput:{n}"
    if not math.isfinite(sxz):
        return "InvalidInput:sxz"
    for n, v in (("sxx", sxx), ("szz", szz)):
        if not (math.isfinite(v) and v > 0):
            return f"InvalidInput:{n}"
    if not sxx * szz - sxz * sxz > 0:
        return "InvalidInput:sxz"
    if not (math.isfinite(r) and r > 0):
        return "InvalidInput:r"
    return ""


def main() -> None:
    """Write the data pair."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    dest = ROOT / "tests" / "data"
    dest.mkdir(exist_ok=True)
    for f32 in (False, True):
        lines = build(date, f32=f32)
        (dest / ("pc_shape_f32.tsv" if f32 else "pc_shape.tsv")).write_text(
            "\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
