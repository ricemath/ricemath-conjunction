# Copyright (c) 2026 Kevin J. Rice
"""The import switch, the maturin wheel, the wheel workflow and the docs of the pyo3 route.

The gate runs this file twice: in the checkout (PYTHONPATH=python, RICEMATH_CONJUNCTION_PYO3 names
the built pyo3 library) and in a fresh virtual environment with the installed wheel
(RICEMATH_CONJUNCTION_WHEEL names the wheel file).
"""

import inspect
import json
import os
import re
import subprocess
import sys
import typing
import zipfile
from importlib.resources import files
from pathlib import Path
from types import ModuleType

import pyrmathconjunction as rc
import pytest
from pyrmathconjunction import _numbers, _pyo3
from pyrmathconjunction._native import PROTOTYPES

ROOT = Path(__file__).resolve().parents[2]
ERRORS = (
    "ConjunctionError",
    "InvalidInputError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnavailableError",
    "UnknownError",
)
# Prints the route, the public names with their signatures, and the module of each error class.
PROBE = """
import inspect, json, sys
import pyrmathconjunction as rc
out = {
    "route": None if rc._compiled is None else rc._compiled.__name__,
    "names": sorted(rc.__all__),
    "signatures": {
        n: [p.name for p in inspect.signature(getattr(rc, n)).parameters.values()]
        for n in rc.__all__ if inspect.isfunction(getattr(rc, n))
    },
    "errors": {n: getattr(rc, n).__module__ for n in %r},
}
json.dump(out, sys.stdout)
"""

# Puts the pyo3 library named by RICEMATH_CONJUNCTION_PYO3 in place of the package's own module.
PRELOAD = """
import importlib.machinery, importlib.util, os, sys
path = os.environ["RICEMATH_CONJUNCTION_PYO3"]
name = "pyrmathconjunction._native_pyo3"
loader = importlib.machinery.ExtensionFileLoader(name, path)
spec = importlib.util.spec_from_file_location(name, path, loader=loader)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
sys.modules[name] = module
"""

BLOCK = "import sys\nsys.modules['pyrmathconjunction._native_pyo3'] = None\n"


def _probe(prefix: str) -> dict[str, typing.Any]:
    """Run the probe in a new interpreter after `prefix`, with the package of this checkout."""
    env = os.environ | {"PYTHONPATH": str(ROOT / "python")}
    result = subprocess.run(
        [sys.executable, "-"],
        input=prefix + PROBE % (ERRORS,),
        capture_output=True,
        check=False,
        env=env,
        text=True,
        timeout=50,
    )
    assert result.returncode == 0, result.stderr
    return json.loads(result.stdout)


def _wheel() -> Path:
    path = os.environ.get("RICEMATH_CONJUNCTION_WHEEL")
    if not path:
        pytest.skip("RICEMATH_CONJUNCTION_WHEEL is not set (the gate wheel step sets it)")
    return Path(path)


