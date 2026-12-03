#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the foster, screen, square, approach and encounter bindings against the Rust core."""

import ctypes
import dataclasses
import struct

import pytest
import ricemath_conjunction as rc
from ricemath_conjunction import _native

S1 = rc.State((7000.0, 0.0, 0.0), (0.0, 7.5, 0.0))
S2 = rc.State((7000.5, 1.25, 0.5), (0.25, -7.5, 0.5))
S3 = rc.State((7100.0, -30.0, 5.0), (0.125, 7.25, 0.375))
S4 = rc.State((7099.0, -28.5, 5.5), (-0.5, -7.25, 0.25))
C1 = rc.Cov3(1.0, 0.125, 0.0, 2.0, 0.25, 3.0)
C2 = rc.Cov3(0.5, 0.0, 0.0625, 1.5, 0.0, 2.5)
E1 = rc.Encounter(3.0, 0.5, 9.0, 0.5, 1.0)
E2 = rc.Encounter(-1.5, 2.0, 4.0, -0.25, 2.25)
V1, V2, V3 = rc.Vec3(10.0, 1.0, 0.5), rc.Vec3(-1.0, 0.125, 0.0), rc.Vec3(2.0, 3.0, 4.0)
V4, V5, V6 = rc.Vec3(12.0, -2.0, 1.0), rc.Vec3(-1.5, 0.25, 0.0625), rc.Vec3(3.0, 2.5, 4.5)

# Inputs of two valid calls for each function of this row.
INPUTS = {
    "pc_foster": ((E1, 0.3), (E2, 0.75)),
    "apsis_gap": ((7000.0, 0.01, 7100.0, 0.02), (7200.0, 0.5, 6900.0, 0.125)),
    "encounter_duration": ((3.0, 2.0, 5.0), (0.5, 7.5, 1.25)),
    "ellipsoid_entry_exit": ((V1, V2, V3), (V4, V5, V6)),
    "ellipsoid_duration": ((V1, V2, V3), (V4, V5, V6)),
    "pc_equal_area_square": ((E1, 0.3), (E2, 0.75)),
    "closest_approach": ((S1, S2), (S3, S4)),
    "encounter_frame": ((S1, S2), (S3, S4)),
    "rtn_frame": ((S1,), (S3,)),
    "cov_rtn_to_inertial": ((S1, C1), (S3, C2)),
    "cov_inertial_to_rtn": ((S1, C1), (S3, C2)),
    "encounter_plane_rtn": ((S1, S2, C1, C2), (S3, S4, C2, C1)),
    "relative_state_rtn": ((S1, S2), (S3, S4)),
    "miss_vector_rtn": ((S1, S2), (S3, S4)),
    "encounter_plane": ((S1, S2, C1, C2), (S3, S4, C2, C1)),
}

# Bit patterns, hex of the little-endian IEEE words, from one run of the Rust core of each
# function (through the C library), never from the binding under test. The first string of a
# pair is f64 and the second is f32; f32 words are written with struct.pack("<f", v).
HEX: dict[tuple[str, int], tuple[str, str]] = {}


def _flat(value: object) -> list[float]:
    if isinstance(value, float):
        return [value]
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return _flat(dataclasses.astuple(value))
    return [x for item in value for x in _flat(item)]  # type: ignore[attr-defined]


def _bits(value: object, *, f32: bool) -> str:
    return "".join(struct.pack("<f" if f32 else "<d", x).hex() for x in _flat(value))


CASES = [(name, i) for name, calls in INPUTS.items() for i in range(len(calls))]


@pytest.mark.parametrize("f32", [False, True])
@pytest.mark.parametrize(("name", "index"), CASES)
def test_rust_bits(name: str, index: int, *, f32: bool) -> None:
    """Given the Rust core bits, when the binding runs, then the result has the same bits."""
    function = getattr(rc, name + ("_f32" if f32 else ""))
    result = function(*INPUTS[name][index])
    assert _bits(result, f32=f32) == HEX[name, index][f32]


ERRORS = [
    ("pc_foster", (rc.Encounter(1.0, 0.0, 1.0, 0.0, 1.0), -1.0), rc.InvalidInputError),
    ("apsis_gap", (7000.0, -0.5, 7100.0, 0.02), rc.InvalidInputError),
    ("pc_equal_area_square", (E1, -0.3), rc.InvalidInputError),
    ("rtn_frame", (rc.State((0.0, 0.0, 0.0), (0.0, 7.5, 0.0)),), rc.InvalidInputError),
    ("encounter_plane", (S1, S2, rc.Cov3(-1.0, 0.0, 0.0, 1.0, 0.0, 1.0), C2), rc.InvalidInputError),
]


def _c_call(name: str, args: tuple, *, f32: bool) -> tuple[int, _native.Detail]:
    _, kinds, result_kind = next(row for row in _native.PROTOTYPES if row[0] == name)
    cargs = [
        value
        if kind == "value"
        else ctypes.byref(_native.CTYPES[kind, f32](*dataclasses.astuple(value)))
        for kind, value in zip(kinds, args, strict=True)
    ]
    output, detail = _native.CTYPES[result_kind, f32](), _native.Detail()
    full = "rm_conjunction_" + name + ("_f32" if f32 else "")
    status = getattr(_native.LIB, full)(*cargs, ctypes.byref(output), ctypes.byref(detail))
    return status, detail


@pytest.mark.parametrize("f32", [False, True])
@pytest.mark.parametrize(("name", "args", "error"), ERRORS)
def test_error_details(name: str, args: tuple, error: type, *, f32: bool) -> None:
    """Given an error input, when called, then the class and details are those of the C call."""
    status, detail = _c_call(name, args, f32=f32)
    with pytest.raises(error) as caught:
        getattr(rc, name + ("_f32" if f32 else ""))(*args)
    failure = caught.value
    assert status
    assert failure.status == status
    assert failure.name == detail.field.decode()
    assert failure.reason == detail.reason.decode()
    assert failure.reason
    assert failure.position == ((status >> 8) - 1 if status >> 8 else None)
