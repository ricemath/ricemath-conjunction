"""Fresh oracle points for SVERIF: inputs absent from the fixtures, oracle value at 60 digits.

Covers the normal family (normal_upper_tail, normal_upper_quantile, normal_quantile,
normal_interval, normal_centred). Run: python3 tools/sverif/fresh_points.py --date YYYY-MM-DD
[--upstream-src PATH]. Use --audit-quantiles for a read-only exact-input O/X audit.
Needs mpmath and numpy in the environment (for example a venv under
target/sverif-venv).
"""
import argparse
import importlib
import importlib.util
import pathlib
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
mp.mp.dps = 60
FSPEC = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
assert FSPEC is not None
assert FSPEC.loader is not None
FORM = importlib.util.module_from_spec(FSPEC)
FSPEC.loader.exec_module(FORM)
SPEC = importlib.util.spec_from_file_location("gen_quantile", ROOT / "tools/oracle/gen_quantile.py")
assert SPEC is not None
assert SPEC.loader is not None
GEN = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GEN)

TAIL_X = [-7.3, -2.64, -0.37, 0.013, 0.61, 1.93, 3.47, 5.9, 9.2]
PROB = [1e-14, 3.3e-7, 0.0173, 0.2371, 0.4999999, 0.5000001, 0.7712, 0.9871, 1 - 3e-9]
INTERVALS = [(-1.7, 0.4), (-0.03, 0.05), (0.7, 2.9), (-6.1, 5.3), (1.0, 1.0000001)]
CENTRED = [(0.3, 0.07), (-2.2, 1.9), (5.5, 0.011), (0.0, 3.1)]


# Geometry and screening: closest_approach, encounter_frame, principal_2d, mahalanobis_2d,
# apsis_gap, encounter_duration. Inputs are rounded to each precision before the oracle call.
GEOMETRY = [
    ("closest_approach", [1.3, -0.7, 2.1, 0.11, 0.23, -0.05, 7.9, 3.3, -4.4, -0.62, 0.17, 0.41]),
    ("closest_approach", [-5.2, 4.1, 0.9, 1.7, -0.3, 0.2, 2.6, -1.9, 3.7, 0.4, 0.9, -1.1]),
    ("encounter_frame", [1.3, -0.7, 2.1, 0.11, 0.23, -0.05, 7.9, 3.3, -4.4, -0.62, 0.17, 0.41]),
    ("encounter_frame", [-5.2, 4.1, 0.9, 1.7, -0.3, 0.2, 2.6, -1.9, 3.7, 0.4, 0.9, -1.1]),
    ("principal_2d", [2.3, 0.71, 1.1]),
    ("principal_2d", [0.37, -0.19, 4.9]),
    ("principal_2d", [3.1, 0.0, 3.1]),
    ("mahalanobis_2d", [1.7, -0.6, 2.2, 0.31, 1.4]),
    ("mahalanobis_2d", [-0.23, 3.9, 5.1, -1.3, 0.8]),
    ("apsis_gap", [7.3, 0.13, 6.1, 0.29]),
    ("apsis_gap", [2.9, 0.61, 3.2, 0.07]),
    ("apsis_gap", [1.9, 0.05, 4.7, 0.18]),
    ("encounter_duration", [0.37, 1.9, 2.3]),
    ("encounter_duration", [1.1, 0.43, 1.7]),
    ("encounter_duration", [3.1, 2.2, 1.3]),
]
GEOMETRY_FIELDS = {
    "closest_approach": ["t", "miss", "speed"],
    "encounter_frame": FORM.FRAME,
    "principal_2d": FORM.PRINCIPAL,
}


def geometry_value(name: str, texts: list[str]) -> list[str]:
    """Route O of the repository oracle (tools/oracle/formulas.py), called, at 60 digits."""
    a = [mp.mpf(t) for t in texts]
    got = getattr(FORM, "o_" + name)(*a)
    got = [got[k] for k in GEOMETRY_FIELDS[name]] if isinstance(got, dict) else [got]
    return [mp.nstr(v, 17) for v in got]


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
        tag, name, arg, stored, _upstream = line.split("\t")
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


def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date")
    parser.add_argument("--audit-quantiles", action="store_true")
    parser.add_argument("--upstream-src", default=None)
    args = parser.parse_args()
    if args.audit_quantiles:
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
                value = mp.nstr(points(texts, name), 17)
                lines.append(f"{tag}\t{name}\t{' '.join(texts)}\t{value}\t-")
    for dtype, tag in ((np.float64, "f64"), (np.float32, "f32")):
        for name, raw in GEOMETRY:
            texts = [repr(float(dtype(v))) for v in raw]
            if not any(t in seen for t in texts):
                value = " ".join(geometry_value(name, texts))
                lines.append(f"{tag}\t{name}\t{' '.join(texts)}\t{value}\t-")
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
