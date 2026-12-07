"""Fresh oracle points for SVERIF: inputs absent from the fixtures, oracle value at 60 digits.

Covers the normal family and all nine Pc methods (including scale/dilution/shape).
Pc rows include exact binary-input O/S/X references and per-field spec bounds.
Run: python3 tools/sverif/fresh_points.py --date YYYY-MM-DD
[--upstream-src PATH]. Use --audit-quantiles for a read-only exact-input O/X audit.
Needs mpmath, numpy and scipy in the environment (for example a venv under
target/sverif-venv).
"""
import argparse
import importlib
import importlib.util
import math
import pathlib
import platform
import sys
from typing import Any, TypeAlias

import numpy as np

OracleReal: TypeAlias = Any  # Untyped arbitrary-precision values from the oracle environment.
ROOT = pathlib.Path(__file__).resolve().parents[2]
try:
    importlib.import_module("scipy.special")
    SCIPY = "present"
except ModuleNotFoundError:
    # Route O uses mpmath only; scipy is imported by the generator for route X and a version text.
    # The stubs let route O run where scipy is absent. The file header records this.
    import sys
    import types

    for _n in ("scipy", "scipy.special", "scipy.integrate", "scipy.stats"):
        _m = types.ModuleType(_n)
        _m.__version__ = "absent"  # type: ignore[attr-defined]
        sys.modules[_n] = _m
    SCIPY = "absent (route O only)"
mp = importlib.import_module("mpmath")
SPEC = importlib.util.spec_from_file_location("gen_quantile", ROOT / "tools/oracle/gen_quantile.py")
assert SPEC is not None
assert SPEC.loader is not None
GEN = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GEN)

TAIL_X = [-7.3, -2.64, -0.37, 0.013, 0.61, 1.93, 3.47, 5.9, 9.2]
PROB = [1e-14, 3.3e-7, 0.0173, 0.2371, 0.4999999, 0.5000001, 0.7712, 0.9871, 1 - 3e-9]
INTERVALS = [(-1.7, 0.4), (-0.03, 0.05), (0.7, 2.9), (-6.1, 5.3), (1.0, 1.0000001)]
CENTRED = [(0.3, 0.07), (-2.2, 1.9), (5.5, 0.011), (0.0, 3.1)]


def fixture_inputs() -> set[str]:
    """Input texts of every fixture and data row: a fresh point must not equal one."""
    seen: set[str] = set()
    folders = [ROOT / "tests" / "fixtures", ROOT / "tests" / "data"]
    for path in [p for folder in folders for p in folder.glob("*.tsv")]:
        for line in path.read_text().splitlines():
            if not line.startswith("#"):
                seen.update(line.split("\t")[:4])
    return seen


def mass(a: OracleReal, b: OracleReal) -> OracleReal:
    """Route O: probability between the bounds `a` and `b` of a standard normal variable."""
    return mp.erfc(a / mp.sqrt(2)) / 2 - mp.erfc(b / mp.sqrt(2)) / 2


def points(texts: list[str], name: str) -> OracleReal:
    """Return the oracle value of function `name` at the input texts."""
    a = [mp.mpf(t) for t in texts]
    if name == "normal_interval":
        return mass(a[0], a[1])
    if name == "normal_centred":
        return mass(a[0] - a[1], a[0] + a[1])
    return GEN.oracle(name, a[0])


def cases() -> list[tuple[str, list[float]]]:
    """List the function names with their raw inputs."""
    out = [("normal_upper_tail", [x]) for x in TAIL_X]
    for name in ("normal_upper_quantile", "normal_quantile"):
        out += [(name, [p]) for p in PROB]
    out += [("normal_interval", list(i)) for i in INTERVALS]
    return out + [("normal_centred", list(c)) for c in CENTRED]


