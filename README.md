# ricemath-conjunction

This crate calculates the geometry and the collision probability (Pc) of a spacecraft conjunction.
It is for engineers and scientists who write Rust.
It uses Foster numerical integration, the Chan series and the small-radius maximum after Alfano.
You supply the states and the covariances. The crate does not propagate orbits.

- `no_std` support: set `default-features = false`.
- No allocation.
- No unsafe code (`#![forbid(unsafe_code)]`).
- Each function accepts `f32` and `f64`.
- Transcendental functions use `libm`.
- Licence `MIT OR Apache-2.0`.

## Install

```sh
cargo add ricemath-conjunction
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-conjunction = "0.1"
```

For `no_std`, use `ricemath-conjunction = { version = "0.1", default-features = false }`.

## Example

This example calculates the Foster disk Pc from an encounter-plane miss point and covariance.
Lengths and the hard-body radius are in metres. Covariance entries are in square metres.
The result has no unit.

```rust
use ricemath_conjunction::{Encounter, pc_foster};
let encounter = Encounter {
    xm: 3.0_f64,
    zm: 0.0,
    sxx: 4.0,
    sxz: 0.0,
    szz: 1.0,
};
let pc = pc_foster(encounter, 0.01);
assert!(matches!(pc, Ok(value) if value > 0.0 && value < 1.0));
```

The test `readme_quick_start_block_1` in `tests/doc_examples.rs` runs this block.
If you start from two states and their position covariances, call `encounter_plane` first.

## What you can calculate

Relative motion is linear during the short encounter. Lengths use one unit `L` and times use one unit `t`.
Velocities use `L/t` and covariances use `L²`. Probabilities have no unit. Angles are in radians.
To choose a calculation, use the [guide index and “Which function do I need?” map](docs/guide/index.md).

- [Find closest approach and project the encounter plane](docs/guide/closest-approach-and-encounter-plane.md): time, miss distance, relative speed, frame and combined position covariance.
- [Compute collision probability with Foster, Chan, or an equal-area square](docs/guide/collision-probability-foster-chan-square.md): a hard-body disk integral or an approximate model.
- [Find covariance principal axes and Mahalanobis distance](docs/guide/covariance-principal-axes-and-mahalanobis-distance.md): ellipse variances, orientation and miss distance in standard deviations.
- [Compute standard normal interval probability](docs/guide/normal-interval-probability.md): mass from bounds or from a centre and half width.
- [Maximize small-radius collision probability over covariance scale](docs/guide/maximum-small-radius-collision-probability.md): the maximum after Alfano and its standard-deviation scale factor.
- [Screen orbit radial gaps and encounter duration](docs/guide/orbit-screening-and-encounter-duration.md): apsis overlap and time inside a screening sphere.

## Find a function by its inputs and result

The crate root re-exports each function below ([src/lib.rs](src/lib.rs)).
`Encounter` holds `xm, zm` in `L` and `sxx, sxz, szz` in `L²`.
All functions return `Result<value, Error>`.

| Function | Returns (units) | Main inputs (units) | Method or input note |
|---|---|---|---|
| `closest_approach` | `Approach`: time `t`, miss `L`, speed `L/t` | Two `State`s: positions `L`, velocities `L/t` | Straight relative paths; time can be negative. |
| `encounter_frame` | `Frame`: three dimensionless unit vectors | Two `State`s: positions `L`, velocities `L/t` | `y` follows relative velocity; `x,z` span the encounter plane. |
| `encounter_plane` | `Encounter`: miss coordinates `L`, covariance `L²` | Two `State`s (`L`, `L/t`), two `Cov3`s (`L²`) | Projects the sum of position covariances onto the encounter plane. |
| `principal_2d` | `Principal2`: major/minor variances `L²`, angle rad | `sxx, sxy, syy` (`L²`) | Symmetric positive semidefinite covariance; singular matrices are accepted. |
| `mahalanobis_2d` | Mahalanobis distance (dimensionless, standard deviations) | `Encounter` (`L`, `L²`) | Cholesky form; needs positive definite covariance. |
| `pc_small_radius` | Small-radius Pc (dimensionless) | `Encounter` (`L`, `L²`), radius `r` (`L`) | Disk area times density at its centre; an approximation for small radii. |
| `normal_interval` | Standard normal probability (dimensionless) | Bounds `lo, hi` (dimensionless, standard deviations) | Mass in `[lo, hi]`; infinite bounds are accepted. |
| `normal_centred` | Standard normal probability (dimensionless) | `centre, half` (dimensionless, standard deviations) | Mass from centre and half width, also for short intervals. |
| `pc_foster` | Hard-body disk Pc (dimensionless) | `Encounter` (`L`, `L²`), radius `r` (`L`) | Foster numerical integration over the disk. |
| `pc_chan` | Equal-area isotropic model Pc (dimensionless) | `Encounter` (`L`, `L²`), radius `r` (`L`) | Chan series summed to convergence; an approximate model for anisotropic covariance. |
| `pc_equal_area_square` | Equal-area square probability (dimensionless) | `Encounter` (`L`, `L²`), radius `r` (`L`) | Product of normal masses over a square on the principal axes. |
| `pc_max_small_radius` | `PcMax`: maximum Pc and scale `k` (both dimensionless) | `Encounter` (`L`, `L²`), radius `r` (`L`) | After Alfano: maximizes the small-radius approximation for covariance `k² C`. |
| `apsis_gap` | Signed radial gap (`L`) | Semimajor axes `a1, a2` (`L`), eccentricities `e1, e2` (dimensionless) | Apsis filter for elliptic orbits; a positive gap means disjoint radial ranges. |
| `encounter_duration` | Time inside screening sphere (`t`) | Miss (`L`), relative speed (`L/t`), sphere radius `d` (`L`) | Straight relative path; zero when the miss is `d` or more. |

