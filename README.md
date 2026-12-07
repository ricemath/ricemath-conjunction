# ricemath-conjunction

Compute spacecraft conjunction geometry and collision probability (Pc) in Rust for engineers and scientists using Foster numerical integration, the Chan series, and the small-radius maximum after Alfano.

Inputs are states and covariances supplied by the caller. Relative motion is linear over the short encounter;
the crate does not propagate orbits. Lengths use one consistent unit `L`, times use one unit `t`,
velocities use `L/t`, and covariances use `L²`. Probabilities are dimensionless and angles are in radians.

## What you can compute

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a calculation.

- [Find closest approach and project the encounter plane](docs/guide/closest-approach-and-encounter-plane.md): time, miss distance, relative speed, frame, and combined position covariance.
- [Compute collision probability with Foster, Chan, or an equal-area square](docs/guide/collision-probability-foster-chan-square.md): a hard-body disk integral or an approximate model.
- [Find covariance principal axes and Mahalanobis distance](docs/guide/covariance-principal-axes-and-mahalanobis-distance.md): ellipse variances, orientation, and miss distance in standard deviations.
- [Compute standard normal interval probability](docs/guide/normal-interval-probability.md): mass from bounds or from a centre and half width.
- [Maximize small-radius collision probability over covariance scale](docs/guide/maximum-small-radius-collision-probability.md): the maximum after Alfano and its standard-deviation scale factor.
- [Screen orbit radial gaps and encounter duration](docs/guide/orbit-screening-and-encounter-duration.md): apsis overlap and time inside a screening sphere.

## Install and compute collision probability

Version 0.1.0 is implemented but unpublished; `publish = false` remains set. Once the owner publishes it,
the Cargo dependency line for this version is:

```toml
[dependencies]
ricemath-conjunction = "0.1.0"
```

For this checkout, use a local path dependency instead, replacing the path with your checkout location:

```toml
[dependencies]
ricemath-conjunction = { path = "../ricemath-conjunction-rust" }
```

Compute Foster's disk Pc from an encounter-plane miss point and covariance. Here lengths and the
hard-body radius are in metres, and covariance entries are in square metres. The result has no units.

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

This block runs in `tests/doc_examples.rs` as `readme_quick_start_block_1`.
Use `encounter_plane` first when starting from two states and their position covariances.

## Find a function by its inputs and result

Every function below is re-exported at the crate root in [src/lib.rs](src/lib.rs).
`Encounter` holds `xm, zm` in `L` and `sxx, sxz, szz` in `L²`.
All functions return `Result<value, Error>`.

| Function | Returns (units) | Main inputs (units) | Method or input note |
|---|---|---|---|
| `closest_approach` | `Approach`: time `t`, miss `L`, speed `L/t` | Two `State`s: positions `L`, velocities `L/t` | Straight relative paths; time may be negative. |
| `encounter_frame` | `Frame`: three dimensionless unit vectors | Two `State`s: positions `L`, velocities `L/t` | `y` follows relative velocity; `x,z` span the encounter plane. |
| `encounter_plane` | `Encounter`: miss coordinates `L`, covariance `L²` | Two `State`s (`L`, `L/t`), two `Cov3`s (`L²`) | Projects the sum of position covariances onto the encounter plane. |
| `principal_2d` | `Principal2`: major/minor variances `L²`, angle rad | `sxx, sxy, syy` (`L²`) | Symmetric positive semidefinite covariance; singular matrices allowed. |
| `mahalanobis_2d` | Mahalanobis distance (dimensionless, standard deviations) | `Encounter` (`L`, `L²`) | Cholesky form; requires positive definite covariance. |
| `pc_small_radius` | Small-radius Pc (dimensionless) | `Encounter` (`L`, `L²`), radius `r` (`L`) | Disk area times density at its centre; an approximation for small radii. |
| `normal_interval` | Standard normal probability (dimensionless) | Bounds `lo, hi` (dimensionless, standard deviations) | Mass in `[lo, hi]`; infinite bounds allowed. |
| `normal_centred` | Standard normal probability (dimensionless) | `centre, half` (dimensionless, standard deviations) | Mass specified by centre and half width, including short intervals. |
| `pc_foster` | Hard-body disk Pc (dimensionless) | `Encounter` (`L`, `L²`), radius `r` (`L`) | Foster numerical integration over the disk. |
| `pc_chan` | Equal-area isotropic model Pc (dimensionless) | `Encounter` (`L`, `L²`), radius `r` (`L`) | Chan series summed to convergence; an approximate model for anisotropic covariance. |
| `pc_equal_area_square` | Equal-area square probability (dimensionless) | `Encounter` (`L`, `L²`), radius `r` (`L`) | Product of normal masses over a square on the principal axes. |
| `pc_max_small_radius` | `PcMax`: maximum Pc and scale `k` (both dimensionless) | `Encounter` (`L`, `L²`), radius `r` (`L`) | After Alfano: maximizes the small-radius approximation for covariance `k² C`. |
| `apsis_gap` | Signed radial gap (`L`) | Semimajor axes `a1, a2` (`L`), eccentricities `e1, e2` (dimensionless) | Apsis filter for elliptic orbits; a positive gap means disjoint radial ranges. |
| `encounter_duration` | Time inside screening sphere (`t`) | Miss (`L`), relative speed (`L/t`), sphere radius `d` (`L`) | Straight relative path; zero when miss is at least `d`. |

