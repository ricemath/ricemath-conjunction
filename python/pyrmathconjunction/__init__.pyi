# Copyright (c) 2026 Kevin J. Rice
# pyright: reportOverlappingOverload=false
# Types of the public names.

from dataclasses import dataclass
from enum import IntEnum
from fractions import Fraction
from types import ModuleType
from typing import Protocol, TypeAlias, overload

class Float32(Protocol):
    """A numpy.float32 scalar, accepted without a runtime NumPy import."""

    @property
    def itemsize(self) -> int: ...
    def __float__(self) -> float: ...

RealInput: TypeAlias = float | Fraction | Float32

# The compiled pyo3 module in use, or None when the ctypes layer is in use.
_compiled: ModuleType | None

__all__ = [
    "Approach",
    "ConjunctionError",
    "Cov3",
    "Encounter",
    "Frame",
    "InvalidInputError",
    "Kind",
    "LibraryNotFoundError",
    "MonteCarlo",
    "NearLimitWarning",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "Pair",
    "PanicError",
    "PcMax",
    "Principal2",
    "State",
    "UnavailableError",
    "UnknownError",
    "Vec3",
    "__version__",
    "apsis_gap",
    "apsis_gap_f32",
    "closest_approach",
    "closest_approach_f32",
    "cov_inertial_to_rtn",
    "cov_inertial_to_rtn_f32",
    "cov_rtn_to_inertial",
    "cov_rtn_to_inertial_f32",
    "ellipsoid_duration",
    "ellipsoid_duration_f32",
    "ellipsoid_entry_exit",
    "ellipsoid_entry_exit_f32",
    "encounter_duration",
    "encounter_duration_f32",
    "encounter_frame",
    "encounter_frame_f32",
    "encounter_plane",
    "encounter_plane_f32",
    "encounter_plane_rtn",
    "encounter_plane_rtn_f32",
    "mahalanobis_2d",
    "mahalanobis_2d_f32",
    "mahalanobis_3d",
    "mahalanobis_3d_combined",
    "mahalanobis_3d_combined_f32",
    "mahalanobis_3d_f32",
    "mahalanobis_3d_tail",
    "mahalanobis_3d_tail_f32",
    "miss_vector_rtn",
    "miss_vector_rtn_f32",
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
    "pc_equal_area_square",
    "pc_equal_area_square_f32",
    "pc_foster",
    "pc_foster_f32",
    "pc_max_major_axis",
    "pc_max_major_axis_f32",
    "pc_max_orientation_scale",
    "pc_max_orientation_scale_f32",
    "pc_max_small_radius",
    "pc_max_small_radius_f32",
    "pc_monte_carlo",
    "pc_monte_carlo_f32",
    "pc_orientation_bounds",
    "pc_orientation_bounds_f32",
    "pc_small_radius",
    "pc_small_radius_f32",
    "pc_small_radius_scaled",
    "pc_small_radius_scaled_f32",
    "principal_2d",
    "principal_2d_f32",
    "relative_state_rtn",
    "relative_state_rtn_f32",
    "rtn_frame",
    "rtn_frame_f32",
]
__version__: str

@dataclass(frozen=True)
class State:
    r: tuple[RealInput, ...]
    v: tuple[RealInput, ...]

class Uncertain(Protocol):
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
    var_major: Uncertain | None
    var_minor: Uncertain | None
    angle: Uncertain | None
    unavailable: dict[str, str]

@dataclass(frozen=True)
class MeasuredPcMax:
    pc: Uncertain | None
    k: Uncertain | None
    unavailable: dict[str, str]

@dataclass(frozen=True)
class MeasuredPair:
    lo: Uncertain | None
    hi: Uncertain | None
    unavailable: dict[str, str]

@dataclass(frozen=True)
class MeasuredEncounter:
    xm: RealInput | Uncertain
    zm: RealInput | Uncertain
    sxx: RealInput | Uncertain
    sxz: RealInput | Uncertain
    szz: RealInput | Uncertain

@dataclass(frozen=True)
class Cov3:
    xx: RealInput
    xy: RealInput
    xz: RealInput
    yy: RealInput
    yz: RealInput
    zz: RealInput

@dataclass(frozen=True)
class Approach:
    t: float
    miss: float
    speed: float

@dataclass(frozen=True)
class Frame:
    x: tuple[float, ...]
    y: tuple[float, ...]
    z: tuple[float, ...]