def audit_quantiles() -> None:
    """Print exact binary-input O/X and spec bounds without writing generated data."""
    special = importlib.import_module("scipy.special")
    path = ROOT / "tests/sverif/generated/fresh_points.tsv"
    print("type\tfunction\targs\texact_binary_O\tscale\tbound\tX\tstored_error/bound")
    count = 0
    for line in path.read_text().splitlines():
        if line.startswith(("#", "type")):
            continue
        columns = line.split("\t")
        tag, name, arg, stored = columns[:4]
        if name not in ("normal_upper_quantile", "normal_quantile"):
            continue
        # float(str) recovers the exact binary value passed to the Rust API.
        a = mp.mpf(float(arg))
        oracle = GEN.oracle(name, a)
        derivative = mp.sqrt(2 * mp.pi) * mp.exp(oracle * oracle / 2)
        scale = abs(oracle) + abs(a) * derivative
        eps = mp.mpf(2) ** (-23 if tag == "f32" else -52)
        bound = 64 * eps * scale
        upstream = special.ndtri(float(arg))
        if name == "normal_upper_quantile":
            upstream = -upstream
        discrepancy = abs(mp.mpf(stored) - oracle) / bound
        values = (mp.nstr(oracle, 60), mp.nstr(scale, 17), mp.nstr(bound, 17),
                  repr(float(upstream)), mp.nstr(discrepancy, 8))
        print("\t".join((tag, name, arg, *values)))
        count += 1
    if not count:
        message = "No quantile rows to audit"
        raise ValueError(message)
    print(f"# audited {count} quantile rows; O at 60 result digits; k=64")


# All Pc references use exact binary values after independent f32/f64 input rounding.
PC_NAMES = ("pc_foster", "pc_chan", "pc_equal_area_square", "pc_max_small_radius",
            "pc_small_radius_scaled", "pc_dilution_scales", "pc_orientation_bounds",
            "pc_max_major_axis", "pc_max_orientation_scale")
PC_CASES = [
    [1.37, -0.43, 3.7, 0.23, 1.9, 0.17],
    [0.037, 0.0002, 0.03, 0.0, 0.0003, 0.007],
    [0.3, 0.31, 1.0, 0.997, 1.0, 0.13],
    [1.37, -0.43, 3.7, 0.23, 1.9, 0.00037],
    [1.37, -0.43, 3.7, 0.23, 1.9, 17.0],
    [4.0, 0.0, 1.0, 0.0, 1.0, 0.1],
]


def pc_modules() -> tuple[OracleReal, OracleReal, OracleReal]:
    """Load repository oracle definitions, never implementation-library source."""
    sys.path.insert(0, str(ROOT / "tools/oracle"))
    return (importlib.import_module("formulas"), importlib.import_module("gen_pc_shape"),
            importlib.import_module("gen_pc_dilution"))


def pc_disk_x(a: list) -> dict:
    """Conditional disk quadrature with an explicit tolerance for small probabilities."""
    integrate = importlib.import_module("scipy.integrate")
    special = importlib.import_module("scipy.special")
    xm, zm, xx, xz, zz, r = a
    sx, conditional = math.sqrt(xx), math.sqrt(zz-xz*xz/xx)
    def chord(t: float) -> float:
        x, half = r*math.sin(t), r*math.cos(t)
        mu = zm + xz/xx*(x-xm)
        lo, hi = (-half-mu)/conditional, (half-mu)/conditional
        mass_x = (special.ndtr(-lo)-special.ndtr(-hi) if lo > 0
                  else special.ndtr(hi)-special.ndtr(lo))
        return half*math.exp(-((x-xm)/sx)**2/2)/(sx*math.sqrt(2*math.pi))*mass_x
    points_x = np.linspace(-math.pi/2, math.pi/2, 65)
    value_x = integrate.quad(chord, -math.pi/2, math.pi/2, points=points_x,
                             epsabs=1e-290, epsrel=1e-11, limit=300)[0]
    return {"-": value_x}

def pc_dilution_s(name: str, a: list) -> list:
    """Eigenbasis density and bracketed log-scale roots, independent of Lambert W."""
    xm, zm, xx, xz, zz, r, t = a
    eigen = mp.eigsy(mp.matrix([[xx, xz], [xz, zz]]))
    lam, vec = eigen
    distance = sum((xm * vec[0, i] + zm * vec[1, i]) ** 2 / lam[i]
                   for i in range(2))
    def density(log_k: OracleReal) -> OracleReal:
        return r * r / (2 * mp.exp(2 * log_k) * mp.sqrt(lam[0] * lam[1])) * mp.exp(
            -distance / (2 * mp.exp(2 * log_k)))
    if name == "pc_small_radius_scaled":
        vals = [density(mp.log(t))]
    else:
        peak = mp.log(mp.sqrt(distance / 2))
        # Bracketed roots share neither Lambert W nor the crate's Halley iteration.
        vals = [mp.exp(mp.findroot(lambda z: mp.log(density(z)) - mp.log(t),
                (peak + lo, peak + hi), solver="bisect", maxsteps=300))
                for lo, hi in ((-30, 0), (0, 30))]
    return vals


