# Copyright (c) 2026 Kevin J. Rice
"""Number selection and indexed coverage of the Python binding."""

# Read the authoritative inventory independently of the generated dispatch table.
import csv
import dataclasses
import re
import sys
from collections import abc
from fractions import Fraction
from pathlib import Path
from unittest.mock import patch

import pyrmathconjunction as rc
import pytest
from pyrmathconjunction import _functions, _native, _numbers
from pyrmathconjunction._number_forms import FORMS
from test_pyo3_api_parity import _args, _outcome
from test_pyo3_api_parity import pyo3 as pyo3

ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open() as _stream:
    INDEX = {row["function"]: row for row in csv.DictReader(_stream, delimiter="\t")}
RATIOS = tuple(name for name, (_, _, _, ratio) in FORMS.items() if ratio)


def test_rounded_integer_is_checked() -> None:
    """Given 2^53 + 1, a rounded form must reject it before conversion."""
    with pytest.raises((ValueError, OverflowError)):
        rc.normal_upper_tail(2**53 + 1)


def test_bool_is_refused() -> None:
    """A boolean is never a real input number."""
    with pytest.raises(TypeError):
        rc.normal_upper_tail(x=True)


def test_fraction_dispatch() -> None:
    """Fraction arguments use the ratio form without changing rounded results."""
    assert rc.normal_upper_tail(Fraction(1, 2)).hex() == rc.normal_upper_tail(0.5).hex()


def _map(value: object, convert: abc.Callable) -> object:
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return dataclasses.replace(
            value,
            **{f.name: _map(getattr(value, f.name), convert) for f in dataclasses.fields(value)},
        )
    if isinstance(value, (tuple, list)):
        return tuple(_map(x, convert) for x in value)
    return convert(value)


def _example(name: str) -> tuple[object, ...]:
    text = INDEX[name]["example"]
    text = re.sub(r"Encounter \{([^}]+)\}", lambda m: re.sub(r"\w+: ", "", m[1]), text)
    values = [Fraction(x.strip().removesuffix("_f64")) for x in text.split(",")]
    if FORMS[name][0][0] == "encounter":
        return (rc.Encounter(*values[:5]), *values[5:])
    return tuple(values)


def test_inventory_coverage() -> None:
    """Given the index, each form has a binding or a documented reason for omission."""
    page = (ROOT / "docs/python-number-forms.md").read_text()
    assert set(FORMS) == {name for name, _, _ in _native.PROTOTYPES}
    for name, row in INDEX.items():
        line = next(line for line in page.splitlines() if line.startswith(f"| `{name}` |"))
        if name in FORMS:
            _, _, single, ratio = FORMS[name]
            assert callable(getattr(rc, name))
            assert single == (row["f32"] != "-")
            assert callable(getattr(rc, f"{name}_f32"))
            if row["ratio"] != "-" and not ratio:
                assert "No exact C input adapter" in line
            if row["ratio"] == "-":
                assert not ratio
        else:
            assert "No current Python binding" in line


@pytest.mark.parametrize("name", RATIOS)
def test_every_ratio_example(name: str) -> None:
    """Each indexed ratio example agrees bit for bit with the plain binding."""
    exact = _example(name)
    plain = tuple(_map(x, float) for x in exact)
    assert _outcome(getattr(rc, name), *exact) == _outcome(getattr(_functions, name), *plain)
    # Integer-only calls also select the exact-input route, including endpoint errors.
    whole = tuple(_map(x, int) for x in exact)
    rounded = tuple(_map(x, float) for x in whole)
    assert _outcome(getattr(rc, name), *whole) == _outcome(getattr(_functions, name), *rounded)


@pytest.mark.parametrize("name", tuple(FORMS))
def test_every_single_form(name: str) -> None:
    """Every bound f32 form selects the existing single precision implementation."""
    numpy = pytest.importorskip("numpy")
    sample = _example(name) if name in RATIOS else tuple(_args(name))
    single = tuple(_map(x, numpy.float32) for x in sample)
    wide = tuple(_map(x, float) for x in single)
    assert _outcome(getattr(rc, name), *single) == _outcome(
        getattr(_functions, f"{name}_f32"), *wide
    )


