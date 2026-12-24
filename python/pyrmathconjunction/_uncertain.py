# Copyright (c) 2026 Kevin J. Rice
"""Uncertainty dispatch: uncertain arguments go to the `_propagate` functions of the C library.

An argument is uncertain when it has the attributes `nominal` and `std_dev`. The plain call never
comes here: the plain path runs first, and this module is used only after it has found a
nonnumeric argument. No other package is imported.

The C library gets the nominal values, the standard deviations and a correlation matrix. Each
available result is the plain nominal value plus the sum of gradient times (input - nominal),
made with the operators of the caller's own type, so the correlations of the inputs stay in the
result for later calculations.
"""

import ctypes
import dataclasses
import inspect
import itertools
import sys
import typing
import warnings
from collections import abc

from . import _native
from ._errors import NearLimitWarning, check
from ._native import PROTOTYPES, Detail

# Parameter names of the functions that have an uncertain form, in the order of the plain call.
PARAMS = {
    "principal_2d": ("sxx", "sxy", "syy"),
    "pc_small_radius": ("e", "r"),
    "pc_max_small_radius": ("e", "r"),
    "pc_orientation_bounds": ("e", "r"),
    "pc_max_major_axis": ("e", "r"),
    "pc_max_orientation_scale": ("e", "r"),
    "pc_small_radius_scaled": ("e", "r", "k"),
    "pc_dilution_scales": ("e", "r", "threshold"),
    "pc_chan": ("e", "r"),
    "pc_foster": ("e", "r"),
    "pc_equal_area_square": ("e", "r"),
    "normal_interval": ("lo", "hi"),
    "normal_centred": ("centre", "half"),
    "normal_upper_tail": ("x",),
    "normal_upper_quantile": ("q",),
    "normal_quantile": ("p",),
    "apsis_gap": ("a1", "e1", "a2", "e2"),
    "encounter_duration": ("miss", "speed", "d"),
}
# A function with array arguments has no uncertain form; the names are for the error message.
ARRAY_PARAMS = {"pc_monte_carlo": ("relative", "covariance", "r", "normals", "alpha")}
# Output fields of each result kind of the uncertain functions.
OUTPUTS = {
    "value": ("value",),
    "principal2": ("var_major", "var_minor", "angle"),
    "pc_max": ("pc", "k"),
    "pair": ("lo", "hi"),
}
ENCOUNTER_FIELDS = ("xm", "zm", "sxx", "sxz", "szz")
_ARRAY_KINDS = {"matrix6", "normals"}
_KINDS = {name: (inputs, result) for name, inputs, result in PROTOTYPES}
PROTOTYPES_BY_NAME = _KINDS
_STATUS_UNAVAILABLE = 7
_NOTE_NEAR_LIMIT = 1
_NOTE_UNAVAILABLE = 2


@dataclasses.dataclass(frozen=True)
class Measured:
    """A result with its standard deviation; `note` is 0, 1 (near limit) or 2 (unavailable)."""

    value: float
    std_dev: float
    note: int


def _result_class(kind: str) -> type:
    """Make the result class of a kind: one field per output and the unavailable mapping."""
    name = "Measured" + "".join(p.capitalize() for p in kind.split("_"))
    fields: list[tuple[str, typing.Any, typing.Any]] = [
        (f, typing.Any, dataclasses.field(default=None)) for f in OUTPUTS[kind]
    ]
    fields.append(("unavailable", dict, dataclasses.field(default_factory=dict)))
    namespace = {"__module__": __package__ or "pyrmathconjunction"}
    return dataclasses.make_dataclass(name, fields, frozen=True, namespace=namespace)


RESULT_CLASSES = {kind: _result_class(kind) for kind in OUTPUTS if kind != "value"}


def is_measured(value: object) -> bool:
    """Tell whether an object carries a nominal value and a standard deviation."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def split(value: object) -> tuple[float, float]:
    """Return the nominal value and the standard deviation; a plain number is exact."""
    if is_measured(value):
        measured = typing.cast("typing.Any", value)
        return float(measured.nominal), float(measured.std_dev)
    return float(typing.cast("typing.SupportsFloat", value)), 0.0


_READY: set[str] = set()


def _function(base: str, *, f32: bool) -> abc.Callable[..., int]:
    full = f"rm_conjunction_{base}_propagate{'_f32' if f32 else ''}"
    function = getattr(_native.LIB, full)
    if full not in _READY:
        scalar = ctypes.POINTER(ctypes.c_float if f32 else ctypes.c_double)
        function.argtypes = [
            *([scalar] * 6),
            ctypes.POINTER(ctypes.c_int32),
            ctypes.POINTER(Detail),
        ]
        function.restype = ctypes.c_int32
        _READY.add(full)
    return typing.cast("abc.Callable[..., int]", function)


def _items(value: object) -> tuple[object, ...]:
    """Return the fields of an encounter-like argument, or the elements of an array argument."""
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return tuple(getattr(value, f.name) for f in dataclasses.fields(value))
    try:
        return tuple(typing.cast("abc.Iterable[object]", value))
    except TypeError:
        return ()


def _reject_array_elements(
    base: str, params: abc.Sequence[str], values: abc.Sequence[object]
) -> None:
    """Raise a TypeError that names an array argument with a measured element."""
    inputs, _ = _KINDS[base]
    for kind, name, value in zip(inputs, params, values, strict=False):
        if kind in _ARRAY_KINDS and any(is_measured(item) for item in _items(value)):
            message = f"{base}: argument {name} is an array; a measured element is not allowed"
            raise TypeError(message)


def _any_measured(inputs: abc.Sequence[str], values: abc.Sequence[object]) -> bool:
    return any(
        is_measured(v) or (kind == "encounter" and any(is_measured(i) for i in _items(v)))
        for kind, v in zip(inputs, values, strict=False)
    )


def _covariance(a: object, b: object, sa: float, sb: float) -> float:
    """Covariance of two inputs from the caller's own operations; zero when none is known."""
    method = getattr(a, "covariance", None)
    if callable(method):
        return typing.cast("float", method(b))
    package = sys.modules.get("uncertainties")
    matrix = getattr(package, "covariance_matrix", None)
    if matrix is not None:
        try:
            return float(matrix([a, b])[0][1])
        except (TypeError, AttributeError, ValueError):
            return sa * sb if a is b else 0.0
    return sa * sb if a is b else 0.0


