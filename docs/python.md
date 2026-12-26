# Python

## Status

`python/pyrmathconjunction` is the Python package. It exposes all 31 C calculations in f64 and f32.
The wheel uses the compiled pyo3 module `pyrmathconjunction._native_pyo3` (built from `python/pyo3` by
maturin, abi3 for CPython 3.11 or later). The wheel also holds the ctypes layer (`_native.py`,
`_functions.py`, `_errors.py`). `import pyrmathconjunction` imports the pyo3 module when it is present;
else it uses the ctypes layer over the C library of `capi/` (see Setup). The public names, signatures,
result dataclasses and error class names are the same on both routes; `pyrmathconjunction._compiled` is
the pyo3 module in use, or `None` on the ctypes route.
Its runtime uses only the Python standard library; pytest and ruff are development tools.

## Install

```sh
pip install pyrmathconjunction
```

```python
import pyrmathconjunction
```

The package needs CPython 3.11 or later.
A wheel is `cp311-abi3-<platform>`: one wheel per platform for every CPython 3.11 or later.
`.github/workflows/wheels.yml` builds the wheels with maturin-action for these platforms:

- Linux x86_64 and aarch64 (manylinux).
- macOS x86_64 and arm64.
- Windows AMD64.

The workflow runs the replay test on each wheel.

### Build from source

You need a Rust toolchain, maturin and a checkout of the repository.
Build a wheel from the repository root:

```sh
cd python && maturin build --release --locked --out ../target/wheels
```

Then install the wheel file from `target/wheels` with `pip install`.

The gate builds this wheel and installs it in a fresh virtual environment.
It checks that `pyrmathconjunction._native_pyo3` is the module in use.
It then runs the fixture replay through it.

## Why pyo3, and the ctypes fallback

The pyo3 module calls the Rust core directly, with less call overhead than ctypes. The ctypes layer
calls the existing C ABI with `ctypes.CDLL`. Both use the same Rust core and libm operations as C;
neither reimplements a numerical method, and neither has a third-party runtime dependency.
See [the C API](c-api.md) for input checks, status encoding and ABI details.

## Setup

From the repository root, build the shared C library and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --manifest-path capi/Cargo.toml
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the source package importable. At import time it loads the
library named by `RICEMATH_CONJUNCTION_LIB`, else `_lib/` next to `_native.py` (installed wheel),
else `target/release/libricemath_conjunction_capi.so` on Linux,
`target/release/libricemath_conjunction_capi.dylib` on macOS, or
`target/release/ricemath_conjunction_capi.dll` on Windows, relative to the checkout.
To choose another library file, set `RICEMATH_CONJUNCTION_LIB` before importing:

```sh
PYTHONPATH=python RICEMATH_CONJUNCTION_LIB=/absolute/path/libricemath_conjunction_capi.so python3 python/examples/example.py
```

The library override chooses the native library; it does not set Python's import path.
A missing file raises `LibraryNotFoundError` with the requested, installed-wheel and checkout paths.
Build the C library from this checkout so that all required symbols are present.

## API

The following table includes every name in `__all__`. Each calculation has an
unsuffixed f64 function and an explicit `_f32` function. The corresponding C
symbols have the same suffix. Both return Python floats or frozen dataclasses;
f32 inputs round to single precision and results widen exactly to Python floats.
Functions accept positional or keyword arguments; their signatures are available
through `help()` and `inspect.signature()`.

Lengths use one consistent unit L, times use t, velocities use L/t, covariances
use L², angles are radians, and probabilities are dimensionless. The caller
supplies states and covariances; no orbit propagation is performed.