def pc_shape_s(name: str, a: list) -> dict:
    """Eigenbasis orientation extrema and numerical stationary points."""
    xm, zm, xx, xz, zz, r = a
    lam, _ = mp.eigsy(mp.matrix([[xx, xz], [xz, zz]]))
    s2, s1, rho = mp.sqrt(lam[0]), mp.sqrt(lam[1]), mp.hypot(xm, zm)
    def density(major: OracleReal, minor: OracleReal) -> OracleReal:
        return r * r / (2 * major * minor) * mp.exp(-rho * rho / (2 * major * major))
    if name == "pc_orientation_bounds":
        return {"min": density(s2, s1), "max": density(s1, s2)}
    power = 1 if name == "pc_max_major_axis" else 2
    optimum = mp.findroot(lambda z: -power + rho * rho / (s1 * s1) * mp.exp(-2*z),
                         mp.log(rho / s1))
    k = mp.exp(optimum)
    return {"pc": density(k * s1, s2 if power == 1 else k * s2), "k": k}


def pc_reference(name: str, a: list, modules: tuple, route: str) -> dict:
    """Dispatch mathematical routes without calling the implementation under test."""
    fm, shape, dilution = modules
    if name == "pc_foster" and route == "X":
        return pc_disk_x(a)
    if name in PC_NAMES[:4]:
        result = getattr(fm, f"{route.lower()}_{name}")(*a)
        return result if isinstance(result, dict) else {"-": result}
    if name in PC_NAMES[4:6]:
        if route == "S":
            vals = pc_dilution_s(name, a)
        else:
            oo, xx = dilution.references([float(v) for v in a],
                                        scaled=name == "pc_small_radius_scaled")
            vals = oo if route == "O" else xx
        keys = ["-"] if name == "pc_small_radius_scaled" else ["low", "high"]
        return dict(zip(keys, vals, strict=True))
    if route == "O":
        return shape.reference(name, a)
    if route == "X":
        return shape.eigh(name, a)
    return pc_shape_s(name, a)


def pc_condition(name: str, a: list, field: str, modules: tuple) -> OracleReal:
    """Seed condition rule, central differences at 40 digits, independent of Rust."""
    scale = abs(pc_reference(name, a, modules, "O")[field])
    with mp.workdps(40):
        for i, value in enumerate(a):
            h = max(abs(value), mp.mpf(1)) * mp.mpf("1e-12")
            plus, minus = a.copy(), a.copy()
            plus[i], minus[i] = value + h, value - h
            upper = pc_reference(name, plus, modules, "O")[field]
            lower = pc_reference(name, minus, modules, "O")[field]
            scale += abs(value * (upper - lower) / (2 * h))
    return scale


def pc_bound(name: str, typed: list, result: tuple,
             *, dtype: type, modules: tuple) -> tuple:
    """Spec k and condition scale, or extension k from an independent numpy mirror."""
    field, o = result
    if name in PC_NAMES[:4]:
        k = {"pc_foster": 256, "pc_chan": 128,
             "pc_equal_area_square": 128, "pc_max_small_radius": 64}[name]
        return pc_condition(name, [mp.mpf(v) for v in typed], field, modules), k
    _, shape, dilution = modules
    if name in PC_NAMES[4:6]:
        mirror = dilution.mirror(typed, dtype, scaled=name == "pc_small_radius_scaled")
        mirror_value = mirror[0 if field in ("-", "low") else 1]
    else:
        mirror_value = shape.reference(name, typed, dtype)[field]
    eps = mp.mpf(float(np.finfo(dtype).eps))
    units = abs(mp.mpf(float(mirror_value)) - o) / (eps * abs(o))
    k = 16
    while k < 4 * units:
        k *= 2
    assert k <= (2**12 if dtype == np.float32 else 2**30)
    return abs(o), k


