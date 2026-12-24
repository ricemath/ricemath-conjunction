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

from ._errors import check
from ._native import LIB, PROTOTYPES, Detail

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
    if kind == "value":
        return Measured
    name = "Measured" + "".join(p.capitalize() for p in kind.split("_"))
    cls = dataclasses.make_dataclass(name, [(f, Measured) for f in OUTPUTS[kind]], frozen=True)
    cls.__module__ = __package__ or "pyrmathconjunction"
    return cls


RESULT_CLASSES = {kind: _result_class(kind) for kind in OUTPUTS}


def is_measured(value: object) -> bool:
    """Tell whether an object carries a nominal value and a standard deviation."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def split(value: object) -> tuple[float, float]:
    """Return the nominal value and the standard deviation; a plain number is exact."""
    if is_measured(value):
        nominal = float(typing.cast("typing.SupportsFloat", getattr(value, "nominal")))  # noqa: B009
        return nominal, float(typing.cast("typing.SupportsFloat", getattr(value, "std_dev")))  # noqa: B009
    return float(typing.cast("typing.SupportsFloat", value)), 0.0


def _structs(f32: bool) -> dict[str, type]:
    scalar = ctypes.c_float if f32 else ctypes.c_double
    pair = type("Measured_in", (ctypes.Structure,), {"_fields_": (("value", scalar), ("std_dev", scalar))})
    out = type(
        "Measured_out",
        (ctypes.Structure,),
        {"_fields_": (("value", scalar), ("std_dev", scalar), ("note", ctypes.c_int32))},
    )
    encounter = type("Measured_encounter", (ctypes.Structure,), {"_fields_": tuple((n, pair) for n in ENCOUNTER_FIELDS)})
    outs = {
        kind: type(f"Out_{kind}", (ctypes.Structure,), {"_fields_": tuple((f, out) for f in fields)})
        for kind, fields in OUTPUTS.items()
    }
    return {"in": pair, "out": out, "encounter": encounter, **outs}


_TYPES = {False: _structs(f32=False), True: _structs(f32=True)}
_READY: set[str] = set()


def _function(base: str, *, f32: bool) -> abc.Callable[..., int]:
    full = f"rm_conjunction_{base}{'_f32' if f32 else ''}_u"
    function = getattr(LIB, full)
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


def _encounter_items(value: object) -> tuple[object, ...]:
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return tuple(getattr(value, f.name) for f in dataclasses.fields(value))
    return tuple(typing.cast("abc.Iterable[object]", value))


def _arrays_hold_measured(inputs: tuple[str, ...], values: abc.Sequence[object]) -> str | None:
    for kind, value in zip(inputs, values, strict=False):
        if kind in _ARRAY_KINDS:
            try:
                items = tuple(typing.cast("abc.Iterable[object]", value))
            except TypeError:
                continue
            if any(is_measured(item) for item in items):
                return kind
    return None


def reject_array_elements(base: str, params: tuple[str, ...], values: abc.Sequence[object]) -> None:
    """Raise a TypeError that names an array argument with a measured element."""
    inputs, _ = _KINDS[base]
    if _arrays_hold_measured(inputs, values) is None:
        return
    for kind, name, value in zip(inputs, params, values, strict=False):
        if kind in _ARRAY_KINDS and any(is_measured(i) for i in typing.cast("abc.Iterable[object]", value)):
            message = f"{base}: argument {name} is an array; a measured element is not allowed in it"
            raise TypeError(message)


def dispatch(base: str, *, f32: bool, values: abc.Sequence[object]) -> object:
    """Call the measured form; `values` are the bound arguments in the plain order.

    Returns NotImplemented when no argument is measured or the function has no measured form.
    """
    if base not in PARAMS or not any(
        is_measured(v) or any(is_measured(i) for i in _encounter_items(v) if True)
        for v in _safe(values)
    ):
        return NotImplemented
    inputs, result = _KINDS[base]
    types = _TYPES[f32]
    cargs: list[object] = []
    for kind, value in zip(inputs, values, strict=True):
        if kind == "encounter":
            items = [split(i) for i in _encounter_items(value)]
            if len(items) != len(ENCOUNTER_FIELDS):
                message = "encounter must have 5 fields: xm, zm, sxx, sxz, szz"
                raise ValueError(message)
            cargs.append(ctypes.byref(types["encounter"](*items)))
        else:
            cargs.append(types["in"](*split(value)))
    out, detail = types[result](), Detail()
    check(_function(base, f32=f32)(*cargs, ctypes.byref(out), ctypes.byref(detail)), detail)
    fields = [
        Measured(float(o.value), float(o.std_dev), int(o.note))
        for o in (getattr(out, f) for f in (OUTPUTS[result]))
    ]
    return fields[0] if result == "value" else RESULT_CLASSES[result](*fields)


def _safe(values: abc.Sequence[object]) -> abc.Iterator[object]:
    """Yield each argument; an encounter-like argument is replaced by its items (the plain path failed)."""
    for value in values:
        yield value


def fallback(
    base: str, *, f32: bool, args: tuple[object, ...], kwargs: dict[str, object], error: TypeError
) -> object:
    """Handle a TypeError of the plain path: measured call, array message, or the same error."""
    params = PARAMS.get(base) or inspect.signature(lambda: None).parameters
    try:
        bound = _bind(params, args, kwargs)
    except TypeError:
        raise error from None
    if base in _KINDS:
        reject_array_elements(base, tuple(params), bound)
    result = dispatch(base, f32=f32, values=bound) if base in PARAMS else NotImplemented
    if result is NotImplemented:
        raise error
    return result


def _bind(params: abc.Sequence[str], args: tuple[object, ...], kwargs: dict[str, object]) -> list[object]:
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params]
    )
    return list(signature.bind(*args, **kwargs).arguments.values())