| Python names | C function or representation | Result / fields |
|---|---|---|
| `MonteCarlo` | Frozen dataclass | `hits, samples` (integer counts), `pc, lo, hi` (dimensionless) |
| `pc_monte_carlo`, `pc_monte_carlo_f32` | `rm_conjunction_pc_monte_carlo[_f32]` | `MonteCarlo` |
| `Approach` | Frozen dataclass | `t, miss, speed` |
| `ConjunctionError` | Python type | Base class for C status errors |
| `Cov3` | Frozen dataclass | `xx, xy, xz, yy, yz, zz` |
| `Encounter` | Frozen dataclass | `xm, zm, sxx, sxz, szz` |
| `Frame` | Frozen dataclass | `x, y, z` |
| `InvalidInputError` | Python type | Kind 1; also ValueError |
| `Kind` | Python type | IntEnum: INVALID_INPUT=1, NO_VALUE=2, NO_CONVERGENCE=3, NULL_POINTER=4, PANIC=5, UNKNOWN_ERROR=6 |
| `LibraryNotFoundError` | Python type | Missing shared library; also OSError |
| `MeasuredPair`, `MeasuredPcMax`, `MeasuredPrincipal2` | Frozen dataclass | Uncertain-input results: the plain record fields with an uncertainty |
| `NoConvergenceError` | Python type | Kind 3; also ArithmeticError |
| `NoValueError` | Python type | Kind 2; also ArithmeticError |
| `NearLimitWarning` | Python type | UserWarning: an input interval of two standard deviations reaches a limit or seam |
| `NullPointerError` | Python type | Kind 4; also ValueError |
| `Pair` | Frozen dataclass | `lo, hi` |
| `PanicError` | Python type | Kind 5; also RuntimeError |
| `PcMax` | Frozen dataclass | `pc, k` |
| `Principal2` | Frozen dataclass | `var_major, var_minor, angle` |
| `State` | Frozen dataclass | `r, v` |
| `UnknownError` | Python type | Unknown kind; also RuntimeError |
| `UnavailableError` | Python type | No output has finite linear uncertainty; also ArithmeticError |
| `Vec3` | Frozen dataclass | `x, y, z` |
| `__version__` | `rm_conjunction_version` | C library version string |
| `apsis_gap`, `apsis_gap_f32` | `rm_conjunction_apsis_gap`, `rm_conjunction_apsis_gap_f32` | `float` |
| `closest_approach`, `closest_approach_f32` | `rm_conjunction_closest_approach`, `rm_conjunction_closest_approach_f32` | `Approach` |
| `cov_inertial_to_rtn`, `cov_inertial_to_rtn_f32` | `rm_conjunction_cov_inertial_to_rtn`, `rm_conjunction_cov_inertial_to_rtn_f32` | `Cov3` |
| `cov_rtn_to_inertial`, `cov_rtn_to_inertial_f32` | `rm_conjunction_cov_rtn_to_inertial`, `rm_conjunction_cov_rtn_to_inertial_f32` | `Cov3` |
| `ellipsoid_duration`, `ellipsoid_duration_f32` | `rm_conjunction_ellipsoid_duration`, `rm_conjunction_ellipsoid_duration_f32` | `float` |
| `ellipsoid_entry_exit`, `ellipsoid_entry_exit_f32` | `rm_conjunction_ellipsoid_entry_exit`, `rm_conjunction_ellipsoid_entry_exit_f32` | `Pair` |
| `encounter_duration`, `encounter_duration_f32` | `rm_conjunction_encounter_duration`, `rm_conjunction_encounter_duration_f32` | `float` |
| `encounter_frame`, `encounter_frame_f32` | `rm_conjunction_encounter_frame`, `rm_conjunction_encounter_frame_f32` | `Frame` |
| `encounter_plane`, `encounter_plane_f32` | `rm_conjunction_encounter_plane`, `rm_conjunction_encounter_plane_f32` | `Encounter` |
| `encounter_plane_rtn`, `encounter_plane_rtn_f32` | `rm_conjunction_encounter_plane_rtn`, `rm_conjunction_encounter_plane_rtn_f32` | `Encounter` |
| `mahalanobis_2d`, `mahalanobis_2d_f32` | `rm_conjunction_mahalanobis_2d`, `rm_conjunction_mahalanobis_2d_f32` | `float` |
| `mahalanobis_3d`, `mahalanobis_3d_f32` | `rm_conjunction_mahalanobis_3d`, `rm_conjunction_mahalanobis_3d_f32` | `float` |
| `mahalanobis_3d_combined`, `mahalanobis_3d_combined_f32` | `rm_conjunction_mahalanobis_3d_combined`, `rm_conjunction_mahalanobis_3d_combined_f32` | `float` |
| `mahalanobis_3d_tail`, `mahalanobis_3d_tail_f32` | `rm_conjunction_mahalanobis_3d_tail`, `rm_conjunction_mahalanobis_3d_tail_f32` | `float` |
| `miss_vector_rtn`, `miss_vector_rtn_f32` | `rm_conjunction_miss_vector_rtn`, `rm_conjunction_miss_vector_rtn_f32` | `Vec3` |
| `normal_centred`, `normal_centred_f32` | `rm_conjunction_normal_centred`, `rm_conjunction_normal_centred_f32` | `float` |
| `normal_interval`, `normal_interval_f32` | `rm_conjunction_normal_interval`, `rm_conjunction_normal_interval_f32` | `float` |
| `normal_quantile`, `normal_quantile_f32` | `rm_conjunction_normal_quantile`, `rm_conjunction_normal_quantile_f32` | `float` |
| `normal_upper_quantile`, `normal_upper_quantile_f32` | `rm_conjunction_normal_upper_quantile`, `rm_conjunction_normal_upper_quantile_f32` | `float` |
| `normal_upper_tail`, `normal_upper_tail_f32` | `rm_conjunction_normal_upper_tail`, `rm_conjunction_normal_upper_tail_f32` | `float` |
| `pc_chan`, `pc_chan_f32` | `rm_conjunction_pc_chan`, `rm_conjunction_pc_chan_f32` | `float` |
| `pc_dilution_scales`, `pc_dilution_scales_f32` | `rm_conjunction_pc_dilution_scales`, `rm_conjunction_pc_dilution_scales_f32` | `Pair` |
| `pc_equal_area_square`, `pc_equal_area_square_f32` | `rm_conjunction_pc_equal_area_square`, `rm_conjunction_pc_equal_area_square_f32` | `float` |
| `pc_foster`, `pc_foster_f32` | `rm_conjunction_pc_foster`, `rm_conjunction_pc_foster_f32` | `float` |
| `pc_max_major_axis`, `pc_max_major_axis_f32` | `rm_conjunction_pc_max_major_axis`, `rm_conjunction_pc_max_major_axis_f32` | `PcMax` |
| `pc_max_orientation_scale`, `pc_max_orientation_scale_f32` | `rm_conjunction_pc_max_orientation_scale`, `rm_conjunction_pc_max_orientation_scale_f32` | `PcMax` |
| `pc_max_small_radius`, `pc_max_small_radius_f32` | `rm_conjunction_pc_max_small_radius`, `rm_conjunction_pc_max_small_radius_f32` | `PcMax` |
| `pc_orientation_bounds`, `pc_orientation_bounds_f32` | `rm_conjunction_pc_orientation_bounds`, `rm_conjunction_pc_orientation_bounds_f32` | `Pair` |
| `pc_small_radius`, `pc_small_radius_f32` | `rm_conjunction_pc_small_radius`, `rm_conjunction_pc_small_radius_f32` | `float` |
| `pc_small_radius_scaled`, `pc_small_radius_scaled_f32` | `rm_conjunction_pc_small_radius_scaled`, `rm_conjunction_pc_small_radius_scaled_f32` | `float` |
| `principal_2d`, `principal_2d_f32` | `rm_conjunction_principal_2d`, `rm_conjunction_principal_2d_f32` | `Principal2` |
| `relative_state_rtn`, `relative_state_rtn_f32` | `rm_conjunction_relative_state_rtn`, `rm_conjunction_relative_state_rtn_f32` | `State` |
| `rtn_frame`, `rtn_frame_f32` | `rm_conjunction_rtn_frame`, `rm_conjunction_rtn_frame_f32` | `Frame` |