## Check inputs and handle errors

The non-exhaustive `Error` enum implements `Display` and `core::error::Error`.
Inputs are checked in argument order, then in field order for structs; `InvalidInput { name, reason }`
identifies the first failing input. Use the function's rustdoc and [specifications](spec/) for exact checks.

- States must have finite position and velocity components. `encounter_plane` also checks that each
  `Cov3` has finite entries, nonnegative diagonal entries, and nonnegative two-by-two principal minors.
- An input `Encounter` needs finite miss coordinates and covariance entries, positive variances, and
  positive determinant `sxx * szz - sxz * sxz`. `principal_2d` also accepts semidefinite covariance.
- All Pc functions require finite `r > 0`. `normal_interval` rejects NaN bounds and `hi < lo`;
  `normal_centred` requires a finite centre and finite nonnegative half width.
- `apsis_gap` requires finite positive semimajor axes and eccentricities in `[0, 1)`.
  `encounter_duration` requires finite miss at least zero, positive speed, and positive sphere radius.

`NoValue { reason }` reports valid inputs without a finite result: equal velocities in
`closest_approach`, `encounter_frame`, or `encounter_plane`; zero miss in `pc_max_small_radius`;
or a result outside the chosen floating-point type's finite range.
`NoConvergence { reason }` reports an iteration limit in `pc_foster` or `pc_chan`.
The small-radius Pc and its maximum are approximations and can exceed one outside the small-radius regime.

All functions are generic over the sealed `Float` trait for `f32` and `f64`. Choose the type with
an input suffix such as `3.0_f32` or a type annotation, and keep all inputs to one call in that type.
The crate allocates nothing and supports `no_std`: set `default-features = false` on the Cargo dependency.
Transcendental functions use `libm` through `Float`.

## Understand accuracy and validation

[The validation report](docs/validation-report.json) covers all 14 root functions: 757 `f64` rows (335 error rows, 358 route X rows) and 743 `f32` rows (336 error rows, 351 route X rows).
Route O supplies mpmath reference values at 60 digits, checked against independent mpmath route S when fixtures are generated; route X supplies numpy/scipy float64 cross-checks where recorded.
Route P tests properties such as symmetry, scaling, and an orthonormal frame; see [PLAN.md](PLAN.md) and [the specs](spec/).
The report's `worst` is absolute error divided by `EPSILON * scale`, where `scale` includes input conditioning; each fixture sets its factor `k`, so this is neither relative error nor an ULP count.
Validation checks these cases and their error bounds; it does not establish a bound for every input or compare against another conjunction tool.

## C library

The C library exposes 17 functions in f64 and f32 with the bits of the Rust result.
`unsafe` is only at the C boundary; the library is not published.
See [the C API guide](docs/c-api.md) for build, link and call examples.

## JavaScript and WebAssembly

The private, unpublished WebAssembly module exposes 30 functions in f64 and f32 through a JavaScript wrapper.
See [docs/wasm.md](docs/wasm.md) for build instructions, Node usage, and an example checked by the gate.

A pure Go port of every function is in `go/` (package `conjunction`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

- [Excel add-in](docs/excel.md)
## Python

The `pyrmconjunction` package uses standard-library ctypes over the C library.
Its PyPI package is `pyrmconjunction` (platform wheels with the C library inside). See [docs/python.md](docs/python.md) for setup, the API,
thread safety, and a checked example.
The unpublished Perl binding uses FFI::Platypus over the C library; see [docs/perl.md](docs/perl.md).
- [Excel XLL](docs/excel-xll.md)

- MATLAB/Octave functions use a MEX gateway over the C library; see [docs/matlab.md](docs/matlab.md).
## Citations and licence

The [specifications](spec/) and [provenance record](PROVENANCE.md) cite the following sources.
Their recorded citation state is `read: none`; literature locators are `missing`.
The formulas were written from linear relative motion and the bivariate normal distribution,
without reading these literature sources or porting another tool's code.

- J. L. Foster (1992), NASA report on numerical integration of two-dimensional collision probability:
  named for the Foster method; `read: none`.
- F. K. Chan, *Spacecraft Collision Probability* (2008): named for the Chan series; `read: none`.
- S. Alfano (2005), maximum collision probability over covariance size: named for the small-radius
  maximum over scale; `read: none`.
- D. A. Vallado, *Fundamentals of Astrodynamics and Applications*: named for encounter frames;
  `read: none`.
- mpmath 1.4.1, numpy 2.5.5, and scipy 1.18.1 (BSD-3-Clause): called for reference values only;
  citation state `read: none`, source code not read.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE).
