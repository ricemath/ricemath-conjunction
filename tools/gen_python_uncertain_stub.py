#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Add the measured overload after the plain signature of each in-scope function of the Python stub.

Run: python3 -I tools/gen_python_uncertain_stub.py
The plain signature stays first and unchanged. The script is idempotent.
"""

import re
from pathlib import Path

STUB = Path(__file__).resolve().parents[1] / "python/pyrmathconjunction/__init__.pyi"
IN_SCOPE = (
    "principal_2d pc_small_radius pc_max_small_radius pc_orientation_bounds pc_max_major_axis "
    "pc_max_orientation_scale pc_small_radius_scaled pc_dilution_scales pc_chan pc_foster "
    "pc_equal_area_square normal_interval normal_centred normal_upper_tail normal_upper_quantile "
    "normal_quantile apsis_gap encounter_duration"
).split()
RESULT = {
    "float": "Measured",
    "Principal2": "MeasuredPrincipal2",
    "PcMax": "MeasuredPcMax",
    "Pair": "MeasuredPair",
}
TYPES = '''
class Uncertain(Protocol):
    """An object with a nominal value and a standard deviation."""

    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

@dataclass(frozen=True)
class Measured:
    value: float
    std_dev: float
    note: int

@dataclass(frozen=True)
class MeasuredPrincipal2:
    var_major: Measured
    var_minor: Measured
    angle: Measured

@dataclass(frozen=True)
class MeasuredPcMax:
    pc: Measured
    k: Measured

@dataclass(frozen=True)
class MeasuredPair:
    lo: Measured
    hi: Measured

@dataclass(frozen=True)
class MeasuredEncounter:
    xm: float | Uncertain
    zm: float | Uncertain
    sxx: float | Uncertain
    sxz: float | Uncertain
    szz: float | Uncertain
'''
DEF = re.compile(r"^def (\w+)\((.*)\) -> (\w+): \.\.\.$")


def main() -> None:
    """Rewrite the stub in place."""
    lines = STUB.read_text(encoding="utf-8").split("\n")
    out: list[str] = []
    for line in lines:
        match = DEF.match(line)
        base = match.group(1).removesuffix("_f32") if match else ""
        done = bool(out) and out[-1] == "@overload"
        if match and base in IN_SCOPE and match.group(3) in RESULT and not done:
            params = []
            for part in match.group(2).split(", "):
                name, kind = part.split(": ")
                wide = "Encounter | MeasuredEncounter" if kind == "Encounter" else "float | Uncertain"
                params.append(f"{name}: {wide}")
            out += [
                "@overload",
                line,
                "@overload",
                f"def {match.group(1)}({', '.join(params)}) -> {RESULT[match.group(3)]}: ...",
            ]
        else:
            out.append(line)
    text = "\n".join(out)
    if "class Uncertain(Protocol)" not in text:
        text = text.replace("from enum import IntEnum\n", "from enum import IntEnum\n", 1)
        text = text.replace(
            "from types import ModuleType\n",
            "from types import ModuleType\nfrom typing import Protocol, overload\n",
            1,
        )
        marker = "@dataclass(frozen=True)\nclass Cov3:"
        text = text.replace(marker, TYPES.lstrip("\n") + "\n" + marker, 1)
    STUB.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
