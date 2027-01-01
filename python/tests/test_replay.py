# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture record through the public Python package."""

import ast
import ctypes
import dataclasses
import inspect
import os
import re
import struct
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from unittest.mock import patch

import pyrmathconjunction as rc
import pytest
from pyrmathconjunction import _errors, _native

# In Rust FUNCTION_NAMES order: public callable, flat argument kinds, integer positions.
# This catalog currently has no integer arguments; retain the positions for thread replay.
FUNCTIONS: dict[str, tuple[Callable, tuple[str, ...], tuple[int, ...]]] = {
    "closest_approach": (rc.closest_approach, ("state", "state"), ()),
    "encounter_frame": (rc.encounter_frame, ("state", "state"), ()),
    "rtn_frame": (rc.rtn_frame, ("state",), ()),
    "cov_rtn_to_inertial": (rc.cov_rtn_to_inertial, ("state", "cov3"), ()),
    "cov_inertial_to_rtn": (rc.cov_inertial_to_rtn, ("state", "cov3"), ()),
    "encounter_plane": (rc.encounter_plane, ("state", "state", "cov3", "cov3"), ()),
    "principal_2d": (rc.principal_2d, ("value", "value", "value"), ()),
    "mahalanobis_2d": (rc.mahalanobis_2d, ("encounter",), ()),
    "pc_small_radius": (rc.pc_small_radius, ("encounter", "value"), ()),
    "normal_interval": (rc.normal_interval, ("value", "value"), ()),
    "normal_centred": (rc.normal_centred, ("value", "value"), ()),
    "pc_foster": (rc.pc_foster, ("encounter", "value"), ()),
    "pc_chan": (rc.pc_chan, ("encounter", "value"), ()),
    "pc_equal_area_square": (rc.pc_equal_area_square, ("encounter", "value"), ()),
    "pc_max_small_radius": (rc.pc_max_small_radius, ("encounter", "value"), ()),
    "apsis_gap": (rc.apsis_gap, ("value", "value", "value", "value"), ()),
    "encounter_duration": (rc.encounter_duration, ("value", "value", "value"), ()),
    "pc_orientation_bounds": (rc.pc_orientation_bounds, ("encounter", "value"), ()),
    "pc_max_major_axis": (rc.pc_max_major_axis, ("encounter", "value"), ()),
    "pc_max_orientation_scale": (rc.pc_max_orientation_scale, ("encounter", "value"), ()),
    "pc_small_radius_scaled": (rc.pc_small_radius_scaled, ("encounter", "value", "value"), ()),
    "pc_dilution_scales": (rc.pc_dilution_scales, ("encounter", "value", "value"), ()),
    "normal_upper_tail": (rc.normal_upper_tail, ("value",), ()),
    "normal_upper_quantile": (rc.normal_upper_quantile, ("value",), ()),
    "normal_quantile": (rc.normal_quantile, ("value",), ()),
    "ellipsoid_entry_exit": (rc.ellipsoid_entry_exit, ("vec3", "vec3", "vec3"), ()),
    "ellipsoid_duration": (rc.ellipsoid_duration, ("vec3", "vec3", "vec3"), ()),
    "encounter_plane_rtn": (rc.encounter_plane_rtn, ("state", "state", "cov3", "cov3"), ()),
    "relative_state_rtn": (rc.relative_state_rtn, ("state", "state"), ()),
    "miss_vector_rtn": (rc.miss_vector_rtn, ("state", "state"), ()),
    "pc_monte_carlo": (rc.pc_monte_carlo, ("state", "matrix6", "value", "normals", "value"), ()),
    "mahalanobis_3d": (rc.mahalanobis_3d, ("vec3", "vec3", "cov3", "cov3"), ()),
    "mahalanobis_3d_combined": (rc.mahalanobis_3d_combined, ("vec3", "cov3"), ()),
    "mahalanobis_3d_tail": (rc.mahalanobis_3d_tail, ("value",), ()),
}


@dataclasses.dataclass(frozen=True)
class Record:
    """One Rust call, with its original result words for exact comparison."""

    precision: str
    function: str
    case: str
    arguments: tuple[float, ...]
    expected: str
    status: int
    field: str


def decode_bits(words: str) -> tuple[float, ...]:
    """Decode the f64 words used for both precisions by the Rust emitter."""
    assert not words or re.fullmatch(r"[0-9a-f]{16}( [0-9a-f]{16})*", words), words
    return tuple(struct.unpack(">d", bytes.fromhex(word))[0] for word in words.split())


