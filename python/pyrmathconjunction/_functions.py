# Copyright (c) 2026 Kevin J. Rice
"""The public functions, built from one table through one factory."""

import ctypes
import dataclasses
import inspect
import typing
from collections import abc

from ._errors import check
from ._native import CTYPES, LIB, PROTOTYPES, STRUCTS, Detail
from ._types import (
    RESULTS,
)

_SPECS = {name: (inputs, result) for name, inputs, result in PROTOTYPES}


def _to_c(kind: str, value: object, *, f32: bool) -> object:
    if kind == "value":
        return float(typing.cast("typing.SupportsFloat", value))
    items = (
        dataclasses.astuple(value)
        if dataclasses.is_dataclass(value) and not isinstance(value, type)
        else tuple(typing.cast("abc.Iterable[float]", value))
    )
    if kind in {"matrix6", "normals"}:
        if kind == "matrix6" and len(items) != 36:
            message = "covariance must contain exactly 36 row-major values"
            raise ValueError(message)
        return (CTYPES["value", f32] * len(items))(*items)
    return ctypes.byref(CTYPES[kind, f32](*items))


def _from_c(kind: str, out: object) -> object:
    if kind == "value":
        return float(typing.cast("ctypes.c_double | ctypes.c_float", out).value)
    values = [
        int(getattr(out, n))
        if kind == "monte_carlo" and n in {"hits", "samples"}
        else tuple(float(x) for x in getattr(out, n))
        if k
        else float(getattr(out, n))
        for n, k in STRUCTS[kind]
    ]
    return RESULTS[kind](*values)


def _make(name: str, params: tuple[str, ...], *, f32: bool) -> abc.Callable[..., object]:
    inputs, result = _SPECS[name]
    full = f"{name}_f32" if f32 else name
    function = getattr(LIB, f"rm_conjunction_{full}")
    annotations = {
        p: float
        if k == "value"
        else tuple[float, ...]
        if k in {"matrix6", "normals"}
        else RESULTS[k]
        for p, k in zip(params, inputs, strict=True)
    }
    signature = inspect.Signature(
        [
            inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=a)
            for p, a in annotations.items()
        ],
        return_annotation=float if result == "value" else RESULTS[result],
    )

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        cargs = [
            _to_c(k, v, f32=f32) for k, v in zip(inputs, bound.arguments.values(), strict=True)
        ]
        if name == "pc_monte_carlo":
            cargs.insert(4, len(cargs[3]))
        out, detail = CTYPES[result, f32](), Detail()
        check(function(*cargs, ctypes.byref(out), ctypes.byref(detail)), detail)
        return _from_c(result, out)

    call.__name__ = call.__qualname__ = full
    call.__doc__ = (
        f"Call rm_conjunction_{full}({', '.join(params)}) and return its result.\n\n"
        "Raises ConjunctionError (a subclass by kind) when the C status is not 0."
    )
    call.__signature__ = signature  # type: ignore[attr-defined]
    call.__annotations__ = annotations | {"return": signature.return_annotation}
    return call


def _pair(name: str, *params: str) -> tuple[abc.Callable[..., object], abc.Callable[..., object]]:
    return _make(name, params, f32=False), _make(name, params, f32=True)


principal_2d, principal_2d_f32 = _pair("principal_2d", "sxx", "sxy", "syy")
mahalanobis_2d, mahalanobis_2d_f32 = _pair("mahalanobis_2d", "e")
pc_small_radius, pc_small_radius_f32 = _pair("pc_small_radius", "e", "r")
pc_max_small_radius, pc_max_small_radius_f32 = _pair("pc_max_small_radius", "e", "r")
pc_orientation_bounds, pc_orientation_bounds_f32 = _pair("pc_orientation_bounds", "e", "r")
pc_max_major_axis, pc_max_major_axis_f32 = _pair("pc_max_major_axis", "e", "r")
pc_max_orientation_scale, pc_max_orientation_scale_f32 = _pair(
    "pc_max_orientation_scale",
    "e",
    "r",
)
pc_small_radius_scaled, pc_small_radius_scaled_f32 = _pair("pc_small_radius_scaled", "e", "r", "k")
pc_dilution_scales, pc_dilution_scales_f32 = _pair("pc_dilution_scales", "e", "r", "threshold")
pc_chan, pc_chan_f32 = _pair("pc_chan", "e", "r")
normal_interval, normal_interval_f32 = _pair("normal_interval", "lo", "hi")
normal_centred, normal_centred_f32 = _pair("normal_centred", "centre", "half")
normal_upper_tail, normal_upper_tail_f32 = _pair("normal_upper_tail", "x")
normal_upper_quantile, normal_upper_quantile_f32 = _pair("normal_upper_quantile", "q")
normal_quantile, normal_quantile_f32 = _pair("normal_quantile", "p")
pc_foster, pc_foster_f32 = _pair("pc_foster", "e", "r")
pc_equal_area_square, pc_equal_area_square_f32 = _pair("pc_equal_area_square", "e", "r")
apsis_gap, apsis_gap_f32 = _pair("apsis_gap", "a1", "e1", "a2", "e2")
encounter_duration, encounter_duration_f32 = _pair("encounter_duration", "miss", "speed", "d")
ellipsoid_entry_exit, ellipsoid_entry_exit_f32 = _pair("ellipsoid_entry_exit", "dr", "dv", "axes")
ellipsoid_duration, ellipsoid_duration_f32 = _pair("ellipsoid_duration", "dr", "dv", "axes")
closest_approach, closest_approach_f32 = _pair("closest_approach", "s1", "s2")
encounter_frame, encounter_frame_f32 = _pair("encounter_frame", "s1", "s2")
rtn_frame, rtn_frame_f32 = _pair("rtn_frame", "s")
cov_rtn_to_inertial, cov_rtn_to_inertial_f32 = _pair("cov_rtn_to_inertial", "s", "c")
cov_inertial_to_rtn, cov_inertial_to_rtn_f32 = _pair("cov_inertial_to_rtn", "s", "c")
encounter_plane_rtn, encounter_plane_rtn_f32 = _pair(
    "encounter_plane_rtn",
    "s1",
    "s2",
    "c1_rtn",
    "c2_rtn",
)
relative_state_rtn, relative_state_rtn_f32 = _pair("relative_state_rtn", "s1", "s2")
miss_vector_rtn, miss_vector_rtn_f32 = _pair("miss_vector_rtn", "s1", "s2")
encounter_plane, encounter_plane_f32 = _pair("encounter_plane", "s1", "s2", "c1", "c2")


pc_monte_carlo, pc_monte_carlo_f32 = _pair(
    "pc_monte_carlo", "relative", "covariance", "r", "normals", "alpha"
)
for _function in (pc_monte_carlo, pc_monte_carlo_f32):
    _function.__doc__ = """Estimate collision probability using caller-supplied standard normal draws.

    relative: State in L and L/t. covariance: 36 row-major entries ordered
    (rx, ry, rz, vx, vy, vz), with blocks in L^2, L^2/t and L^2/t^2.
    r: positive radius in L. normals: nonempty flat sequence, six finite
    dimensionless standard normal values per sample. alpha: dimensionless
    failure probability strictly between zero and one. No RNG is used.
    Returns MonteCarlo(hits, samples, pc, lo, hi); counts are integers and
    probability and conservative confidence bounds are dimensionless.
    Independent draws are required for the coverage guarantee.
    Raises InvalidInputError naming relative, covariance, r, normals or alpha;
    NoValueError reports unrepresentable arithmetic. Wrong covariance length
    raises ValueError before entering native code.
    """