def _correlation(objects: abc.Sequence[object], devs: abc.Sequence[float]) -> list[float] | None:
    """Row-major correlation matrix; None when all inputs are independent.

    An exact input (zero std_dev) has no correlation, so there is no division by zero.
    """
    n = len(objects)
    matrix = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
    linked = False
    for i in range(n):
        for j in range(n):
            both = is_measured(objects[i]) and is_measured(objects[j])
            if i == j or not both or not (devs[i] > 0.0 and devs[j] > 0.0):
                continue
            r = _covariance(objects[i], objects[j], devs[i], devs[j]) / (devs[i] * devs[j])
            matrix[i][j] = max(-1.0, min(1.0, r))
            linked = linked or matrix[i][j] != 0.0
    return list(itertools.chain.from_iterable(matrix)) if linked else None


def _input_names(base: str) -> list[str]:
    inputs, _ = _KINDS[base]
    names: list[str] = []
    for kind, param in zip(inputs, PARAMS[base], strict=True):
        names.extend(ENCOUNTER_FIELDS if kind == "encounter" else (param,))
    return names


def dispatch(base: str, *, f32: bool, values: abc.Sequence[object]) -> object:
    """Call the uncertain form; `values` are the bound arguments in the plain order.

    Returns NotImplemented when no argument is measured or the function has no uncertain form.
    """
    inputs, result = _KINDS[base]
    if base not in PARAMS or not _any_measured(inputs, values):
        return NotImplemented
    objects: list[object] = []
    for kind, value in zip(inputs, values, strict=True):
        if kind == "encounter":
            items = _items(value)
            if len(items) != len(ENCOUNTER_FIELDS):
                message = "encounter must have 5 fields: xm, zm, sxx, sxz, szz"
                raise ValueError(message)
            objects.extend(items)
        else:
            objects.append(value)
    nominals, devs = zip(*(split(o) for o in objects), strict=True)
    scalar = ctypes.c_float if f32 else ctypes.c_double
    n, m = len(objects), len(OUTPUTS[result])
    correlation = _correlation(objects, devs)
    c_corr = (scalar * (n * n))(*correlation) if correlation else None
    out_value, out_dev, gradient = (scalar * m)(), (scalar * m)(), (scalar * (m * n))()
    notes, detail = (ctypes.c_int32 * m)(), Detail()
    status = _function(base, f32=f32)(
        (scalar * n)(*nominals),
        (scalar * n)(*devs),
        c_corr,
        out_value,
        out_dev,
        gradient,
        notes,
        ctypes.byref(detail),
    )
    if status & 255 == _STATUS_UNAVAILABLE and not detail.field:
        # Every output is unavailable in this status; the error names them.
        detail.field = ",".join(OUTPUTS[result]).encode()
    check(status, detail)
    return _build(base, objects, nominals, (out_value, gradient, notes), result)


def _build(
    base: str,
    objects: abc.Sequence[object],
    nominals: abc.Sequence[float],
    raw: tuple[typing.Any, typing.Any, typing.Any],
    result: str,
) -> object:
    """Make each output from its plain nominal value and the caller's own deviations."""
    out_value, gradient, notes = raw
    names = _input_names(base)
    n = len(objects)
    fields: list[object] = []
    unavailable: dict[str, str] = {}
    for k, label in enumerate(OUTPUTS[result]):
        note = int(notes[k])
        where = names[(note >> 8) - 1] if 1 <= (note >> 8) <= len(names) else ""
        if note & 255 == _NOTE_UNAVAILABLE:
            unavailable[label] = f"input {where}" if where else "no single linear uncertainty"
            fields.append(None)
            continue
        if note & 255 == _NOTE_NEAR_LIMIT:
            warnings.warn(
                NearLimitWarning(
                    f"{base}: near_limit: {label} is near a limit of "
                    f"{where or 'a branch quantity or an input'}"
                ),
                stacklevel=4,
            )
        x = typing.cast("typing.Any", float(out_value[k]))
        for i in range(n):
            if is_measured(objects[i]):
                deviation = typing.cast("typing.Any", objects[i]) - nominals[i]
                x = x + float(gradient[k * n + i]) * deviation
        fields.append(x)
    if result == "value":
        return fields[0]
    return RESULT_CLASSES[result](*fields, unavailable=unavailable)


def fallback(
    base: str, *, f32: bool, args: tuple[object, ...], kwargs: dict[str, object], error: TypeError
) -> object:
    """Handle a TypeError of the plain path: an uncertain call, an array message, or the error."""
    params = PARAMS.get(base) or ARRAY_PARAMS.get(base)
    if params is None:
        raise error
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params]
    )
    try:
        values = list(signature.bind(*args, **kwargs).arguments.values())
    except TypeError:
        raise error from None
    _reject_array_elements(base, params, values)
    result = dispatch(base, f32=f32, values=values)
    if result is NotImplemented:
        raise error
    return result
