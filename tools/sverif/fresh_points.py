"""Independent normal-family SVERIF references, evaluated at exact binary inputs.

Run in the oracle environment: python -I tools/sverif/fresh_points.py --date YYYY-MM-DD.
No library under test is called. O: erfc/erfinv; S: density quadrature/log-tail
root; X: SciPy ndtr/ndtri or float64 density quadrature. No upstream code read.
"""
import argparse
import importlib
import pathlib
import platform
import struct
from typing import Any, TypeAlias

import numpy as np

OracleReal: TypeAlias = Any
ROOT = pathlib.Path(__file__).resolve().parents[2]
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
special = importlib.import_module("scipy.special")
integrate = importlib.import_module("scipy.integrate")
mp.mp.dps = 60
<<<<<<< HEAD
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
=======
>>>>>>> origin/dev-001

TAIL_X = [-7.3, -2.64, -0.37, 0.013, 0.61, 1.93, 3.47, 5.9, 9.2]
PROB = [1e-14, 3.3e-7, 0.0173, 0.2371, 0.4999999, 0.5000001, 0.7712, 0.9871, 1 - 3e-9]
INTERVALS = [(-1.7, 0.4), (-0.03, 0.05), (0.7, 2.9), (-6.1, 5.3), (1.0, 1.0000001)]
CENTRED = [(0.3, 0.07), (-2.2, 1.9), (5.5, 0.011), (0.0, 3.1), (2.14, 8.6e-5)]


<<<<<<< HEAD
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
=======
def fixture_inputs(dtype: type[np.float32] | type[np.float64]) -> set[tuple[str, tuple[str, ...]]]:
    """Canonical full (function, binary arguments) tuples for this precision."""
    seen = set()
    for folder in (ROOT / "tests/fixtures", ROOT / "tests/data"):
        for path in sorted(folder.glob("*.tsv")):
            if ("_f32" in path.stem) != (dtype == np.float32):
                continue
            for line in path.read_text().splitlines():
                c = line.split("\t")
                if line.startswith("#") or len(c) < 3 or not c[0].startswith("normal_"):
                    continue
                args = tuple(float(dtype(float(v))).hex() for v in c[2].split())
                seen.add((c[0], args))
>>>>>>> origin/dev-001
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


def main() -> None:
    """Write references, recording all routes, bounds, binary tuples and freshness."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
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
<<<<<<< HEAD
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
=======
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
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text("\n".join(lines)+"\n")
>>>>>>> origin/dev-001


if __name__ == "__main__":
    main()