`State.r`, `State.v` and each `Frame` axis are three-element tuples. Other
record fields are scalars. `Pair.lo` and `Pair.hi` hold bounds, crossing times,
or dilution scales according to the function. Inputs may be the corresponding
dataclasses or sequences with the same layout. State and frame sequences contain
three-element vectors; other sequences contain scalars in table order.

A failed C call raises a subclass of `ConjunctionError`. Its fields are:

| Field | Meaning |
|---|---|
| `status` | Full C status code |
| `kind`, `kind_name` | Low-byte error kind and its text name |
| `position` | Zero-based C argument position, or None |
| `name`, `reason` | Core input name and explanation from this call's detail struct |
| `expected`, `found`, `index` | Integer details, or None when their validity bit is clear |
| `expected_value`, `found_value` | Floating details, or None when their validity bit is clear |

Numeric details are currently unset for core errors. Argument binding or conversion
can also raise Python errors such as `TypeError` before any C call. Catch
`InvalidInputError` for invalid numeric input or `ConjunctionError` for all C failures.

## Numbers with an uncertainty

You can call the same function by the same name with numbers that carry an uncertainty. The plain call
above does not change: plain numbers give the same type and the same bits as before, and no other package
is loaded. Only when an argument is not a plain number does the call take the uncertainty path.

An uncertain number is any object that has the attributes `nominal` and `std_dev`, and that supports `+`,
`-` and `*` with floats. Give the arguments in the same order as in the plain call.

