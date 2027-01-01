# Copyright (c) 2026 Kevin J. Rice
"""Select indexed number forms without importing an optional numeric package."""

import ctypes
import dataclasses
import functools
import inspect
import math
import sys
from collections import abc
from fractions import Fraction
from types import ModuleType
from typing import TypeGuard, cast

from . import _native
from ._errors import ConjunctionError, check
from ._number_forms import FORMS
from ._types import RESULTS

_RECORDS = tuple(RESULTS.values())


class Ratio(ctypes.Structure):
    """The signed 64-bit numerator and denominator of the C ABI."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


EncounterRatio = type(
    "EncounterRatio",
    (ctypes.Structure,),
    {"_fields_": tuple((n, Ratio) for n, _ in _native.STRUCTS["encounter"])},
)


def _sequence(value: object) -> TypeGuard[abc.Iterable[object]]:
    numpy = sys.modules.get("numpy")
    return isinstance(value, (tuple, list, getattr(numpy, "ndarray", ())))


def _leaves(value: object) -> abc.Iterator[object]:
    if (
        isinstance(value, _RECORDS)
        and dataclasses.is_dataclass(value)
        and not isinstance(value, type)
    ):
        for field in dataclasses.fields(value):
            yield from _leaves(getattr(value, field.name))
    elif _sequence(value):
        for item in value:
            yield from _leaves(item)
    else:
        yield value


def _checked(value: object, *, single: bool = False) -> object:
    if isinstance(value, (bool, getattr(sys.modules.get("numpy"), "bool_", ()))):
        message = "bool is not a real number"
        raise TypeError(message)
    if isinstance(value, (int, Fraction)):
        rounded = float(value)
        if (isinstance(value, int) or value.denominator == 1) and int(rounded) != value:
            message = "integer is not exactly representable in float"
            raise ValueError(message)
    else:
        # Preserve measured objects and the existing nonnumeric error path.
        rounded = value
    if (
        single
        and isinstance(rounded, (int, float))
        and math.isfinite(rounded)
        and abs(rounded) > float.fromhex("0x1.fffffep+127")
    ):
        message = "value is outside the finite f32 range"
        raise OverflowError(message)
    return rounded


def _convert(value: object) -> object:
    if (
        isinstance(value, _RECORDS)
        and dataclasses.is_dataclass(value)
        and not isinstance(value, type)
    ):
        return dataclasses.replace(
            value,
            **{f.name: _convert(getattr(value, f.name)) for f in dataclasses.fields(value)},
        )
    if _sequence(value):
        return tuple(_convert(item) for item in value)
    return _checked(value)


def _ratio(value: object) -> Ratio:
    number = Fraction(cast("int | Fraction", value))
    if not -(2**63) <= number.numerator < 2**63 or not 0 < number.denominator < 2**63:
        message = "ratio numerator or denominator is outside the signed 64-bit C range"
        raise OverflowError(message)
    return Ratio(number.numerator, number.denominator)


def _ratio_call(name: str, values: tuple[object, ...]) -> object:
    inputs, result, _, _ = FORMS[name]
    cargs = []
    ctypes_args = []
    for kind, value in zip(inputs, values, strict=True):
        if kind == "value":
            cargs.append(_ratio(value))
            ctypes_args.append(Ratio)
        else:
            record = EncounterRatio(*(_ratio(x) for x in _leaves(value)))
            cargs.append(ctypes.byref(record))
            ctypes_args.append(ctypes.POINTER(EncounterRatio))
    out, detail = _native.CTYPES[result, False](), _native.Detail()
    function = getattr(_native.LIB, f"rm_conjunction_{name}_ratio")
    function.argtypes = [
        *ctypes_args,
        ctypes.POINTER(type(out)),
        ctypes.POINTER(_native.Detail),
    ]
    function.restype = ctypes.c_int32
    check(function(*cargs, ctypes.byref(out), ctypes.byref(detail)), detail)
    if result == "value":
        return float(out.value)
    return RESULTS[result](*(getattr(out, n) for n, _ in _native.STRUCTS[result]))


def _wrap(
    name: str,
    plain: abc.Callable,
    single: abc.Callable,
    *,
    explicit: bool,
    compiled: ModuleType | None,
) -> abc.Callable:
    original = single if explicit else plain
    signature = inspect.signature(original)

    @functools.wraps(original)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = tuple(bound.arguments.values())
        leaves = tuple(x for value in values for x in _leaves(value))
        numpy = sys.modules.get("numpy")
        float32 = getattr(numpy, "float32", ())
        use_single = explicit or (bool(leaves) and all(isinstance(x, float32) for x in leaves))
        for x in leaves:
            _checked(x, single=use_single)
        _, _, has_single, has_ratio = FORMS[name]
        exact_inputs = bool(leaves) and all(isinstance(x, (int, Fraction)) for x in leaves)
        if has_ratio and exact_inputs and not use_single:
            try:
                return _ratio_call(name, values)
            except ConjunctionError as error:
                if compiled is not None:
                    compiled.raise_status(error.status, error.name, error.reason)
                raise
        if not has_ratio and exact_inputs and any(isinstance(x, Fraction) for x in leaves):
            message = f"{name} has no ratio form for its structured or array inputs"
            raise TypeError(message)
        if use_single and not has_single:
            message = f"{name} has no f32 form in the index"
            raise TypeError(message)
        if not any(isinstance(x, (int, Fraction)) for x in leaves):
            return (single if use_single else plain)(*args, **kwargs)
        converted = [_convert(value) for value in values]
        return (single if use_single else plain)(*converted)

    return call


def install(namespace: dict[str, object]) -> None:
    """Apply generated form selection to both existing binding backends."""
    compiled = cast("ModuleType | None", namespace.get("_compiled"))
    for name in FORMS:
        plain = cast("abc.Callable", namespace[name])
        single = cast("abc.Callable", namespace[f"{name}_f32"])
        namespace[name] = _wrap(name, plain, single, explicit=False, compiled=compiled)
        namespace[f"{name}_f32"] = _wrap(name, plain, single, explicit=True, compiled=compiled)
