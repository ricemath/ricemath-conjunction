# Copyright (c) 2026 Kevin J. Rice
"""Check the functions of pyrmathconjunction._native_pyo3 against the ctypes layer.

Each test proves the scenario of the same name in python/tests/features/pyo3_api_parity.feature.
The inputs are arbitrary; every expected value comes from the ctypes layer, not from this file.
The gate builds python/pyo3 and gives the path of the built library in RICEMATH_CONJUNCTION_PYO3.
"""

import array
import ast
import dataclasses
import importlib.machinery
import importlib.util
import inspect
import math
import os
import re
import sys
import tomllib
from collections import abc
from fractions import Fraction
from functools import lru_cache
from pathlib import Path
from types import ModuleType
from typing import cast

import pyrmathconjunction
import pytest
from pyrmathconjunction import _errors, _native, _numbers, _pyo3

ROOT = Path(__file__).resolve().parents[2]
NAME = "pyrmathconjunction._native_pyo3"
STUB = ROOT / "python/pyrmathconjunction/_native_pyo3.pyi"
CLASS_NAMES = {
    c.__name__
    for c in vars(_errors).values()
    if isinstance(c, type) and issubclass(c, _errors.ConjunctionError)
}
# One input of each kind, given as plain numbers (arbitrary inputs, not fixture values).
SAMPLES: dict[str, object] = {
    "value": 0.5,
    "matrix6": (0.0,) * 36,
    "normals": (0.0,) * 12,
    "state": ((7.0, 0.1, 0.0), (0.0, 7.5, 0.2)),
    "cov3": (1.0, 0.1, 0.0, 2.0, 0.0, 3.0),
    "encounter": (0.1, 0.2, 1.0, 0.1, 2.0),
    "vec3": (1.0, 2.0, 3.0),
}
STATE2 = ((7.0, 0.2, 0.1), (0.1, -7.5, 0.3))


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
    assert spec is not None, f"no module spec for {path}"
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    sys.modules[NAME] = module
    return module


def _public() -> dict[str, abc.Callable[..., object]]:
    """Every public function of the ctypes layer."""
    return {
        n: getattr(pyrmathconjunction, n)
        for n in pyrmathconjunction.__all__
        if inspect.isfunction(getattr(pyrmathconjunction, n))
    }


def _kinds(name: str) -> tuple[str, ...]:
    specs = {n: inputs for n, inputs, _result in _native.PROTOTYPES}
    return specs[name.removesuffix("_f32")]


def _plain(value: object) -> object:
    """Return a result as plain data: floats by their repr, so that NaN equals NaN."""
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        value = dataclasses.astuple(value)
    if isinstance(value, tuple):
        return tuple(_plain(v) for v in value)
    return repr(_float(value))


def _float(value: object) -> float:
    """Return the value as a float; a result is always a number here."""
    _require(isinstance(value, (int, float)), f"not a number: {value!r}")
    return float(value)  # type: ignore[arg-type]


def _outcome(function: abc.Callable[..., object], *args: object) -> tuple[object, ...]:
    """Return the result, or the error class (with message and fields for a ConjunctionError)."""
    try:
        result = function(*args)
    except (TypeError, ValueError, ArithmeticError, RuntimeError) as e:
        if isinstance(e, _errors.ConjunctionError) or type(e).__module__ == NAME:
            return ("error", type(e).__name__, str(e), vars(e))
        return ("error", type(e).__name__)
    return ("ok", _plain(result))


@lru_cache
def _public_pyo3(module: ModuleType) -> dict[str, abc.Callable]:
    """Compare the public dispatcher on both backends, including its range checks."""
    namespace: dict[str, object] = dict(_pyo3.functions(module))
    namespace["_compiled"] = module
    _numbers.install(namespace)
    return {name: function for name, function in namespace.items() if callable(function)}


