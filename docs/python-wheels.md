# pyrmathconjunction wheels

## Platforms

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds these wheels:

| Operating system | CPU | Platform tag | Python tag | Build machine |
| --- | --- | --- | --- | --- |
| Linux | x86_64 | manylinux, `x86_64` | `cp311-abi3` | `ubuntu-24.04` |
| Linux | aarch64 | manylinux, `aarch64` | `cp311-abi3` | `ubuntu-24.04-arm` |
| macOS | x86_64 | macosx, `x86_64` | `cp311-abi3` | `macos-15-intel` |
| macOS | arm64 | macosx, `arm64` | `cp311-abi3` | `macos-15` |
| Windows | AMD64 | `win_amd64` | `cp311-abi3` | `windows-2022` |

The workflow builds no musllinux wheel.

The workflow uses `manylinux: auto` and sets no minimum glibc version.
The workflow and `pyproject.toml` set no minimum macOS version.

## Contents of a wheel

- The compiled pyo3 module `pyrmathconjunction._native_pyo3`.
- The Python files of the package, which include the `ctypes` layer.
- The marker file `py.typed`.
- The type stub files `__init__.pyi` and `_native_pyo3.pyi`.

The wheel does not contain the separate C library.
The compiled module calls the Rust core directly.

## Dependencies

A wheel has no runtime dependency (`dependencies = []`).

## Source distribution

The workflow builds no source distribution.
To build on another platform, read [Build from source](python-install.md#build-from-source).

## How the wheels are built

1. A push of a tag that starts with `v` starts the workflow. A person can also start it by hand.
2. The workflow builds each wheel with maturin and Rust 1.100.1.
3. It installs each wheel in a new virtual environment.
4. It runs the replay test of the reference records through the wheel.
5. It saves each wheel as a workflow artifact.

The workflow has no step that uploads a wheel to PyPI.
