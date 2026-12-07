"""Independent normal-family SVERIF references, evaluated at exact binary inputs.

Covers the normal family plus RTN/RTN-encounter and ellipsoid extensions.
Run in the oracle environment: python -I tools/sverif/fresh_points.py --date YYYY-MM-DD.
No library under test is called. O: erfc/erfinv; S: density quadrature/log-tail
<<<<<<< HEAD
root; X: SciPy ndtr/ndtri or float64 density quadrature. No upstream code read.
Use --audit-quantiles for a read-only exact-input O/X audit.
=======
root; X: SciPy ndtr/ndtri or float64 density quadrature. Geometry and screening
retain preliminary five-column route-O rows. No upstream code read.
>>>>>>> origin/dev-001
"""
import argparse
import importlib
import importlib.util
import pathlib
import platform
import struct
import sys
from typing import Any, TypeAlias

import numpy as np

OracleReal: TypeAlias = Any
ROOT = pathlib.Path(__file__).resolve().parents[2]
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
special = importlib.import_module("scipy.special")
integrate = importlib.import_module("scipy.integrate")
mp.mp.dps = 60
FSPEC = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
assert FSPEC is not None
assert FSPEC.loader is not None
FORM = importlib.util.module_from_spec(FSPEC)
FSPEC.loader.exec_module(FORM)

TAIL_X = [-7.3, -2.64, -0.37, 0.013, 0.61, 1.93, 3.47, 5.9, 9.2]
PROB = [1e-14, 3.3e-7, 0.0173, 0.2371, 0.4999999, 0.5000001, 0.7712, 0.9871, 1 - 3e-9]
INTERVALS = [(-1.7, 0.4), (-0.03, 0.05), (0.7, 2.9), (-6.1, 5.3), (1.0, 1.0000001)]
CENTRED = [(0.3, 0.07), (-2.2, 1.9), (5.5, 0.011), (0.0, 3.1), (2.14, 8.6e-5)]


<<<<<<< HEAD
def extension_fixture_inputs() -> set[str | tuple[float, ...]]:
    """Input texts of every fixture and data row: a fresh point must not equal one."""
    seen: set[str | tuple[float, ...]] = set()
    folders = [ROOT / "tests" / "fixtures", ROOT / "tests" / "data"]
    for path in [p for folder in folders for p in folder.glob("*.tsv")]:
        for line in path.read_text().splitlines():
            if not line.startswith("#"):
                seen.update(line.split("\t")[:4])
                for cell in line.split("\t"):
                    try:
                        values = tuple(float(v) for v in cell.split("|")[0].split())
                    except ValueError:
                        continue
                    if len(values) >= 6:
                        seen.add(values)
    return seen
=======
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
>>>>>>> origin/dev-001


def fixture_inputs(dtype: type[np.float32] | type[np.float64]) -> set[tuple[str, tuple[str, ...]]]:
    """Canonical full (function, binary arguments) tuples for this precision."""
    seen = set()
    for folder in (ROOT / "tests/fixtures", ROOT / "tests/data"):
        for path in sorted(folder.glob("*.tsv")):
            if ("_f32" in path.stem) != (dtype == np.float32):
                continue
            for line in path.read_text().splitlines():
                c = line.split("\t")
                if line.startswith("#") or len(c) < 3:
                    continue
                if not (c[0].startswith("normal_") or c[0] in {n for n, _ in GEOMETRY}):
                    continue
                args = tuple(float(dtype(float(v))).hex() for v in c[2].split())
                seen.add((c[0], args))
    return seen


def density(x: OracleReal) -> OracleReal:
    """Return the standard normal density for the independent integral route."""
    return mp.exp(-x*x/2) / mp.sqrt(2*mp.pi)


def mass(a: OracleReal, b: OracleReal) -> OracleReal:
    """Route O from complementary error functions (reflect negative intervals)."""
    if b <= 0:
        return mass(-b, -a)
    return (mp.erfc(a/mp.sqrt(2)) - mp.erfc(b/mp.sqrt(2))) / 2