```python
import pyrmathconjunction as rc


class Measured:
    """A number with a nominal value and one source of uncertainty."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __add__(self, other):
        return Measured(self.nominal + float(other), self.std_dev)

    __radd__ = __add__

    def __sub__(self, other):
        return Measured(self.nominal - float(other), self.std_dev)

    def __rsub__(self, other):
        return Measured(float(other) - self.nominal, self.std_dev)

    def __mul__(self, factor):
        return Measured(self.nominal * factor, self.std_dev * abs(factor))

    __rmul__ = __mul__


plain = rc.normal_quantile(0.3)  # plain call
measured = rc.normal_quantile(Measured(0.3, 0.01))  # same name, same argument order

print(f"plain: {plain:.6g}")
print(f"same bits: {measured.nominal == plain}")
print(f"std_dev: {measured.std_dev:.4g}")
```

Output:

```text
plain: -0.524401
same bits: True
std_dev: 0.02876
```

`Measured` here is a small type for the example; use the uncertainty type of your own package. The nominal value of the result is equal to the plain
result bit for bit. If two arguments come from one source, the result keeps that link, so the difference of
two results has the standard deviation of the combined derivative. When the C function gives an error at the
nominal point, the call raises the error class of the binding with the name of the input or output. Near a
corner or the limit of an input, you get the result with a `NearLimitWarning`.

## Threads

The C library has no mutable call state. Each Python call allocates its own input,
output and error detail structs; no error is stored between calls. `ctypes.CDLL`
releases the Python interpreter lock during native calls. Independent calls may
run in parallel; Python argument conversion and result construction still use
the interpreter lock. Frozen input records can be shared between threads.

`python/tests/test_threads.py` uses `ThreadPoolExecutor(max_workers=8)` to run
every native fixture record four times, in both precisions. It compares each
result bit for bit with a serial call and compares error class, status and name,
with a 20-second test budget.

## Equal bits

Python delegates all calculations to the C ABI over the Rust core. The f64
results have the Rust f64 bits. The f32 functions round inputs to f32 and widen
results to Python float without loss of f32 information. Transcendental functions
use the core's libm implementation. Python does no extra numerical calculation
on results. `python/tests/test_replay.py` compares every native fixture record's
result bits, status and input name against the Rust-emitted stream named by
`RICEMATH_CONJUNCTION_RESULTS`; the gate generates that stream before pytest.
Printed decimal output uses fewer digits and is not a replacement for bit checks.

## Example

[`python/examples/example.py`](../python/examples/example.py) uses km and seconds,
unit position covariances, both precisions, and an invalid radius. It imports only
`sys` and the package, and prints the same lines and formats as the C example.
Run it with the setup command above. `python/tests/test_example.py` runs it in a
subprocess, compares its output with the following block, checks that this block
matches the C guide, and checks the API table against `__all__`.

<!-- expected output of python/examples/example.py -->
```text
closest_approach: 0.0338135974786 0.214615663305 14.9030198282
encounter_plane: 0.214615663305 0 2 0 2
rtn_frame y: 0 1 0
pc_foster: 0.0389405834299
pc_chan: 0.0389405834299
pc_equal_area_square: 0.0389051728449
pc_max_small_radius: 0.132436598822 0.353553390593
pc_foster_f32: 0.0389406
error: 513 1 invalid_input 1 r
```

## Monte Carlo with supplied draws

`pc_monte_carlo(relative, covariance, r, normals, alpha)` and its `_f32` form
use the caller's draws in order, without an RNG. `relative` is a `State` in L
and L/t. `covariance` contains exactly 36 row-major entries ordered
`(rx, ry, rz, vx, vy, vz)`; its blocks use L², L²/t and L²/t². `r` is a
positive radius in L. `normals` is a nonempty flat sequence of finite,
dimensionless standard normals, six per sample. `alpha` is dimensionless,
strictly between zero and one. The frozen `MonteCarlo` result holds integer
`hits` and `samples`, dimensionless `pc`, and confidence bounds `lo` and `hi`.
Independent normal draws are required for the conservative coverage guarantee.
Deterministic draws reproduce counts but do not guarantee coverage.

`InvalidInputError` names `relative`, `covariance`, `r`, `normals` or `alpha`;
`NoValueError` reports arithmetic that cannot be represented finitely.
A covariance with a length other than 36 raises `ValueError` before the native
call. Nonsymmetric or indefinite covariance is rejected; no jitter is added.
Both the ctypes route and the compiled route replay every Monte Carlo fixture
against the Rust results, including errors and both precisions.
