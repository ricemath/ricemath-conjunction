# Copyright (c) 2026 Kevin J. Rice
"""Uncertainty dispatch: measured arguments go to the `_u` functions of the C library.

An argument is measured when it has the attributes `nominal` and `std_dev`. The plain call never
comes here: the plain path runs first, and this module is used only after it has found a
nonnumeric argument. No other package is imported.
"""

import ctypes
import dataclasses
import inspect
import typing
from collections import abc

from . import _native
from ._errors import check
from ._native import PROTOTYPES, Detail

# Parameter names of the functions that have a measured form, in the order of the plain call.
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
# A function with array arguments has no measured form; the names are for the error message.
ARRAY_PARAMS = {"pc_monte_carlo": ("relative", "covariance", "r", "normals", "alpha")}
# Output fields of each result kind of the measured functions.
OUTPUTS = {
    "value": ("value",),
    "principal2": ("var_major", "var_minor", "angle"),
    "pc_max": ("pc", "k"),
    "pair": ("lo", "hi"),
}
ENCOUNTER_FIELDS = ("xm", "zm", "sxx", "sxz", "szz")
_ARRAY_KINDS = {"matrix6", "normals"}
_KINDS = {name: (inputs, result) for name, inputs, result in PROTOTYPES}


@dataclasses.dataclass(frozen=True)
class Measured:
    """A result with its standard deviation; `note` is 0, 1 (near limit) or 2 (unavailable)."""

    value: float
    std_dev: float
    note: int


def _result_class(kind: str) -> type:
    name = "Measured" + "".join(p.capitalize() for p in kind.split("_"))
    fields = [(f, Measured) for f in OUTPUTS[kind]]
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


def _structs(*, f32: bool) -> dict[str, type]:
    scalar = ctypes.c_float if f32 else ctypes.c_double
    pair = type(
        "Measured_in",
        (ctypes.Structure,),
        {"_fields_": (("value", scalar), ("std_dev", scalar))},
    )
    out = type(
        "Measured_out",
        (ctypes.Structure,),
        {
            "_fields_": (
                ("value", scalar),
                ("std_dev", scalar),
                ("note", ctypes.c_int32),
            )
        },
    )
    encounter = type(
        "Measured_encounter",
        (ctypes.Structure,),
        {"_fields_": tuple((n, pair) for n in ENCOUNTER_FIELDS)},
    )
    outs = {
        kind: type(
            f"Out_{kind}",
            (ctypes.Structure,),
            {"_fields_": tuple((f, out) for f in fields)},
        )
        for kind, fields in OUTPUTS.items()
    }
    return {"in": pair, "out": out, "encounter": encounter, **outs}


_TYPES = {False: _structs(f32=False), True: _structs(f32=True)}
_READY: set[str] = set()


def _function(base: str, *, f32: bool) -> abc.Callable[..., int]:
    full = f"rm_conjunction_{base}{'_f32' if f32 else ''}_u"
    function = getattr(_native.LIB, full)
    if full not in _READY:
        types = _TYPES[f32]
        inputs, result = _KINDS[base]
        args = [
            ctypes.POINTER(types["encounter"]) if kind == "encounter" else types["in"]
            for kind in inputs
        ]
        args += [ctypes.POINTER(types[result]), ctypes.POINTER(Detail)]
        function.argtypes = args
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
        is_measured(v)
        or (kind == "encounter" and any(is_measured(i) for i in _items(v)))
        for kind, v in zip(inputs, values, strict=False)
    )


def dispatch(base: str, *, f32: bool, values: abc.Sequence[object]) -> object:
    """Call the measured form; `values` are the bound arguments in the plain order.

    Returns NotImplemented when no argument is measured or the function has no measured form.
    """
    inputs, result = _KINDS[base]
    if base not in PARAMS or not _any_measured(inputs, values):
        return NotImplemented
    types = _TYPES[f32]
    cargs: list[object] = []
    for kind, value in zip(inputs, values, strict=True):
        if kind == "encounter":
            items = [split(i) for i in _items(value)]
            if len(items) != len(ENCOUNTER_FIELDS):
                message = "encounter must have 5 fields: xm, zm, sxx, sxz, szz"
                raise ValueError(message)
            cargs.append(ctypes.byref(types["encounter"](*items)))
        else:
            cargs.append(types["in"](*split(value)))
    out, detail = types[result](), Detail()
    check(
        _function(base, f32=f32)(*cargs, ctypes.byref(out), ctypes.byref(detail)),
        detail,
    )
    fields = [
        Measured(float(o.value), float(o.std_dev), int(o.note))
        for o in (getattr(out, f) for f in OUTPUTS[result])
    ]
    return fields[0] if result == "value" else RESULT_CLASSES[result](*fields)


def fallback(
    base: str,
    *,
    f32: bool,
    args: tuple[object, ...],
    kwargs: dict[str, object],
    error: TypeError,
) -> object:
    """Handle a TypeError of the plain path: a measured call, an array message, or the error."""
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