def references(name: str, a: list[OracleReal]) -> tuple[OracleReal, ...]:
    """O, S, X and analytic condition scale at the exact independently rounded inputs."""
    v = a[0]
    if name in ("normal_upper_quantile", "normal_quantile"):
        q = min(v, 1-v)
        # Guard digits retain 60 result digits when 1-2*q is close to one.
        with mp.workdps(max(60, int(-mp.log10(q))+65)):
            o = mp.sqrt(2)*mp.erfinv(1-2*q)
        start = mp.sqrt(-2*mp.log(q))
        s = mp.findroot(lambda z: mp.log(mp.erfc(z/mp.sqrt(2))/2)-mp.log(q),
                        (start, start+1))
        if v > mp.mpf("0.5"):
            o, s = -o, -s
        x = -float(special.ndtri(float(v)))
        if name == "normal_quantile":
            o, s, x = -o, -s, -x
        return o, s, mp.mpf(x), abs(o)+abs(v)/density(o)
    if name == "normal_upper_tail":
        o = mp.erfc(v/mp.sqrt(2))/2
        s = mp.quad(density, [v, max(v, mp.mpf(0)), mp.inf])
        return o, s, mp.mpf(float(special.ndtr(-float(v)))), abs(o)+abs(v*density(v))
    lo, hi = (v, a[1]) if name == "normal_interval" else (v-a[1], v+a[1])
    o = mass(lo, hi)
    mid = (lo+hi)/2
    norm = density(mid)
    s = norm*mp.quad(lambda z: density(z)/norm, [lo, mid, hi])
    if name == "normal_interval":
        scale = abs(o)+abs(lo*density(lo))+abs(hi*density(hi))
        x = (special.ndtr(-float(lo))-special.ndtr(-float(hi)) if lo >= 0
             else special.ndtr(float(hi))-special.ndtr(float(lo)))
    else:
        scale = abs(o)+abs(v*(density(hi)-density(lo)))+abs(a[1]*(density(hi)+density(lo)))
        # Integrate in the original centre/half coordinates, retaining tiny widths.
        x = float(a[1])*integrate.quad(
            lambda t: np.exp(-(float(v)+float(a[1])*t)**2/2)/np.sqrt(2*np.pi), -1, 1)[0]
    return o, s, mp.mpf(float(x)), scale


def cases(dtype: type[np.float32] | type[np.float64]) -> list[tuple[str, list[float], str]]:
    """Fresh base points plus adjacent representable probes at each normal branch."""
    out = [("normal_upper_tail", [x], "tail") for x in TAIL_X]
    for name in ("normal_upper_quantile", "normal_quantile"):
        out += [(name, [p], "inverse") for p in PROB if 0 < dtype(p) < 1]
        for p in (0.25, 0.5, 0.75):
            out += [(name, [float(np.nextafter(dtype(p), dtype(d)))], "inverse-neighbor")
                    for d in (0, 1)]
    out += [("normal_interval", list(i), "interval") for i in INTERVALS]
    out += [("normal_centred", list(c), "centred") for c in CENTRED]
    for h in (np.nextafter(dtype(0.125), dtype(0)), dtype(0.125),
              np.nextafter(dtype(0.125), dtype(1))):
        out += [("normal_centred", [0.37, float(h)], "h=1/8")]
    for c in (np.nextafter(dtype(8), dtype(0)), dtype(8),
              np.nextafter(dtype(8), dtype(16))):
        out += [("normal_centred", [float(c), 0.125], "abs(c)*h=1")]
    for z in (np.nextafter(dtype(0), dtype(-1)), dtype(0),
              np.nextafter(dtype(0), dtype(1))):
        out += [("normal_interval", [float(z), 0.43], "lo=0"),
                ("normal_interval", [-0.43, float(z)], "hi=0")]
    return out


