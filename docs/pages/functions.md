# ricemath-conjunction

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Two objects fly in space. Will they hit each other? This library helps you answer that question.
Satellites, rocket stages and pieces of debris move very fast.
A close pass of two of them is a "conjunction".
You give the library the position, the speed and the size of the uncertainty of each object.
The library tells you how close they come, when they come closest, and how likely a hit is.
Satellite operators and flight safety engineers use it to decide if a satellite must move away.
For example, two satellites pass 200 metres apart, and each position is only known to within 100 metres.
The library can tell you that the chance of a hit is small, for example 1 in 10 000. You then decide if that is too high.

## Words to know

- **Conjunction:** a close pass of two objects in space.
- **State:** the position and the velocity (speed and direction) of one object at one time.
- **Covariance:** a table of numbers that tells how uncertain a position is. A big number means a big uncertainty.
- **Variance:** the uncertainty in one direction. It is the square of the standard deviation.
- **Standard deviation:** the usual size of the error of a measured value. It has the unit of the value.
- **Miss distance:** the smallest distance between two objects while they pass.
- **Encounter plane:** the flat plane, at right angles to the relative velocity, in which the miss happens.
- **Hard-body radius:** the radius of a sphere that holds both objects together. A hit means the centres come closer than this radius.
- **Pc:** the probability of collision. It is a number from 0 (no chance) to 1 (sure hit).
- **Mahalanobis distance:** the miss distance counted in units of the uncertainty. A value of 3 means "3 standard deviations away".
- **Eigenvalue and principal axes:** the sizes and the directions of the longest and the shortest uncertainty.
- **Eccentricity:** a number from 0 (a circle) up to, but not including, 1 (a long thin ellipse). It tells how stretched an orbit is.
- **Units `L` and `t`:** you choose one unit of length (for example metre) and one unit of time (for example second). Use the same units in all inputs.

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

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** An `Approach` with `t` (time of closest approach after the common time, in `t`; negative if the objects already move apart), `miss` (smallest distance, in `L`) and `speed` (relative speed, in `L / t`).

**It fails when:** a number in `s1` or `s2` is not finite (the error names `s1` or `s2`), or both velocities are equal, so there is no single closest time (`NoValue`).

**Method:** It treats both objects as moving on straight lines and finds the time where the distance between them is smallest.

### encounter_frame

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** A `Frame` with three unit vectors: `x` (along the miss vector), `y` (along the relative velocity) and `z` (`x` cross `y`). The plane of `x` and `z` is the encounter plane.

**It fails when:** a number in `s1` or `s2` is not finite, both velocities are equal, or a step gives a value that is not finite (`NoValue`).

**Method:** It builds the axes from the relative velocity and the relative position at the closest time.

### encounter_plane

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. The velocity must not equal the velocity of `s1`.
- `c1`: a `Cov3` for object 1, in `L^2`, in the frame of its state. Each part must be finite, the diagonal must be at least 0, and each 2 x 2 principal minor must be at least 0.
- `c2`: a `Cov3` for object 2, with the same rules as `c1`.

**Result:** An `Encounter`: the miss point `xm`, `zm` and the combined covariance `sxx`, `sxz`, `szz` in the encounter plane.

**It fails when:** a state or a covariance is not valid (the error names `s1`, `s2`, `c1` or `c2`), both velocities are equal, or a result is not finite (`NoValue`). A covariance of zero is accepted here, but the probability functions then reject the result.

**Method:** It adds the two covariances, projects them on the encounter plane, and reads the miss point in the axes of the encounter frame.

## Uncertainty of the position

### principal_2d

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

**Inputs:**
- `sxx`: variance along the first axis, in `L^2`. It must be finite and at least 0.
- `sxy`: covariance of the two axes, in `L^2`. It must be finite, and `sxy^2` must not be more than `sxx * syy`.
- `syy`: variance along the second axis, in `L^2`. It must be finite and at least 0.

**Result:** A `Principal2` with `var_major` (the larger eigenvalue), `var_minor` (the smaller, at least 0) and `angle` (direction of the long axis, in radians, above -pi/2 and up to pi/2).

**It fails when:** `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy^2` is more than `sxx * syy` (the error names the input), or a result is too large for the number type (`NoValue`). Zero and singular matrices are accepted.

**Method:** It solves the eigenvalue problem of the 2 x 2 matrix with a stable closed form.

### mahalanobis_2d

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

**Inputs:**
- `e`: an `Encounter` (miss point in `L`, covariance in `L^2`). All fields must be finite, `sxx` and `szz` must be greater than 0, and `sxx * szz - sxz^2` must be greater than 0.

**Result:** A number without unit: the distance in standard deviations.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant), or the result is not finite (`NoValue`).

**Method:** It computes the square root of the miss vector times the inverse covariance times the miss vector.

## Probability of collision

Each function in this group takes the same `e` and `r`:

