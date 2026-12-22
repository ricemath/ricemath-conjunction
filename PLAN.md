# PLAN: ricemath-conjunction

Status 2026-12-01: all rows of release 0.1 are done. Release 0.1.0 is ready for the owner;
the owner does the first publish. Nothing is published and `publish = false` remains in place.
Plan source: the owner's `ricemathplan` directory
(domains/astro-astronomy-astrodynamics.md row ASTRO-6; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Scope of release 0.1

Conjunction geometry and the probability of collision on states and covariances that the caller gives, for
`f32` and `f64`:

- Geometry (the seed): the closest approach of two states on straight lines (time, miss distance, relative
  speed) and the encounter frame.
- The encounter plane: the miss point and the combined position covariance of the two objects in the plane
  normal to the relative velocity.
- The bivariate normal on the encounter plane (the seed): the principal axes of a 2 x 2 covariance, the
  Mahalanobis distance of the miss point, the small-radius probability of collision, and the normal mass of
  an interval (by the bounds and by the centre and the half width).
- The two-dimensional probability of collision (Pc) of a hard-body disk: Foster numerical integration, the
  Chan series, and the equal-area square.
- The maximum small-radius Pc over a scale factor of the covariance (after Alfano), and the scale factor.
- Two screening filters: the radial gap of two orbits (apsis filter) and the time that a straight relative
  path stays inside a screening sphere.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate; dependency `libm` only, no dev-dependency; lint
standard v1 (`tools/lint/`, section "Lint standard v1" of `AGENTS.md`).

Adjustments to the plan row ASTRO-6 (2026-12-01, the seed's recommendation; the owner may change them):

1. No TLE or SGP4 propagation and no search for the time of closest approach along orbits: the inputs are
   states and covariances at the encounter, and the relative motion is linear over the encounter (the
   short-encounter model). Propagation is a later crate.
2. The probability is the two-dimensional short-encounter Pc. No three-dimensional or long-encounter Pc, no
   Monte Carlo was outside release 0.1; the owner authorized caller-draw Rust sampling on 2026-12-22.
3. Chan: the series of the equal-area isotropic model, summed to convergence (not a fixed number of terms).
4. Alfano: the closed maximum of the small-radius Pc over a scale factor `k` of the covariance (`C -> k^2 C`).
   Other "maximum Pc" variants (over the shape or the orientation of the covariance) are later.
5. Added to the plan row: the equal-area square Pc (a product of two normal masses, a cheap check of the disk
   value) and the two screening filters (apsis gap, encounter duration).

Why this crate is worth it next to the existing conjunction tools (plan note "check overlap with existing
tools"; no other tool was read or compared): it is `no_std` Rust with no allocation, for embedded and wasm
use; it gives `f32` and `f64` with the same bits on every platform (`libm`); every function has fixtures with
a condition-scaled bound from two independent mpmath routes plus numpy or scipy; it is one core for later
Python, C and wasm bindings; and its provenance is clean (written new from the relations, no code read).

Later, not in 0.1: propagation (TLE/SGP4 or numerical), the search for the time of closest approach, the
three-dimensional and long-encounter Pc, the maximum Pc over the covariance shape, the Python
package (its own repository), other languages, a comparison with another conjunction tool or with
published test cases, the platform matrix of the owner decision of 2026-11-28.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float` (`src/float.rs`), implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `E`, `FRAC_1_SQRT_2`, `FRAC_2_SQRT_PI`, `NAN`, `EPSILON`, `MAX`, `MIN_POSITIVE`, ...), `From<u16>` for small integers, `to_f64`, and the operations the functions need, with `erf`, `erfc` and `ln_gamma`. All transcendental operations go through `libm`. |
| C2 | Units: the crate is unit-neutral. All lengths in one unit `L`, all times in one unit `t`; speeds in `L / t`, variances in `L^2`, angles in radians. A probability has no unit. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`, `NoConvergence { reason }`. Inputs are checked first, in the order of the arguments (each stub doc lists its rules); the name is the argument or field name (`"s1"`, `"c2"`, `"sxz"`, `"r"`). `NoValue`: the inputs are valid but no value exists (a zero relative velocity, a zero Mahalanobis distance for the maximum Pc, a result above the largest value of the type). `NoConvergence`: the step limit of a quadrature or a series. Helpers: `crate::error::{invalid, no_value, check_finite, check_positive, check_non_negative, check_state, check_encounter, value}`. |
| C4 | Free functions in one public module per row (`approach`, `gauss2`, `normal` in the seed; `encounter`, `foster`, `chan`, `alfano`, `square`, `screen`). Every function name is unique in the crate, so the crate root can re-export all of them. The seed re-exports its own functions; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |
| C5 | Types (`src/types.rs`, plain `Copy` structs with public fields): `State { r, v }`, `Cov3 { xx, xy, xz, yy, yz, zz }`, `Approach { t, miss, speed }`, `Frame { x, y, z }`, `Encounter { xm, zm, sxx, sxz, szz }`, `Principal2 { var_major, var_minor, angle }`, `PcMax { pc, k }`. An `Encounter` is valid when `xm`, `zm`, `sxz` are finite, `sxx`, `szz` are greater than 0 and `sxx szz - sxz^2 > 0` (`check_encounter`). |
| C6 | The encounter frame: `y` along the relative velocity `dv = v2 - v1`, `z` along `dr x y` (normal to the plane of the relative path), `x = y x z` (along the miss vector), with `dr = r2 - r1`. When the miss vector is zero: `k` is the index of the smallest `|y_k|` (the first on ties), `x = normalize(e_k - y_k y)`, `z = x x y`. The miss point is `(miss, 0)` in the plane of `x` and `z`. |
| C7 | `vector` (`sub`, `scale`, `div`, `dot`, `cross`, `norm`): the operation order is fixed (no fused multiply-add), `norm` scales by the largest part (no overflow). |
| C8 | Stable forms (seed): the minor eigenvalue of a 2 x 2 covariance as `det / var_major` (the textbook `m - d` cancels for a thin ellipse); the angle in `(-pi/2, pi/2]`, 0 or `pi/2` when `sxy = 0`; the Mahalanobis distance by the Cholesky form `hypot(xm / sqrt(sxx), (zm - sxz xm / sxx) / sqrt(det / sxx))`; the normal mass of an interval by a midpoint Hermite series for a short interval and an `erfc` difference on one side of 0 (the textbook `erf` difference cancels in the tails and for a short interval). |
| C9 | Encounter plane (row `ENCOUNTER-PLANE`): the frame of C6, `C = C1 + C2`, `sxx = x^T C x`, `sxz = x^T C z`, `szz = z^T C z`, `xm = miss`, `zm = 0`. |
| C10 | Foster (row `FOSTER-PC`): the principal axes (C8), the miss point on them, the 1-D integral over `t` in `[-pi/2, pi/2]` (`p = r sin t`, chord half `h = r cos t`) of the density of `p` times the normal mass of the chord (`normal_centred`); composite 20-point Gauss-Legendre (nodes computed at run time) with break points at the density peak and the chord edges, panels doubled to `sqrt(EPSILON)` agreement, at most `2^10` panels, then `NoConvergence`. |
| C11 | Chan (row `CHAN-PC`): `u = r^2 / sqrt(det)`, `v = d^2`; `P = sum_m exp(-v/2) (v/2)^m / m! * P(m + 1, u/2)` with the regularized lower incomplete gamma `P`; summed until the terms are below `EPSILON` of the sum past the peak of the weights; at most `2^20` terms. |
| C12 | Alfano maximum (row `ALFANO-MAX-PC`): with the covariance `k^2 C` the small-radius Pc is `r^2 / (2 k^2 sqrt(det)) exp(-d^2 / (2 k^2))`; its maximum is at `k = d / sqrt 2`: `pc = r^2 / (e d^2 sqrt(det))`. `d = 0`: `NoValue`. |
| C13 | Equal-area square (row `EQUAL-AREA-SQUARE-PC`): the square of side `r sqrt(pi)` (the area of the disk) on the principal axes; `P` is the product of two `normal_centred` masses. |
| C14 | Screening filters (row `SCREENING-FILTERS`): `apsis_gap = max(q1, q2) - min(Q1, Q2)` with `q = a (1 - e)`, `Q = a (1 + e)`; `encounter_duration = 2 sqrt((d - miss)(d + miss)) / speed`, 0 when `miss >= d`. |

Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`),
`scale = |o| + sum_i |a_i do/da_i|` (the condition of the result for a relative rounding of each input;
central differences of route O at 40 digits). `k` is 32 for closed forms (`closest_approach`, `principal_2d`,
`normal_interval`, `normal_centred`, the screening filters), 64 for compound forms (`encounter_frame`,
`mahalanobis_2d`, `pc_small_radius`, `pc_max_small_radius`), 128 for `encounter_plane`, `pc_chan` and
`pc_equal_area_square`, 256 for `pc_foster`. A scale-0 row must give `o` exactly.

Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 14 functions, columns
`function variant args error o scale k x`. `args` is one column with the inputs separated by one space
(`encounter_plane` has 24 inputs). The variant is `-` for a scalar result and the field name for a struct
result (`x_x x_y x_z y_x ...` for a frame). The f32 file has its own rounded inputs (a value that rounds to an
invalid input becomes an error row). Input error rows for every argument. A case is left out when a result
is below `1e-290` (f64) or `1e-30` (f32), an angle is within `1e-6` of `+-pi/2`, or a scale is above the
largest value of the type.

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from the
relations of linear relative motion and of the bivariate normal distribution. Each spec cites the sources
that the plan names (Foster for the numerical integration, Chan for the series, Alfano for the maximum Pc;
Vallado for the frames) with `read: none` and no locator. No code of another conjunction tool was read or
copied (`PROVENANCE.md`). mpmath, numpy and scipy were called for values only; their source was not read.

| Route | What | Where |
|---|---|---|
| O | The defining relations in mpmath at 60 digits: the projection and the cross-product frame, the closed 2 x 2 forms, the erf and erfc forms, `mpmath.quad` on the principal axes with break points (Foster), the series with `mpmath.gammainc` (Chan), the closed maximum (Alfano), the erfc product (square) | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: `mpmath.findroot` of the derivative of the squared distance, the Gram-Schmidt frame, `mpmath.eigsy`, the 2 x 3 projection `P C P^T`, `mpmath.quad` of the density, the conditional normal of `z` given `x` on the input axes (Foster), `mpmath.quad` of the Rice density (Chan), the root of `d ln P / d ln k` (Alfano), the conic radius and `mpmath.polyroots` (filters). The generator stops when O and S differ by more than `1e-30` of the scale (`1e-25` for the quadratures) | the generator only |
| X | numpy and scipy in float64 of the textbook forms (`numpy.linalg.eigvalsh`, `scipy.special.ndtr`, `scipy.integrate.quad`, `scipy.stats.ncx2.cdf`): a coarse check (an `x` farther than `1e-6` scale from `o` is dropped) | the `x` column |
| P | Properties: an orthonormal right-handed frame, shift and swap invariance, the minimum of the separation, trace and determinant of the eigenvalues, scaling of `d` and of the Pc, mirror symmetry and additivity of the normal mass, limits (small `r`, zero miss), f32 against f64 | `tests/common/`, the test files |

Hard cases in the fixtures: a miss of `1e-3` at `1e4`; a near-parallel path (`1e-12`); a zero miss vector
(the frame rule C6); a thin covariance `(1, 1e-11, 1e-20)` and `sxy^2` near `sxx syy`; a correlation of
`0.999`; normal tails to 40 and intervals of length `1e-10`; a half width `8.6e-5` at the centre `-2.14`
(the side of a small square); Pc from `1e-200` to 1, `r` from `1e-4` to `1e4` deviations; a path that only
touches the screening sphere (`miss = 1 - 2^-30`).

Where the bound rejects a textbook form: the minor eigenvalue `m - d` of a thin covariance and the `erf`
difference of a tail or a short interval (`tests/replay_guard.rs` holds both), and the normal mass of a
short side as the difference of two near bounds (a float mirror of the square Pc with `normal_interval` on
the bounds was 936 units of the `k = 128` bound off on the row `2 1 1 0.2 0.5 1e-4`; with `normal_centred`
it was 0.6 units; this is why the rows call `normal_centred`).

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `tools/` or `tests/common/`. The tolerances are set
from the condition of the problem, not from the code of the row. If a row cannot meet a tolerance with a
correct method, the author does not change the fixture and writes in the commit message: the function, the
fixture rows (variant, arguments), the largest measured error in units of the fixture bound, and the method
used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `approach`, `gauss2`, `normal`, `vector`, oracle, fixtures, stubs, specs, gate, lint standard v1 | - |
| ENCOUNTER-PLANE | `encounter`: 1 function | - |
| FOSTER-PC | `foster`: 1 function | - |
| CHAN-PC | `chan`: 1 function | - |
| ALFANO-MAX-PC | `alfano`: 1 function | - |
| EQUAL-AREA-SQUARE-PC | `square`: 1 function | - |
| SCREENING-FILTERS | `screen`: 2 functions | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all six rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: 17 functions in f64 and f32, error details, generated header, C smoke test, fixture replay, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | Private WebAssembly module, JavaScript wrapper, types check, fixture replay with native bits, docs/wasm.md and gate-checked Node example | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Unpublished ctypes package, 30 functions in f64 and f32, fixture and thread replay, docs/python.md and gate-checked Python example | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file (disjoint
files), so the six function rows run in parallel without conflicts. A row may call the seed modules; no
function row calls the module of another function row.

## Not measured or not done in the seed

- The tolerance factors `k` of Foster, Chan and the square were measured with a float64 Python mirror of
  the stub methods on the f64 rows (largest: Foster 23 units of `eps scale`, Chan 0.4, square 0.6; bounds
  256, 128, 128). The other factors are set by the kind of function, not measured by a mirror. No f32
  mirror was run.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed functions
  meet theirs, and `tests/replay_guard.rs` proves that broken values fail.
- No comparison with another conjunction tool or published test cases (none read, nothing downloaded).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.

## Caller-draw Monte Carlo (owner authorization 2026-12-22)

CONJ-MONTE-CARLO-RS adds `monte_carlo::pc_monte_carlo` and `monte_carlo::MonteCarlo`.
The caller supplies a relative state, its full 6 by 6 covariance and six standard normal
values per sample. The relative path is straight over all real time. The result contains
hits, sample count, probability and a conservative binomial confidence interval.
The module derives its formulas without external source text. Independent references
live in `tests/data/monte_carlo.tsv`, generated by `tools/oracle/gen_monte_carlo.py`;
seed reference files remain unchanged. Other-language bindings and curved paths are later work.
