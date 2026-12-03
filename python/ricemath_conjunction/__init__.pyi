# Copyright (c) 2026 Kevin J. Rice
# Types of the public names.

from dataclasses import dataclass
from enum import IntEnum

__all__ = [
    "ConjunctionError",
    "Encounter",
    "InvalidInputError",
    "Kind",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "Pair",
    "PanicError",
    "PcMax",
    "Principal2",
    "UnknownError",
    "__version__",
    "mahalanobis_2d",
    "mahalanobis_2d_f32",
    "normal_centred",
    "normal_centred_f32",
    "normal_interval",
    "normal_interval_f32",
    "normal_quantile",
    "normal_quantile_f32",
    "normal_upper_quantile",
    "normal_upper_quantile_f32",
    "normal_upper_tail",
    "normal_upper_tail_f32",
    "pc_chan",
    "pc_chan_f32",
    "pc_dilution_scales",
    "pc_dilution_scales_f32",
    "pc_max_major_axis",
    "pc_max_major_axis_f32",
    "pc_max_orientation_scale",
    "pc_max_orientation_scale_f32",
    "pc_max_small_radius",
    "pc_max_small_radius_f32",
    "pc_orientation_bounds",
    "pc_orientation_bounds_f32",
    "pc_small_radius",
    "pc_small_radius_f32",
    "pc_small_radius_scaled",
    "pc_small_radius_scaled_f32",
    "principal_2d",
    "principal_2d_f32",
]
__version__: str

@dataclass(frozen=True)
class Encounter:
    xm: float
    zm: float
    sxx: float
    sxz: float
    szz: float

@dataclass(frozen=True)
class Principal2:
    var_major: float
    var_minor: float
    angle: float

@dataclass(frozen=True)
class PcMax:
    pc: float
    k: float

@dataclass(frozen=True)
class Pair:
    lo: float
    hi: float

class Kind(IntEnum):
    INVALID_INPUT = 1
    NO_VALUE = 2
    NO_CONVERGENCE = 3
    NULL_POINTER = 4
    PANIC = 5
    UNKNOWN_ERROR = 6

class LibraryNotFoundError(OSError): ...

class ConjunctionError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

class InvalidInputError(ConjunctionError, ValueError): ...
class NoValueError(ConjunctionError, ArithmeticError): ...
class NoConvergenceError(ConjunctionError, ArithmeticError): ...
class NullPointerError(ConjunctionError, ValueError): ...
class PanicError(ConjunctionError, RuntimeError): ...
class UnknownError(ConjunctionError, RuntimeError): ...

def principal_2d(sxx: float, sxy: float, syy: float) -> Principal2: ...
def principal_2d_f32(sxx: float, sxy: float, syy: float) -> Principal2: ...
def mahalanobis_2d(e: Encounter) -> float: ...
def mahalanobis_2d_f32(e: Encounter) -> float: ...
def pc_small_radius(e: Encounter, r: float) -> float: ...
def pc_small_radius_f32(e: Encounter, r: float) -> float: ...
def pc_max_small_radius(e: Encounter, r: float) -> PcMax: ...
def pc_max_small_radius_f32(e: Encounter, r: float) -> PcMax: ...
def pc_orientation_bounds(e: Encounter, r: float) -> Pair: ...
def pc_orientation_bounds_f32(e: Encounter, r: float) -> Pair: ...
def pc_max_major_axis(e: Encounter, r: float) -> PcMax: ...
def pc_max_major_axis_f32(e: Encounter, r: float) -> PcMax: ...
def pc_max_orientation_scale(e: Encounter, r: float) -> PcMax: ...
def pc_max_orientation_scale_f32(e: Encounter, r: float) -> PcMax: ...
def pc_small_radius_scaled(e: Encounter, r: float, k: float) -> float: ...
def pc_small_radius_scaled_f32(e: Encounter, r: float, k: float) -> float: ...
def pc_dilution_scales(e: Encounter, r: float, threshold: float) -> Pair: ...
def pc_dilution_scales_f32(e: Encounter, r: float, threshold: float) -> Pair: ...
def pc_chan(e: Encounter, r: float) -> float: ...
def pc_chan_f32(e: Encounter, r: float) -> float: ...
def normal_interval(lo: float, hi: float) -> float: ...
def normal_interval_f32(lo: float, hi: float) -> float: ...
def normal_centred(centre: float, half: float) -> float: ...
def normal_centred_f32(centre: float, half: float) -> float: ...
def normal_upper_tail(x: float) -> float: ...
def normal_upper_tail_f32(x: float) -> float: ...
def normal_upper_quantile(q: float) -> float: ...
def normal_upper_quantile_f32(q: float) -> float: ...
def normal_quantile(p: float) -> float: ...
def normal_quantile_f32(p: float) -> float: ...