- `e`: an `Encounter` (miss point in `L`, covariance in `L^2`). All fields must be finite, `sxx` and `szz` must be greater than 0, and `sxx * szz - sxz^2` must be greater than 0.
- `r`: the hard-body radius, in `L`. It must be finite and greater than 0.

### pc_small_radius

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, the covariance is not positive definite (the error names `sxz`), or `r` is not finite and greater than 0 (the error names `r`). It also fails when the result is not finite (`NoValue`).

**Method:** It multiplies the area of the disk by the Gaussian density at the miss point.

### pc_foster

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number from 0 to 1, without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the smaller standard deviation is zero or a value is not finite (`NoValue`), or the numerical integration does not converge within 10 refinements (`NoConvergence`).

**Method:** It integrates the Gaussian density over the disk with Gauss-Legendre quadrature, with breaks where the integrand changes fast.

### pc_chan

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), a value is not finite (`NoValue`), or the series needs more than 100000 terms or the mixture needs more than 2^20 terms (`NoConvergence`).

**Method:** It replaces the disk by a disk of equal area in a round uncertainty and sums a series for the result.

### pc_equal_area_square

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), or the smaller standard deviation is zero or a value is not finite (`NoValue`).

**Method:** It replaces the disk by a square of equal area and uses the exact normal mass on each side.

### pc_max_small_radius

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** A `PcMax` with `pc` (the largest probability of the small-radius estimate) and `k` (the factor of the standard deviations where it happens).

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the miss is zero, or the result is not finite (`NoValue`).

**Method:** It scales the covariance by `k^2` and finds the `k` that gives the largest small-radius probability.

## Normal distribution

### normal_interval

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

**Inputs:**
- `lo`: lower bound, in standard deviations of the standard normal curve. It must not be NaN. It can be minus infinity.
- `hi`: upper bound, in the same units. It must not be NaN and must be at least `lo`. It can be plus infinity.

**Result:** The probability, from 0 to 1. Equal bounds give 0.

**It fails when:** `lo` or `hi` is NaN, or `hi` is less than `lo` (the error names the input).

**Method:** It uses the error function in a stable form, so tails and short intervals keep their digits.

### normal_centred

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

**Inputs:**
- `centre`: the middle of the range, in standard deviations. It must be finite.
- `half`: the half width of the range, in standard deviations. It must be finite and at least 0.

**Result:** The probability, from 0 to 1.

**It fails when:** `centre` is not finite, or `half` is not finite or is less than 0 (the error names the input).

**Method:** It uses the error function in a stable form with the centre and the half width, so it forms no two near-equal bounds.

## Screening filters

### apsis_gap

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

**Inputs:**
- `a1`: semi-major axis of orbit 1 (half the length of the long axis), in `L`. It must be finite and greater than 0.
- `e1`: eccentricity of orbit 1, without unit. It must be at least 0 and less than 1.
- `a2`: semi-major axis of orbit 2, in `L`, with the same rule as `a1`.
- `e2`: eccentricity of orbit 2, with the same rule as `e1`.

**Result:** The gap between the two height ranges of the orbits, in `L`. A positive gap means the orbits never share a height. A gap of 0 or less does not prove a collision.

**It fails when:** an axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more (the error names the input), or the gap is not finite (`NoValue`).

**Method:** It subtracts the lowest of the two highest points from the highest of the two lowest points of the orbits.

### encounter_duration

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

**Inputs:**
- `miss`: the miss distance, in `L`. It must be finite and at least 0.
- `speed`: the relative speed, in `L / t`. It must be finite and greater than 0.
- `d`: the radius of the screening sphere (not the diameter), in `L`. It must be finite and greater than 0.

**Result:** The time inside the sphere, in `t`. It is 0 when `miss` is `d` or more.

**It fails when:** `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0 (the error names the input), or the result is not finite (`NoValue`).

**Method:** It finds the length of the chord of the sphere on a straight path and divides it by the speed.

### apsis_gap_batch

**In plain words:** Height gap of many orbit pairs in one call.

**Inputs:** The slices of `apsis_gap`, of the length of `out`. `out` gets one result for each lane.

**Result:** Each lane holds the result or error of `apsis_gap`, with the same bits.

**It fails when:** a slice length differs (`BatchError`, nothing is written).

**Method:** It calls `apsis_gap` for each lane, in chunks of at most 64 lanes.

### encounter_duration_batch

**In plain words:** Time inside a screening sphere for many passes in one call.

**Inputs:** The slices of `encounter_duration`, of the length of `out`. `out` gets one result for each lane.

**Result:** Each lane holds the result or error of `encounter_duration`, with the same bits.

**It fails when:** a slice length differs (`BatchError`, nothing is written).

**Method:** It calls `encounter_duration` for each lane, in chunks of at most 64 lanes.

### batch_kernel

**In plain words:** The name of the batch kernel.

**Result:** The text `scalar`.

**It fails when:** it never fails.

**Method:** It returns a fixed text.
## Sampling the relative state

### pc_monte_carlo

**In plain words:** Counts hits in the possible close passes that you supply. It gives the fraction of hits and a range for the chance of a hit.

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
