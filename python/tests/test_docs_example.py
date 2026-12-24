# Copyright (c) 2026 Kevin J. Rice
"""The documented same-name call: the nominal result equals the plain result bit for bit."""

import pyrmathconjunction as rc
from uncertain_type import Lin


def test_documented_call_agrees_with_plain() -> None:
    """The uncertain call of the page gives the plain bits and a positive std_dev."""
    plain = rc.normal_quantile(0.3)
    measured = rc.normal_quantile(Lin.var(0.3, 0.01))
    msg = "documented call differs from the plain call"
    if measured.nominal.hex() != plain.hex() or not measured.std_dev > 0.0:
        raise AssertionError(msg)