def test_number_dispatch_preserves_compiled_function_origin() -> None:
    """Given compiled wrappers, number dispatch retains their original native functions."""
    # A stand-in exercises the same wrapper chain without requiring an installed wheel.
    compiled = ModuleType("compiled")

    for name, _inputs, _result in PROTOTYPES:
        for full in (name, f"{name}_f32"):

            def native() -> float:
                return 0.5

            # Distinct objects catch wrappers that retain another name or precision.
            setattr(compiled, full, native)
    functions = _pyo3.functions(compiled)
    namespace: dict[str, object] = dict(functions)
    _numbers.install(namespace)
    for name, function in namespace.items():
        assert inspect.isfunction(function)
        assert vars(function)["__wrapped__"] is functions[name]
        assert inspect.unwrap(function) is getattr(compiled, name), name


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when the package is imported, then _native_pyo3 is in use."""
    _wheel()
    compiled = vars(rc)["_compiled"]
    assert "wheel-venv" in Path(rc.__file__).as_posix(), rc.__file__
    assert compiled is not None, "the installed wheel fell back to the ctypes layer"
    assert compiled.__name__ == "pyrmathconjunction._native_pyo3"
    assert compiled.__file__.endswith((".abi3.so", ".pyd")), compiled.__file__
    for name in ERRORS:
        assert getattr(rc, name) is getattr(compiled, name), name
    for name in rc.__all__:
        value = getattr(rc, name)
        if inspect.isfunction(value):
            wrapped = inspect.unwrap(value)
            assert wrapped is getattr(compiled, name), name


def test_wheel_holds_both_layers() -> None:
    """Given the built wheel, when its file list is read, then both layers are in it."""
    with zipfile.ZipFile(_wheel()) as wheel:
        names = set(wheel.namelist())
    assert any(re.fullmatch(r"pyrmathconjunction/_native_pyo3\.abi3\.(so|pyd)", n) for n in names)
    for layer in ("__init__", "_errors", "_functions", "_native", "_pyo3", "_types"):
        assert f"pyrmathconjunction/{layer}.py" in names, layer


def test_assistant_resource_matches_documentation() -> None:
    """Given the wheel, when its assistant resource is opened, then it equals the documentation."""
    _wheel()
    assert "wheel-venv" in Path(rc.__file__).as_posix(), rc.__file__
    documented = ROOT / "docs/assistant/functions.json"
    assert files("pyrmathconjunction").joinpath("assistant.json").read_bytes() == (
        documented.read_bytes()
    )


def test_fallback_to_the_ctypes_layer() -> None:
    """Given no importable pyo3 module, when the package is imported, then ctypes is used."""
    if os.environ.get("RICEMATH_CONJUNCTION_WHEEL") or not os.environ.get(
        "RICEMATH_CONJUNCTION_LIB"
    ):
        pytest.skip("runs in the checkout, where the gate sets RICEMATH_CONJUNCTION_LIB")
    ctypes_route = _probe(BLOCK)
    assert ctypes_route["route"] is None
    assert set(ctypes_route["errors"].values()) == {"pyrmathconjunction._errors"}
    assert ctypes_route["names"] == sorted(rc.__all__)


def test_both_routes_have_the_same_public_names() -> None:
    """Given both routes, when names are compared, then names, signatures and errors agree."""
    if os.environ.get("RICEMATH_CONJUNCTION_WHEEL") or not os.environ.get(
        "RICEMATH_CONJUNCTION_PYO3"
    ):
        pytest.skip("runs in the checkout, where the gate sets RICEMATH_CONJUNCTION_PYO3")
    ctypes_route = _probe(BLOCK)
    pyo3_route = _probe(PRELOAD)
    assert pyo3_route["route"] == "pyrmathconjunction._native_pyo3"
    assert pyo3_route["names"] == ctypes_route["names"]
    assert pyo3_route["signatures"] == ctypes_route["signatures"]
    assert set(pyo3_route["errors"]) == set(ctypes_route["errors"])
    assert set(pyo3_route["errors"].values()) == {"pyrmathconjunction._native_pyo3"}


def test_wheel_workflow_publishes_only_on_py_tag() -> None:
    """Given wheels.yml, when read, then local jobs build and only publish publishes."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    assert "LIB_PYTHON_PACKAGE: pyrmathconjunction" in text
    assert "python -m maturin build --release --locked" in text
    assert "/.github/workflows/" not in text
    build_part, _, publish_part = text.partition("\n  publish:\n")
    assert publish_part, "wheels.yml has a publish job"
    assert "pypa/gh-action-pypi-publish@" not in build_part
    assert "pypa/gh-action-pypi-publish@" in publish_part
    assert "if: startsWith(github.ref, 'refs/tags/py-v')" in publish_part
    assert 'tags: ["py-v*"]' in text
    assert text.count("id-token: write") == 1
    assert "id-token: write" in publish_part
    assert "secrets." not in text
    assert "cibuildwheel" not in text


def test_docs_name_the_compiled_module() -> None:
    """Given docs/python.md, when it is read, then it says the wheel uses the pyo3 module."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8").lower()
    assert "the wheel uses the compiled pyo3 module `pyrmathconjunction._native_pyo3`" in text


def test_compiled_route_import_needs_no_c_library() -> None:
    """Given compiled code and version metadata, when importing, then ctypes stays unloaded."""
    if not os.environ.get("RICEMATH_CONJUNCTION_PYO3"):
        pytest.skip("RICEMATH_CONJUNCTION_PYO3 is not set (the gate sets it)")
    probe = _probe(
        PRELOAD
        + "import importlib.metadata\n"
        + f"importlib.metadata.version = lambda name: {rc.__version__!r}\n"
        + "os.environ['RICEMATH_CONJUNCTION_LIB'] = '/missing-conjunction-library'\n"
    )
    assert probe["route"] == "pyrmathconjunction._native_pyo3"
    assert "pc_monte_carlo" in probe["names"]
