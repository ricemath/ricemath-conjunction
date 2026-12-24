# Copyright (c) 2026 Kevin J. Rice
"""Add the measured overload after the plain signature of each in-scope function.

Run: python3 -I tools/gen_python_uncertain_stub.py
The plain signature stays first and unchanged. The script is idempotent.
"""

import re
from pathlib import Path

STUB = Path(__file__).resolve().parents[1] / "python/pyrmathconjunction/__init__.pyi"
IN_SCOPE = (
    "principal_2d",
    "pc_small_radius",
    "pc_max_small_radius",
    "pc_orientation_bounds",
    "pc_max_major_axis",
    "pc_max_orientation_scale",
    "pc_small_radius_scaled",
    "pc_dilution_scales",
    "pc_chan",
    "pc_foster",
    "pc_equal_area_square",
    "normal_interval",
    "normal_centred",
    "normal_upper_tail",
    "normal_upper_quantile",
    "normal_quantile",
    "apsis_gap",
    "encounter_duration",
)
RESULT = {
    "float": "Measured",
    "Principal2": "MeasuredPrincipal2",
    "PcMax": "MeasuredPcMax",
    "Pair": "MeasuredPair",
}
TYPES = '''class Uncertain(Protocol):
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
MAX_LINE = 100
WIDE_ENCOUNTER = "Encounter | MeasuredEncounter"


def _overload(match: re.Match[str]) -> str:
    """Return the measured overload line for a plain signature."""
    params = []
    for part in match.group(2).split(", "):
        name, kind = part.split(": ")
        wide = WIDE_ENCOUNTER if kind == "Encounter" else "float | Uncertain"
        params.append(f"{name}: {wide}")
    return f"def {match.group(1)}({', '.join(params)}) -> {RESULT[match.group(3)]}: ..."


def _wrap(line: str) -> str:
    """Return a measured overload line over 100 characters as one parameter per line."""
    match = re.match(r"^def (\w+)\((.*)\) -> (Measured\w*): \.\.\.$", line)
    if not match or len(line) <= MAX_LINE:
        return line
    params = "".join(f"    {part},\n" for part in match.group(2).split(", "))
    return f"def {match.group(1)}(\n{params}) -> {match.group(3)}: ..."


def main() -> None:
    """Rewrite the stub in place."""
    out: list[str] = []
    for line in STUB.read_text(encoding="utf-8").split("\n"):
        match = DEF.match(line)
        base = match.group(1).removesuffix("_f32") if match else ""
        done = bool(out) and out[-1] == "@overload"
        if match and base in IN_SCOPE and match.group(3) in RESULT and not done:
            out += ["@overload", line, "@overload", _overload(match)]
        else:
            out.append(line)
    text = "\n".join(_wrap(line) for line in out)
    head = "# pyright: reportOverlappingOverload=false\n"
    if head not in text:
        first, _, rest = text.partition("\n")
        text = first + "\n" + head + rest
    doc = '    """An object with a nominal value and a standard deviation."""\n\n'
    text = text.replace(doc, "")
    if "class Uncertain(Protocol)" not in text:
        text = text.replace(
            "from types import ModuleType\n",
            "from types import ModuleType\nfrom typing import Protocol, overload\n",
            1,
        )
        marker = "@dataclass(frozen=True)\nclass Cov3:"
        text = text.replace(marker, TYPES + marker, 1)
    STUB.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
