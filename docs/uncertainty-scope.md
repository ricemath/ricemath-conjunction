# Scope of uncertain numbers

This page lists each public function of the crate. It tells which function can take a number with an
uncertainty, which can not, and the places in each function where the result changes its form.
The page is made by `python3 -I tools/oracle/uncertainty_scope.py`. Do not edit it by hand.

## Rule

- In scope: a function that takes real numbers (`f64` or `f32`) and returns a number or a small record of
  numbers.
- Not in scope: exact and integer functions, functions that take arrays or callbacks, batch and SIMD
  functions, and helpers. The reason is in the table.
- A seam is a place where the formula, a table row, a clamp or a regime changes. At a seam, the step is the
  change of the value across the seam. The slopes are the derivatives on both sides.
- The result is `corner` when the step is at most 1 % of the std_dev that the caller can expect, and `jump`
  when it is larger. The std_dev is stated for each row.

## Table of the public functions

| function | scope | limits of the input, or the reason |
| --- | --- | --- |
| `pc_max_small_radius` | in scope | as mahalanobis_2d; r > 0; miss distance > 0 (zero gives NoValue) |
| `pc_orientation_bounds` | in scope | as pc_max_small_radius |
| `pc_max_major_axis` | in scope | as pc_max_small_radius; miss distance rho > 0 |
| `pc_max_orientation_scale` | in scope | as pc_max_small_radius; miss distance rho > 0 |
| `pc_small_radius_scaled` | in scope | as pc_small_radius; scale k > 0 |
| `pc_dilution_scales` | in scope | as pc_small_radius; 0 < threshold <= pc_max_small_radius (above it: NoValue) |
| `pc_max_small_radius_u` | not in scope | already accepts measured inputs |
| `pc_max_small_radius_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `pc_orientation_bounds_u` | not in scope | already accepts measured inputs |
| `pc_orientation_bounds_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `pc_max_major_axis_u` | not in scope | already accepts measured inputs |
| `pc_max_major_axis_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `pc_max_orientation_scale_u` | not in scope | already accepts measured inputs |
| `pc_max_orientation_scale_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `pc_small_radius_scaled_u` | not in scope | already accepts measured inputs |
| `pc_small_radius_scaled_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `pc_dilution_scales_u` | not in scope | already accepts measured inputs |
| `pc_dilution_scales_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `closest_approach` | in scope | has Rust _u and _propagate forms in src/uncertain_geometry.rs and C forms in capi/include/ricemath_conjunction_uncertain.h; finite states; relative speed > 0 (zero gives NoValue) |
| `encounter_frame` | in scope | has Rust _u and _propagate forms in src/uncertain_geometry.rs and C forms in capi/include/ricemath_conjunction_uncertain.h; finite states; relative speed > 0; any miss (zero miss uses a fallback axis) |
| `rtn_frame` | in scope | has Rust _u and _propagate forms in src/uncertain_geometry.rs and C forms in capi/include/ricemath_conjunction_uncertain.h; finite state; r and v not parallel |
| `cov_rtn_to_inertial` | in scope | has Rust _u and _propagate forms in src/uncertain_geometry.rs and C forms in capi/include/ricemath_conjunction_uncertain.h; finite state; finite covariance |
| `cov_inertial_to_rtn` | in scope | has Rust _u and _propagate forms in src/uncertain_geometry.rs and C forms in capi/include/ricemath_conjunction_uncertain.h; finite state; finite covariance |
| `encounter_plane_rtn` | in scope | has Rust _u and _propagate forms in src/uncertain_geometry.rs and C forms in capi/include/ricemath_conjunction_uncertain.h; finite states; finite covariances in RTN |
| `relative_state_rtn` | in scope | has Rust _u and _propagate forms in src/uncertain_geometry.rs and C forms in capi/include/ricemath_conjunction_uncertain.h; finite states; r and v of object 1 not parallel |
| `miss_vector_rtn` | in scope | has Rust _u and _propagate forms in src/uncertain_geometry.rs and C forms in capi/include/ricemath_conjunction_uncertain.h; finite states; r and v of object 1 not parallel |
| `batch_kernel` | not in scope | helper: returns the kernel name, no real input |
| `batch_force_scalar` | not in scope | helper: switches the batch kernel, no real input |
| `apsis_gap_batch` | not in scope | batch function (arrays in, array out) |
| `encounter_duration_batch` | not in scope | batch function (arrays in, array out) |
| `pc_chan` | in scope | as mahalanobis_2d; r > 0 |
| `pc_chan_u` | not in scope | already accepts measured inputs |
| `pc_chan_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `mahalanobis_3d` | not in scope | the slope needs the derivative of the Cholesky factor of C, which has no finite value near a singular C; the caller can apply the first-order rule to the plain result |
| `mahalanobis_3d_combined` | not in scope | as mahalanobis_3d |
| `mahalanobis_3d_batch` | not in scope | batch function (arrays in, array out) |
| `mahalanobis_3d_tail` | in scope | has Rust mahalanobis_3d_tail_u in src/uncertain.rs; finite d >= 0; analytic first-order slope -sqrt(2/pi) d^2 exp(-d^2/2) |
| `encounter_plane` | in scope | has Rust _u and _propagate forms in src/uncertain_geometry.rs and C forms in capi/include/ricemath_conjunction_uncertain.h; finite states; finite covariances; positive combined covariance in the plane |
| `pc_foster` | in scope | as mahalanobis_2d; r > 0; minor standard deviation > 0 |
| `pc_foster_u` | not in scope | already accepts measured inputs |
| `pc_foster_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `principal_2d` | in scope | sxx >= 0, syy >= 0, sxy finite, sxy^2 <= sxx syy |
| `mahalanobis_2d` | in scope | has Rust _u and _propagate forms in src/uncertain_geometry.rs and C forms in capi/include/ricemath_conjunction_uncertain.h; finite fields; sxx > 0, szz > 0, sxx szz - sxz^2 > 0 |
| `pc_small_radius` | in scope | as mahalanobis_2d; r > 0; not clamped to 1 (the estimate can exceed 1 when r is not small) |
| `pc_small_radius_u` | not in scope | already accepts measured inputs |
| `pc_small_radius_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `principal_2d_u` | not in scope | already accepts measured inputs |
| `principal_2d_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `pc_monte_carlo` | not in scope | takes an array of random normals and a 6x6 covariance array (array input) |
| `normal_interval` | in scope | lo <= hi, no NaN; infinite ends allowed |
| `normal_centred` | in scope | centre finite or not NaN; half >= 0 |
| `normal_upper_tail` | in scope | x not NaN |
| `normal_upper_quantile` | in scope | 0 < q < 1 |
| `normal_quantile` | in scope | 0 < p < 1 |
| `normal_interval_u` | not in scope | already accepts measured inputs |
| `normal_interval_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `normal_centred_u` | not in scope | already accepts measured inputs |
| `normal_centred_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `normal_upper_tail_u` | not in scope | already accepts measured inputs |
| `normal_upper_tail_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `normal_upper_quantile_u` | not in scope | already accepts measured inputs |
| `normal_upper_quantile_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `normal_quantile_u` | not in scope | already accepts measured inputs |
| `normal_quantile_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `apsis_gap` | in scope | a > 0 and 0 <= e < 1 for both orbits |
| `encounter_duration` | in scope | miss >= 0, speed > 0, d > 0 |
| `ellipsoid_entry_exit` | in scope | has Rust _u and _propagate forms in src/uncertain_geometry.rs and C forms in capi/include/ricemath_conjunction_uncertain.h; finite dr, dv; axes > 0; relative velocity not zero; a miss gives NoValue |
| `ellipsoid_duration` | in scope | has Rust _u and _propagate forms in src/uncertain_geometry.rs and C forms in capi/include/ricemath_conjunction_uncertain.h; finite dr, dv; axes > 0; relative velocity not zero; a miss gives 0 |
| `apsis_gap_u` | not in scope | already accepts measured inputs |
| `apsis_gap_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `encounter_duration_u` | not in scope | already accepts measured inputs |
| `encounter_duration_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `pc_equal_area_square` | in scope | as mahalanobis_2d; r > 0; minor standard deviation > 0 |
| `pc_equal_area_square_u` | not in scope | already accepts measured inputs |
| `pc_equal_area_square_propagate` | not in scope | already propagates arrays of uncertain inputs |
| `mahalanobis_3d_tail_u` | not in scope | already accepts measured inputs |

## Seams of the functions in scope

Numbers are calculated with mpmath at 50 digits from the mathematical definition. The step is the value
on the right minus the value on the left, with a probe of 1e-40. The slopes use a probe of 1e-20.

| function | seam | source | step | slope left | slope right | result | typical std_dev | note |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `apsis_gap` | q1 = q2 (a2 varied) | src/screen.rs:99-104 | 7.5e-41 | 0.0 | 0.75 | corner | a std_dev of 0.01 (length unit of a) |  |
| `apsis_gap` | apo1 = apo2 (a2 varied) | src/screen.rs:99-104 | 8.5e-41 | -0.1 | 0.95 | corner | a std_dev of 0.01 (length unit of a) |  |
| `encounter_duration` | miss = d (left slope at d - 1e-12) | src/screen.rs:151 | -3.77124e-21 | -156210.0 | 0.0 | corner | a miss std_dev of 0.1 (the slope is unbounded at the seam) | no finite miss/radius slope at the tangent; exact inputs give zero uncertainty; interior points near the tangent give near_limit |
| `normal_interval / normal_centred` | half width h = 1/8 (series to erf) | src/normal.rs:54-63 | 1.58335e-40 | 0.791675 | 0.791675 | corner | any std_dev (the value is continuous) | two formulas for one value; no change of the true function |
| `normal_interval / normal_centred` | |c| h = 1 (series to erf), c = 8, h = 1/8 | src/normal.rs:54 | 0.0 | 1.54708e-14 | 1.54708e-14 | corner | any std_dev (the value is continuous) | two formulas for one value |
| `pc_chan` | Mahalanobis distance d = 0 (x = 0) | src/chan.rs:92 | -3.03265e-41 | -1.51633e-11 | -1.51633e-11 | corner | a Pc std_dev of 1e-3 of the value | slope in d, not in x |
| `principal_2d` | sxx = syy with sxy = 0: the angle (rad) | src/gauss2.rs:96-100 | 1.5708 | 0.0 | 1.0 | jump | an angle std_dev of 0.01 rad | slopes are those of var_major; var_major itself has a corner |

Functions of the table with no row above have one formula over their whole input limits. Their seams
are the limits of the input: a bound that returns an error (for example a zero relative speed in
`closest_approach`, a zero miss distance in `pc_max_small_radius`, or a threshold above the maximum in
`pc_dilution_scales`) is a pole or an end of the domain, and a caller with an uncertainty must keep the
whole interval of the input inside the limits.

Other places to know:

- `pc_foster` and `pc_chan` clamp the result with `min(1)` (`src/foster.rs:316`, `src/chan.rs:112`). The
  true Pc is at most 1, so the clamp changes the value only by rounding: step 0, `corner`.
- `pc_small_radius` is not clamped and can exceed 1 when `r` is not small.
- `closest_approach` and `encounter_frame`: when the miss vector is zero the code takes a fallback axis
  (`src/approach.rs:41-48`). The miss is continuous there (a cone, slopes -1 and +1, a `corner`), but the
  unit vector `x` of the frame jumps (a `jump` of 2 in its norm).
