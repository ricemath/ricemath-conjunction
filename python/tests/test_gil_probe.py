# Copyright (c) 2026 Kevin J. Rice
"""Given a fresh process, when the package is imported, then the GIL state fits the build."""

import importlib.util
import json
import os
import pathlib
import subprocess
import sys
import sysconfig

import pyrmathconjunction

PROBE = pathlib.Path(__file__).with_name("gil_probe.py")
SPEC = importlib.util.spec_from_file_location("gil_probe", PROBE)
assert SPEC is not None
assert SPEC.loader is not None
gil_probe = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(gil_probe)

FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
BUILD = "free" if FREE else "locked"


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, then the values before and after the import fit the Python build."""
    folder = str(pathlib.Path(pyrmathconjunction.__file__).resolve().parent.parent)
    env = os.environ | {
        "PYTHONPATH": folder,
        "PROBE_PYTHON": sys.executable,
        "PROBE_FILE": str(PROBE),
    }
    done = subprocess.run(
        ["/usr/bin/env", "sh", "-c", 'exec "$PROBE_PYTHON" "$PROBE_FILE"'],
        capture_output=True,
        text=True,
        env=env,
        check=False,
    )
    assert done.returncode == 0, done.stderr
    seen = json.loads(done.stdout.strip().splitlines()[-1])
    assert gil_probe.compare((seen["before"], seen["after"]), BUILD), seen
    if FREE:
        assert seen == {"before": False, "after": False}


def test_compare_rejects_a_wrong_pair() -> None:
    """Given a wrong pair, then compare says False."""
    assert not gil_probe.compare((False, True), "locked")
    assert not gil_probe.compare((False, True), "free")
    assert not gil_probe.compare((True, True), "free")
    assert gil_probe.compare((True, True), "locked")
