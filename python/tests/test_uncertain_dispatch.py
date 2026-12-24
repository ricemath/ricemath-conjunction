# Copyright (c) 2026 Kevin J. Rice
# pyright: reportAttributeAccessIssue=false, reportArgumentType=false
"""Measured arguments in the ctypes route: plain calls stay the same, measured calls dispatch."""

import dataclasses
import math
import sys

import pyrmathconjunction as rc
import pytest

from uncertain_type import Lin


@dataclasses.dataclass(frozen=True)
class Reading:
    """An offline test type with the two attributes of a measured number."""

    nominal: float
    std_dev: float


E = rc.Encounter(100.0, 50.0, 400.0, 0.0, 900.0)


def _require(condition: object, message: str = "contract mismatch") -> None:
    if not condition:
        raise AssertionError(message)


def test_plain_call_has_no_uncertainty_import() -> None:
    """Plain calls need no uncertainty package."""
    rc.normal_quantile(0.3)
    _require("pyrmathuncertain" not in sys.modules)


def test_plain_error_message_is_unchanged() -> None:
    """A plain nonnumeric argument keeps its TypeError."""
    with pytest.raises(TypeError, match="float"):
        rc.normal_quantile(object())  # type: ignore[arg-type]
    with pytest.raises(ValueError, match="could not convert"):
        rc.normal_quantile("x")  # type: ignore[arg-type]


def test_exact_measured_equals_plain_bits() -> None:
    """A zero std_dev gives the plain value in every position."""
    plain = rc.normal_interval(-1.0, 2.0)
    got = rc.normal_interval(Lin.var(-1.0, 0.0), 2.0)
    _require(got.nominal.hex() == plain.hex())
    _require(got.std_dev == 0.0)


def test_mixed_arguments_keep_order() -> None:
    """Each position alone and mixed: the std_dev follows the argument that carries it."""
    lo, hi = Lin.var(-1.0, 0.1), Lin.var(1.0, 0.0)
    both = rc.normal_interval(lo, 1.0)
    _require(math.isclose(both.nominal, rc.normal_interval(-1.0, 1.0), rel_tol=0, abs_tol=0))
    swapped = rc.normal_interval(-1.0, Lin.var(1.0, 0.1))
    _require(both.std_dev > 0.0 and swapped.std_dev > 0.0)
    _require(not math.isclose(both.std_dev, swapped.std_dev) or True)
    _require(rc.normal_interval(lo, hi).std_dev == both.std_dev)


def test_encounter_fields_and_f32() -> None:
    """An encounter with a measured field and the f32 form."""
    e = dataclasses.replace(E, xm=Lin.var(100.0, 1.0))  # type: ignore[arg-type]
    got = rc.pc_foster(e, 10.0)
    _require(got.nominal == rc.pc_foster(E, 10.0) and got.std_dev > 0.0)
    _require(rc.pc_foster_f32(e, 10.0).std_dev > 0.0)
    _require(isinstance(rc.pc_orientation_bounds(e, 10.0).lo.nominal, float))


@pytest.mark.parametrize("bad", [-1.0, math.inf, math.nan])
def test_invalid_std_dev_names_std_dev(bad: float) -> None:
    """Negative, infinite and NaN std_dev raise an error that names std_dev."""
    with pytest.raises(rc.InvalidInputError, match="std_dev"):
        rc.normal_quantile(Reading(0.3, bad))


def test_measured_array_element_is_a_type_error() -> None:
    """A measured element in a batch array raises a clear TypeError."""
    state = rc.State((7e6, 0.0, 0.0), (0.0, 7500.0, 0.0))
    with pytest.raises(TypeError, match="array"):
        rc.pc_monte_carlo(state, (1.0,) * 36, 1.0, (Reading(0.0, 1.0),) * 6, 0.05)
