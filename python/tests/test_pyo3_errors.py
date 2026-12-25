# Copyright (c) 2026 Kevin J. Rice
"""Check the exception classes of pyrmathconjunction._native_pyo3 against the ctypes layer.

Each test proves the scenario of the same name in python/tests/features/pyo3_errors.feature. The
gate builds python/pyo3 and gives the path of the built library in RICEMATH_CONJUNCTION_PYO3.
"""

import importlib.machinery
import importlib.util
import os
import sys
import tomllib
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathconjunction import _errors, _native

ROOT = Path(__file__).resolve().parents[2]
NAME = "pyrmathconjunction._native_pyo3"
CLASS_NAMES = (
    "ConjunctionError",
    "InvalidInputError",
    "NoValueError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "UnavailableError",
    "UnknownError",
)
# Statuses for every kind, with and without an argument position, and kinds without a class.
STATUSES = (1, 1 + 256 * 3, 2, 3, 4, 4 + 256 * 2, 5, 6, 7, 99)


def _require(condition: object, message: str = "contract mismatch") -> None:
    if not condition:
        raise AssertionError(message)


@pytest.fixture(scope="module")
def pyo3() -> ModuleType:
    """Load the built module under its package name."""
    path = os.environ.get("RICEMATH_CONJUNCTION_PYO3")
    if not path:
        pytest.skip("RICEMATH_CONJUNCTION_PYO3 is not set (the gate sets it)")
    if NAME in sys.modules:
        return sys.modules[NAME]
    loader = importlib.machinery.ExtensionFileLoader(NAME, path)
    spec = importlib.util.spec_from_file_location(NAME, path, loader=loader)
    _require(spec is not None, f"no module spec for {path}")
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    sys.modules[NAME] = module
    return module


def _ctypes_error(status: int, field: str, reason: str) -> _errors.ConjunctionError:
    detail = _native.Detail()
    detail.code = status
    detail.field = field.encode()
    detail.reason = reason.encode()
    with pytest.raises(_errors.ConjunctionError) as caught:
        _errors.check(status, detail)
    return caught.value


def _pyo3_error(pyo3: ModuleType, status: int, field: str, reason: str) -> BaseException:
    with pytest.raises(pyo3.ConjunctionError) as caught:
        pyo3.raise_status(status, field, reason)
    return caught.value


def _same(pyo3: ModuleType, got: BaseException, want: _errors.ConjunctionError) -> None:
    cls = type(want).__name__
    _require(type(got).__name__ == cls, f"{type(got).__name__} != {cls}")
    _require(isinstance(got, getattr(pyo3, cls)), f"not an instance of {cls}")
    _require(str(got) == str(want), f"message {got} != {want}")
    _require(vars(got) == vars(want), f"fields {vars(got)} != {vars(want)}")
    for builtin in type(want).__mro__:
        if builtin.__module__ == "builtins":
            _require(isinstance(got, builtin), f"{cls} is not a {builtin.__name__}")


def test_pyo3_package_builds_outside_the_root_workspace(pyo3: ModuleType) -> None:
    """Scenario 'pyo3 package builds outside the root workspace'."""
    _require(Path(pyo3.__file__).is_file(), "the built module is missing")
    _require((ROOT / "python/pyo3/Cargo.lock").is_file(), "python/pyo3 has no own Cargo.lock")
    root_lock = (ROOT / "Cargo.lock").read_text(encoding="utf-8")
    _require("pyo3" not in root_lock, "the root Cargo.lock names pyo3")
    package = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    _require(package["lib"]["crate-type"] == ["cdylib"], "crate-type is not cdylib")
    _require(package["dependencies"]["pyo3"]["version"].startswith("="), "pyo3 is not pinned")
    features = set(package["dependencies"]["pyo3"]["features"])
    _require(features == {"extension-module"}, f"pyo3 features {features}")
    declared = package["features"]
    _require(declared["default"] == ["abi3"], "abi3 is not the default feature")
    _require(declared["abi3"] == ["pyo3/abi3-py311"], "the abi3 feature does not set abi3-py311")
    _require(declared["free-threaded"] == [], "the free-threaded feature is missing")
    _require(package["lints"] == {"workspace": True}, "the package does not use the lint tables")
    _require(
        package["workspace"]["lints"] == root["workspace"]["lints"],
        "the lint tables of python/pyo3 differ from the root lint tables",
    )


def test_pyo3_exception_classes_match_the_ctypes_error_classes(pyo3: ModuleType) -> None:
    """Scenario 'pyo3 exception classes match the ctypes error classes'."""
    for name in CLASS_NAMES:
        ours, theirs = getattr(pyo3, name), getattr(_errors, name)
        _require(ours.__name__ == theirs.__name__, name)
        _require(ours.__module__ == NAME, f"{name} module {ours.__module__}")
        _require(
            [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__],
            f"{name} bases differ",
        )
        _require(issubclass(ours, Exception), f"{name} is not an Exception")
        _require(ours.__doc__ == theirs.__doc__ or name == "ConjunctionError", f"{name} doc")
    for kind in _errors.Kind:
        want = type(_ctypes_error(int(kind), "x", "y"))
        got = _pyo3_error(pyo3, int(kind), "x", "y")
        _require(type(got).__name__ == want.__name__, f"kind {kind}: {type(got).__name__}")
        _require(got.kind == int(kind), f"kind {kind}: status number {got.kind}")
        fields = set(vars(_ctypes_error(int(kind), "x", "y")))
        _require(set(vars(got)) == fields, f"kind {kind}: fields {set(vars(got))} != {fields}")


def test_each_status_maps_to_the_same_error_class(pyo3: ModuleType) -> None:
    """Scenario 'each status maps to the same error class'."""
    for status in STATUSES:
        for field, reason in (("r", "must be greater than 0"), ("", "")):
            got = _pyo3_error(pyo3, status, field, reason)
            _same(pyo3, got, _ctypes_error(status, field, reason))


def test_each_rust_error_maps_to_the_class_of_its_c_status(pyo3: ModuleType) -> None:
    """Scenario 'each status maps to the same error class', for errors made in Rust."""
    names = pyo3.raise_core_example("")
    _require(
        set(names) == {"invalid_input", "invalid_input_unplaced", "no_value", "no_convergence"},
        f"examples {names}",
    )
    kinds = set()
    for which in names:
        with pytest.raises(pyo3.ConjunctionError) as caught:
            pyo3.raise_core_example(which)
        got = caught.value
        kinds.add(got.kind)
        _same(pyo3, got, _ctypes_error(got.status, got.name, got.reason))
    _require(kinds == {1, 2, 3}, f"kinds {kinds}")
    with pytest.raises(pyo3.InvalidInputError) as placed:
        pyo3.raise_core_example("invalid_input")
    # The example names "r" in the C parameters ("s1", "r"): position 1, as the C library gives.
    _require(placed.value.position == 1, f"position {placed.value.position}")
    _require(placed.value.status >> 8 == 2, f"status {placed.value.status}")


def test_root_cargo_toml_changes_only_the_workspace_exclude() -> None:
    """Scenario 'root Cargo.toml changes only the workspace exclude'."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    root = tomllib.loads(text)
    _require(root["workspace"]["exclude"] == ["python/pyo3"], "workspace exclude")
    _require(root["workspace"]["members"] == ["capi", "wasm"], "workspace members")
    lines = [line for line in text.splitlines() if "pyo3" in line]
    _require(lines == ['exclude = ["python/pyo3"]'], f"pyo3 lines {lines}")