def audit_quantiles() -> None:
    """Print exact binary-input O/X and spec bounds without writing generated data."""
    path = ROOT / "tests/sverif/generated/fresh_points.tsv"
    print("type\tfunction\targs\texact_binary_O\tscale\tbound\tX\tstored_error/bound")
    count = 0
    for line in path.read_text().splitlines():
        if line.startswith(("#", "type")):
            continue
        cells = line.split("\t")
        if len(cells) != 14:
            continue
        tag, name, arg, stored = cells[:4]
        if name not in ("normal_upper_quantile", "normal_quantile"):
            continue
        # float(str) recovers the exact binary value passed to the Rust API.
        a = mp.mpf(float(arg))
        oracle, _secondary, _x, scale = references(name, [a])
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
    """Fresh complete tuples, including near-collinear frames and slow crossings."""
    out = []
    c1 = [3.7, 0.13, -0.21, 2.3, 0.17, 1.1]
    c2 = [1.9, -0.07, 0.11, 4.1, -0.23, 2.7]
    for offset in (0.37, 1.23, -0.81):
        s1 = [17.3, -2.7 + offset, 4.1, 0.31, 2.13, -0.47]
        s2 = [19.1, offset, 3.2, -0.27, 1.71, 0.63]
        tails = [[], c1, c1, s2, s2, s2+c1+c2]
        out.extend((name,s1+tail) for name,tail in zip(EXTENSION_NAMES[:6], tails, strict=True))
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
sys.path.insert(0, str(ROOT / "tools/oracle"))
RTN = importlib.import_module("gen_rtn")
ENCOUNTER = importlib.import_module("gen_encounter_rtn")
dot = RTN.gen.fm.dot
def ellipsoid_value(name: str, args: list[OracleReal], route: str) -> list[OracleReal]:
    """Quadratic O, closest-point half-chord S, NumPy polynomial roots X."""
    a = np.array(args)
    sqrt = np.sqrt if route == "X" else mp.sqrt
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
def extension_value(name: str, args: list[OracleReal], route: str) -> list[OracleReal]:
    """Independent O/S/X defining relations, with every result component returned."""
    sqrt = np.sqrt if route == "X" else mp.sqrt
    if name in EXTENSION_NAMES[:3]:
        return list(RTN.evaluate(*args, name=name, route=route).values())
    if name in EXTENSION_NAMES[3:6] and route != "S":
        dtype = np.float64 if route == "X" else None
        return list(ENCOUNTER.evaluate(*args, name=name, dtype=dtype).values())
    def frame(values: OracleReal) -> OracleReal:
        values = RTN.evaluate(*values, name="rtn_frame", route=route).values()
        return np.array(list(values)).reshape(3, 3)
    if name.startswith("ellipsoid_"):
        return ellipsoid_value(name,args,route)
    a = np.array(args)
    def cov(values: OracleReal) -> OracleReal:
        xx, xy, xz, yy, yz, zz = values
        return np.array([[xx, xy, xz], [xy, yy, yz], [xz, yz, zz]])
    f = frame(args[:6])
    dr, dv = a[6:9]-a[:3], a[9:12]-a[3:6]
    if name == "relative_state_rtn":
        return list(f @ dr) + list(f @ dv)
    miss = dr-dot(dr, dv)/dot(dv, dv)*dv
    if name == "miss_vector_rtn":
        return list(f @ miss)
    g = frame(args[6:12])
    c = (f.T @ cov(a[12:18]) @ f
         + g.T @ cov(a[18:24]) @ g)
    y, x = dv/sqrt(dot(dv, dv)), miss/sqrt(dot(miss, miss))
    z = np.cross(x, y)
    plane = np.array([x, z])
    m = plane @ c @ plane.T
    return [sqrt(dot(miss, miss)), 0, m[0, 0], m[0, 1], m[1, 1]]
