# pyrmathconjunction

This package calculates the geometry and the collision probability (Pc) of a spacecraft conjunction.
It is for engineers and scientists who write Python and screen satellite conjunctions.
It uses Foster numerical integration, the Chan series and the small-radius maximum after Alfano.
You supply the states and the covariances.
The package does not propagate orbits.

## Install

```sh
pip install pyrmathconjunction
```

- Python: version 3.11 or later (CPython).
- Wheels: Linux x86_64 and aarch64 (manylinux), macOS x86_64 and arm64, and Windows AMD64.
- A wheel has no runtime dependency.

For more, read the [install guide](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/python-notes.md).

To build from source, read the [install instructions](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/python.md#install).

## Example

This example uses kilometres and seconds. The covariances are in square kilometres.
The hard-body radius is 0.3 km.

```python
import pyrmathconjunction as rc

first = rc.State((7000, 0, 0), (0, 7.5, 0))
second = rc.State((7000.1, 0.5, -0.2), (0, -7.4, 0.3))
covariance = rc.Cov3(1, 0, 0, 1, 0, 1)

approach = rc.closest_approach(first, second)
plane = rc.encounter_plane(first, second, covariance, covariance)

print(f"time of closest approach: {approach.t:.6g} s")
print(f"miss distance: {approach.miss:.6g} km")
print(f"collision probability: {rc.pc_foster(plane, 0.3):.6g}")
```

Output:

```text
time of closest approach: 0.0338136 s
miss distance: 0.214616 km
collision probability: 0.0219969
```

## What you can calculate

Lengths use one unit L and times use one unit t.
Velocities use L/t and covariances use L².
Angles are in radians. Probabilities have no unit.
Each function below uses `f64`. Add the suffix `_f32` to the name to use `f32`.

- Closest approach and frames: `closest_approach` (time, miss, speed), `encounter_frame` (encounter axes),
  `rtn_frame` (radial, transverse, normal axes).
- Relative motion in RTN: `relative_state_rtn` (position and velocity), `miss_vector_rtn` (miss vector).
- Covariance: `cov_rtn_to_inertial` and `cov_inertial_to_rtn` (rotations),
  `principal_2d` (principal axes), `mahalanobis_2d` (distance in standard deviations).
- Encounter plane: `encounter_plane` (inertial covariances), `encounter_plane_rtn` (RTN covariances).
- Collision probability: `pc_foster` (disk integral), `pc_chan` (series),
  `pc_equal_area_square` (equal-area square), `pc_small_radius` (small-radius approximation),
  `pc_small_radius_scaled` (with scaled covariance).
- Covariance uncertainty: `pc_max_small_radius` (maximum over scale), `pc_orientation_bounds`
  (limits over rotation), `pc_max_major_axis` (maximum over the major axis),
  `pc_max_orientation_scale` (maximum over rotation and scale),
  `pc_dilution_scales` (scales at a threshold).
- Normal distribution: `normal_interval` (mass between bounds), `normal_centred` (mass about a centre),
  `normal_upper_tail` (upper tail), `normal_quantile` and `normal_upper_quantile` (quantiles).
- Screening and duration: `apsis_gap` (radial gap of two orbits), `encounter_duration`
  (time in a sphere), `ellipsoid_duration` (time in an ellipsoid),
  `ellipsoid_entry_exit` (entry and exit times).

The small-radius Pc and its maximum are approximations.
Outside the small-radius regime they can be more than one.

## Errors and number types

A failed calculation raises a subclass of `ConjunctionError`.

- `InvalidInputError` (also `ValueError`): an input is not valid. The field `name` identifies the input.
- `NoValueError` (also `ArithmeticError`): the inputs are valid, but there is no finite result.
- `NoConvergenceError` (also `ArithmeticError`): a calculation reached its iteration limit.
- `NullPointerError` (also `ValueError`), `PanicError` and `UnknownError` (also `RuntimeError`):
  faults in the native layer.

`LibraryNotFoundError` (also `OSError`) tells you that the shared library is missing.
It is not a subclass of `ConjunctionError`.
A wrong argument can also raise a Python error such as `TypeError`.

You can pass `int` or `float` values.
You can pass the package dataclasses or sequences with the same layout.
The `_f32` functions round the inputs to single precision.
All results are Python floats or frozen dataclasses.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/validation-report.json)
covers 14 functions of the Rust core, not all functions of this package.
It has 757 `f64` rows and 743 `f32` rows.
The reference values come from mpmath at 60 digits, with numpy and scipy cross-checks where recorded.
The value `worst` is the absolute error divided by `EPSILON * scale`.
It is not a relative error and not an ULP count.
The report does not give an error bound for every input.
It does not compare the results with another conjunction tool.

## Rust core

The package calls the Rust crate [`ricemath-conjunction`](https://crates.io/crates/ricemath-conjunction).
For the full API, read the [Python guide](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/python.md).

## Licence

`MIT OR Apache-2.0`