def pc_case_rows(name: str, raw: list, dtype: type, modules: tuple) -> list[str]:
    """Round inputs first, evaluate all routes and serialize each result field."""
    typed = [float(dtype(v)) for v in raw]
    if name == "pc_small_radius_scaled":
        typed.append(float(dtype(0.73)))
    elif name == "pc_dilution_scales":
        maximum = modules[0].o_pc_max_small_radius(*[mp.mpf(v) for v in typed])["pc"]
        typed.append(float(dtype(float(maximum / 3))))
    a = [mp.mpf(v) for v in typed]
    text = " ".join(repr(v) for v in typed)
    results = [pc_reference(name, a if route != "X" else typed, modules, route)
               for route in ("O", "S", "X")]
    rows = []
    for field, o in results[0].items():
        independent, x = results[1][field], results[2][field]
        scale, k = pc_bound(name, typed, (field, o), dtype=dtype, modules=modules)
        assert abs(independent - o) <= mp.mpf("1e-30") * scale, (name, field)
        assert abs(mp.mpf(x) - o) <= mp.mpf("1e-6") * scale, (name, field, x, o)
        tag = "f32" if dtype == np.float32 else "f64"
        cells = [tag, name, text, mp.nstr(o, 60), "-", field,
                 mp.nstr(scale, 17), str(k), mp.nstr(independent, 60), repr(float(x))]
        rows.append("\t".join(cells))
    return rows


def pc_rows(date: str) -> list[str]:
    """Make per-field Pc rows with spec bounds set without calling the crate."""
    if SCIPY.startswith("absent"):
        message = "SciPy is required for independent Pc route X"
        raise RuntimeError(message)
    modules = pc_modules()
    rows = [
        (f"# Pc generator: fresh_points.py 2.0; date {date}; "
         f"Python {platform.python_version()}; mpmath {mp.__version__}; "
         f"numpy {np.__version__}; scipy {importlib.import_module('scipy').__version__}; "
         "O/S 60 digits"),
        ("# Pc columns: type function args O upstream(-) variant scale k S X; "
         "O/S agreement <= 1e-30 scale; X agreement <= 1e-6 scale"),
        ("# Pc bound: |y-O| <= k eps scale; X <= bound+|X-O|; "
         "original methods: spec k and condition scale; extensions: scale=|O|, "
         "k power of two >=16 and >=4 times independent typed numpy mirror error"),
    ]
    seen = set()
    for folder in ("fixtures", "data"):
        for path in (ROOT / "tests" / folder).glob("*.tsv"):
            seen.update(line.split("\t")[2] for line in path.read_text().splitlines()
                        if not line.startswith("#"))
    for dtype in (np.float64, np.float32):
        for name in PC_NAMES:
            print(f"Pc {dtype.__name__} {name}", flush=True)
            generated = [line for raw in PC_CASES
                         for line in pc_case_rows(name, raw, dtype, modules)]
            assert all(line.split("\t")[2] not in seen for line in generated)
            rows.extend(generated)
    return rows


def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date")
    parser.add_argument("--audit-quantiles", action="store_true")
    parser.add_argument("--upstream-src", default=None)
    parser.add_argument("--pc-only", action="store_true", help="Preserve existing normal rows")
    args = parser.parse_args()
    if args.audit_quantiles:
        with mp.workdps(60):
            audit_quantiles()
        return
    if args.date is None:
        parser.error("--date is required when generating points")
    seen = fixture_inputs()
    upstream = "none" if args.upstream_src is None else "given"
    head = (
        f"# generator: tools/sverif/fresh_points.py {args.date} "
        f"mpmath {mp.__version__} scipy {SCIPY}"
    )
    lines = [f"{head} upstream {upstream}", "type\tfunction\targs\toracle\tupstream"]
    for dtype, tag in ((np.float64, "f64"), (np.float32, "f32")):
        for name, raw in cases():
            texts = [repr(float(dtype(v))) for v in raw]
            if not any(t in seen for t in texts):
                with mp.workdps(60):
                    value = mp.nstr(points(texts, name), 17)
                lines.append(f"{tag}\t{name}\t{' '.join(texts)}\t{value}\t-")
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    if args.pc_only:
        lines = [line for line in out.read_text().splitlines()
                 if "\tpc_" not in line and not line.startswith("# Pc")]
    with mp.workdps(60):
        lines.extend(pc_rows(args.date))
    out.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
