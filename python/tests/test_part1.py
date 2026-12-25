#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay Rust core bits and check the public ctypes package contract."""

import ast
import ctypes
import dataclasses
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pyrmathconjunction as rc
import pytest
from pyrmathconjunction import _native

MIN_VALID = 2
THREE_D = ("mahalanobis_3d", "mahalanobis_3d_combined", "mahalanobis_3d_tail")
ROOT = Path(__file__).resolve().parents[2]
FUNCTIONS = tuple(name for name in rc.__all__ if inspect.isfunction(getattr(rc, name)))


def _require(condition: object, message: str = "contract mismatch") -> None:
    if not condition:
        raise AssertionError(message)


def _decode(bits: str) -> list[float]:
    return [struct.unpack(">d", bytes.fromhex(word))[0] for word in bits.split()]


def _arguments(kinds: tuple[str, ...], values: list[float]) -> list[object]:
    """Cut the flat input values into one argument for each input kind."""
    if kinds == ("state", "matrix6", "value", "normals", "value"):
        return [
            rc.State(tuple(values[:3]), tuple(values[3:6])),
            tuple(values[6:42]),
            values[42],
            tuple(values[44:]),
            values[43],
        ]
    args: list[object] = []
    for kind in kinds:
        if kind == "value":
            args.append(values.pop(0))
            continue
        count = sum(1 if length is None else length for _, length in _native.STRUCTS[kind])
        taken, values = values[:count], values[count:]
        if kind == "state":
            args.append(rc.State(tuple(taken[:3]), tuple(taken[3:])))
        else:
            args.append(getattr(rc, _native_class(kind))(*taken))
    return args


def _native_class(kind: str) -> str:
    return "".join(part.capitalize() for part in kind.split("_"))


@pytest.mark.parametrize("name", FUNCTIONS)
def test_rust_bits(name: str) -> None:
    """Given Rust results, when each binding runs, then its bits agree exactly."""
    base = name.removesuffix("_f32")
    f32 = name.endswith("_f32")
    if base in THREE_D:
        pytest.skip("replayed with the tolerance of the Rust test in test_distance3.py")
    # The replay stream numbers the functions without the three-dimensional distance exports.
    rows = [row for row in _native.PROTOTYPES if row[0] not in THREE_D]
    function_id = next(i for i, row in enumerate(rows) if row[0] == base)
    precision = "f32" if f32 else "f64"
    path = Path(os.environ["RICEMATH_CONJUNCTION_RESULTS"])
    valid = set()
    for line in path.read_text().splitlines():
        columns = line.split("\t")
        if columns[:3] != ["R", precision, str(function_id)]:
            continue
        _, _, _, case, inputs, expected, status, field = columns
        values = _decode(inputs)
        args = _arguments(_native.PROTOTYPES[function_id][1], values)
        if int(status):
            with pytest.raises(rc.ConjunctionError) as caught:
                getattr(rc, name)(*args)
            _require(caught.value.status == int(status), case)
            _require(caught.value.name == ("" if field == "-" else field), case)
            continue
        result = getattr(rc, name)(*args)
        actual = (
            dataclasses.astuple(result)
            if dataclasses.is_dataclass(result) and not isinstance(result, type)
            else (result,)
        )
        # Hex bits come from one Rust core run, never from the binding under test.
        # Rust widens f32 to f64 for the TSV; compare f32 via struct.pack("<f", v).
        fmt = "<f" if f32 else "<d"
        _require(
            [
                struct.pack(fmt, component)
                for value in actual
                for component in (value if isinstance(value, tuple) else (value,))
            ]
            == [struct.pack(fmt, v) for v in _decode(expected)],
            case,
        )
        valid.add(inputs)
    _require(len(valid) >= MIN_VALID, name)


@pytest.mark.parametrize("f32", [False, True])
@pytest.mark.parametrize(
    ("name", "args", "error"),
    [
        ("principal_2d", (-1.0, 0.0, 1.0), rc.InvalidInputError),
        ("pc_max_small_radius", (rc.Encounter(0, 0, 1, 0, 1), 0.1), rc.NoValueError),
        ("pc_chan", (rc.Encounter(1, 0, 1, 0, 1), -1.0), rc.InvalidInputError),
        ("normal_interval", (2.0, 1.0), rc.InvalidInputError),
    ],
)
def test_error_details(name: str, args: tuple, error: type, *, f32: bool) -> None:
    """Given an error, when called, then class and details match that C call."""
    full = name + ("_f32" if f32 else "")
    _, kinds, result_kind = next(row for row in _native.PROTOTYPES if row[0] == name)
    cargs = [
        value
        if kind == "value"
        else ctypes.byref(_native.CTYPES[kind, f32](*dataclasses.astuple(value)))
        for kind, value in zip(kinds, args, strict=True)
    ]
    output, detail = _native.CTYPES[result_kind, f32](), _native.Detail()
    status = getattr(_native.LIB, "rm_conjunction_" + full)(
        *cargs,
        ctypes.byref(output),
        ctypes.byref(detail),
    )
    with pytest.raises(error) as caught:
        getattr(rc, full)(*args)
    failure = caught.value
    _require(failure.status == status)
    _require(failure.kind == _native.LIB.rm_conjunction_error_kind(status))
    _require(
        failure.kind_name == _native.LIB.rm_conjunction_error_kind_name(status).decode(),
    )
    _require(failure.name == detail.field.decode())
    _require(failure.reason == detail.reason.decode())
    _require(failure.reason)
    _require(failure.position == ((status >> 8) - 1 if status >> 8 else None))
    for bit, field in enumerate(("expected", "found", "index", "expected_value", "found_value")):
        _require(
            getattr(failure, field)
            == (getattr(detail, field) if detail.set & (1 << bit) else None),
        )


def test_public_stubs() -> None:
    """Given exports, when inspecting the stub, then names and parameters match."""
    tree = ast.parse((ROOT / "python/pyrmathconjunction/__init__.pyi").read_text())
    functions = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    names = {node.name for node in tree.body if isinstance(node, ast.ClassDef)}
    names.update(
        node.target.id
        for node in tree.body
        if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name)
    )
    _require(set(rc.__all__) <= names | functions.keys())
    for name in FUNCTIONS:
        _require(
            list(inspect.signature(getattr(rc, name)).parameters)
            == [arg.arg for arg in functions[name].args.args],
        )


def test_version() -> None:
    """Given Cargo metadata, when importing, then the C version agrees."""
    _require(f'version = "{rc.__version__}"' in (ROOT / "Cargo.toml").read_text())


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when importing, then both locations are named."""
    missing = tmp_path / "missing.so"
    env = os.environ | {"RICEMATH_CONJUNCTION_LIB": str(missing)}
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathconjunction"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    _require(result.returncode != 0)
    _require("LibraryNotFoundError" in result.stderr)
    _require(str(missing) in result.stderr)
    _require(str(ROOT / "target" / "release") in result.stderr)
