# Copyright (c) 2026 Kevin J. Rice
"""Conjunction geometry and collision probability.

The package uses the compiled pyo3 module `pyrmathconjunction._native_pyo3` when it can be imported
(the installed wheel holds it). Otherwise it uses the ctypes layer over the C library. The public
names, signatures, result dataclasses and error class names are the same on both routes.
"""

from importlib import metadata

try:
    from . import _native_pyo3 as _compiled
except ImportError:
    _compiled = None

from ._errors import (
    ConjunctionError,
    InvalidInputError,
    Kind,
    NearLimitWarning,
    NoConvergenceError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnavailableError,
    UnknownError,
)
from ._native import LibraryNotFoundError
from ._types import (
    Approach,
    Cov3,
    Encounter,
    Frame,
    MonteCarlo,
    Pair,
    PcMax,
    Principal2,
    State,
    Vec3,
)
from ._uncertain import RESULT_CLASSES
from ._uncertain import Measured as Measured

MeasuredPair = RESULT_CLASSES["pair"]
MeasuredPcMax = RESULT_CLASSES["pc_max"]
MeasuredPrincipal2 = RESULT_CLASSES["principal2"]

if _compiled is None:
    from ._functions import (
        apsis_gap,
        apsis_gap_f32,
        closest_approach,
        closest_approach_f32,
        cov_inertial_to_rtn,
        cov_inertial_to_rtn_f32,
        cov_rtn_to_inertial,
        cov_rtn_to_inertial_f32,
        ellipsoid_duration,
        ellipsoid_duration_f32,
        ellipsoid_entry_exit,
        ellipsoid_entry_exit_f32,
        encounter_duration,
        encounter_duration_f32,
        encounter_frame,
        encounter_frame_f32,
        encounter_plane,
        encounter_plane_f32,
        encounter_plane_rtn,
        encounter_plane_rtn_f32,
        mahalanobis_2d,
        mahalanobis_2d_f32,
        mahalanobis_3d,
        mahalanobis_3d_combined,
        mahalanobis_3d_combined_f32,
        mahalanobis_3d_f32,
        mahalanobis_3d_tail,
        mahalanobis_3d_tail_f32,
        miss_vector_rtn,
        miss_vector_rtn_f32,
        normal_centred,
        normal_centred_f32,
        normal_interval,
        normal_interval_f32,
        normal_quantile,
        normal_quantile_f32,
        normal_upper_quantile,
        normal_upper_quantile_f32,
        normal_upper_tail,
        normal_upper_tail_f32,
        pc_chan,
        pc_chan_f32,
        pc_dilution_scales,
        pc_dilution_scales_f32,
        pc_equal_area_square,
        pc_equal_area_square_f32,
        pc_foster,
        pc_foster_f32,
        pc_max_major_axis,
        pc_max_major_axis_f32,
        pc_max_orientation_scale,
        pc_max_orientation_scale_f32,
        pc_max_small_radius,
        pc_max_small_radius_f32,
        pc_monte_carlo,
        pc_monte_carlo_f32,
        pc_orientation_bounds,
        pc_orientation_bounds_f32,
        pc_small_radius,
        pc_small_radius_f32,
        pc_small_radius_scaled,
        pc_small_radius_scaled_f32,
        principal_2d,
        principal_2d_f32,
        relative_state_rtn,
        relative_state_rtn_f32,
        rtn_frame,
        rtn_frame_f32,
    )
    from ._native import LIB

    __version__ = LIB.rm_conjunction_version().decode()
else:
    from ._pyo3 import functions as _functions_over

    globals().update(_functions_over(_compiled))
    for _name in (
        "ConjunctionError",
        "InvalidInputError",
        "NoConvergenceError",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "UnavailableError",
        "UnknownError",
    ):
        globals()[_name] = getattr(_compiled, _name)
    try:
        __version__ = metadata.version("pyrmathconjunction")
    except metadata.PackageNotFoundError:
        # A checkout with the pyo3 module but no installed distribution: ask the C library.
        from ._native import LIB

        __version__ = LIB.rm_conjunction_version().decode()

__all__ = [
    "Approach",
    "ConjunctionError",
    "Cov3",
    "Encounter",
    "Frame",
    "InvalidInputError",
    "Kind",
    "LibraryNotFoundError",
    "MeasuredPair",
    "MeasuredPcMax",
    "MeasuredPrincipal2",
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

from ._numbers import install as _install_number_forms

_install_number_forms(globals())
