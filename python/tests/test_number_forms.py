# Copyright (c) 2026 Kevin J. Rice
"""Number selection and indexed coverage of the Python binding."""

from fractions import Fraction

import pyrmathconjunction as rc
import pytest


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
