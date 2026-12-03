# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent calls with serial calls over every native fixture record."""

from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_conjunction as rc
from test_replay import FUNCTIONS, Record, call_arguments, load_records, result_bits


def outcome(record: Record) -> str | tuple[type, int, str]:
    """Capture result bits or the error class, status and input name of one call."""
    function = FUNCTIONS[record.function][0]
    if record.precision == "f32":
        function = getattr(rc, record.function + "_f32")
    try:
        return result_bits(function(*call_arguments(record)))
    except rc.ConjunctionError as error:
        return type(error), error.status, error.name


def test_concurrent_calls_equal_serial_bits() -> None:
    """Given eight threads, when every record runs four times, then serial bits agree."""
    started = monotonic()
    records, end = load_records()
    assert len(records) == end
    assert {(row.precision, row.function) for row in records} == {
        (precision, name) for precision in ("f64", "f32") for name in FUNCTIONS
    }
    serial = [outcome(record) for record in records]
    assert any(isinstance(value, str) for value in serial)
    assert any(isinstance(value, tuple) for value in serial)
    # The C library has no state; each call makes its own detail struct.
    # ctypes.CDLL releases the Python lock while the C function runs.
    with ThreadPoolExecutor(max_workers=8) as executor:
        for repeat in range(4):
            for record, expected, actual in zip(
                records, serial, executor.map(outcome, records), strict=True
            ):
                assert actual == expected, (repeat, record.precision, record.case)
    assert monotonic() - started < 20, "thread replay must finish within 20 seconds"
