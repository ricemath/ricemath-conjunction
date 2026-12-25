# Copyright (c) 2026 Kevin J. Rice
"""Check the three-dimensional miss distance against the reference rows of tests/data."""

import pathlib
import sys

import pyrmathconjunction as rc
import pytest

DATA = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
EPS = {"": 2.0**-52, "_f32": 2.0**-23}
FILES = {"": "distance3.tsv", "_f32": "distance3_f32.tsv"}


def cases(suffix: str):
    """Yield (function, numbers, error, o, scale) for each row of one reference file."""
    for line in (DATA / FILES[suffix]).read_text().splitlines():
        if line.startswith("#"):
            continue
        name, *cells = line.split("\t")
        if name not in ("mahalanobis_3d", "mahalanobis_3d_tail"):
            continue
        for cell in cells:
            inputs, result = cell.split("|")
            error, o, scale, _x = result.split(" ")
            yield name, [float(v) for v in inputs.split(" ")], error, o, scale


def call(name: str, a: list[float], suffix: str):
    """Call the function of the named row with the arguments in the file order."""
    f = getattr(rc, name + suffix)
    if name == "mahalanobis_3d_tail":
        return f(a[0])
    v = lambda i: rc.Vec3(*a[i : i + 3])  # noqa: E731
    c = lambda i: rc.Cov3(*a[i : i + 6])  # noqa: E731
    return f(v(0), v(3), c(6), c(12))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_reference_rows(suffix: str) -> None:
    """Given the reference rows, when each is called, then the result is in the Rust bound."""
    seen = 0
    for name, a, error, o, scale in cases(suffix):
        seen += 1
        if error != "-":
            with pytest.raises(rc.InvalidInputError) as caught:
                call(name, a, suffix)
            assert error == "InvalidInput:" + caught.value.name
            continue
        o, scale = float(o), float(scale)
        bound = 64.0 * EPS[suffix] * scale * abs(o) + sys.float_info.min
        assert abs(call(name, a, suffix) - o) <= bound
        if name == "mahalanobis_3d":
            r = rc.Vec3(*(a[3 + i] - a[i] for i in range(3)))
            c = rc.Cov3(*(a[6 + i] + a[12 + i] for i in range(6)))
            combined = getattr(rc, "mahalanobis_3d_combined" + suffix)(r, c)
            assert abs(combined - o) <= bound * 4
    assert seen >= 100


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_invalid_tail_input(suffix: str) -> None:
    """Given d below 0, when the tail runs, then InvalidInputError names d."""
    with pytest.raises(rc.InvalidInputError) as caught:
        getattr(rc, "mahalanobis_3d_tail" + suffix)(-1.0)
    assert caught.value.name == "d"
    assert abs(rc.mahalanobis_3d_tail(2.0) - 0.261464129949111) < 1e-14
