# Copyright (c) 2026 Kevin J. Rice
"""Four threads match one thread bit for bit; the import keeps the GIL state."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import load_records
from test_threads import outcome


def test_four_threads_equal_one_thread() -> None:
    """Given four threads, when they run every row, then the bits equal the one-thread run."""
    records, end = load_records()
    assert len(records) == end
    serial = [outcome(record) for record in records]
    with ThreadPoolExecutor(max_workers=4) as executor:
        parallel = list(executor.map(outcome, records))
    assert parallel == serial


def test_import_keeps_the_gil_state() -> None:
    """Given a GIL that is off before the import, when the package loads, then it is still off."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathconjunction\n"
        "after = check() if check else None\n"
        "assert not (before is False and after is not False), (before, after)\n"
    )
    done = subprocess.run(  # The checked-in snippet runs with the current interpreter.
        [sys.executable, "-"], input=code, capture_output=True, text=True, check=False, timeout=30
    )
    assert done.returncode == 0, done.stderr