def _same(pyo3: ModuleType, name: str, *args: object) -> tuple[object, ...]:
    want = _outcome(getattr(pyrmathconjunction, name), *args)
    got = _outcome(_public_pyo3(pyo3)[name], *args)
    _require(got == want, f"{name}{args}: pyo3 {got} != ctypes {want}")
    return want


def _args(name: str, **change: object) -> list[object]:
    """Sample arguments of a function; a second state differs from the first."""
    args = []
    for kind in _kinds(name):
        given = change.get(kind, SAMPLES[kind])
        args.append(STATE2 if kind == "state" and args.count(given) else given)
    return args


def _signature(function: abc.Callable[..., object]) -> list[tuple[object, ...]]:
    """Return the name, kind and default of each parameter."""
    return [(p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()]


def test_every_public_name_has_the_same_signature(pyo3: ModuleType) -> None:
    """Scenario 'every public name has the same signature'."""
    public = _public()
    _require(len(public) == 2 * len(_native.PROTOTYPES), f"{len(public)} public functions")
    for name, function in public.items():
        ours = getattr(pyo3, name, None)
        assert callable(ours), f"pyo3 has no function {name}"
        want = _signature(function)
        got = _signature(ours)
        _require(all(p[2] is inspect.Parameter.empty for p in want), f"{name} has a default")
        _require(got == want, f"{name}: {got} != {want}")
        # Defaults omitted: no parameter has a default, so a short call fails in both layers.
        _require(
            _outcome(ours)[:2] == _outcome(function)[:2] == ("error", "TypeError"),
            name,
        )
        _same(pyo3, name, *_args(name))


def test_same_input_raises_the_same_error_class(pyo3: ModuleType) -> None:
    """Scenario 'same input raises the same error class'."""
    raised = set()
    for name in _public():
        for change in (
            {"value": 0.0},
            {"value": -1.0},
            {"value": math.nan},
            {"value": math.inf},
            {"value": "x"},
            {"value": None},
            {"state": ()},
            {"state": ((1.0, 2.0, 3.0, 4.0),)},
            {"state": ([1.0, 2.0, 3.0],)},
            {"state": (("a",),)},
            {"cov3": (), "encounter": (), "vec3": ()},
            {"cov3": (1.0,) * 7, "encounter": (1.0,) * 6, "vec3": (1.0,) * 4},
            {"cov3": (math.nan,), "encounter": (-1.0,), "vec3": (0.0,)},
            {"encounter": (0.0, 0.0, 1.0, 2.0, 1.0)},
            {"value": 1e300},
        ):
            outcome = _same(pyo3, name, *_args(name, **change))
            raised.add(outcome[1] if outcome[0] == "error" else "ok")
    _require({"InvalidInputError", "TypeError", "RuntimeError", "ok"} <= raised, str(raised))


def test_f64_and_f32_forms_exist_in_both(pyo3: ModuleType) -> None:
    """Scenario 'f64 and f32 forms exist in both'."""
    for name, _inputs, _result in _native.PROTOTYPES:
        for full in (name, f"{name}_f32"):
            _require(full in pyrmathconjunction.__all__, f"ctypes has no {full}")
            _require(callable(getattr(pyo3, full, None)), f"pyo3 has no {full}")


def test_buffer_inputs_are_accepted_and_checked(pyo3: ModuleType) -> None:
    """Scenario 'buffer inputs are accepted and checked'."""
    for name in _public():
        flat = [k for k in _kinds(name) if k in {"cov3", "encounter", "vec3"}]
        if not flat:
            continue
        for make in (
            lambda v: array.array("d", v),
            lambda v: array.array("f", v),
            lambda v: memoryview(array.array("d", [x for x in v for _ in (0, 1)]))[::2],
            lambda v: array.array("d", [*v, 1.0]),
            lambda _v: array.array("d"),
            lambda _v: b"",
            lambda _v: b"\x01\x02",
            lambda _v: array.array("i", [1, 2]),
            lambda _v: array.array("u", "ab"),
        ):
            change = {k: make(_tuple(SAMPLES[k])) for k in flat}
            _same(pyo3, name, *_args(name, **change))
    plain_foster = cast("abc.Callable[..., object]", pyrmathconjunction.pc_foster)
    wrong = array.array("u", "ab")
    with pytest.raises(TypeError):
        plain_foster(wrong, 1.0)
    with pytest.raises(TypeError):
        pyo3.pc_foster(wrong, 1.0)
    encounter = array.array("d", _tuple(SAMPLES["encounter"]))
    _require(pyo3.pc_foster(encounter, 0.5) == plain_foster(encounter, 0.5))


def _tuple(value: object) -> tuple[float, ...]:
    """Return a sample of a flat kind as a tuple of floats."""
    _require(isinstance(value, tuple), f"not a tuple: {value!r}")
    return tuple(_float(v) for v in value)  # type: ignore[union-attr]


def test_no_unsafe_and_no_numpy_crate() -> None:
    """Scenario 'no unsafe and no numpy crate'."""
    for path in (ROOT / "python/pyo3/src").rglob("*.rs"):
        text = path.read_text(encoding="utf-8")
        _require(re.search(r"\bunsafe\b", text) is None, f"{path} has unsafe")
    package = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    names = set(package.get("dependencies", {})) | set(package.get("dev-dependencies", {}))
    _require("numpy" not in names, f"dependencies {names}")
    _require("numpy" not in (ROOT / "python/pyo3/Cargo.lock").read_text(encoding="utf-8"))


def _stub_functions() -> dict[str, list[str]]:
    tree = ast.parse(STUB.read_text(encoding="utf-8"))
    return {
        node.name: [a.arg for a in (*node.args.posonlyargs, *node.args.args)]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }


def test_stubs_match_the_pyo3_module(pyo3: ModuleType) -> None:
    """Scenario 'stubs match the pyo3 module'."""
    stubs = _stub_functions()
    tree = ast.parse(STUB.read_text(encoding="utf-8"))
    classes = {n.name for n in tree.body if isinstance(n, ast.ClassDef)}
    module_functions = {
        n: f for n in dir(pyo3) if not n.startswith("_") and callable(f := getattr(pyo3, n))
    }
    _require(classes == CLASS_NAMES, f"stub classes {classes}")
    _require(set(stubs) | classes == set(module_functions), "stub names differ from the module")
    for name, params in stubs.items():
        got = list(inspect.signature(module_functions[name]).parameters)
        _require(params == got, f"{name}: stub {params} != module {got}")


def test_monte_carlo_draws_and_shapes(pyo3: ModuleType) -> None:
    """Given supplied draws, when either native route runs, then counts and errors agree."""
    relative = ((0.0, 0.0, 0.0), (0.0, 1.0, 0.0))
    for name in ("pc_monte_carlo", "pc_monte_carlo_f32"):
        for covariance, normals, alpha in (
            ((0.0,) * 36, (0.0,) * 12, 0.05),
            ((0.0,) * 35, (0.0,) * 6, 0.05),
            ((0.0,) * 37, (0.0,) * 6, 0.05),
            ((0.0,) * 36, (), 0.05),
            ((0.0,) * 36, (0.0,) * 5, 0.05),
            ((0.0,) * 36, (math.nan,) * 6, 0.05),
            ((0.0,) * 36, (0.0,) * 6, 0.0),
            ((0.0,) * 36, (0.0,) * 6, 1.0),
        ):
            _same(pyo3, name, relative, covariance, 1.0, normals, alpha)
        result = getattr(pyrmathconjunction, name)(relative, (0.0,) * 36, 1.0, (0.0,) * 12, 0.05)
        _require(type(result.hits) is type(result.samples) is int)
        _require(result.hits == result.samples == 2)


def test_ratio_backend_errors(pyo3: ModuleType) -> None:
    """A ratio error has the exception class of the active Python backend."""
    with pytest.raises(pyo3.InvalidInputError):
        _public_pyo3(pyo3)["normal_interval"](Fraction(2), Fraction(1))
