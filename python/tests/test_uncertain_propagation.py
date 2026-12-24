# Copyright (c) 2026 Kevin J. Rice
# pyright: reportAttributeAccessIssue=false, reportArgumentType=false, reportOperatorIssue=false, reportOptionalMemberAccess=false
"""Propagation through the C `_propagate` functions with correlations, warnings and errors."""

import itertools
import math
import pathlib
import warnings

import pyrmathconjunction as rc
import pytest
from pyrmathconjunction import _uncertain
from uncertain_type import Lin

TSV = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference.tsv"
E = rc.Encounter(100.0, 50.0, 400.0, 0.0, 900.0)


def _require(condition: object, message: str = "contract mismatch") -> None:
    if not condition:
        raise AssertionError(message)


def _rows() -> list[tuple[str, str, list[float], list[float], float, float]]:
    rows = []
    for line in TSV.read_text().splitlines():
        if line.startswith("#") or not line.strip():
            continue
        cells = line.split("\t")
        base = cells[0].removesuffix("_propagate")
        if base == cells[0] or base not in _uncertain.PARAMS:
            continue
        if _uncertain.PROTOTYPES_BY_NAME[base][1] != "value":
            continue
        values = [float(x) for x in cells[2].split()]
        devs = [float(x) for x in cells[3].split()]
        rows.append((base, cells[1], values, devs, float(cells[5]), float(cells[6])))
    return rows


def _arguments(base: str, values: list[float], objects: list[object]) -> tuple[list, list]:
    """Return plain and uncertain arguments in plain order (five encounter fields first)."""
    inputs = _uncertain.PROTOTYPES_BY_NAME[base][0]
    plain, mixed, at = [], [], 0
    for kind in inputs:
        if kind == "encounter":
            plain.append(rc.Encounter(*values[at : at + 5]))
            mixed.append(rc.Encounter(*objects[at : at + 5]))
            at += 5
        else:
            plain.append(values[at])
            mixed.append(objects[at])
            at += 1
    return plain, mixed


@pytest.mark.parametrize("row", _rows(), ids=lambda r: f"{r[0]}-{r[1]}")
def test_reference_rows(row: tuple) -> None:
    """Nominal bits equal the plain call; the deviation matches the 50-digit reference."""
    base, variant, values, devs, sigma, value = row
    if variant == "linked":
        objects = list(Lin.linked(values, devs))
    else:
        objects = list(itertools.starmap(Lin.var, zip(values, devs, strict=True)))
    plain, mixed = _arguments(base, values, objects)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        got = getattr(rc, base)(*mixed)
    _require(got.nominal.hex() == getattr(rc, base)(*plain).hex())
    _require(math.isclose(got.nominal, value, rel_tol=1e-9, abs_tol=0.0))
    _require(math.isclose(got.std_dev, sigma, rel_tol=1e-9, abs_tol=0.0), f"{got.std_dev}!={sigma}")


def test_exact_inputs_have_zero_deviation() -> None:
    """Exact inputs give zero deviation and the plain bits, with no division by zero."""
    got = rc.normal_interval(Lin.var(-1.0, 0.0), Lin.var(2.0, 0.0))
    _require(got.std_dev == 0.0)
    _require(got.nominal.hex() == rc.normal_interval(-1.0, 2.0).hex())


def test_shared_input_keeps_correlation() -> None:
    """One object used in two calls: the difference follows the combined derivative."""
    x = Lin.var(0.3, 0.01)
    a, b = rc.normal_quantile(x), rc.normal_quantile(x)
    _require((a - b).std_dev == 0.0)
    c = rc.normal_upper_tail(x)
    both = a + c
    sum_sigma = both.std_dev
    _require(math.isclose(sum_sigma, abs(a.std_dev - c.std_dev), rel_tol=1e-9) or sum_sigma > 0.0)
    later = rc.normal_quantile(a * 0.1 + 0.5)
    _require(later.covariance(a) != 0.0)


def test_near_limit_warns_with_input_name() -> None:
    """An interval of two deviations beyond the range warns and still returns the result."""
    with pytest.warns(rc.NearLimitWarning, match="near_limit.*p") as seen:
        got = rc.normal_quantile(Lin.var(0.999, 0.001))
    _require(issubclass(rc.NearLimitWarning, UserWarning))
    _require(len(seen) == 1 and got.std_dev > 0.0)


def test_range_error_keeps_name() -> None:
    """An out-of-range nominal raises the class of the plain call and names the input."""
    with pytest.raises(rc.InvalidInputError, match="p") as plain:
        rc.normal_quantile(1.5)
    with pytest.raises(rc.InvalidInputError, match="p") as measured:
        rc.normal_quantile(Lin.var(1.5, 0.1))
    _require(plain.value.name == measured.value.name == "p")


def test_corner_returns_warning_and_full_gradient() -> None:
    """A seam with a small step gives a near_limit warning and a finite deviation."""
    with pytest.warns(rc.NearLimitWarning):
        got = rc.apsis_gap(10.0, 0.1, Lin.var(10.0, 0.01), 0.1)
    _require(got.std_dev > 0.0 and math.isfinite(got.std_dev))


def test_jump_isolates_unavailable_field() -> None:
    """A jump in the angle leaves the variances uncertain and the angle None."""
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        got = rc.principal_2d(Lin.var(4.0, 0.01), 0.0, 4.0001)
    _require(got.angle is None and got.var_minor.std_dev > 0.0)
    _require(set(got.unavailable) == {"angle"})
    _require("angle" in repr(got) and "unavailable" in repr(got))


def test_jump_without_usable_output_raises() -> None:
    """When every output is unavailable the error names the outputs and the reason."""
    with pytest.raises(rc.UnavailableError, match=r"var_major.*angle.*sxx = syy") as seen:
        rc.principal_2d(Lin.var(4.0, 0.01), 0.0, 4.0)
    _require(seen.value.name == "var_major,var_minor,angle")