def load_records() -> tuple[list[Record], int]:
    """Read the required result stream, rejecting malformed or incomplete records."""
    path = os.environ.get("RICEMATH_CONJUNCTION_RESULTS")
    assert path, "RICEMATH_CONJUNCTION_RESULTS must name the Rust fixture result file"
    records = []
    end = None
    cases = set()
    names = tuple(FUNCTIONS)
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        assert end is None, "record after END (or duplicate END)"
        if line.startswith("END "):
            assert re.fullmatch(r"END [0-9]+", line), line
            end = int(line[4:])
            continue
        cells = line.split("\t")
        assert len(cells) == 8, f"malformed record: {line}"
        tag, precision, number, case, arguments, expected, status, field = cells
        assert tag == "R", line
        assert precision in {"f64", "f32"}, line
        assert re.fullmatch(r"0|[1-9][0-9]*", number), line
        assert int(number) < len(names), f"unknown native function: {number}"
        assert re.fullmatch(r"0|[1-9][0-9]*", status), line
        assert int(status) != 100, line
        assert (precision, case) not in cases, f"duplicate case: {precision}:{case}"
        cases.add((precision, case))
        decode_bits(expected)
        records.append(
            Record(
                precision,
                names[int(number)],
                case,
                decode_bits(arguments),
                expected,
                int(status),
                field,
            ),
        )
    assert end is not None, "missing END count"
    return records, end


def call_arguments(record: Record) -> tuple[object, ...]:
    """Build public input records from the Rust flat argument layout."""
    if record.function == "pc_monte_carlo":
        values = record.arguments
        return (
            rc.State(values[:3], values[3:6]),
            values[6:42],
            values[42],
            values[44:],
            values[43],
        )
    _, kinds, integers = FUNCTIONS[record.function]
    values = record.arguments
    arguments: list[object] = []
    for kind in kinds:
        count = {"value": 1, "state": 6, "cov3": 6, "encounter": 5, "vec3": 3}[kind]
        taken, values = values[:count], values[count:]
        assert len(taken) == count, f"too few arguments: {record.case}"
        if kind == "state":
            arguments.append(rc.State(taken[:3], taken[3:]))
        elif kind == "value":
            arguments.append(taken[0])
        else:
            constructor = {"cov3": rc.Cov3, "encounter": rc.Encounter, "vec3": rc.Vec3}[kind]
            arguments.append(constructor(*taken))
    assert not values, f"unused arguments: {record.case}"
    for position in integers:
        value = arguments[position]
        assert isinstance(value, float), f"non-scalar integer argument: {record.case}"
        arguments[position] = int(value)
    return tuple(arguments)


def result_bits(result: object) -> str:
    """Flatten public scalar or dataclass results in Rust field order."""
    values = (
        dataclasses.astuple(result)
        if dataclasses.is_dataclass(result) and not isinstance(result, type)
        else (result,)
    )
    # Python returns f32 as a widened float, matching the emitter's f64 words.
    return " ".join(
        struct.pack(">d", component).hex()
        for value in values
        for component in (value if isinstance(value, tuple) else (value,))
    )


def compare_call(record: Record) -> str | None:
    """Return a diagnostic for one mismatch; reusable by concurrent replay tests."""
    function = FUNCTIONS[record.function][0]
    if record.precision == "f32":
        function = getattr(rc, record.function + "_f32")
    status, field, bits = 0, "-", ""
    try:
        bits = result_bits(function(*call_arguments(record)))
    except rc.ConjunctionError as error:
        status, field = error.status, error.name or "-"
    actual = (status, field, bits)
    expected = (record.status, record.field, record.expected)
    if actual != expected:
        return f"{record.precision}:{record.function}:{record.case}: {expected=}; {actual=}"
    return None


def test_fixture_rows_replay() -> None:
    """Given Rust records, when Python calls each one, then status, field and bits agree."""
    records, end = load_records()
    differences = []
    count = 0
    for record in records:
        difference = compare_call(record)
        if difference is not None:
            count += 1
            if len(differences) < 10:
                differences.append(difference)
    assert len(records) == end, f"END count: expected {end}, got {len(records)}"
    assert not count, f"{count} replay differences (first ten):\n" + "\n".join(differences)


def test_every_function_covered() -> None:
    """Given the stream, when counted, then every table entry has both precisions and END agrees."""
    records, end = load_records()
    assert len(records) == end, f"END count: expected {end}, got {len(records)}"
    expected = {(precision, name) for precision in ("f64", "f32") for name in FUNCTIONS}
    seen = {(record.precision, record.function) for record in records}
    assert seen == expected, f"missing functions: {expected - seen}"
    public = {name for name in rc.__all__ if inspect.isfunction(getattr(rc, name))}
    mapped = {name + suffix for name in FUNCTIONS for suffix in ("", "_f32")}
    assert mapped == public, f"table/public mismatch: {mapped ^ public}"