@pytest.mark.parametrize("name", RATIOS)
def test_each_ratio_rejects_large_integer(name: str) -> None:
    """The rounded ratio form checks every scalar and encounter field."""
    args = _example(name)
    for position, value in enumerate(args):
        if dataclasses.is_dataclass(value) and not isinstance(value, type):
            replacements = [
                dataclasses.replace(value, **{f.name: 2**53 + 1}) for f in dataclasses.fields(value)
            ]
        else:
            replacements = [2**53 + 1]
        for bad in replacements:
            changed = list(args)
            changed[position] = bad
            with pytest.raises((ValueError, OverflowError)):
                getattr(rc, name)(*changed)


def test_mixed_types_and_keywords() -> None:
    """Mixed floats choose the plain function and preserve keyword order."""
    assert rc.normal_interval(hi=Fraction(1), lo=-1.0).hex() == rc.normal_interval(-1.0, 1.0).hex()
    with pytest.raises(ValueError, match="exactly representable"):
        rc.normal_interval(-1.0, 2**53 + 1)
    with pytest.raises(ValueError, match="exactly representable"):
        rc.normal_interval(2**53 + 1, 1.0)


def test_denominator_and_ratio_bounds() -> None:
    """Zero denominators and values outside the C exact-input range are errors."""
    with pytest.raises(ZeroDivisionError):
        rc.normal_upper_tail(Fraction(1, 0))
    with pytest.raises(OverflowError, match="64-bit"):
        rc.normal_upper_tail(Fraction(1, 2**64))


def test_f32_range() -> None:
    """Explicit f32 calls reject a finite double above the single precision range."""
    with pytest.raises(rc.InvalidInputError):
        rc.normal_upper_tail_f32(1e39)


def test_no_numpy_import_for_plain_call() -> None:
    """The package only consults NumPy when the caller has already imported it."""
    with patch.dict(sys.modules):
        sys.modules.pop("numpy", None)
        rc.normal_upper_tail(0.0)
        assert "numpy" not in sys.modules


def test_ratio_uses_c_entry_point() -> None:
    """An all-exact call reaches the C ratio ABI instead of silently converting first."""
    with patch.object(_numbers, "_ratio_call", return_value=0.125) as ratio:
        assert rc.normal_upper_tail(Fraction(1, 2)) == 0.125
        ratio.assert_called_once_with("normal_upper_tail", (Fraction(1, 2),))


def test_numpy32_selects_single() -> None:
    """Single precision dispatch differs from a wide calculation where rounding matters."""
    numpy = pytest.importorskip("numpy")
    x = numpy.float32(0.2)
    assert rc.normal_upper_tail(x).hex() == rc.normal_upper_tail_f32(float(x)).hex()
    assert rc.normal_upper_tail(x).hex() != rc.normal_upper_tail(float(x)).hex()


def test_numpy_arrays_and_nested_bool() -> None:
    """Array elements participate in type selection and boolean refusal."""
    numpy = pytest.importorskip("numpy")
    args = tuple(_map(x, numpy.float32) for x in _args("pc_monte_carlo"))
    args = tuple(numpy.asarray(x, dtype=numpy.float32) if isinstance(x, tuple) else x for x in args)
    assert _outcome(rc.pc_monte_carlo, *args) == _outcome(_functions.pc_monte_carlo_f32, *args)
    with pytest.raises(TypeError, match="bool"):
        rc.pc_small_radius(rc.Encounter(True, 0.0, 1.0, 0.0, 1.0), 0.1)
    with pytest.raises(TypeError, match="bool"):
        rc.normal_upper_tail(numpy.bool_(False))


def test_unsupported_ratio_has_reason() -> None:
    """A structure without a C adapter refuses an all-Fraction ratio call."""
    with pytest.raises(TypeError, match="no ratio form"):
        rc.mahalanobis_2d(rc.Encounter(*(Fraction(x) for x in (1, 0, 1, 0, 1))))


def test_ratio_backend_errors(pyo3: object) -> None:
    """A ratio error has the exception class of the active Python backend."""
    from pyrmathconjunction import _pyo3

    namespace = _pyo3.functions(pyo3)
    namespace["_compiled"] = pyo3
    _numbers.install(namespace)
    error = pyo3.InvalidInputError
    with pytest.raises(error):
        namespace["normal_interval"](Fraction(2), Fraction(1))
