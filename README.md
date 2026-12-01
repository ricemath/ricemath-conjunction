# ricemath-conjunction

Conjunction geometry and the probability of collision in Rust for `f32` and `f64`: the closest approach of
two objects on straight lines and the encounter frame; the encounter plane with the combined position
covariance; the principal axes, the Mahalanobis distance and the small-radius probability of collision; the
two-dimensional probability of collision of a hard-body disk by Foster's numerical integration, the Chan
series and the equal-area square; the maximum small-radius probability over a covariance scale factor
(after Alfano); and two screening filters. The inputs are states and covariances that the caller gives:
there is no orbit propagation. `no_std`, no allocation, no unsafe code, results bit-identical on every
platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All 14 public functions of release 0.1 are implemented and validated. Release 0.1.0 is ready for the
owner to publish. Nothing is on crates.io yet; the crate keeps `publish = false`. See the
[release checklist](docs/release-checklist-0.1.md) for the owner's steps and remaining open points.

Every function is checked against an mpmath oracle at 60 digits and a second, independent mpmath route,
against numpy or scipy in float64, and by properties (an orthonormal frame, invariance under a shift or a
swap of the objects, scaling laws, symmetries, limits). Each tolerance is a small multiple of the rounding
unit times the condition scale of the row; the textbook forms fail it where their cancellation is larger
than the condition of the problem (the minor eigenvalue of a thin covariance, the `erf` difference in the
tails or for a short interval; `PLAN.md` lists the cases). There is no comparison with another conjunction
tool yet.

```rust
use ricemath_conjunction::{Encounter, State, closest_approach, pc_small_radius};

let s1 = State { r: [0.0_f64, 0.0, 0.0], v: [0.0, 0.0, 0.0] };
let s2 = State { r: [10.0, 3.0, 0.0], v: [-2.0, 0.0, 0.0] };
let a = closest_approach(s1, s2).unwrap(); // t = 5, miss = 3, speed = 2
let e = Encounter { xm: a.miss, zm: 0.0, sxx: 4.0, sxz: 0.0, szz: 1.0 };
let pc = pc_small_radius(e, 0.01).unwrap(); // about 8.1e-6
```

For an isotropic covariance at zero miss, Foster's disk integral agrees with
`1 - exp(-r^2 / (2 s^2))`, where `s` is the standard deviation in each direction:

```rust
use ricemath_conjunction::{Encounter, pc_foster};

let s = 2.0_f64;
let r = 1.0_f64;
let e = Encounter { xm: 0.0, zm: 0.0, sxx: s * s, sxz: 0.0, szz: s * s };
let pc = pc_foster(e, r).unwrap();
let expected = -libm::expm1(-r * r / (2.0 * s * s));
assert!((pc - expected).abs() < 1e-14);
```

The crate is unit-neutral: give all lengths in one unit `L` and all times in one unit `t`; a speed is then
in `L / t` and a variance in `L^2`. Angles are in radians.

## Functions

The summaries and stated ranges below follow `spec/*.yaml`. A valid encounter has finite fields,
positive variances and a positive covariance determinant. Fixture ranges describe measured cases,
not a guarantee for every floating-point input.

The largest route O errors are the `worst` values in
[the validation report](docs/validation-report.json), in units of each fixture's
`EPSILON * scale`: `abs(result - oracle) / (EPSILON * scale)`.
They are not relative errors or ULP counts; the pass threshold is the fixture factor `k`
(32 to 256, depending on the function). Struct results include all fields.

| Function | What it gives | Stated range (short form) | Largest O error f64 | Largest O error f32 |
|---|---|---|---|---|
| `closest_approach` | Time, miss distance and relative speed at closest approach on straight lines | Finite states; unequal velocities; fixtures include a 1e-3 miss at 1e4 | 3.360e-01 | 3.591e-01 |
| `encounter_frame` | Encounter frame of two states on straight lines | Finite states; unequal velocities; zero miss supported | 4.766e-01 | 5.060e-01 |
| `encounter_plane` | Miss point and combined position covariance in the encounter plane | Finite states and Cov3; nonnegative diagonals and 2 x 2 minors; unequal velocities | 5.579e-01 | 2.515e-01 |
| `principal_2d` | Principal axes of a 2 x 2 covariance | Finite entries; nonnegative diagonals; sxy^2 <= sxx syy; singular matrices allowed | 4.578e-01 | 2.339e-01 |
| `mahalanobis_2d` | Mahalanobis distance of the miss point | Valid encounter; positive determinant; fixtures to 30 deviations | 2.889e-01 | 1.636e-01 |
| `pc_small_radius` | Small-radius probability of collision | Valid encounter; finite r > 0; thin-ellipse fixtures | 1.519e-01 | 1.158e-01 |
| `normal_interval` | Standard normal mass in [lo, hi], stable in tails and short intervals | Non-NaN bounds; hi >= lo; infinite bounds allowed; fixtures to 40 | 7.193e-01 | 3.787e-01 |
| `normal_centred` | Standard normal mass by centre and half width, stable in tails and short intervals | Finite centre and half >= 0; fixtures include a half width of 8.6e-5 | 6.420e-01 | 8.101e-01 |
| `pc_foster` | Two-dimensional Pc by Foster numerical integration over the hard-body disk | Valid encounter; finite r > 0; NoConvergence after 2^10 panels per piece; fixtures P = 1e-200 to 1, r = 1e-4 to 1e4 deviations | 5.755e-01 | 3.409e-01 |
| `pc_chan` | Pc by the Chan series of the equal-area isotropic model, summed to convergence | Valid encounter; finite r > 0; NoConvergence after 2^20 terms; Foster encounter fixtures | 3.950e-01 | 4.653e-01 |
| `pc_equal_area_square` | Pc over the equal-area square on the principal axes, a product of two normal masses | Valid encounter; finite r > 0; Foster encounter fixtures | 5.486e-01 | 2.807e-01 |
| `pc_max_small_radius` | Largest small-radius Pc over covariance scale k, and the maximizing k | Valid encounter; finite r > 0; NoValue at d = 0; Foster encounter fixtures | 3.771e-01 | 2.734e-01 |
| `apsis_gap` | Radial gap of two elliptic orbits (apsis filter) | Finite a > 0 and e in [0, 1); LEO, GPS, GEO and near-equal-shell fixtures | 3.390e-01 | 2.905e-01 |
| `encounter_duration` | Time a straight relative path stays inside a screening sphere | Finite miss >= 0; finite speed > 0 and d > 0; grazing-path fixtures | 0.000e+00 | 1.343e-01 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
