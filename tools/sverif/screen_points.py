"""Generate independent screen endpoint and finite-extreme evidence, without Rust.

O uses conic apsides and the factored chord. S uses the conic-radius equation
and the normalized quadratic roots. Inputs are rounded separately before either
route. Subnormal expected results are rounded to the caller type; the replay
requires those exact bits when k*eps*scale is below half a subnormal unit.
"""
from __future__ import annotations

import platform
from pathlib import Path
from typing import Any, TypeAlias

import mpmath as mp
import numpy as np

OracleReal: TypeAlias = Any
ROOT = Path(__file__).resolve().parents[2]


def cases(dtype: type) -> list[tuple[str, list[float]]]:
    """Vary every screen argument through finite specials and domain neighbors."""
    tiny = float(np.nextafter(dtype(0), dtype(1)))
    normal = float(np.finfo(dtype).tiny)
    maximum = float(np.finfo(dtype).max)
    values = [-maximum, -1.0, -tiny, -0.0, 0.0, tiny,
              float(np.nextafter(dtype(normal), dtype(0))), normal,
              float(np.nextafter(dtype(1), dtype(0))), 1.0,
              float(np.nextafter(dtype(1), dtype(2))), maximum]
    rows = []
    for name, default in (("apsis_gap", [2.3, 0.1, 3.7, 0.2]),
                          ("encounter_duration", [0, 1, 1])):
        for i in range(len(default)):
            for value in values:
                a = [float(dtype(v)) for v in default]
                a[i] = value
                rows.append((name, a))
    for d in (tiny, normal, maximum):
        rows.extend((("encounter_duration", [0, d, d]),
                     ("encounter_duration", [float(dtype(d / 2)), d, d])))
    # Both adjacent sides of zero speed/radius and tangent miss are above.
    # Neighbors of the equal-apsis decisions select each max/min branch.
    for neighbor in (np.nextafter(dtype(2), dtype(0)), dtype(2),
                     np.nextafter(dtype(2), dtype(3))):
        rows.extend(("apsis_gap", [2, e, float(neighbor), e]) for e in (0, 0.25))
    # Equal periapses (1.5) and equal apoapses (3), with unequal eccentricities.
    for centre, e1, e2 in ((3, 0.25, 0.5), (2, 0.5, 0.5)):
        rows.extend(("apsis_gap", [2 if centre == 3 else 3,
                                  e1 if centre == 3 else 0, float(neighbor), e2])
                    for neighbor in (np.nextafter(dtype(centre), dtype(0)), dtype(centre),
                                     np.nextafter(dtype(centre), dtype(centre + 1))))
    # The gap crosses zero when the second periapsis meets the first apoapsis.
    rows.extend(("apsis_gap", [2, 0.5, float(neighbor), 0.25])
                for neighbor in (np.nextafter(dtype(4), dtype(0)), dtype(4),
                                 np.nextafter(dtype(4), dtype(5))))
    rows.extend(("encounter_duration", [float(np.nextafter(dtype(maximum), dtype(0))),
                                        speed, maximum]) for speed in (0.5, 1, 2))
    return rows


def invalid(name: str, a: list[float]) -> str:
    """Classify domains in signature order, independently of implementation."""
    fields = ("a1", "e1", "a2", "e2") if name == "apsis_gap" else ("miss", "speed", "d")
    for field, value in zip(fields, a, strict=True):
        valid = 0 <= value < 1 if field.startswith("e") else (
            value >= 0 if field == "miss" else value > 0)
        if not valid:
            return field
    return "-"


def reference(name: str, a: list[OracleReal], route: str) -> OracleReal:
    """Conic radii or roots of the normalized straight-path equation."""
    if name == "apsis_gap":
        a1, e1, a2, e2 = a
        def radii(axis: OracleReal, ecc: OracleReal) -> tuple[OracleReal, OracleReal]:
            if route == "O":
                return axis * (1 - ecc), axis * (1 + ecc)
            parameter = axis * (1 - ecc * ecc)
            return parameter / (1 + ecc), parameter / (1 - ecc)
        q1, p1 = radii(a1, e1)
        q2, p2 = radii(a2, e2)
        return max(q1, q2) - min(p1, p2)
    miss, speed, d = a
    if miss >= d:
        return mp.mpf(0)
    if route == "O":
        return 2 * mp.sqrt(d - miss) * mp.sqrt(d + miss) / speed
    root = mp.sqrt(1 - (miss / d)**2) * d / speed
    return root - (-root)


def main() -> None:
    """Write exact-input O/S, analytic condition scales, and domain decisions."""
    lines = [(f"# tools/sverif/screen_points.py; Python {platform.python_version()}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; O/S 800 digits"),
             "# type function args error O-rounded S-rounded scale k; k=32 (screen spec)",
             "# O/S agreement <=1e-700 max(1,|O|); exact-bit subnormal replay"]
    # Retain differences across the entire finite exponent range (including S conic radii).
    with mp.workdps(800):
        for dtype, tag in ((np.float64, "f64"), (np.float32, "f32")):
            for name, values in cases(dtype):
                text = " ".join(map(repr, values))
                error = invalid(name, values)
                if error != "-":
                    lines.append(f"{tag}\t{name}\t{text}\t{error}\t-\t-\t-\t32")
                    continue
                a = [mp.mpf(v) for v in values]
                o, s = (reference(name, a, route) for route in ("O", "S"))
                assert abs(o - s) <= mp.mpf("1e-700") * max(1, abs(o)), (name, a)
                if abs(o) > mp.mpf(float(np.finfo(dtype).max)):
                    lines.append(f"{tag}\t{name}\t{text}\tNoValue\t-\t-\t-\t32")
                    continue
                # Analytic screen condition scale; branch ties use the larger bound.
                if name == "apsis_gap":
                    a1, e1, a2, e2 = a
                    scale = abs(o) + a1*(1+2*e1) + a2*(1+2*e2)
                elif a[0] < a[2]:
                    m, _, d = a
                    scale = abs(o) * (2 + (m*m+d*d)/(d*d-m*m))
                else:
                    scale = abs(o)
                rounded = [repr(float(dtype(float(v)))) for v in (o, s)]
                lines.append("\t".join((tag, name, text, "-", *rounded,
                                        str(mp.nstr(scale, 20)), "32")))
    # Group records by precision; pipes delimit records within a physical TSV line.
    packed = lines[:3] + ["|".join(row for row in lines[3:] if row.startswith(tag + "\t"))
                          for tag in ("f64", "f32")]
    (ROOT / "tests/sverif/generated/screen_points.tsv").write_text("\n".join(packed) + "\n")


if __name__ == "__main__":
    main()
