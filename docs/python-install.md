# Install pyrmathconjunction

```sh
pip install pyrmathconjunction
```

## Python versions

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
Each wheel has the tag `cp311-abi3`.
Thus one wheel for each platform serves CPython 3.11 and later.
The [wheel notes](python-wheels.md) list the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathconjunction
```

On Windows (Command Prompt):

```bat
py -m venv .venv
.venv\Scripts\activate
python -m pip install pyrmathconjunction
```

## Check the installation

Run this command. It prints one collision probability.

```sh
python -c "import pyrmathconjunction as rc; print(rc.pc_foster(rc.Encounter(0, 0, 1, 0, 1), 0.3))"
```

This is the same check as Python code:

```python
import pyrmathconjunction as rc

print(rc.pc_foster(rc.Encounter(0, 0, 1, 0, 1), 0.3))
```

## Build from source

Use this procedure when no wheel matches your platform.
The wheel workflow builds no source distribution, so you need a copy of the repository.

You need these tools:

- Rust. The file `rust-toolchain.toml` selects the `stable` channel.
  The wheel workflow uses version 1.100.1.
- maturin, version 1.9 or later and earlier than 2.

Start in the repository root.
Run the build command that the repository checks use:

```sh
cd python
maturin build --quiet --release --locked --offline --out ../target/wheels --target-dir ../target/pyo3-wheel
```

The option `--offline` needs all Rust crates in the Cargo cache.
Remove this option to let Cargo download them.

Then install the wheel file from `target/wheels`.
Replace `<wheel file>` with the name of that file.

```sh
python -m pip install ../target/wheels/<wheel file>
```

## Use a C library that you built

The package normally uses the compiled module in the wheel.
When Python cannot import that module, the package uses the C library through `ctypes`.

Build the C library in the repository root:

```sh
cargo build --locked --release --manifest-path capi/Cargo.toml
```

Set the environment variable `RICEMATH_CONJUNCTION_LIB` to the full path of the library file.
Set it before you import the package.
The file is in `target/release`:

- Linux: `libricemath_conjunction_capi.so`
- macOS: `libricemath_conjunction_capi.dylib`
- Windows: `ricemath_conjunction_capi.dll`

The variable selects the library only. It does not install the Python package.

## The library is not found

The import fails when the package has no compiled module and finds no C library.
You see `LibraryNotFoundError`, which is a subclass of `OSError`.
The message has this form:

```text
C library not found: RICEMATH_CONJUNCTION_LIB=None; installed wheel: <path>; checkout: <path>
```

The message shows the value of the variable and the two other places for the library.

## Uninstall

```sh
python -m pip uninstall pyrmathconjunction
```
