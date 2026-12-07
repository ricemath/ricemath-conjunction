"""Fresh oracle points for SVERIF: inputs absent from the fixtures, oracle value at 60 digits.

Covers the normal family (normal_upper_tail, normal_upper_quantile, normal_quantile,
normal_interval, normal_centred), RTN/RTN-encounter and ellipsoid extensions.
Run: python3 tools/sverif/fresh_points.py --date YYYY-MM-DD
[--upstream-src PATH]. Use --audit-quantiles for a read-only exact-input O/X audit.
Needs mpmath and numpy in the environment (for example a venv under
target/sverif-venv).
"""
import argparse
import importlib
import importlib.util
import pathlib
import platform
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
        cells = line.split("\t")
        if len(cells) != 5:
            continue
        tag, name, arg, stored, _upstream = cells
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


EXTENSION_NAMES = (
    "rtn_frame", "cov_rtn_to_inertial", "cov_inertial_to_rtn",
    "relative_state_rtn", "miss_vector_rtn", "encounter_plane_rtn",
    "ellipsoid_entry_exit", "ellipsoid_duration",
)


def extension_cases() -> list[tuple[str, list[float]]]:
    """Fresh complete input tuples, including rounded neighbors and slow crossings."""
    out = []
    c1 = [3.7, 0.13, -0.21, 2.3, 0.17, 1.1]
    c2 = [1.9, -0.07, 0.11, 4.1, -0.23, 2.7]
    for offset in (0.37, 1.23, -0.81):
        s1 = [17.3, -2.7 + offset, 4.1, 0.31, 2.13, -0.47]
        s2 = [19.1, offset, 3.2, -0.27, 1.71, 0.63]
        for name in EXTENSION_NAMES[:6]:
            args = s1.copy()
            if name.startswith("cov_"):
                args += c1
            elif name in EXTENSION_NAMES[3:6]:
                args += s2
                if name == "encounter_plane_rtn":
                    args += c1 + c2
            out.append((name, args))
        # Distinct, defined near-collinear frame in both caller types.
        out.append(("rtn_frame", [1.0, 0.0, 0.0, 1.0, 2.0 ** -20, offset * 2.0 ** -20]))
    for p, v, axes in (
        ([-3.7, 0.31, -0.27], [0.83, -0.07, 0.11], [2.3, 1.7, 1.1]),
        ([3.7, 0.31, -0.27], [0.83, 0.07, -0.11], [2.3, 1.7, 1.1]),
        ([0.17, -0.23, 0.31], [0.43, 0.19, -0.13], [1.3, 2.1, 0.9]),
        ([-2.7, 1.0 - 2.0 ** -22, 0.0], [0.73, 0.0, 0.0], [1.0]*3),
        ([-2.7, 0.37, 0.0], [2.0 ** -70, 0.0, 0.0], [1.0]*3),
    ):
        out.extend((name, p + v + axes) for name in EXTENSION_NAMES[6:])
    return out


def dot(a: OracleReal, b: OracleReal) -> OracleReal:
    """Scalar defining inner product."""
    return sum(x*y for x, y in zip(a, b, strict=True))


def extension_frame(state: list[OracleReal], route: str) -> OracleReal:
    """Cross-product O/X, independent Gram-Schmidt S; exact arithmetic for O/S."""
    r, v = np.array(state[:3]), np.array(state[3:6])
    sqrt = np.sqrt if route == "X" else mp.sqrt
    def unit(a: OracleReal) -> OracleReal:
        return a / sqrt(dot(a, a))
    x = unit(r)
    if route == "S":
        y = unit(v-dot(v, x)*x)
        z = np.cross(x, y)
    else:
        z = unit(np.cross(r, v))
        y = np.cross(z, x)
    return np.array([x, y, z])


def extension_congruence(f: OracleReal, c: OracleReal, route: str) -> OracleReal:
    """O scalar defining sums; S/X independent matrix products."""
    if route != "O":
        return f @ c @ f.T
    return np.array([[sum(f[i, a]*c[a, b]*f[j, b] for a in range(3) for b in range(3))
                      for j in range(len(f))] for i in range(len(f))])


def extension_inputs() -> set[tuple[float, ...]]:
    """Compare full numeric tuples, including packed ellipsoid reference cells."""
    seen = set()
    for folder in (ROOT / "tests/fixtures", ROOT / "tests/data"):
        for path in folder.glob("*.tsv"):
            for line in path.read_text().splitlines():
                if line.startswith("#"):
                    continue
                for cell in line.split("\t"):
                    try:
                        values = tuple(float(v) for v in cell.split("|")[0].split())
                    except ValueError:
                        continue
                    if len(values) >= 6:
                        seen.add(values)
    return seen