def test_results_variable_required() -> None:
    """Given no result path, when loading records, then fail and name the variable."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_CONJUNCTION_RESULTS", None)
        try:
            load_records()
        except AssertionError as error:
            diagnostic = str(error)
        else:
            message = "missing RICEMATH_CONJUNCTION_RESULTS did not fail"
            raise AssertionError(message)
        assert "RICEMATH_CONJUNCTION_RESULTS" in diagnostic


def test_concurrent_error_details() -> None:
    """Given real failures, when calls overlap, then every detail remains call-local."""

    def observe(index: int) -> tuple:
        suffix = "_f32" if index % 2 else ""
        try:
            if index % 3 == 1:
                getattr(rc, "normal_interval" + suffix)(float("nan"), float("nan"))
            elif index % 3 == 2:
                getattr(rc, "pc_chan" + suffix)(rc.Encounter(1500, 0, 1, 0, 1), 0.1)
            else:
                getattr(rc, "pc_max_small_radius" + suffix)(rc.Encounter(0, 0, 1, 0, 1), 1)
        except rc.ConjunctionError as error:
            return (
                type(error),
                error.status,
                error.kind,
                error.kind_name,
                error.name,
                error.reason,
                error.position,
                error.expected,
                error.found,
                error.index,
                error.expected_value,
                error.found_value,
            )
        message = "expected a real public-call failure"
        raise AssertionError(message)

    serial = [observe(index) for index in range(6)]
    assert {result[0] for result in serial} == {
        rc.InvalidInputError,
        rc.NoValueError,
        rc.NoConvergenceError,
    }
    assert all(result[5] for result in serial)
    for result in serial:
        if result[0] is rc.NoConvergenceError:
            assert result[1:7] == (3, 3, "no_convergence", "", "the Chan Poisson mixture", None)
            assert result[7:] == (None,) * 5
    with ThreadPoolExecutor(max_workers=8) as executor:
        actual = list(executor.map(observe, range(96)))
    assert actual == [serial[index % 6] for index in range(96)]


def test_native_catalog_complete() -> None:
    """Given native exports, when replay is built, then no supported API is skipped."""
    native = {name for name, _inputs, _result in _native.PROTOTYPES}
    assert set(FUNCTIONS) == native, f"missing native APIs: {native - FUNCTIONS.keys()}"


def test_public_keyword_signatures_and_results() -> None:
    """Given each plain API, when called by keyword, then its stub result type agrees."""
    tree = ast.parse((Path(__file__).parents[1] / "pyrmathconjunction/__init__.pyi").read_text())
    declarations = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            # The first overload is the plain numeric API; later ones accept measured inputs.
            declarations.setdefault(node.name, node)
    records, _end = load_records()
    successful = {}
    for record in records:
        if record.status == 0:
            successful.setdefault((record.precision, record.function), record)
    expected = {(precision, name) for precision in ("f64", "f32") for name in FUNCTIONS}
    assert successful.keys() == expected
    for (precision, name), record in successful.items():
        full = name + ("_f32" if precision == "f32" else "")
        function = getattr(rc, full)
        declaration = declarations[full]
        parameters = [arg.arg for arg in declaration.args.args]
        signature = inspect.signature(function)
        assert list(signature.parameters) == parameters, full
        assert all(
            p.kind == inspect.Parameter.POSITIONAL_OR_KEYWORD
            and p.default is inspect.Parameter.empty
            for p in signature.parameters.values()
        ), full
        arguments = call_arguments(record)
        result = function(**dict(zip(parameters, arguments, strict=True)))
        assert isinstance(declaration.returns, ast.Name), full
        expected_type = (
            float if declaration.returns.id == "float" else getattr(rc, declaration.returns.id)
        )
        assert type(result) is expected_type, full
        assert result_bits(result) == record.expected, full


def test_real_null_pointer_transport_details() -> None:
    """Given a null native output, when C returns, then Python keeps its transport kind."""
    detail = _native.Detail()
    code = _native.LIB.rm_conjunction_normal_interval(0.0, 1.0, None, ctypes.byref(detail))
    assert code == 4 + 3 * 256
    with pytest.raises(_errors.NullPointerError) as caught:
        _errors.check(code, detail)
    error = caught.value
    assert error.status == code
    assert error.kind == rc.Kind.NULL_POINTER
    assert error.position == 2
    assert error.name == "out"
    assert error.reason == "the pointer is null"
    assert all(
        getattr(error, field) is None
        for field in ("expected", "found", "index", "expected_value", "found_value")
    )


def test_rtn_covariance_error_positions() -> None:
    """Given bad RTN covariances, when Python calls, then their owning argument survives."""
    s1 = rc.State((7, 0, 0), (0, 7, 0))
    s2 = rc.State((8, 1, 0), (0, 6, 1))
    valid = rc.Cov3(1, 0, 0, 1, 0, 1)
    fields = tuple(field.name for field in dataclasses.fields(valid))
    for suffix in ("", "_f32"):
        function = getattr(rc, "encounter_plane_rtn" + suffix)
        for owner in (0, 1):
            for field in fields:
                bad = dataclasses.replace(valid, **{field: float("nan")})
                covariances = (bad, valid) if owner == 0 else (valid, bad)
                with pytest.raises(rc.InvalidInputError) as caught:
                    function(s1, s2, *covariances)
                error = caught.value
                assert error.status == 1 + 256 * (owner + 3)
                assert error.position == owner + 2
                assert error.name == "c"
                assert error.reason == "finite entries and nonnegative variances required"
        with pytest.raises(rc.InvalidInputError) as caught:
            function(s1, s2, dataclasses.replace(valid, xx=-1), dataclasses.replace(valid, zz=-1))
        assert caught.value.status == 769
        assert caught.value.name == "c"