@dataclass(frozen=True)
class Encounter:
    xm: RealInput
    zm: RealInput
    sxx: RealInput
    sxz: RealInput
    szz: RealInput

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

@dataclass(frozen=True)
class Vec3:
    x: RealInput
    y: RealInput
    z: RealInput

class Kind(IntEnum):
    INVALID_INPUT = 1
    NO_VALUE = 2
    NO_CONVERGENCE = 3
    NULL_POINTER = 4
    PANIC = 5
    UNKNOWN_ERROR = 6
    UNAVAILABLE = 7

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
class UnavailableError(ConjunctionError, ArithmeticError): ...
class NearLimitWarning(UserWarning): ...

@overload
def principal_2d(sxx: RealInput, sxy: RealInput, syy: RealInput) -> Principal2: ...
@overload
def principal_2d(
    sxx: RealInput | Uncertain,
    sxy: RealInput | Uncertain,
    syy: RealInput | Uncertain,
) -> MeasuredPrincipal2: ...
@overload
def principal_2d_f32(sxx: RealInput, sxy: RealInput, syy: RealInput) -> Principal2: ...
@overload
def principal_2d_f32(
    sxx: RealInput | Uncertain,
    sxy: RealInput | Uncertain,
    syy: RealInput | Uncertain,
) -> MeasuredPrincipal2: ...
def mahalanobis_2d(e: Encounter) -> float: ...
def mahalanobis_2d_f32(e: Encounter) -> float: ...
def mahalanobis_3d(r1: Vec3, r2: Vec3, c1: Cov3, c2: Cov3) -> float: ...
def mahalanobis_3d_f32(r1: Vec3, r2: Vec3, c1: Cov3, c2: Cov3) -> float: ...
def mahalanobis_3d_combined(r: Vec3, c: Cov3) -> float: ...
def mahalanobis_3d_combined_f32(r: Vec3, c: Cov3) -> float: ...
def mahalanobis_3d_tail(d: RealInput) -> float: ...
def mahalanobis_3d_tail_f32(d: RealInput) -> float: ...
@overload
def pc_small_radius(e: Encounter, r: RealInput) -> float: ...
@overload
def pc_small_radius(e: Encounter | MeasuredEncounter, r: RealInput | Uncertain) -> Uncertain: ...
@overload
def pc_small_radius_f32(e: Encounter, r: RealInput) -> float: ...
@overload
def pc_small_radius_f32(
    e: Encounter | MeasuredEncounter, r: RealInput | Uncertain
) -> Uncertain: ...
@overload
def pc_max_small_radius(e: Encounter, r: RealInput) -> PcMax: ...
@overload
def pc_max_small_radius(
    e: Encounter | MeasuredEncounter,
    r: RealInput | Uncertain,
) -> MeasuredPcMax: ...
@overload
def pc_max_small_radius_f32(e: Encounter, r: RealInput) -> PcMax: ...
@overload
def pc_max_small_radius_f32(
    e: Encounter | MeasuredEncounter,
    r: RealInput | Uncertain,
) -> MeasuredPcMax: ...
@overload
def pc_orientation_bounds(e: Encounter, r: RealInput) -> Pair: ...
@overload
def pc_orientation_bounds(
    e: Encounter | MeasuredEncounter,
    r: RealInput | Uncertain,
) -> MeasuredPair: ...
@overload
def pc_orientation_bounds_f32(e: Encounter, r: RealInput) -> Pair: ...
@overload
def pc_orientation_bounds_f32(
    e: Encounter | MeasuredEncounter,
    r: RealInput | Uncertain,
) -> MeasuredPair: ...
@overload
def pc_max_major_axis(e: Encounter, r: RealInput) -> PcMax: ...
@overload
def pc_max_major_axis(
    e: Encounter | MeasuredEncounter, r: RealInput | Uncertain
) -> MeasuredPcMax: ...
@overload
def pc_max_major_axis_f32(e: Encounter, r: RealInput) -> PcMax: ...
@overload
def pc_max_major_axis_f32(
    e: Encounter | MeasuredEncounter,
    r: RealInput | Uncertain,
) -> MeasuredPcMax: ...
@overload
def pc_max_orientation_scale(e: Encounter, r: RealInput) -> PcMax: ...
@overload
def pc_max_orientation_scale(
    e: Encounter | MeasuredEncounter,
    r: RealInput | Uncertain,
) -> MeasuredPcMax: ...
@overload
def pc_max_orientation_scale_f32(e: Encounter, r: RealInput) -> PcMax: ...
@overload
def pc_max_orientation_scale_f32(
    e: Encounter | MeasuredEncounter,
    r: RealInput | Uncertain,
) -> MeasuredPcMax: ...
@overload
def pc_small_radius_scaled(e: Encounter, r: RealInput, k: RealInput) -> float: ...
@overload
def pc_small_radius_scaled(
    e: Encounter | MeasuredEncounter,
    r: RealInput | Uncertain,
    k: RealInput | Uncertain,
) -> Uncertain: ...
@overload
def pc_small_radius_scaled_f32(e: Encounter, r: RealInput, k: RealInput) -> float: ...
@overload
def pc_small_radius_scaled_f32(
    e: Encounter | MeasuredEncounter,
    r: RealInput | Uncertain,
    k: RealInput | Uncertain,
) -> Uncertain: ...
@overload
def pc_dilution_scales(e: Encounter, r: RealInput, threshold: RealInput) -> Pair: ...
@overload
def pc_dilution_scales(
    e: Encounter | MeasuredEncounter,
    r: RealInput | Uncertain,
    threshold: RealInput | Uncertain,
) -> MeasuredPair: ...
@overload
def pc_dilution_scales_f32(e: Encounter, r: RealInput, threshold: RealInput) -> Pair: ...
@overload
def pc_dilution_scales_f32(
    e: Encounter | MeasuredEncounter,
    r: RealInput | Uncertain,
    threshold: RealInput | Uncertain,
) -> MeasuredPair: ...
@overload
def pc_chan(e: Encounter, r: RealInput) -> float: ...
@overload
def pc_chan(e: Encounter | MeasuredEncounter, r: RealInput | Uncertain) -> Uncertain: ...
@overload
def pc_chan_f32(e: Encounter, r: RealInput) -> float: ...
@overload
def pc_chan_f32(e: Encounter | MeasuredEncounter, r: RealInput | Uncertain) -> Uncertain: ...
@overload
def normal_interval(lo: RealInput, hi: RealInput) -> float: ...
@overload
def normal_interval(lo: RealInput | Uncertain, hi: RealInput | Uncertain) -> Uncertain: ...
@overload
def normal_interval_f32(lo: RealInput, hi: RealInput) -> float: ...
@overload
def normal_interval_f32(lo: RealInput | Uncertain, hi: RealInput | Uncertain) -> Uncertain: ...
@overload
def normal_centred(centre: RealInput, half: RealInput) -> float: ...
@overload
def normal_centred(centre: RealInput | Uncertain, half: RealInput | Uncertain) -> Uncertain: ...
@overload
def normal_centred_f32(centre: RealInput, half: RealInput) -> float: ...
@overload
def normal_centred_f32(centre: RealInput | Uncertain, half: RealInput | Uncertain) -> Uncertain: ...
@overload
def normal_upper_tail(x: RealInput) -> float: ...
@overload
def normal_upper_tail(x: RealInput | Uncertain) -> Uncertain: ...
@overload
def normal_upper_tail_f32(x: RealInput) -> float: ...
@overload
def normal_upper_tail_f32(x: RealInput | Uncertain) -> Uncertain: ...
@overload
def normal_upper_quantile(q: RealInput) -> float: ...
@overload
def normal_upper_quantile(q: RealInput | Uncertain) -> Uncertain: ...
@overload
def normal_upper_quantile_f32(q: RealInput) -> float: ...
@overload
def normal_upper_quantile_f32(q: RealInput | Uncertain) -> Uncertain: ...
@overload
def normal_quantile(p: RealInput) -> float: ...
@overload
def normal_quantile(p: RealInput | Uncertain) -> Uncertain: ...
@overload
def normal_quantile_f32(p: RealInput) -> float: ...
@overload
def normal_quantile_f32(p: RealInput | Uncertain) -> Uncertain: ...
@overload
def pc_foster(e: Encounter, r: RealInput) -> float: ...
@overload
def pc_foster(e: Encounter | MeasuredEncounter, r: RealInput | Uncertain) -> Uncertain: ...
@overload
def pc_foster_f32(e: Encounter, r: RealInput) -> float: ...
@overload
def pc_foster_f32(e: Encounter | MeasuredEncounter, r: RealInput | Uncertain) -> Uncertain: ...
@overload
def pc_equal_area_square(e: Encounter, r: RealInput) -> float: ...
@overload
def pc_equal_area_square(
    e: Encounter | MeasuredEncounter, r: RealInput | Uncertain
) -> Uncertain: ...
@overload
def pc_equal_area_square_f32(e: Encounter, r: RealInput) -> float: ...
@overload
def pc_equal_area_square_f32(
    e: Encounter | MeasuredEncounter,
    r: RealInput | Uncertain,
) -> Uncertain: ...
@overload
def apsis_gap(a1: RealInput, e1: RealInput, a2: RealInput, e2: RealInput) -> float: ...
@overload
def apsis_gap(
    a1: RealInput | Uncertain,
    e1: RealInput | Uncertain,
    a2: RealInput | Uncertain,
    e2: RealInput | Uncertain,
) -> Uncertain: ...
@overload
def apsis_gap_f32(a1: RealInput, e1: RealInput, a2: RealInput, e2: RealInput) -> float: ...
@overload
def apsis_gap_f32(
    a1: RealInput | Uncertain,
    e1: RealInput | Uncertain,
    a2: RealInput | Uncertain,
    e2: RealInput | Uncertain,
) -> Uncertain: ...
@overload
def encounter_duration(miss: RealInput, speed: RealInput, d: RealInput) -> float: ...
@overload
def encounter_duration(
    miss: RealInput | Uncertain,
    speed: RealInput | Uncertain,
    d: RealInput | Uncertain,
) -> Uncertain: ...
@overload
def encounter_duration_f32(miss: RealInput, speed: RealInput, d: RealInput) -> float: ...
@overload
def encounter_duration_f32(
    miss: RealInput | Uncertain,
    speed: RealInput | Uncertain,
    d: RealInput | Uncertain,
) -> Uncertain: ...
def ellipsoid_entry_exit(dr: Vec3, dv: Vec3, axes: Vec3) -> Pair: ...
def ellipsoid_entry_exit_f32(dr: Vec3, dv: Vec3, axes: Vec3) -> Pair: ...
def ellipsoid_duration(dr: Vec3, dv: Vec3, axes: Vec3) -> float: ...
def ellipsoid_duration_f32(dr: Vec3, dv: Vec3, axes: Vec3) -> float: ...
def closest_approach(s1: State, s2: State) -> Approach: ...
def closest_approach_f32(s1: State, s2: State) -> Approach: ...
def encounter_frame(s1: State, s2: State) -> Frame: ...
def encounter_frame_f32(s1: State, s2: State) -> Frame: ...
def rtn_frame(s: State) -> Frame: ...
def rtn_frame_f32(s: State) -> Frame: ...
def cov_rtn_to_inertial(s: State, c: Cov3) -> Cov3: ...
def cov_rtn_to_inertial_f32(s: State, c: Cov3) -> Cov3: ...
def cov_inertial_to_rtn(s: State, c: Cov3) -> Cov3: ...
def cov_inertial_to_rtn_f32(s: State, c: Cov3) -> Cov3: ...
def encounter_plane_rtn(s1: State, s2: State, c1_rtn: Cov3, c2_rtn: Cov3) -> Encounter: ...
def encounter_plane_rtn_f32(s1: State, s2: State, c1_rtn: Cov3, c2_rtn: Cov3) -> Encounter: ...
def relative_state_rtn(s1: State, s2: State) -> State: ...
def relative_state_rtn_f32(s1: State, s2: State) -> State: ...
def miss_vector_rtn(s1: State, s2: State) -> Vec3: ...
def miss_vector_rtn_f32(s1: State, s2: State) -> Vec3: ...
def encounter_plane(s1: State, s2: State, c1: Cov3, c2: Cov3) -> Encounter: ...
def encounter_plane_f32(s1: State, s2: State, c1: Cov3, c2: Cov3) -> Encounter: ...

@dataclass(frozen=True)
class MonteCarlo:
    hits: int
    samples: int
    pc: float
    lo: float
    hi: float

def pc_monte_carlo(
    relative: State,
    covariance: tuple[RealInput, ...],
    r: RealInput,
    normals: tuple[RealInput, ...],
    alpha: RealInput,
) -> MonteCarlo: ...
def pc_monte_carlo_f32(
    relative: State,
    covariance: tuple[RealInput, ...],
    r: RealInput,
    normals: tuple[RealInput, ...],
    alpha: RealInput,
) -> MonteCarlo: ...