def extension_lines() -> list[str]:
    """Emit every component with independent S/X and condition bounds."""
    lines = [
        f"# ext v2: py {platform.python_version()} mp {mp.__version__} np {np.__version__}",
        "# O/S exact binary inputs at 60 dps; scale=|O|+sum|a*dO/da| via mp.diff; X=NumPy",
        "# k follows extension specs; columns: type function args component O S X scale k",
    ]
    existing = extension_fixture_inputs()
    for dtype, tag in ((np.float64, "f64"), (np.float32, "f32")):
        for name, raw in extension_cases():
            texts = [repr(float(dtype(v))) for v in raw]
            text = " ".join(texts)
            assert tuple(float(t) for t in texts) not in existing, f"not fresh: {name} {text}"
            a = [mp.mpf(float(t)) for t in texts]
            o = extension_value(name, a, "O")
            s = extension_value(name, a, "S")
            x = extension_value(name, [float(t) for t in texts], "X")
            scales = []
            for j, value in enumerate(o):
                def component(*values: OracleReal, j: int = j, name: str = name) -> OracleReal:
                    return extension_value(name, list(values), "O")[j]
                scales.append(abs(value) + sum(abs(v*mp.diff(component, a, tuple(
                    int(i == k) for k in range(len(a))))) for i, v in enumerate(a) if v))
            for j, (ov, sv, xv, scale) in enumerate(zip(o, s, x, scales, strict=True)):
                k = 32 if name.startswith("ellipsoid_") else 64
                if name in EXTENSION_NAMES[3:6]:
                    ratio = 4*abs(mp.mpf(float(xv))-ov)/(mp.mpf(2)**-52*scale) if scale else 0
                    k = max(16, 2**int(mp.ceil(mp.log(max(1, ratio), 2))))
                assert abs(ov-sv) <= mp.mpf("1e-45")*max(1, scale)
                assert abs(ov-float(xv)) <= mp.mpf("1e-6")*max(1, scale)
                values = [mp.nstr(v, 60) for v in (ov, sv, mp.mpf(float(xv)), scale)]
                lines.append("\t".join((tag, name, text, str(j), *values, str(k))))
    return lines
def main() -> None:
    """Write references, recording all routes, bounds, binary tuples and freshness."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date")
    parser.add_argument("--audit-quantiles", action="store_true")
    args = parser.parse_args()
    if args.audit_quantiles:
        audit_quantiles()
        return
    if args.date is None:
        parser.error("--date is required unless --audit-quantiles is used")
    lines = [
        (f"# generator: tools/sverif/fresh_points.py 2; date {args.date}; "
        f"python {platform.python_version()}; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}; 60 digits"),
        "# inputs: exact binary f32/f64 rounded before O/S/X; bits: big-endian IEEE hex",
        "# scale=|O|+sum |a_i dO/da_i|; k=32 mass/tail, 64 inverse; bound=k*eps*scale",
        "# oracle_residual=O-f64(O); replay records actual errors including this residual",
        "# freshness: full function/binary tuple absent from same-type fixtures/data",
        "type\tfunction\targs\toracle\toracle_residual\tscale\tk\ts\tx\ts_error\tx_error\tfresh\tinput_bits\tcase",
    ]
    for dtype, tag in ((np.float64, "f64"), (np.float32, "f32")):
        seen = fixture_inputs(dtype)
        emitted = set()
        for name, raw, case in cases(dtype):
            values = [float(dtype(v)) for v in raw]
            bits = tuple(v.hex() for v in values)
            key = (name, bits)
            if key in seen or key in emitted:
                continue
            emitted.add(key)
            a = [mp.mpf(v) for v in values]  # NOT mp.mpf(repr(v)): exact binary input.
            o, s, x, scale = references(name, a)
            assert abs(o-s) <= mp.mpf("1e-50")*scale, (name, values, o, s)
            assert abs(o-x) <= mp.mpf("1e-6")*scale, (name, values, o, x)
            k = 64 if "quantile" in name else 32
            encoded = " ".join(struct.pack(">f" if tag == "f32" else ">d", v).hex()
                               for v in values)
            fields = [tag, name, " ".join(repr(v) for v in values), mp.nstr(o, 60),
                      mp.nstr(o-mp.mpf(float(o)), 60), mp.nstr(scale, 60), str(k),
                      mp.nstr(s, 60), mp.nstr(x, 60), mp.nstr(abs(o-s), 17),
                      mp.nstr(abs(o-x), 17), "true", encoded, case]
            lines.append("\t".join(fields))
<<<<<<< HEAD
    lines.extend(extension_lines())
=======
    for dtype, tag in ((np.float64, "f64"), (np.float32, "f32")):
        seen = fixture_inputs(dtype)
        for name, raw in GEOMETRY:
            values = [float(dtype(v)) for v in raw]
            if (name, tuple(v.hex() for v in values)) in seen:
                continue
            texts = [repr(v) for v in values]
            value = " ".join(geometry_value(name, texts))
            lines.append(f"{tag}\t{name}\t{' '.join(texts)}\t{value}\t-")
>>>>>>> origin/dev-001
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text("\n".join(lines)+"\n")


if __name__ == "__main__":
    main()