## Errors and number types

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`.
The crate checks the arguments in order, and the fields of a struct in order.
`InvalidInput { name, reason }` names the first input that is not valid.
For the exact checks, read the rustdoc of the function and the [specifications](spec/).

- States must have finite position and velocity components.
- `encounter_plane` also checks each `Cov3`: finite entries, nonnegative diagonal entries and nonnegative two-by-two principal minors.
- An input `Encounter` needs finite miss coordinates and covariance entries and positive variances.
  Its determinant `sxx * szz - sxz * sxz` must be positive. `principal_2d` also accepts semidefinite covariance.
- All Pc functions need a finite `r > 0`.
- `normal_interval` rejects NaN bounds and `hi < lo`. `normal_centred` needs a finite centre and a finite nonnegative half width.
- `apsis_gap` needs finite positive semimajor axes and eccentricities in `[0, 1)`.
- `encounter_duration` needs a finite miss of zero or more, a positive speed and a positive sphere radius.

`NoValue { reason }` tells you that the inputs are valid but have no finite result. This occurs for:

- equal velocities in `closest_approach`, `encounter_frame` or `encounter_plane`;
- zero miss in `pc_max_small_radius`;
- a result outside the finite range of the floating-point type.

`NoConvergence { reason }` tells you that `pc_foster` or `pc_chan` reached its iteration limit.
The small-radius Pc and its maximum are approximations. Outside the small-radius regime they can be more than one.

All functions are generic over the sealed `Float` trait for `f32` and `f64`.
Choose the type with an input suffix such as `3.0_f32`, or with a type annotation.
Use one type for all inputs of a call.

## Accuracy and validation

[The validation report](docs/validation-report.json) covers all 14 root functions.
It has 757 `f64` rows (335 error rows, 358 route X rows) and 743 `f32` rows (336 error rows, 351 route X rows).
Route O gives mpmath reference values at 60 digits. Fixture generation checks them against an independent mpmath route S.
Route X gives numpy/scipy float64 cross-checks where they are recorded.
Route P tests properties such as symmetry, scaling and an orthonormal frame. See [PLAN.md](PLAN.md) and [the specs](spec/).
The value `worst` in the report is the absolute error divided by `EPSILON * scale`.
The `scale` includes input conditioning, and each fixture sets its factor `k`.
Thus `worst` is not a relative error and not an ULP count.
Validation checks these cases and their error bounds. It does not give a bound for every input.
It does not compare the results with another conjunction tool.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathconjunction`).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over the Rust core, with 17 functions in f64 and f32.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with a JavaScript wrapper for JavaScript.
Status: complete, not yet published.
Install it from npm with `npm install @ricemath/conjunction`. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `conjunction`, standard library only).
Status: complete, not yet published. Install it with `go get ricemath.com/conjunction@latest`. See https://pkg.go.dev/ricemath.com/conjunction and [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (FFI::Platypus).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in over the WebAssembly module for Excel.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (64-bit Windows desktop).
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (MEX gateway).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) and the [provenance record](PROVENANCE.md) cite the sources below.
Their recorded citation state is `read: none`, and the literature locators are `missing`.
The formulas come from linear relative motion and the bivariate normal distribution.
The authors did not read these literature sources and did not port the code of another tool.

- J. L. Foster (1992), NASA report on numerical integration of two-dimensional collision probability:
  named for the Foster method; `read: none`.
- F. K. Chan, *Spacecraft Collision Probability* (2008): named for the Chan series; `read: none`.
- S. Alfano (2005), maximum collision probability over covariance size: named for the small-radius
  maximum over scale; `read: none`.
- D. A. Vallado, *Fundamentals of Astrodynamics and Applications*: named for encounter frames;
  `read: none`.
- mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause): called for reference values only;
  citation state `read: none`, source code not read.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE).