def extension_value(name: str, args: list[OracleReal], route: str) -> list[OracleReal]:
    """Independent O/S/X defining relations, with every result component returned."""
    sqrt = np.sqrt if route == "X" else mp.sqrt
    a = np.array(args)
    if name.startswith("ellipsoid_"):
        p, q = a[:3]/a[6:], a[3:6]/a[6:]
        aa, bb, cc = dot(q, q), dot(p, q), dot(p, p)-1
        if route == "X":
            roots = sorted(np.roots([aa, 2*bb, cc]))
        elif route == "S":
            centre = -bb/aa
            half = sqrt((1-dot(p+centre*q, p+centre*q))/aa)
            roots = [centre-half, centre+half]
        else:
            root = sqrt(bb*bb-aa*cc)
            roots = [(-bb-root)/aa, (-bb+root)/aa]
        return [roots[1]-roots[0]] if name.endswith("duration") else roots
    def cov(values: OracleReal) -> OracleReal:
        xx, xy, xz, yy, yz, zz = values
        return np.array([[xx, xy, xz], [xy, yy, yz], [xz, yz, zz]])
    f = extension_frame(args[:6], route)
    if name == "rtn_frame":
        return list(f.flat)
    if name.startswith("cov_"):
        m = extension_congruence(f.T if name == "cov_rtn_to_inertial" else f, cov(a[6:]), route)
        return [m[0, 0], m[0, 1], m[0, 2], m[1, 1], m[1, 2], m[2, 2]]
    dr, dv = a[6:9]-a[:3], a[9:12]-a[3:6]
    if name == "relative_state_rtn":
        return list(f @ dr) + list(f @ dv)
    miss = dr-dot(dr, dv)/dot(dv, dv)*dv
    if name == "miss_vector_rtn":
        return list(f @ miss)
    g = extension_frame(args[6:12], route)
    c = (extension_congruence(f.T, cov(a[12:18]), route)
         + extension_congruence(g.T, cov(a[18:24]), route))
    y = dv/sqrt(dot(dv, dv))
    z = np.cross(dr, y)
    z = z/sqrt(dot(z, z))
    x = np.cross(y, z)
    if route == "S":
        x = miss/sqrt(dot(miss, miss))
        z = np.cross(x, y)
    m = extension_congruence(np.array([x, z]), c, route)
    return [sqrt(dot(miss, miss)), 0, m[0, 0], m[0, 1], m[1, 1]]


def extension_lines() -> list[str]:
    """Emit every component with independent S/X and input-condition bounds."""
    lines = [
        "# extensions v1: O/S 60 dps; exact caller binary inputs; scale=|O|+sum |a*dO/da|",
        (f"# Python {platform.python_version()} mpmath {mp.__version__} "
         f"numpy {np.__version__}; X=NumPy"),
        ("# k: RTN 64; encounter per-part power-of-two >=16 "
         "and >=4*X-error/(eps64*scale); ellipsoid 32"),
        "# extension columns: type function args component O S X scale k",
    ]
    existing = extension_inputs()
    for dtype, tag in ((np.float64, "f64"), (np.float32, "f32")):
        for name, raw in extension_cases():
            texts = [repr(float(dtype(v))) for v in raw]
            text = " ".join(texts)
            if tuple(float(t) for t in texts) in existing:
                message = f"not fresh: {name} {text}"
                raise ValueError(message)
            # mp.mpf(float) imports the exact binary caller input, not its decimal printout.
            a = [mp.mpf(float(t)) for t in texts]
            o = extension_value(name, a, "O")
            s = extension_value(name, a, "S")
            x = extension_value(name, [float(t) for t in texts], "X")
            scales = [abs(v) for v in o]
            for i, value in enumerate(a):
                if not value:
                    continue
                h = abs(value) * mp.mpf(2)**-65
                plus, minus = a.copy(), a.copy()
                plus[i], minus[i] = value+h, value-h
                hi = extension_value(name, plus, "O")
                lo = extension_value(name, minus, "O")
                for j, (up, down) in enumerate(zip(hi, lo, strict=True)):
                    scales[j] += abs(value*(up-down)/(2*h))
            for j, (ov, sv, xv, scale) in enumerate(zip(o, s, x, scales, strict=True)):
                k = 32 if name.startswith("ellipsoid_") else 64
                if name in EXTENSION_NAMES[3:6]:
                    # Spec: power-of-two k >=16, >=4 times independent X error / eps scale.
                    ratio = 4*abs(mp.mpf(float(xv))-ov)/(mp.mpf(2)**-52*scale) if scale else 0
                    k = max(16, 2**int(mp.ceil(mp.log(max(1, ratio), 2))))
                assert abs(ov-sv) <= mp.mpf("1e-45")*max(1, scale)
                assert abs(ov-float(xv)) <= mp.mpf("1e-6")*max(1, scale)
                values = [mp.nstr(v, 60) for v in (ov, sv, mp.mpf(float(xv)), scale)]
                lines.append("\t".join((tag, name, text, str(j), *values, str(k))))
    return lines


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
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    lines.extend(extension_lines())
    out.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
