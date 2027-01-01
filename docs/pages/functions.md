# ricemath-conjunction

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conjunction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conjunction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conjunction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conjunction/blob/main/vb/README.md)

## In plain words

This library tells you how likely it is that two objects in space hit each other. You give it where each object is, how fast it moves and how unsure you are about its position.

**What you can do with it:**

- Find when two objects pass closest and how close they get: [closest_approach](#closest_approach).
- Look at the pass from the side, in the flat "encounter plane": [encounter_frame](#encounter_frame) and [encounter_plane](#encounter_plane).
- Work out the chance of a hit, the <abbr title="Pc: the probability of collision, a number from 0 (no chance) to 1 (sure hit)">Pc</abbr>: [pc_foster](#pc_foster) (most exact), [pc_chan](#pc_chan), [pc_equal_area_square](#pc_equal_area_square) and [pc_small_radius](#pc_small_radius) (fast).
- Find the worst case when you do not trust the size of the uncertainty: [pc_max_small_radius](#pc_max_small_radius).
- Give a function numbers with a standard deviation: the 30 functions that the C library propagates have a measured form in Fortran and in MATLAB and Octave. See the page of each language.
- Say how big a miss is in units of the uncertainty: [mahalanobis_2d](#mahalanobis_2d). Find the shape of the uncertainty: [principal_2d](#principal_2d).
- Drop pairs that can never meet, before you do more work: [apsis_gap](#apsis_gap) and [encounter_duration](#encounter_duration). Do many pairs in one call: [apsis_gap_batch](#apsis_gap_batch) and [encounter_duration_batch](#encounter_duration_batch).
- Check an answer by counting hits in sampled passes: [pc_monte_carlo](#pc_monte_carlo).
- Find how much of a bell curve lies in a range: [normal_interval](#normal_interval) and [normal_centred](#normal_centred).

**Who uses it:**

- Satellite operators. They decide if a satellite must move away from another object.
- Flight safety engineers. They check how likely a rocket stage or a piece of debris is to hit a satellite.
- Space-traffic analysts. They screen many pairs of objects and keep only the pairs that need a closer look.
- Students and researchers. They compare the methods for the chance of a hit on the same input.

**Main topics:**

- [Collision avoidance of spacecraft](https://en.wikipedia.org/wiki/Collision_avoidance_%28spacecraft%29): the job of finding out if two objects in orbit come too close, and of acting on it. A close pass of two objects is a "conjunction".
- [Covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix): a table of numbers that says how uncertain a position is, and in which direction.
- [Normal distribution](https://en.wikipedia.org/wiki/Normal_distribution): the bell curve. The library treats the position error as a bell curve in two dimensions.
- [Mahalanobis distance](https://en.wikipedia.org/wiki/Mahalanobis_distance): a distance that is counted in units of the uncertainty.
- [Numerical integration](https://en.wikipedia.org/wiki/Numerical_integration): adding up a quantity over a region by many small steps. [Gauss-Legendre quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature) does this for the exact chance of a hit.
- [Orbital eccentricity](https://en.wikipedia.org/wiki/Orbital_eccentricity) and [apsides](https://en.wikipedia.org/wiki/Apsis): the shape of an orbit, and its lowest and highest points. They drive the quick screening filters.
- [Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method): estimate a chance by counting hits in many sampled cases.

**A small example.** Object 1 is at rest at the origin. Object 2 starts at `(10, 3, 0)` and moves with the velocity `(-2, 0, 0)`.

```rust
use ricemath_conjunction::{State, closest_approach};
let s1 = State { r: [0.0_f64, 0.0, 0.0], v: [0.0, 0.0, 0.0] };
let s2 = State { r: [10.0, 3.0, 0.0], v: [-2.0, 0.0, 0.0] };
let a = closest_approach(s1, s2).unwrap();
assert_eq!((a.t, a.miss, a.speed), (5.0, 3.0, 2.0));
```

Object 2 comes closest after 5 time units. It misses object 1 by 3 length units. It moves at speed 2 as seen from object 1.

Next, say that the miss point is 3 units off along the first axis of the encounter plane, where the standard deviation is 3 (variance 9), and 0 units off along the second axis, where the standard deviation is 1. [mahalanobis_2d](#mahalanobis_2d) then gives `1.0`: the miss is 1 standard deviation. For a hard-body radius of 0.1 and a miss of 0, with a standard deviation of 1 in both directions, [pc_small_radius](#pc_small_radius) gives `0.005`: a chance of 1 in 200.

![A close pass seen from object 1: object 2 moves along a straight line and passes 3 length units from object 1](../images/conjunction-close-pass.svg)

You give lengths in one unit `L` and times in one unit `t`, for example metres and seconds. The library does not propagate orbits: you supply the states and the covariances.

## Words to know

Each term links to its English Wikipedia article where one fits. The other terms have a short definition here.

- **Conjunction:** a close pass of two objects in space. See [collision avoidance](https://en.wikipedia.org/wiki/Collision_avoidance_%28spacecraft%29).
- **State:** the position and the [velocity](https://en.wikipedia.org/wiki/Velocity) (speed and direction) of one object at one time.
- **[Covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix) (covariance):** a table of numbers that tells how uncertain a position is. A big number means a big uncertainty.
- **[Variance](https://en.wikipedia.org/wiki/Variance):** the uncertainty in one direction. It is the square of the standard deviation.
- **[Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation):** the usual size of the error of a measured value. It has the unit of the value.
- **Miss distance:** the smallest distance between two objects while they pass.
- **Encounter plane:** the flat plane, at right angles to the relative velocity, in which the miss happens. See also [relative velocity](https://en.wikipedia.org/wiki/Relative_velocity).
- **Hard-body radius:** the radius of a sphere that holds both objects together. A hit means the centres come closer than this radius.
- **Pc:** the probability of collision. It is a number from 0 (no chance) to 1 (sure hit). See [probability](https://en.wikipedia.org/wiki/Probability).
- **[Mahalanobis distance](https://en.wikipedia.org/wiki/Mahalanobis_distance):** the miss distance counted in units of the uncertainty. A value of 3 means "3 standard deviations away".
- **[Eigenvalue and principal axes](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors):** the sizes and the directions of the longest and the shortest uncertainty.
- **[Eccentricity](https://en.wikipedia.org/wiki/Orbital_eccentricity):** a number from 0 (a circle) up to, but not including, 1 (a long thin ellipse). It tells how stretched an orbit is.
- **[Semi-major axis](https://en.wikipedia.org/wiki/Semi-major_and_semi-minor_axes):** half the length of the long axis of an orbit ellipse.
- **[Apsis](https://en.wikipedia.org/wiki/Apsis):** the lowest or the highest point of an orbit.
- **[Normal distribution](https://en.wikipedia.org/wiki/Normal_distribution):** the bell curve. A "standard normal" value has mean 0 and standard deviation 1.
- **[Quantile](https://en.wikipedia.org/wiki/Quantile_function):** the limit below (or above) which a random value falls with a given chance.
- **[Numerical integration](https://en.wikipedia.org/wiki/Numerical_integration) and [Gauss-Legendre quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature):** add up a quantity over a region with many weighted samples of it.
- **[Cholesky factor](https://en.wikipedia.org/wiki/Cholesky_decomposition):** a triangular matrix `L` with `C = L L^T`. It turns independent bell-curve draws into draws with covariance `C`.
- **[Confidence interval](https://en.wikipedia.org/wiki/Confidence_interval):** a range that holds the true value with a stated chance.
- **[Inertial frame](https://en.wikipedia.org/wiki/Inertial_frame_of_reference):** a set of axes that does not turn or accelerate. The states in this library use one.
- **RTN axes:** the radial (away from the centre), transverse (along the motion) and normal (across the orbit plane) axes of one object.
- **[SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data):** one CPU instruction that works on several numbers at once.
- **Units `L` and `t`:** you choose one unit of length (for example metre) and one unit of time (for example second). Use the same units in all inputs.

## How the parts fit together

![A map of the function groups: screen, project to the encounter plane, then compute the probability of collision, with a Monte Carlo check](../images/conjunction-call-map.svg)

The usual order of calls is:

1. **Screen** (optional). [apsis_gap](#apsis_gap) needs only the two orbit shapes. [closest_approach](#closest_approach) and [encounter_duration](#encounter_duration) need the two states. The batch functions ([apsis_gap_batch](#apsis_gap_batch), [encounter_duration_batch](#encounter_duration_batch)) do the same for many pairs.
2. **Project.** [encounter_plane](#encounter_plane) turns two states and two covariances into one `Encounter`. It calls [encounter_frame](#encounter_frame) and [closest_approach](#closest_approach) inside.
3. **Look at the shape** (optional). [principal_2d](#principal_2d) gives the axes of the uncertainty. [mahalanobis_2d](#mahalanobis_2d) gives the miss in standard deviations.
4. **Compute the probability.** Use [pc_foster](#pc_foster) for the most exact answer. Use [pc_chan](#pc_chan) as a second answer. Use [pc_equal_area_square](#pc_equal_area_square) or [pc_small_radius](#pc_small_radius) for a cheap answer. Use [pc_max_small_radius](#pc_max_small_radius) for the worst case over the size of the uncertainty.
5. **Check** (optional). [pc_monte_carlo](#pc_monte_carlo) counts hits in sampled passes that you supply.

The functions [normal_interval](#normal_interval) and [normal_centred](#normal_centred) serve the others: [pc_foster](#pc_foster) and [pc_equal_area_square](#pc_equal_area_square) call [normal_centred](#normal_centred) for the chance on a chord or on a side. Call them yourself when you need the chance that a normal value is in a range.

## Number types

Each plain function `name` takes `f64`. Its `name_f32` form takes `f32` and rounds the result once. Its `name_u` form takes measured numbers. Its `name_ratio` form takes integers and exact ratios. A ratio result is exact when the function has an exact formula in [the number forms list](../number-forms.tsv); otherwise it rounds each ratio once to `f64` and returns the plain result. A 64-bit integer that `f64` cannot hold is an error, never rounded.

For example, `apsis_gap(1.0_f64, 0.0, 4.0, 0.0)` returns `Ok(3.0)`; `apsis_gap_f32(1.0_f32, 0.0, 4.0, 0.0)` returns `Ok(3.0_f32)`; `apsis_gap_u` with those four values wrapped in `Measured::exact` returns value `3.0` with standard deviation `0.0`; and `apsis_gap_ratio(1_i64, 0_i64, 4_i64, 0_i64)` returns `Ok(3.0)`. The list shows the forms for every function.

## Basic types

Each function takes `f64` or `f32` numbers. Each function returns a `Result`.
On failure it gives one of three errors:

- `InvalidInput`: an input is wrong. The error names it.
- `NoValue`: the inputs are valid, but the answer is not a finite number.
- `NoConvergence`: a series or an iteration did not finish.

The input types are:

- `State`: `r` (position `[x, y, z]`, in `L`) and `v` (velocity `[vx, vy, vz]`, in `L / t`).
- `Cov3`: the 3 x 3 position covariance (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`, in `L^2`).
- `Encounter`: the miss point `xm`, `zm` (in `L`) and the covariance `sxx`, `sxz`, `szz` (in `L^2`) in the encounter plane.

## Geometry of the close pass

### closest_approach

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

**More detail:** The result is for object 2 as seen from object 1. Let `dr` be the relative position and `dv` the relative velocity, and `u = dv / |dv|`. The time is `t = -(dr . u) / |dv|` (a [dot product](https://en.wikipedia.org/wiki/Dot_product)) and the miss is the length of `dr x u` (a [cross product](https://en.wikipedia.org/wiki/Cross_product)). The model has no gravity and no curve in the paths, so use it for a short encounter. A negative `t` means the closest point lies before the common time. In the example at the top of the page, `t` is 5, the miss is 3 and the speed is 2.

**How it fits:** Call [apsis_gap](#apsis_gap) before it to drop pairs that cannot meet. Call [encounter_plane](#encounter_plane) after it to add the uncertainty, or [encounter_duration](#encounter_duration) to find how long the pass lasts.

![The example of closest_approach: object 2 flies on a straight line and passes 3 length units from object 1 after 5 time units](../images/conjunction-close-pass.svg)

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** An `Approach` with `t` (time of closest approach after the common time, in `t`; negative if the objects already move apart), `miss` (smallest distance, in `L`) and `speed` (relative speed, in `L / t`).

**It fails when:** a number in `s1` or `s2` is not finite (the error names `s1` or `s2`), or both velocities are equal, so there is no single closest time (`NoValue`).

**Method:** It treats both objects as moving on straight lines and finds the time where the distance between them is smallest.

**Sources:** none named; method in `docs/methods/approach.md#closest_approach`.

### encounter_frame

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

**More detail:** The frame is a set of three unit vectors at right angles to each other. The `y` axis points along the relative velocity. The `x` axis points along the miss vector, from object 1 to object 2 at the closest time. The `z` axis is `x` cross `y`. For the example states of `closest_approach`, `x` is `[0, 1, 0]`, `y` is `[-1, 0, 0]` and `z` is `[0, 0, 1]`. When the miss is exactly zero, the `x` axis has no direction of its own, so the function picks one by a fixed rule and always returns the same axes.

**How it fits:** [encounter_plane](#encounter_plane) calls this function, then writes the two covariances on the `x` and `z` axes. For only the time and the distance, use [closest_approach](#closest_approach).

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** A `Frame` with three unit vectors: `x` (along the miss vector), `y` (along the relative velocity) and `z` (`x` cross `y`). The plane of `x` and `z` is the encounter plane.

**It fails when:** a number in `s1` or `s2` is not finite, both velocities are equal, or a step gives a value that is not finite (`NoValue`).

**Method:** It builds the axes from the relative velocity and the relative position at the closest time.

**Sources:** none named; method in `docs/methods/approach.md#encounter_frame`.

### encounter_plane

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

**More detail:** The two objects are independent, so their covariances add: `C = c1 + c2`. The function then writes `C` on the two axes of the plane: `sxx` along the miss, `szz` at right angles to it, and `sxz` for the link between them. The miss point is `xm` (the miss distance) and `zm` (exactly 0). With a unit covariance for each object in the example of `closest_approach`, the result is `xm = 3`, `sxx = 2` and `szz = 2`. This is the input form that every `pc_` function and [mahalanobis_2d](#mahalanobis_2d) take. See also [covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix).

**How it fits:** Call [closest_approach](#closest_approach) before it if you only screen. Call a probability function after it, for example [pc_foster](#pc_foster), or [mahalanobis_2d](#mahalanobis_2d) to read the miss in standard deviations.

![The encounter plane: a hard-body disk at the origin and the uncertainty ellipse centred on the miss point](../images/conjunction-encounter-plane.svg)

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. The velocity must not equal the velocity of `s1`.
- `c1`: a `Cov3` for object 1, in `L^2`, in the frame of its state. Each part must be finite, the diagonal must be at least 0, and each 2 x 2 principal minor must be at least 0.
- `c2`: a `Cov3` for object 2, with the same rules as `c1`.

**Result:** An `Encounter`: the miss point `xm`, `zm` and the combined covariance `sxx`, `sxz`, `szz` in the encounter plane.

**It fails when:** a state or a covariance is not valid (the error names `s1`, `s2`, `c1` or `c2`), both velocities are equal, or a result is not finite (`NoValue`). A covariance of zero is accepted here, but the probability functions then reject the result.

**Method:** It adds the two covariances, projects them on the encounter plane, and reads the miss point in the axes of the encounter frame.

## Uncertainty of the position

**Sources:** none named; method in `docs/methods/encounter.md#encounter_plane`.

### principal_2d

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

**More detail:** The uncertainty in a plane is an ellipse. This function finds its two axes: `var_major` is the variance along the long axis, `var_minor` along the short axis, and `angle` is the direction of the long axis. They are the [eigenvalues and eigenvectors](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) of the 2 x 2 matrix. The code finds `var_minor` as `(sxx syy - sxy^2) / var_major`. The textbook form `sxx/2 + syy/2 - d` loses digits for a thin ellipse, and this form does not. For `sxx = 2`, `sxy = 0`, `syy = 1` the result is `2`, `1` and angle `0`.

**How it fits:** [pc_foster](#pc_foster) and [pc_equal_area_square](#pc_equal_area_square) call it to find the axes of the uncertainty. For the miss in units of this uncertainty, use [mahalanobis_2d](#mahalanobis_2d).

**Inputs:**
- `sxx`: variance along the first axis, in `L^2`. It must be finite and at least 0.
- `sxy`: covariance of the two axes, in `L^2`. It must be finite, and `sxy^2` must not be more than `sxx * syy`.
- `syy`: variance along the second axis, in `L^2`. It must be finite and at least 0.

**Result:** A `Principal2` with `var_major` (the larger eigenvalue), `var_minor` (the smaller, at least 0) and `angle` (direction of the long axis, in radians, above -pi/2 and up to pi/2).

**It fails when:** `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy^2` is more than `sxx * syy` (the error names the input), or a result is too large for the number type (`NoValue`). Zero and singular matrices are accepted.

**Method:** It solves the eigenvalue problem of the 2 x 2 matrix with a stable closed form.

**Sources:** none named; method in `docs/methods/gauss2.md#principal_2d`.

### mahalanobis_2d

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

**More detail:** The result is `sqrt(m^T C^-1 m)`, where `m = (xm, zm)` is the miss point and `C` is the covariance. It is 0 for a miss of 0. A value of 1 is the same as 1 standard deviation. The code takes the square roots in two steps (a [Cholesky](https://en.wikipedia.org/wiki/Cholesky_decomposition) form), so no terms of both signs cancel. For `xm = 3`, `zm = 4` and a unit covariance, the result is 5. It is the distance, not its square.

**How it fits:** Call it on the `Encounter` that [encounter_plane](#encounter_plane) gives. [closest_approach](#closest_approach) gives the miss in length units; this function gives it in standard deviations. [pc_chan](#pc_chan) and [pc_small_radius](#pc_small_radius) use this distance inside.

**Inputs:**
- `e`: an `Encounter` (miss point in `L`, covariance in `L^2`). All fields must be finite, `sxx` and `szz` must be greater than 0, and `sxx * szz - sxz^2` must be greater than 0.

**Result:** A number without unit: the distance in standard deviations.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant), or the result is not finite (`NoValue`).

**Method:** It computes the square root of the miss vector times the inverse covariance times the miss vector.

## Distance in three dimensions

These functions give the miss distance in standard deviations when you have two positions and their 3 x 3 covariances, with no encounter frame. They also give the chance that a normal error in three dimensions is at least that far. Use them to screen pairs before a collision-probability run. The functions are in Rust, Go (`Mahalanobis3d`, `Mahalanobis3dCombined`, `Mahalanobis3dBatch`, `Mahalanobis3dTail`) and Ada (`Mahalanobis_3D`, `Mahalanobis_3D_Combined`, `Mahalanobis_3D_Batch`, `Mahalanobis_3D_Tail`). WebAssembly and JavaScript have `mahalanobis3d`, `mahalanobis3dCombined` and `mahalanobis3dTail`; the Excel add-in has `MAHALANOBIS_3D`, `MAHALANOBIS_3D_COMBINED` and `MAHALANOBIS_3D_TAIL`. The batch form is not in those two languages: a call there passes one list of numbers and has no output slice, so call the single form in a loop. The C, Fortran, MATLAB, Python, Java, C#, R, Perl and COBOL pages list the functions under "Not in this language" until a later task adds them.

**Sources:** none named; method in `docs/methods/gauss2.md#mahalanobis_2d`.

### mahalanobis_3d

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

**More detail:** The result is `sqrt(r^T C^-1 r)` with `r = r2 - r1` and `C = c1 + c2`. The code makes a [Cholesky](https://en.wikipedia.org/wiki/Cholesky_decomposition) factor of `C` and solves a triangular system, so it forms no inverse. For `r = (3, 4, 0)` and two unit covariances, the result is `5 / sqrt(2)`. The distance in the encounter plane ([mahalanobis_2d](#mahalanobis_2d)) is never larger than this one.

**Inputs:**
- `r1`: Position of object 1, in `L`. Finite.
- `r2`: Position of object 2, in `L`. Finite.
- `c1`: Position covariance of object 1, in `L²`. Parts finite.
- `c2`: Position covariance of object 2, in `L²`. Parts finite. `c1 + c2` positive definite.

**Result:** A number of type `T`, without unit: the distance in standard deviations.

**It fails when:** a part of `r1`, `r2`, `c1` or `c2` is not finite (the name is the argument), or `c1 + c2` is not positive definite (the name is `c2`). Correct the input. the result is above the largest value of the type. Scale the inputs.

**Method:** The result is `sqrt(r^T C^-1 r)` with `r = r2 - r1` and `C = c1 + c2`.

### mahalanobis_3d_combined

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

**More detail:** It is `mahalanobis_3d` for one combined covariance `C`: `d = sqrt(r^T C^-1 r)`.

**Inputs:**
- `r`: Relative position, in `L`. Finite.
- `c`: Combined covariance, in `L²`. Parts finite. Positive definite.

**Result:** A number of type `T`, without unit: the distance in standard deviations.

**It fails when:** a part of `r` or `c` is not finite, or `c` is not positive definite (the name is `c`). the result is above the largest value of the type.

**Method:** It is `mahalanobis_3d` for one combined covariance `C`: `d = sqrt(r^T C^-1 r)`..

### mahalanobis_3d_batch

**In plain words:** Computes the three-dimensional distance in standard deviations for many pairs in one call. Use it to screen a catalogue.

**More detail:** Lane `i` has the result of `mahalanobis_3d` for `r1[i]`, `r2[i]`, `c1[i]`, `c2[i]`. Every slice must have the length of `r1`. You give the output memory, so the call allocates nothing.

**Inputs:**
- `r1, r2`: Positions, one per lane, in `L`. Finite.
- `c1, c2`: Covariances, one per lane, in `L²`. Parts finite. Each sum positive definite.
- `out`: One result per lane, in `none`. Same length as `r1`.

**Result:** `Ok(())` after it wrote every lane of `out`. A lane that is invalid holds its own `Err`.

**It fails when:** a slice has a length different from `r1`; no lane is written. The error names the first such argument.

**Method:** Lane `i` has the result of `mahalanobis_3d` for `r1[i]`, `r2[i]`, `c1[i]`, `c2[i]`.

### mahalanobis_3d_tail

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

**More detail:** The result is `erfc(d / sqrt 2) + sqrt(2 / pi) d exp(-d^2 / 2)`, the upper tail of the chi distribution with three degrees of freedom. It is 1 for `d = 0` and about 0.2615 for `d = 2`. It does not use a hard-body radius or a speed, so it is not a collision probability: for one, call [pc_foster](#pc_foster).

**Inputs:**
- `d`: Distance in standard deviations, in `none`. Finite and at least 0.

**Result:** A number of type `T` from 0 to 1: the chance of a length of at least `d`.

**It fails when:** `d` is not finite or is less than 0 (the name is `d`).

**Method:** The result is `erfc(d / sqrt 2) + sqrt(2 / pi) d exp(-d^2 / 2)`, the upper tail of the chi distribution with three degrees of freedom.

**When not to use this:** do not use these numbers to decide whether to move a satellite. A distance in standard deviations and its tail are screening numbers, not a collision probability. For that decision, use the collision probability ([pc_foster](#pc_foster)) and the rules of the operator.

## Probability of collision

Each function in this group takes the same `e` and `r`:

- `e`: an `Encounter` (miss point in `L`, covariance in `L^2`). All fields must be finite, `sxx` and `szz` must be greater than 0, and `sxx * szz - sxz^2` must be greater than 0.
- `r`: the hard-body radius, in `L`. It must be finite and greater than 0.

### pc_small_radius

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

**More detail:** The estimate is `pi r^2` times the value of the bell curve at the centre of the disk. In symbols: `r^2 / (2 sqrt(det)) * exp(-d^2 / 2)`, with `det = sxx szz - sxz^2` and `d` the Mahalanobis distance of the miss. It is close to the true value when `r` is small against the standard deviations. It is not cut at 1, so for a large `r` it can be more than 1. For a miss of 0, a unit covariance and `r = 0.1`, it gives `0.005`.

**How it fits:** Call it on the `Encounter` from [encounter_plane](#encounter_plane). Use [pc_foster](#pc_foster) when `r` is not small. Use [pc_max_small_radius](#pc_max_small_radius) to scale the uncertainty and find the worst case of this same estimate.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, the covariance is not positive definite (the error names `sxz`), or `r` is not finite and greater than 0 (the error names `r`). It also fails when the result is not finite (`NoValue`).

**Method:** It multiplies the area of the disk by the Gaussian density at the miss point.

**Sources:** none named; method in `docs/methods/gauss2.md#pc_small_radius`.

### pc_foster

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

**More detail:** The chance of a hit is the part of the two-dimensional bell curve that lies inside the disk of radius `r`. The function writes this as one integral over an angle. Each slice is a chord of the disk, and its chance comes from the exact normal mass of the chord. It adds the slices with [Gauss-Legendre quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature) (a 20-point rule), a kind of [numerical integration](https://en.wikipedia.org/wiki/Numerical_integration). It cuts the range at points where the integrand changes fast, and it doubles the number of panels until two results agree. The result is at most 1. For a miss of 0, a unit covariance and `r = 1`, it gives `1 - exp(-1/2)`, about 0.3935.

**How it fits:** Call it on the `Encounter` from [encounter_plane](#encounter_plane). Compare it with [pc_chan](#pc_chan) for a second answer. [pc_small_radius](#pc_small_radius) and [pc_equal_area_square](#pc_equal_area_square) are cheaper, and not exact for a large disk.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number from 0 to 1, without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the smaller standard deviation is zero or a value is not finite (`NoValue`), or the numerical integration does not converge within 10 refinements (`NoConvergence`).

**Method:** It integrates the Gaussian density over the disk with Gauss-Legendre quadrature, with breaks where the integrand changes fast.

**Sources:** none named; method in `docs/methods/foster.md#pc_foster`.

### pc_chan

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

**More detail:** The method first replaces the real uncertainty by a round one that has the same area. It then writes the chance as a sum of terms. Each term is a [Poisson](https://en.wikipedia.org/wiki/Poisson_distribution) weight times a [regularized incomplete gamma function](https://en.wikipedia.org/wiki/Incomplete_gamma_function). The code builds each term from logarithms, so no term overflows or underflows, and it sums until the series has converged. The result is at most 1. For a miss of 0 and a unit covariance it equals `1 - exp(-r^2 / 2)`. When the real uncertainty is far from round, the equal-area model differs from the exact disk integral.

**How it fits:** Call it on the `Encounter` from [encounter_plane](#encounter_plane). Use it next to [pc_foster](#pc_foster): the two should agree when the uncertainty is nearly round.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), a value is not finite (`NoValue`), or the series needs more than 100000 terms or the mixture needs more than 2^20 terms (`NoConvergence`).

**Method:** It replaces the disk by a disk of equal area in a round uncertainty and sums a series for the result.

**Sources:** none named; method in `docs/methods/chan.md#pc_chan`.

### pc_equal_area_square

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

**More detail:** The disk has the area `pi r^2`. The function swaps it for a square with the same area, so the side is `r sqrt(pi)`. The square is turned to the axes from [principal_2d](#principal_2d). The chance is the product of two normal masses, one for each side, and each comes from [normal_centred](#normal_centred). When the miss is small and the uncertainty is much smaller than the square, the result is 1.

**How it fits:** Call it on the `Encounter` from [encounter_plane](#encounter_plane). It is a cheap alternative to [pc_foster](#pc_foster) and [pc_chan](#pc_chan).

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), or the smaller standard deviation is zero or a value is not finite (`NoValue`).

**Method:** It replaces the disk by a square of equal area and uses the exact normal mass on each side.

**Sources:** none named; method in `docs/methods/square.md#pc_equal_area_square`.

### pc_max_small_radius

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

**More detail:** Scale the covariance by `k^2`. The small-radius chance then is `r^2 exp(-d^2 / (2 k^2)) / (2 k^2 sqrt(det))`, with `d` the Mahalanobis distance of the miss. The function finds the `k` where this is largest. The maximum is at `k = d / sqrt(2)`, and its value is `r^2 / (e d^2 sqrt(det))`, with `e` Euler's number. The method follows the idea of the maximum probability of Alfano. This estimate is not cut at 1. The result has `pc` and `k`.

**How it fits:** Call it on the `Encounter` from [encounter_plane](#encounter_plane). It is the worst case of [pc_small_radius](#pc_small_radius) over the size of the uncertainty. For the chance with the stated uncertainty, use [pc_foster](#pc_foster).

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** A `PcMax` with `pc` (the largest probability of the small-radius estimate) and `k` (the factor of the standard deviations where it happens).

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the miss is zero, or the result is not finite (`NoValue`).

**Method:** It scales the covariance by `k^2` and finds the `k` that gives the largest small-radius probability.

## Normal distribution

**Sources:** none named; method in `docs/methods/alfano.md#pc_max_small_radius`.

### normal_interval

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

**More detail:** The result is `Phi(hi) - Phi(lo)`, where `Phi` is the cumulative function of the [standard normal distribution](https://en.wikipedia.org/wiki/Normal_distribution). Bounds are in standard deviations from the mean. With `lo = -1` and `hi = 1` it gives `0.6826894921370859`. With minus infinity and plus infinity it gives 1. The code uses the [error function](https://en.wikipedia.org/wiki/Error_function) in a form that keeps the digits in the tails and for short intervals.

**How it fits:** Use [normal_centred](#normal_centred) when you know the centre and the half width. [pc_foster](#pc_foster) and [pc_equal_area_square](#pc_equal_area_square) use the centred form.

**Inputs:**
- `lo`: lower bound, in standard deviations of the standard normal curve. It must not be NaN. It can be minus infinity.
- `hi`: upper bound, in the same units. It must not be NaN and must be at least `lo`. It can be plus infinity.

**Result:** The probability, from 0 to 1. Equal bounds give 0.

**It fails when:** `lo` or `hi` is NaN, or `hi` is less than `lo` (the error names the input).

**Method:** It uses the error function in a stable form, so tails and short intervals keep their digits.

**Sources:** none named; method in `docs/methods/normal.md#normal_interval`.

### normal_centred

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

**More detail:** The result is `Phi(centre + half) - Phi(centre - half)` for the standard normal curve. For a short interval (half width at most 1/8, and `centre` times `half` at most 1) the code adds a [Taylor series](https://en.wikipedia.org/wiki/Taylor_series) of the integral about the midpoint, so the width is not lost. For other cases it uses the error function. A half width of 0 gives 0.

**How it fits:** It gives the same answer as [normal_interval](#normal_interval) for the bounds `centre - half` and `centre + half`. [pc_foster](#pc_foster) and [pc_equal_area_square](#pc_equal_area_square) call it.

**Inputs:**
- `centre`: the middle of the range, in standard deviations. It must be finite.
- `half`: the half width of the range, in standard deviations. It must be finite and at least 0.

**Result:** The probability, from 0 to 1.

**It fails when:** `centre` is not finite, or `half` is not finite or is less than 0 (the error names the input).

**Method:** It uses the error function in a stable form with the centre and the half width, so it forms no two near-equal bounds.

## Screening filters

**Sources:** none named; method in `docs/methods/normal.md#normal_centred`.

### apsis_gap

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

**More detail:** An orbit is an ellipse. Its lowest distance from the centre is `q = a (1 - e)` and its highest is `Q = a (1 + e)`, with `a` the [semi-major axis](https://en.wikipedia.org/wiki/Semi-major_and_semi-minor_axes) and `e` the [eccentricity](https://en.wikipedia.org/wiki/Orbital_eccentricity). The gap is `max(q1, q2) - min(Q1, Q2)`. A positive gap means the two height ranges do not overlap, so a pair with a gap larger than the screening distance cannot meet. A gap of 0 or less does not prove a collision. For two circles of radius 1 and 4 the gap is 3.

**How it fits:** Use it first in a screening chain. Pairs that pass go on to [closest_approach](#closest_approach) and [encounter_duration](#encounter_duration). For many pairs, call [apsis_gap_batch](#apsis_gap_batch).

**Inputs:**
- `a1`: semi-major axis of orbit 1 (half the length of the long axis), in `L`. It must be finite and greater than 0.
- `e1`: eccentricity of orbit 1, without unit. It must be at least 0 and less than 1.
- `a2`: semi-major axis of orbit 2, in `L`, with the same rule as `a1`.
- `e2`: eccentricity of orbit 2, with the same rule as `e1`.

**Result:** The gap between the two height ranges of the orbits, in `L`. A positive gap means the orbits never share a height. A gap of 0 or less does not prove a collision.

**It fails when:** an axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more (the error names the input), or the gap is not finite (`NoValue`).

**Method:** It subtracts the lowest of the two highest points from the highest of the two lowest points of the orbits.

**Sources:** none named; method in `docs/methods/screen.md#apsis_gap`.

### encounter_duration

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

**More detail:** The path is a straight line that passes at the distance `miss` from the centre of a sphere of radius `d`. The part of the line inside the sphere is a chord of length `2 sqrt((d - miss)(d + miss))`. The function divides it by the speed. For `miss = 0`, `speed = 1` and `d = 1` the time is 2. A path that only touches the sphere, or misses it, gives 0.

**How it fits:** Get `miss` and `speed` from [closest_approach](#closest_approach). Check pairs with [apsis_gap](#apsis_gap) first. For many passes, call [encounter_duration_batch](#encounter_duration_batch).

**Inputs:**
- `miss`: the miss distance, in `L`. It must be finite and at least 0.
- `speed`: the relative speed, in `L / t`. It must be finite and greater than 0.
- `d`: the radius of the screening sphere (not the diameter), in `L`. It must be finite and greater than 0.

**Result:** The time inside the sphere, in `t`. It is 0 when `miss` is `d` or more.

**It fails when:** `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0 (the error names the input), or the result is not finite (`NoValue`).

**Method:** It finds the length of the chord of the sphere on a straight path and divides it by the speed.

**Sources:** none named; method in `docs/methods/screen.md#encounter_duration`.

### apsis_gap_batch

**In plain words:** Height gap of many orbit pairs in one call.

**More detail:** Each lane is one pair of orbits. The function copies one result for each lane into `out`: the value or the error of [apsis_gap](#apsis_gap). It checks all slice lengths first, so on a length error it writes nothing. The result is the same as a loop over the scalar function. With the feature `simd`, the code can use [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) instructions on the CPU, with the same results bit for bit.

**How it fits:** It is the batch form of [apsis_gap](#apsis_gap). Use [encounter_duration_batch](#encounter_duration_batch) for the next filter, and [batch_kernel](#batch_kernel) to see which code ran.

**Inputs:** The slices of `apsis_gap`, of the length of `out`. `out` gets one result for each lane.

**Result:** Each lane holds the result or error of `apsis_gap`, with the same bits.

**It fails when:** a slice length differs (`BatchError`, nothing is written).

**Method:** It calls `apsis_gap` for each lane, in chunks of at most 64 lanes.

**Sources:** Same method as `apsis_gap`.

### encounter_duration_batch

**In plain words:** Time inside a screening sphere for many passes in one call.

**More detail:** Each lane is one pass. The function copies one result for each lane into `out`: the value or the error of [encounter_duration](#encounter_duration). It checks all slice lengths first, so on a length error it writes nothing. The result is the same, bit for bit, as a loop over the scalar function.

**How it fits:** It is the batch form of [encounter_duration](#encounter_duration). Use [apsis_gap_batch](#apsis_gap_batch) for the orbit filter, and [batch_kernel](#batch_kernel) to see which code ran.

**Inputs:** The slices of `encounter_duration`, of the length of `out`. `out` gets one result for each lane.

**Result:** Each lane holds the result or error of `encounter_duration`, with the same bits.

**It fails when:** a slice length differs (`BatchError`, nothing is written).

**Method:** It calls `encounter_duration` for each lane, in chunks of at most 64 lanes.

**Sources:** Same method as `encounter_duration`.

### batch_kernel

**In plain words:** The name of the batch kernel: `scalar`, `avx2` or `neon`.

**More detail:** It returns `scalar` when SIMD is unavailable, disabled, or forced off. With `simd` enabled, x86-64 builds that also enable `std` return `avx2` when the processor supports it; AArch64 builds return `neon` when the processor supports it. Otherwise it returns `scalar`. All kernels give the same bits as the scalar function.

**How it fits:** Call it to log which code ran after [apsis_gap_batch](#apsis_gap_batch) or [encounter_duration_batch](#encounter_duration_batch).

**Result:** `scalar` when no enabled SIMD kernel is available, or when scalar is forced; `avx2` on supported x86-64 with `simd` and `std`; `neon` on supported AArch64 with `simd`.

**It fails when:** it never fails.

**Method:** It checks the enabled runtime kernel: AVX2 first, then NEON, and returns `scalar` if neither is available or scalar is forced.

## Sampling the relative state

**Sources:** none named; method in `docs/methods/batch.md#batch_kernel`.

### pc_monte_carlo

**In plain words:** Counts hits in the possible close passes that you supply. It gives the fraction of hits and a range for the chance of a hit.

**More detail:** You supply draws of six independent standard normal numbers for each sample. The function turns each draw into a possible relative state with the [Cholesky factor](https://en.wikipedia.org/wiki/Cholesky_decomposition) of the covariance, as `m + L z`. For each state it finds the smallest distance over all time, like [closest_approach](#closest_approach), and counts a hit when it is less than the radius. The range is a [confidence interval](https://en.wikipedia.org/wiki/Binomial_proportion_confidence_interval) built from a Hoeffding bound ([Hoeffding inequality](https://en.wikipedia.org/wiki/Hoeffding%27s_inequality)): `d = sqrt(log(2 / alpha) / (2 n))`, so the bounds are `p - d` and `p + d`, cut to `[0, 1]`. The idea is the [Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method).

**How it fits:** Use [pc_foster](#pc_foster) when you start from an `Encounter`: it is fast and has no sampling noise. Use this function to check it, or when you want the full 6 x 6 state uncertainty with the speed included.

**Inputs:** A mean relative `State` at one time, a symmetric 6 by 6 covariance in the order `rx ry rz vx vy vz`, a positive combined radius, a slice with six normal draws per sample, and `alpha`, the chance that the range misses the true probability. Use independent standard normal draws. All values must be finite. The covariance must permit Cholesky elimination with nonnegative pivots. Singular matrices are allowed when zero pivots have zero residuals. Use units `L` for position and radius, `L/t` for velocity, and `L^2`, `L^2/t`, `L^2/t^2` for the covariance blocks. The slice must be nonempty and its length a multiple of six. The sample count must be at most `2^24` for `f32` or `2^53` for `f64`. `alpha` must be greater than zero and less than one.

**Result:** `MonteCarlo { hits, samples, pc, interval }`. The two bounds are in `[0,1]`. A hit means the minimum distance over all real time is strictly less than the radius. The relative path is straight. The range is conservative; it uses a binomial tail bound and needs independent draws to have its stated coverage.

**Errors:** `InvalidInput` names the first invalid argument. `NoValue` means an intermediate result cannot be represented finitely. A matrix very close to singular may fail because of rounding; no extra noise is added.

**Example (Rust):**

```rust
use ricemath_conjunction::{State, monte_carlo::pc_monte_carlo};
let mean = State { r: [0.0_f64; 3], v: [0.0, 1.0, 0.0] };
let covariance = [[0.0; 6]; 6];
let draws = [0.0; 12]; // A deterministic example, not a random experiment.
let result = pc_monte_carlo(mean, covariance, 1.0, &draws, 1.0 / 20.0).unwrap();
assert_eq!(result.hits, 2);
```

Choose another `alpha` for a different confidence level. `1/20` gives at least 95% coverage, and `1/100` gives at least 99%, before rounding. Identical inputs give identical results. The crate supplies no random generator.

Small probabilities need many draws. A probability of one in a million needs about 100 million draws for a relative standard error of 10%. This conservative range needs about 185 trillion draws for an absolute half width of `1e-7` at 95% confidence. A zero count does not prove that a collision is impossible.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Sources:** none named; method in `docs/methods/monte_carlo.md#pc_monte_carlo`.

### mahalanobis_3d_tail_u

The Rust form `distance3::mahalanobis_3d_tail_u(Measured<T>)` returns the plain
three-dimensional normal tail with its first-order standard deviation. It warns
when two input standard deviations extend below zero. See
[the analytic method and example](../methods/distance3.md#mahalanobis_3d_tail_u).

## Numbers with uncertainty

The [guide page](../guide/numbers-with-an-uncertainty.md) explains the idea with a plain call and an uncertain call side by side.

Plain calls keep their arguments and result types. To propagate uncertainty, give one
`Measured::new(value, std_dev)` per real argument in the same order. The `Measured` type is shared by the ricemath libraries, so a value from another library goes in with no conversion. The `_u` form assumes
independent inputs. The `_propagate` form takes value and standard-deviation arrays and an
optional correlation matrix, and returns the full gradient. Standard deviations use the input
unit. Correlation matrices must be symmetric, positive semidefinite, and have diagonal one.

```rust
use ricemath_conjunction::{normal, Measured};
let plain = normal::normal_centred(0.6_f64, 0.1)?;
let measured = normal::normal_centred_u(Measured::exact(0.6), Measured::new(0.1, 0.001)?)?;
assert_eq!(plain.to_bits(), measured.value.to_bits());
# Ok::<(), ricemath_conjunction::UncertainError>(())
```

| Plain function | Uncertain forms | Limits and seams |
| --- | --- | --- |
| `normal_interval` | `normal_interval_u`, `normal_interval_propagate` | Warn when the uncertain width crosses zero, half width 1/8, or absolute centre times half width 1. Infinite bounds retain zero limiting slopes. |
| `normal_centred` | `normal_centred_u`, `normal_centred_propagate` | Warn when half width crosses zero, half width 1/8, or absolute centre times half width 1. |
| `normal_upper_tail` | `normal_upper_tail_u`, `normal_upper_tail_propagate` | No finite input boundary or branch seam. |
| `normal_upper_quantile` | `normal_upper_quantile_u`, `normal_upper_quantile_propagate` | Warn when the probability reaches 0 or 1 within two standard deviations. |
| `normal_quantile` | `normal_quantile_u`, `normal_quantile_propagate` | Warn when the probability reaches 0 or 1 within two standard deviations. |
| `pc_small_radius` | `pc_small_radius_u`, `pc_small_radius_propagate` | Warn when the radius is within two standard deviations of 0. No other seam; the result is not clamped. |
| `pc_equal_area_square` | `pc_equal_area_square_u`, `pc_equal_area_square_propagate` | Warn (near_limit) when the radius is within two standard deviations of 0 or the minor standard deviation is within two standard deviations of 0. No seam; the gradient is the chain rule through the two normal masses. |
| `principal_2d` | `principal_2d_u`, `principal_2d_propagate` | Three outputs. At `sxx = syy` with `sxy = 0` the slopes depend on the direction: all outputs are unavailable. Within two standard deviations of that point the angle jumps and is unavailable, and the eigenvalues give the near_limit warning. Warn also near a zero variance. |
| `apsis_gap` | `apsis_gap_u`, `apsis_gap_propagate` | Warn near either radius tie and the semi-major axis or eccentricity limits. Compare all nearby combinations of side gradients, including linked inputs. |
| `encounter_duration` | `encounter_duration_u`, `encounter_duration_propagate` | Warn near the miss, speed, radius limits or inside near tangency. At tangency, an uncertain miss/radius has no finite slope and is unavailable; full propagation is unavailable even for exact inputs. Outside near tangency is also unavailable. |

Nominal values have the same bits as the plain call. All exact inputs give zero standard deviation
in `_u`. A nominal value outside the plain domain retains the plain error. A numerical seam whose
step exceeds one percent of the propagated deviation is unavailable; smaller steps are included
in the deviation and full gradient. Unrepresentable deviations or gradients are also unavailable.
`Uncertain` displays any warning with its input name.

The functions `closest_approach`, `encounter_frame`, `rtn_frame`, `cov_rtn_to_inertial`, `cov_inertial_to_rtn`, `encounter_plane`, `encounter_plane_rtn`, `relative_state_rtn`, `miss_vector_rtn`, `mahalanobis_2d`, `ellipsoid_entry_exit` and `ellipsoid_duration` have `_u` and `_propagate` forms in Rust, C, Go, JavaScript, Excel (Office.js) and Ada. They take the inputs flat, in the order of the plain function, and give the value, the standard deviation, the Jacobian and the covariance of all outputs. In Ada, the package `Geometry_Measured` also has the forms of `pc_max_small_radius`, `pc_max_major_axis`, `pc_max_orientation_scale`, `pc_orientation_bounds`, `pc_small_radius_scaled` and `pc_dilution_scales`. The batch functions, `pc_monte_carlo` and the helpers take plain numbers or arrays only.

**Sources:** none named; method in `docs/methods/distance3.md#mahalanobis_3d_tail_u`.
