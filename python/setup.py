# Copyright (c) 2026 Kevin J. Rice
"""Build a platform wheel that holds the C library of `capi/` in `pyrmconjunction/_lib/`."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent


def _library_name() -> str:
    if sys.platform == "win32":
        return "ricemath_conjunction_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_conjunction_capi.dylib"
    return "libricemath_conjunction_capi.so"


class BuildPyWithLibrary(build_py):
    """Build the C library with cargo and copy it into the build copy of the package."""

    def run(self) -> None:
        """Copy the Python files, then build and copy the C library."""
        super().run()
        # Command.spawn finds cargo on PATH and raises on a non-zero exit.
        previous = Path.cwd()
        os.chdir(ROOT)
        try:
            self.spawn(
                ["cargo", "build", "--release", "--locked", "-p", "ricemath-conjunction-capi"]
            )
        finally:
            os.chdir(previous)
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        source = release / _library_name()
        if not source.is_file():
            message = f"C library not built: {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmconjunction" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / source.name)


class BinaryDistribution(Distribution):
    """Mark the distribution as platform specific, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report a binary payload, so the platform tag is used."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no CPython ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Return the py3, none and platform tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


setup(
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
)
