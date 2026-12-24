# Copyright (c) 2026 Kevin J. Rice
"""Check the foster, screen, square, approach and encounter bindings against the Rust core."""

import ctypes
import dataclasses
import struct

import pyrmathconjunction as rc
import pytest
from pyrmathconjunction import _native

S1 = rc.State((7000.0, 0.0, 0.0), (0.0, 7.5, 0.0))
S2 = rc.State((7000.5, 1.25, 0.5), (0.25, -7.5, 0.5))
S3 = rc.State((7100.0, -30.0, 5.0), (0.125, 7.25, 0.375))
S4 = rc.State((7099.0, -28.5, 5.5), (-0.5, -7.25, 0.25))
C1 = rc.Cov3(1.0, 0.125, 0.0, 2.0, 0.25, 3.0)
C2 = rc.Cov3(0.5, 0.0, 0.0625, 1.5, 0.0, 2.5)
E1 = rc.Encounter(3.0, 0.5, 9.0, 0.5, 1.0)
E2 = rc.Encounter(-1.5, 2.0, 4.0, -0.25, 2.25)
V1, V2, V3 = rc.Vec3(10.0, 1.0, 0.5), rc.Vec3(-1.0, 0.125, 0.0), rc.Vec3(2.0, 3.0, 4.0)
V4, V5, V6 = (
    rc.Vec3(12.0, -2.0, 1.0),
    rc.Vec3(-1.5, 0.25, 0.0625),
    rc.Vec3(3.0, 2.5, 4.5),
)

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
HEX: dict[tuple[str, int], tuple[str, str]] = {
    ("pc_foster", 0): (
        "ca8408d7c9a9813f",
        "504e0d3c",
    ),
    ("pc_foster", 1): (
        "2501e9efb040a03f",
        "8905023d",
    ),
    ("apsis_gap", 0): (
        "0000000000005cc0",
        "0000e0c2",
    ),
    ("apsis_gap", 1): (
        "0000000000f49ac0",
        "00a0d7c4",
    ),
    ("encounter_duration", 0): (
        "0000000000001040",
        "00008040",
    ),
    ("encounter_duration", 1): (
        "8e20b009658dd33f",
        "296b9c3e",
    ),
    ("ellipsoid_entry_exit", 0): (
        "80b10e4497262140a15c69b84a5a2640",
        "ba34094157d23241",
    ),
    ("ellipsoid_entry_exit", 1): (
        "32bbf87b048918405976866945a92340",
        "2448c4402c4a1d41",
    ),
    ("ellipsoid_duration", 0): (
        "87ac6ad1cdce0440",
        "70762640",
    ),
    ("ellipsoid_duration", 1): (
        "fa6228ae0c930d40",
        "65986c40",
    ),
    ("pc_equal_area_square", 0): (
        "e25fe4d388a7813f",
        "473c0d3c",
    ),
    ("pc_equal_area_square", 1): (
        "9e5f357d7642a03f",
        "b513023d",
    ),
    ("closest_approach", 0): (
        "75b189f9aee0b43f9f83f6c0f207e83fc5f80ddc54052e40",
        "7805a73d973f403fa62a7041",
    ),
    ("closest_approach", 1): (
        "9599640b84bfb93ff275fd237bb8f23fb3e877402b072d40",
        "22fccd3ddbc3953f59396841",
    ),
    ("encounter_frame", 0): (
        "68ba134daf2ce63f6fe56b11f733a23ffc70209a170be73f12f5df26090e913f82ebe32851faefbf12f5df26090ea13f5b5a6b8eb310e73f2b8cf31ddcb586bfe3d63ff5982de6bf",
        "7a65313fb99f113dbc58383f4a70883c8ad27fbf4a70083d9c85383fe1ae35bcc76c31bf",
    ),
    ("encounter_frame", 1): (
        "99f420159911edbf183ca3e76a35a23fa0a68ab46ca9da3f35f66f72340ca6bf335822d918f8efbfc49159285da381bf7eaa6562d29dda3ff939f1c285619abfed47acecf616ed3f",
        "c88c68bf57ab113d654bd53ea46130bdc8c07fbfea1a0dbc91eed43e2c0cd3bcb6b7683f",
    ),
    ("rtn_frame", 0): (
        "000000000000f03f000000000000000000000000000000000000000000000000000000000000f03f000000000000000000000000000000000000000000000000000000000000f03f",
        "0000803f0000000000000000000000000000803f0000000000000000000000000000803f",
    ),
    ("rtn_frame", 1): (
        "a3fd66c2ecffef3ff12439ea8f4e71bf9786a18d6a13473fe4e5066b8422713fa105ec3efff4ef3fa6b63963e770aa3fb8022bdbed314ebf11dfa4a37470aabf1fd18e1911f5ef3f",
        "66ff7f3f80748abb549b383a2414893bf9a77f3f3b87533d6e8f71baa58353bd88a87f3f",
    ),
    ("cov_rtn_to_inertial", 0): (
        "000000000000f03f000000000000c03f00000000000000000000000000000040000000000000d03f0000000000000840",
        "0000803f0000003e00000000000000400000803e00004040",
    ),
    ("cov_rtn_to_inertial", 1): (
        "272c4f686dfedf3f6ca92448e721513f10761ea01020af3ff46b3805f60af83f30ec75d4e589aabf84e45950b7fa0340",
        "6cf3ff3e380f893a8500793dae57c03f2c4f54bdb9d51f40",
    ),
    ("cov_inertial_to_rtn", 0): (
        "000000000000f03f000000000000c03f00000000000000000000000000000040000000000000d03f0000000000000840",
        "0000803f0000003e00000000000000400000803e00004040",
    ),
    ("cov_inertial_to_rtn", 1): (
        "d02f4b20e000e03f38d5667ad41d4ebf1dfce40af964b03fb97d8a7af60af83f384c8d94358aaa3f32f5a7ba4cfa0340",
        "0007003fa0ee70bac927833db357c03fac51543d64d21f40",
    ),
    ("encounter_plane_rtn", 0): (
        "9f83f6c0f207e83f0000000000000000a8522b5b06460c40f80652f1340b00c0cc0a093b08e10b40",
        "973f403f0000000032306240a65900c040085f40",
    ),
    ("encounter_plane_rtn", 1): (
        "f275fd237bb8f23f0000000000000000f49bd8d749430140397e946bfb6af73f24080ffcdb511340",
        "dbc3953f000000004e1a0a40db57bb3fde8e9a40",
    ),
    ("relative_state_rtn", 0): (
        "000000000000e03f000000000000f43f000000000000e03f000000000000d03f0000000000002ec0000000000000e03f",
        "0000003f0000a03f0000003f0000803e000070c10000003f",
    ),
    ("relative_state_rtn", 1): (
        "71fa69027b18f0bf2ee452886050f83fcd7ccd31140fdb3f63524c47c60ae2bfdba84a20acfa2cc0bbce455efffbe33f",
        "d8c380bf0483c23fa178d83e335610bf61d567c1fbdf1f3f",
    ),
    ("miss_vector_rtn", 0): (
        "8c4dcc7705a7e03f8068ba83fd569b3f179b98ef0a4ee13f",
        "2c38053f00b8da3c58700a3f",
    ),
    ("miss_vector_rtn", 1): (
        "98b20a5dc100f1bf8bfa10ec48e3af3f5c81ecb63214df3f",
        "0b0688bf111a7f3d95a1f83e",
    ),
    ("encounter_plane", 0): (
        "9f83f6c0f207e83f0000000000000000de997e0fb6430d40eae16b1e390100c0fd943d7f58e30a40",
        "973f403f00000000af1d6a40c80900c0c21a5740",
    ),
    ("encounter_plane", 1): (
        "f275fd237bb8f23f0000000000000000e6fdaa35a3300140c5a9a9a7cab7f73fcacb3a6cdc5b1340",
        "dbc3953f000000001985094054bebd3fe2de9a40",
    ),
}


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
    ("rtn_frame", (rc.State((0.0, 0.0, 0.0), (0.0, 7.5, 0.0)),), rc.NoValueError),
    (
        "encounter_plane",
        (S1, S2, rc.Cov3(-1.0, 0.0, 0.0, 1.0, 0.0, 1.0), C2),
        rc.InvalidInputError,
    ),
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
    status = getattr(_native.LIB, full)(
        *cargs, ctypes.byref(output), ctypes.byref(detail)
    )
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
