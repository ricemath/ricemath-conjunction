# ricemathconjunction

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#vb)

`ricemathconjunction` is an R package for spacecraft conjunctions. A conjunction is a close pass of two objects in space.
Two objects fly in space. Will they hit each other? This package helps you answer that question.
You give it the position, the speed and the size of the uncertainty of each object.
The package tells you how close they come, when they come closest, and how likely a hit is.
Satellite operators and flight safety engineers use it to decide if a satellite must move away.
The package does not calculate orbits. You supply the states and the covariances.
You do not need to know Rust.

## Install

The package calls the C library of this project. Get the C library from the [release page](https://github.com/ricemath/ricemath-conjunction/releases).
Then install the package from the source folder. Set `RICEMATH_CONJUNCTION_LIBDIR` to the folder of the C library, and `RICEMATH_CONJUNCTION_INCLUDE` to the folder of the header `ricemath_conjunction.h`.

```sh
RICEMATH_CONJUNCTION_LIBDIR=/path/to/lib RICEMATH_CONJUNCTION_INCLUDE=/path/to/include R CMD INSTALL r
```

- R: version 4.0 or later.
- The package `testthat` is needed only to run the tests.
- Load line: `library(ricemathconjunction)`

## Quick start

This program uses kilometres and seconds. The covariances are in square kilometres.
The hard-body radius (the radius of a sphere that holds both objects) is 0.3 km.
It prints the time and the distance of the closest approach, and the probability of a collision (Pc).

```r
library(ricemathconjunction)

first <- c(7000, 0, 0, 0, 7.5, 0)
second <- c(7000.1, 0.5, -0.2, 0, -7.4, 0.3)
covariance <- c(1, 0, 0, 1, 0, 1)

approach <- closest_approach(first, second)
plane <- encounter_plane(first, second, covariance, covariance)

cat(sprintf("time of closest approach: %.6g s\n", approach[["t"]]))
cat(sprintf("miss distance: %.6g km\n", approach[["miss"]]))
cat(sprintf("collision probability: %.6g\n", pc_foster(plane, 0.3)))
```

Output:

```text
time of closest approach: 0.0338136 s
miss distance: 0.214616 km
collision probability: 0.0219969
```

## How to read an error

When the library rejects an input, the function stops with an error of class `ricemath_error`.
Both objects below have the same velocity, so they never come closer or move apart.
The error tells the kind, the name of the input and a reason.

```r
library(ricemathconjunction)

first <- c(7000, 0, 0, 0, 7.5, 0)
second <- c(7000.1, 0.5, -0.2, 0, 7.5, 0)

err <- tryCatch(closest_approach(first, second), ricemath_error = function(e) e)
print(err$kind)
print(err$reason)
```

Output:

```text
[1] "no_value"
[1] "the relative velocity is zero"
```

The error has these fields:

- `kind`: the name of the kind of error. It is `invalid_input` when an input is not valid, `no_value` when the inputs are valid but there is no finite result, and `no_convergence` when a calculation reached its iteration limit.
- `field`: the name of the input that is wrong. It can be empty.
- `reason`: a short text that tells why.
- `status`: the number of the status.

A wrong number of values in an input is an ordinary R error with a message such as `expected 12 numbers, got 3`.
The R session goes on after every error.

## Numbers with an uncertainty

You can call the same function by the same name with numbers that carry an uncertainty. The plain call
above does not change: plain numbers give the same type and the same bits as before. Only when an argument
is an object of the S3 class `uncertain` does the call take the uncertainty path.

An uncertain object has the accessors `nominal()` and `std_dev()`, and works with `+`, `-` and `*`. Give
the arguments in the same order as in the plain call.

```r
library(ricemathconjunction)

plain <- normal_quantile(0.3)                      # plain call
measured <- normal_quantile(measured_number(0.3, 0.01))  # same name, same argument order

print(plain)
print(nominal(measured))  # the same number, bit for bit
print(std_dev(measured))  # the uncertainty of the result
```

`measured_number` stands for the constructor of your own uncertainty class. The nominal value of the result
is equal to the plain result bit for bit. If two arguments come from one source, the result keeps that
link, so the difference of two results has the standard deviation of the combined derivative. When the C
function gives an error at the nominal point, the call raises the error of the binding with the name of
the input or output. Near a corner or the limit of an input, you get the result with a `near_limit`
warning.

## Functions

Lengths use one unit L and times use one unit t. You choose the units, and you use them in all inputs.
For example, L is the kilometre and t is the second.
Velocities use L/t and covariances use L². Angles are in radians. Probabilities have no unit.
A covariance is a table of numbers that tells how uncertain a position is. A big number means a big uncertainty.
Each function has the argument `single = FALSE`. Set it to `TRUE` to round the inputs to single precision (32 bits).
A state is `c(rx, ry, rz, vx, vy, vz)`. A covariance is `c(xx, xy, xz, yy, yz, zz)`. An encounter is `c(xm, zm, sxx, sxz, szz)`. A vector is `c(x, y, z)`.

Index:

- Geometry of the close pass: [`closest_approach`](#closest_approach), [`encounter_frame`](#encounter_frame), [`encounter_plane`](#encounter_plane)
- Frames and covariances in RTN: [`rtn_frame`](#rtn_frame), [`cov_rtn_to_inertial`](#cov_rtn_to_inertial), [`cov_inertial_to_rtn`](#cov_inertial_to_rtn), [`relative_state_rtn`](#relative_state_rtn), [`miss_vector_rtn`](#miss_vector_rtn), [`encounter_plane_rtn`](#encounter_plane_rtn)
- Uncertainty of the position: [`principal_2d`](#principal_2d), [`mahalanobis_2d`](#mahalanobis_2d)
- Probability of collision: [`pc_small_radius`](#pc_small_radius), [`pc_foster`](#pc_foster), [`pc_chan`](#pc_chan), [`pc_equal_area_square`](#pc_equal_area_square), [`pc_max_small_radius`](#pc_max_small_radius), [`pc_orientation_bounds`](#pc_orientation_bounds), [`pc_max_major_axis`](#pc_max_major_axis), [`pc_max_orientation_scale`](#pc_max_orientation_scale), [`pc_small_radius_scaled`](#pc_small_radius_scaled), [`pc_dilution_scales`](#pc_dilution_scales)
- Normal distribution: [`normal_interval`](#normal_interval), [`normal_centred`](#normal_centred), [`normal_upper_tail`](#normal_upper_tail), [`normal_upper_quantile`](#normal_upper_quantile), [`normal_quantile`](#normal_quantile)
- Screening filters: [`apsis_gap`](#apsis_gap), [`encounter_duration`](#encounter_duration), [`ellipsoid_entry_exit`](#ellipsoid_entry_exit), [`ellipsoid_duration`](#ellipsoid_duration)

## Geometry of the close pass

### `closest_approach`

- **In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.
- **Call:** `closest_approach(s1, s2, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s1` | `numeric(6)` | L, L/t | Position `r` and velocity `v` of object 1 | Six finite numbers |
  | `s2` | `numeric(6)` | L, L/t | Position and velocity of object 2, at the same time and in the same frame as `s1` | Six finite numbers; the velocity must differ from the velocity of `s1` |

- **Result:** A named numeric vector with `t` (time of closest approach after the common time, in t; negative if the objects already move apart), `miss` (smallest distance, in L) and `speed` (relative speed, in L/t).
- **Errors:**
  - kind `invalid_input`: a number in `s1` or `s2` is not finite. `err$field` names the state. Correct the number.
  - kind `no_value`: both velocities are equal, so there is no closest time. Give two different velocities.
- **Method:** It treats both objects as moving on straight lines and finds the time where the distance between them is smallest.

### `encounter_frame`

- **In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.
- **Call:** `encounter_frame(s1, s2, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s1` | `numeric(6)` | L, L/t | Position `r` and velocity `v` of object 1 | Six finite numbers |
  | `s2` | `numeric(6)` | L, L/t | Position and velocity of object 2, at the same time and in the same frame as `s1` | Six finite numbers; the velocity must differ from the velocity of `s1` |

- **Result:** A vector of 9 numbers with three unit vectors: `x` (along the miss vector), `y` (along the relative velocity) and `z` (`x` cross `y`). The plane of `x` and `z` is the encounter plane.
- **Errors:**
  - kind `invalid_input`: a number in `s1` or `s2` is not finite. `err$field` names the state. Correct the number.
  - kind `no_value`: both velocities are equal, or a step gives a value that is not finite. Give two different velocities.
- **Method:** It builds the axes from the relative velocity and the relative position at the closest time.

### `encounter_plane`

- **In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.
- **Call:** `encounter_plane(s1, s2, c1, c2, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s1` | `numeric(6)` | L, L/t | Position `r` and velocity `v` of object 1 | Six finite numbers |
  | `s2` | `numeric(6)` | L, L/t | Position and velocity of object 2, at the same time and in the same frame as `s1` | Six finite numbers; the velocity must differ from the velocity of `s1` |
  | `c1` | `numeric(6)` | L² | Position covariance of object 1 (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`), in the frame of its state | Finite; diagonal at least 0; each 2 x 2 principal minor at least 0 |
  | `c2` | `numeric(6)` | L² | Position covariance of object 2 (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`), in the frame of its state | Finite; diagonal at least 0; each 2 x 2 principal minor at least 0 |

- **Result:** A named numeric vector with the miss point `xm`, `zm` (in L) and the combined covariance `sxx`, `sxz`, `szz` (in L²) in the encounter plane.
- **Errors:**
  - kind `invalid_input`: a number in `s1` or `s2` is not finite. `err$field` names the state. Correct the number.
  - kind `invalid_input`: a covariance is not valid (`err$field` is `c1` or `c2`). Correct the diagonal or the minors.
  - kind `no_value`: both velocities are equal, so there is no closest time. Give two different velocities.
  - kind `no_value`: a result is not finite. Use smaller or less extreme numbers. A covariance of zero is accepted here, but the probability functions then reject the result.
- **Method:** It adds the two covariances, projects them on the encounter plane, and reads the miss point in the axes of the encounter frame.

## Frames and covariances in RTN

### `rtn_frame`

- **In plain words:** Gives you the three axes that follow one object: away from the centre of the Earth, along the path, and across the orbit plane. Use it when a covariance is given in these axes (RTN).
- **Call:** `rtn_frame(s, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `numeric(6)` | L, L/t | Position and velocity of one object | Six finite numbers; the position must not be zero and must not be parallel to the velocity |

- **Result:** A vector of 9 numbers with three unit vectors: `x` (radial, along the position), `y` (transverse) and `z` (normal, along the angular momentum).
- **Errors:**
  - kind `invalid_input`: a number in `s` is not finite. Correct the number.
  - kind `no_value`: the position is zero, or parallel to the velocity, so there are no RTN axes. Give a valid state.
- **Method:** It takes `x` along the position, `z` along the cross product of position and velocity, and `y` as `z` cross `x`.

### `cov_rtn_to_inertial`

- **In plain words:** Turns an uncertainty that is given in the RTN axes of an object into the same uncertainty in the fixed (inertial) axes. Use it before you combine covariances of two objects.
- **Call:** `cov_rtn_to_inertial(s, c, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `numeric(6)` | L, L/t | Position and velocity of one object | Six finite numbers; the position must not be zero and must not be parallel to the velocity |
  | `c` | `numeric(6)` | L² | Position covariance of object 1 (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`), in RTN axes | Finite; diagonal at least 0; each 2 x 2 principal minor at least 0 |

- **Result:** A named numeric vector (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`) in the inertial frame, in L².
- **Errors:**
  - kind `invalid_input`: a number in `s` is not finite. Correct the number.
  - kind `invalid_input`: a number in `c` is not finite, or a diagonal value is less than 0. Correct the covariance.
  - kind `no_value`: the position is zero, or parallel to the velocity, so there are no RTN axes. Give a valid state.
- **Method:** It forms F^T C F, where the rows of F are the RTN axes.

### `cov_inertial_to_rtn`

- **In plain words:** Turns an uncertainty in the fixed (inertial) axes into the RTN axes of an object. Use it when you want to read the uncertainty as radial, transverse and normal parts.
- **Call:** `cov_inertial_to_rtn(s, c, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `numeric(6)` | L, L/t | Position and velocity of one object | Six finite numbers; the position must not be zero and must not be parallel to the velocity |
  | `c` | `numeric(6)` | L² | Position covariance of object 1 (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`), in the inertial frame | Finite; diagonal at least 0; each 2 x 2 principal minor at least 0 |

- **Result:** A named numeric vector (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`) in RTN axes, in L².
- **Errors:**
  - kind `invalid_input`: a number in `s` is not finite. Correct the number.
  - kind `invalid_input`: a number in `c` is not finite, or a diagonal value is less than 0. Correct the covariance.
  - kind `no_value`: the position is zero, or parallel to the velocity, so there are no RTN axes. Give a valid state.
- **Method:** It forms F C F^T, where the rows of F are the RTN axes.

### `relative_state_rtn`

- **In plain words:** Gives the position and the velocity of object 2 as object 1 sees them, in the RTN axes of object 1. Use it to read the pass as radial, transverse and normal parts.
- **Call:** `relative_state_rtn(s1, s2, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s1` | `numeric(6)` | L, L/t | Position `r` and velocity `v` of object 1 | Six finite numbers |
  | `s2` | `numeric(6)` | L, L/t | Position and velocity of object 2, at the same time and in the same frame as `s1` | Six finite numbers; the velocity must differ from the velocity of `s1` |

- **Result:** A named numeric vector (`rx`, `ry`, `rz`, `vx`, `vy`, `vz`) with the relative position `r` (in L) and the relative velocity `v` (in L/t) of object 2 seen from object 1, in the RTN axes of object 1.
- **Errors:**
  - kind `invalid_input`: a number in `s1` or `s2` is not finite. `err$field` names the state. Correct the number.
  - kind `no_value`: the position is zero, or parallel to the velocity, so there are no RTN axes. Give a valid state.
- **Method:** It projects the difference of the two positions and of the two velocities on the RTN axes of `s1`. It adds no term for the turning of the axes.

### `miss_vector_rtn`

- **In plain words:** Gives the miss vector at the closest time in the RTN axes of object 1. Use it to tell on which side, and in which direction, the objects pass each other.
- **Call:** `miss_vector_rtn(s1, s2, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s1` | `numeric(6)` | L, L/t | Position `r` and velocity `v` of object 1 | Six finite numbers |
  | `s2` | `numeric(6)` | L, L/t | Position and velocity of object 2, at the same time and in the same frame as `s1` | Six finite numbers; the velocity must differ from the velocity of `s1` |

- **Result:** A named numeric vector with `x` (radial), `y` (transverse) and `z` (normal) parts of the miss vector at the closest time, in L.
- **Errors:**
  - kind `invalid_input`: a number in `s1` or `s2` is not finite. `err$field` names the state. Correct the number.
  - kind `no_value`: both velocities are equal, so there is no closest time. Give two different velocities.
  - kind `no_value`: the position is zero, or parallel to the velocity, so there are no RTN axes. Give a valid state.
- **Method:** It finds the closest time, moves the relative position to that time and projects it on the RTN axes of `s1`.

### `encounter_plane_rtn`

- **In plain words:** Does the same as `encounter_plane`, but the two covariances are given in the RTN axes of their objects. Use it when your data provider gives RTN covariances.
- **Call:** `encounter_plane_rtn(s1, s2, c1_rtn, c2_rtn, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s1` | `numeric(6)` | L, L/t | Position `r` and velocity `v` of object 1 | Six finite numbers |
  | `s2` | `numeric(6)` | L, L/t | Position and velocity of object 2, at the same time and in the same frame as `s1` | Six finite numbers; the velocity must differ from the velocity of `s1` |
  | `c1_rtn` | `numeric(6)` | L² | Position covariance of object 1 (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`), in the RTN axes of its state | Finite; diagonal at least 0; each 2 x 2 principal minor at least 0 |
  | `c2_rtn` | `numeric(6)` | L² | Position covariance of object 2 (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`), in the RTN axes of its state | Finite; diagonal at least 0; each 2 x 2 principal minor at least 0 |

- **Result:** A named numeric vector with the miss point `xm`, `zm` (in L) and the combined covariance `sxx`, `sxz`, `szz` (in L²) in the encounter plane.
- **Errors:**
  - kind `invalid_input`: a number in `s1` or `s2` is not finite. `err$field` names the state. Correct the number.
  - kind `invalid_input`: a covariance is not valid (`err$field` is `c1_rtn` or `c2_rtn`). Correct the diagonal or the minors.
  - kind `no_value`: both velocities are equal, so there is no closest time. Give two different velocities.
  - kind `no_value`: the position is zero, or parallel to the velocity, so there are no RTN axes. Give a valid state.
  - kind `no_value`: a result is not finite. Use smaller or less extreme numbers.
- **Method:** It turns each covariance into inertial axes, and then does the same steps as `encounter_plane`.

## Uncertainty of the position

### `principal_2d`

- **In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.
- **Call:** `principal_2d(sxx, sxy, syy, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sxx` | `number` | L² | Variance along the first axis | Finite and at least 0 |
  | `sxy` | `number` | L² | Covariance of the two axes | Finite; `sxy²` at most `sxx * syy` |
  | `syy` | `number` | L² | Variance along the second axis | Finite and at least 0 |

- **Result:** A named numeric vector with `var_major` (the larger eigenvalue, in L²), `var_minor` (the smaller, at least 0, in L²) and `angle` (direction of the long axis, in radians, above -π/2 and up to π/2).
- **Errors:**
  - kind `invalid_input`: `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy²` is more than `sxx * syy`. `err$field` names the input.
  - kind `no_value`: a result is too large for the number type. Use smaller numbers.
- **Method:** It solves the eigenvalue problem of the 2 x 2 matrix with a stable closed form.

### `mahalanobis_2d`

- **In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.
- **Call:** `mahalanobis_2d(e, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `numeric(5)` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |

- **Result:** A number without unit: the distance in standard deviations.
- **Errors:**
  - kind `invalid_input`: a field of `e` is not valid (`err$field` is the field, or `sxz` for the determinant). Correct the input.
  - kind `no_value`: the result is not finite. Use smaller numbers.
- **Method:** It computes the square root of the miss vector times the inverse covariance times the miss vector.

## Probability of collision

### `pc_small_radius`

- **In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.
- **Call:** `pc_small_radius(e, r, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `numeric(5)` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `number` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A number without unit: the probability, from 0 to 1.
- **Errors:**
  - kind `invalid_input`: a field of `e` is not valid (`err$field` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - kind `no_value`: the smaller standard deviation is zero or a value is not finite. Use a valid covariance.
- **Method:** It multiplies the area of the disk by the Gaussian density at the miss point. Use it only when the radius is small, compared with the uncertainty.

### `pc_foster`

- **In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.
- **Call:** `pc_foster(e, r, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `numeric(5)` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `number` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A number without unit: the probability, from 0 to 1.
- **Errors:**
  - kind `invalid_input`: a field of `e` is not valid (`err$field` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - kind `no_value`: the smaller standard deviation is zero or a value is not finite. Use a valid covariance.
  - kind `no_convergence`: the integration does not converge within 10 refinements. Use a different radius or covariance.
- **Method:** It integrates the Gaussian density over the disk with Gauss-Legendre quadrature, with breaks where the integrand changes fast.

### `pc_chan`

- **In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.
- **Call:** `pc_chan(e, r, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `numeric(5)` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `number` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A number without unit: the probability, from 0 to 1.
- **Errors:**
  - kind `invalid_input`: a field of `e` is not valid (`err$field` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - kind `no_value`: a value is not finite. Use smaller numbers.
  - kind `no_convergence`: the series needs more than 100000 terms, or the mixture needs more than 2^20 terms. Use a different radius or covariance.
- **Method:** It replaces the disk by a disk of equal area in a round uncertainty and sums a series for the result.

### `pc_equal_area_square`

- **In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.
- **Call:** `pc_equal_area_square(e, r, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `numeric(5)` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `number` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A number without unit: the probability, from 0 to 1.
- **Errors:**
  - kind `invalid_input`: a field of `e` is not valid (`err$field` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - kind `no_value`: the smaller standard deviation is zero or a value is not finite. Use a valid covariance.
- **Method:** It replaces the disk by a square of equal area and uses the exact normal mass on each side.

### `pc_max_small_radius`

- **In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.
- **Call:** `pc_max_small_radius(e, r, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `numeric(5)` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `number` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A named numeric vector with `pc` (the largest probability, without unit) and `k` (the scale of the covariance that gives it, without unit).
- **Errors:**
  - kind `invalid_input`: a field of `e` is not valid (`err$field` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - kind `no_value`: the miss is zero, or the result is not finite. Give a miss that is not zero.
- **Method:** It scales the covariance by `k²` and finds the `k` that gives the largest small-radius probability.

### `pc_orientation_bounds`

- **In plain words:** Gives the lowest and the highest probability that you get when the covariance turns around the miss point and keeps its shape. Use it to see how much the unknown direction of the uncertainty matters. Like the small-radius probability, it is an approximation.
- **Call:** `pc_orientation_bounds(e, r, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `numeric(5)` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `number` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A named numeric vector with `lo` (the smallest small-radius probability) and `hi` (the largest), over all turns of the covariance. Both have no unit.
- **Errors:**
  - kind `invalid_input`: a field of `e` is not valid (`err$field` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - kind `no_value`: a smaller standard deviation is zero. Use a valid covariance.
- **Method:** It takes the two eigenvalues of the covariance and evaluates the small-radius formula at the two extreme turns.

### `pc_max_major_axis`

- **In plain words:** Gives the largest probability that you get when you stretch or shrink only the longest axis of the uncertainty, and the scale at which it happens. Use it when only that axis is poorly known. It is an approximation.
- **Call:** `pc_max_major_axis(e, r, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `numeric(5)` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `number` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A named numeric vector with `pc` (the largest small-radius probability, without unit) and `k` (the scale of the major axis that gives it, without unit).
- **Errors:**
  - kind `invalid_input`: a field of `e` is not valid (`err$field` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - kind `no_value`: the miss is zero, or a smaller standard deviation is zero. Give a miss that is not zero.
- **Method:** It scales only the major axis of the covariance and finds the scale that gives the largest small-radius probability.

### `pc_max_orientation_scale`

- **In plain words:** Gives the largest probability that you get when the covariance can turn and change its size. Use it for a worst-case screening. It is an approximation, and it can be more than one when the radius is not small.
- **Call:** `pc_max_orientation_scale(e, r, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `numeric(5)` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `number` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A named numeric vector with `pc` (the largest small-radius probability, without unit) and `k` (the scale that gives it, without unit).
- **Errors:**
  - kind `invalid_input`: a field of `e` is not valid (`err$field` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - kind `no_value`: the miss is zero, or a smaller standard deviation is zero. Give a miss that is not zero.
- **Method:** It uses the closed form of the maximum over all turns and all scales of the covariance.

### `pc_small_radius_scaled`

- **In plain words:** Gives the small-radius probability when you make the covariance bigger or smaller by a scale `k`. Use it to see how the probability changes when the uncertainty is wrong by a known factor.
- **Call:** `pc_small_radius_scaled(e, r, k, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `numeric(5)` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `number` | L | Hard-body radius | Finite and greater than 0 |
  | `k` | `number` | none | Scale of the covariance: the covariance is multiplied by `k²` | Finite and greater than 0 |

- **Result:** A number without unit: the small-radius probability for the scaled covariance.
- **Errors:**
  - kind `invalid_input`: a field of `e` is not valid (`err$field` is the field, or `sxz` for the determinant), or `r` or `k` is not finite or not greater than 0. Correct the input.
  - kind `no_value`: the result is not finite. Use smaller numbers.
- **Method:** It evaluates the small-radius formula with the covariance multiplied by `k²`.

### `pc_dilution_scales`

- **In plain words:** Finds the two scales of the covariance at which the probability falls to a level that you choose. Use it to see how wrong the uncertainty must be before the risk is below that level (the dilution region).
- **Call:** `pc_dilution_scales(e, r, threshold, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `numeric(5)` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `number` | L | Hard-body radius | Finite and greater than 0 |
  | `threshold` | `number` | none | Probability level to cross | Finite and greater than 0 |

- **Result:** A named numeric vector with `lo` and `hi`: the two scales `k` (without unit) at which the small-radius probability equals the threshold. Between them the probability is above the threshold.
- **Errors:**
  - kind `invalid_input`: a field of `e` is not valid (`err$field` is the field, or `sxz` for the determinant), or `r` or `threshold` is not finite or not greater than 0. Correct the input.
  - kind `no_value`: the miss is zero, the threshold is more than the largest probability, or the result is not finite. Use a lower threshold.
- **Method:** It solves the equation of the small-radius probability with the Lambert W function, on its two branches.

## Normal distribution

### `normal_interval`

- **In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.
- **Call:** `normal_interval(lo, hi, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lo` | `number` | none | Lower bound, in standard deviations | Not NaN |
  | `hi` | `number` | none | Upper bound, in standard deviations | Not NaN; at least `lo` |

- **Result:** A number without unit: the probability that a standard normal value lies between `lo` and `hi`.
- **Errors:**
  - kind `invalid_input`: `lo` or `hi` is NaN, or `hi` is less than `lo`. `err$field` names the input.
- **Method:** It uses the error function in a stable form, so tails and short intervals keep their digits.

### `normal_centred`

- **In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.
- **Call:** `normal_centred(centre, half, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `centre` | `number` | none | Centre of the interval, in standard deviations | Finite |
  | `half` | `number` | none | Half width of the interval | Finite and at least 0 |

- **Result:** A number without unit: the probability that a standard normal value lies within `half` of `centre`.
- **Errors:**
  - kind `invalid_input`: `centre` is not finite, or `half` is not finite or is less than 0. `err$field` names the input.
- **Method:** It uses the error function in a stable form with the centre and the half width, so it forms no two near-equal bounds.

### `normal_upper_tail`

- **In plain words:** Gives the chance that a normal value is above a point. For example, 3 standard deviations gives about 1 in 750. Use it for a one-sided test.
- **Call:** `normal_upper_tail(x, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | Point, in standard deviations | Not NaN |

- **Result:** A number without unit: the probability that a standard normal value is more than `x`.
- **Errors:**
  - kind `invalid_input`: `x` is NaN. Give a number.
- **Method:** It uses the complementary error function, so the far tail keeps its digits.

### `normal_upper_quantile`

- **In plain words:** Does the reverse of `normal_upper_tail`: it gives the point above which a chosen share of the normal values lie. Use it to find the number of standard deviations for a given risk.
- **Call:** `normal_upper_quantile(q, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | Upper-tail probability | Greater than 0 and less than 1 |

- **Result:** A number in standard deviations: the point `x` where the upper tail equals `q`.
- **Errors:**
  - kind `invalid_input`: `q` is not between 0 and 1. Give a number inside the range.
  - kind `no_value`: the iteration does not converge. Use a value that is not so near 0 or 1.
- **Method:** It starts from the leading term of the tail and applies at most eight Halley steps.

### `normal_quantile`

- **In plain words:** Gives the point below which a chosen share of the normal values lie. For example, 0.975 gives about 1.96. Use it to find limits of a confidence interval.
- **Call:** `normal_quantile(p, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | none | Lower-tail probability | Greater than 0 and less than 1 |

- **Result:** A number in standard deviations: the point `x` where the probability of a smaller value equals `p`.
- **Errors:**
  - kind `invalid_input`: `p` is not between 0 and 1. Give a number inside the range.
  - kind `no_value`: the iteration does not converge. Use a value that is not so near 0 or 1.
- **Method:** It uses the inverse of the upper tail, with the sign reversed.

## Screening filters

### `apsis_gap`

- **In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.
- **Call:** `apsis_gap(a1, e1, a2, e2, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | `number` | L | Semi-major axis of orbit 1 | Finite and greater than 0 |
  | `e1` | `number` | none | Eccentricity of orbit 1 | Finite; at least 0 and less than 1 |
  | `a2` | `number` | L | Semi-major axis of orbit 2 | Finite and greater than 0 |
  | `e2` | `number` | none | Eccentricity of orbit 2 | Finite; at least 0 and less than 1 |

- **Result:** A number in L: the gap between the two orbits in distance from the centre. A negative value means that the distance ranges overlap.
- **Errors:**
  - kind `invalid_input`: an axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more. `err$field` names the input.
  - kind `no_value`: the gap is not finite. Use smaller numbers.
- **Method:** It subtracts the lowest of the two highest points from the highest of the two lowest points of the orbits.

### `encounter_duration`

- **In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.
- **Call:** `encounter_duration(miss, speed, d, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `miss` | `number` | L | Miss distance | Finite and at least 0 |
  | `speed` | `number` | L/t | Relative speed | Finite and greater than 0 |
  | `d` | `number` | L | Radius of the sphere | Finite and greater than 0 |

- **Result:** A number in t: the time that the path spends inside the sphere.
- **Errors:**
  - kind `invalid_input`: `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0. `err$field` names the input.
  - kind `no_value`: the result is not finite. Use smaller numbers.
- **Method:** It finds the length of the chord of the sphere on a straight path and divides it by the speed.

### `ellipsoid_entry_exit`

- **In plain words:** Gives the time when a straight path enters an ellipsoid and the time when it leaves it. Use it when the safety volume around an object is not a sphere.
- **Call:** `ellipsoid_entry_exit(dr, dv, axes, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dr` | `numeric(3)` | L | Relative position at time 0 | Finite |
  | `dv` | `numeric(3)` | L/t | Relative velocity | Finite |
  | `axes` | `numeric(3)` | L | Semi-axes `x`, `y`, `z` of the ellipsoid, which is centred on object 1 | Finite; greater than 0 |

- **Result:** A named numeric vector with `lo` (the entry time) and `hi` (the exit time), in t. A time can be negative.
- **Errors:**
  - kind `invalid_input`: a number is not finite, or an axis is not greater than 0. `err$field` names the input.
  - kind `no_value`: the relative velocity is zero, or the path misses the ellipsoid. Check the path.
- **Method:** It solves the quadratic equation of a straight path in an ellipsoid with stable roots.

### `ellipsoid_duration`

- **In plain words:** Gives how long a straight path stays inside an ellipsoid. It is 0 when the path misses the ellipsoid.
- **Call:** `ellipsoid_duration(dr, dv, axes, single = FALSE)`. With `single = TRUE` the function rounds the inputs to single precision (32 bits).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dr` | `numeric(3)` | L | Relative position at time 0 | Finite |
  | `dv` | `numeric(3)` | L/t | Relative velocity | Finite |
  | `axes` | `numeric(3)` | L | Semi-axes `x`, `y`, `z` of the ellipsoid, which is centred on object 1 | Finite; greater than 0 |

- **Result:** A number in t: the time that the path spends inside the ellipsoid.
- **Errors:**
  - kind `invalid_input`: a number is not finite, or an axis is not greater than 0. `err$field` names the input.
  - kind `no_value`: the relative velocity is zero. Give a moving path.
- **Method:** It uses the discriminant of the same quadratic equation: duration = 2 √disc / A.

## Number types

All inputs are numeric vectors. Integers are turned into numbers.
All results are numeric vectors. A result with several parts has names, for example `t`, `miss` and `speed`.

The small-radius probability and its maxima are approximations.
Outside the small-radius regime they can be more than one.

The batch functions are in the Rust library only.

### `mahalanobis_3d`

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

**Call:** `mahalanobis_3d(r1, r2, c1, c2, single = FALSE)`. A position is `c(x, y, z)`; a covariance is `c(xx, xy, xz, yy, yz, zz)`.

**Inputs:**
- `r1`: Position of object 1, in `L`. Finite.
- `r2`: Position of object 2, in `L`. Finite.
- `c1`: Position covariance of object 1 (xx, xy, xz, yy, yz, zz), in `L^2`. Finite.
- `c2`: Position covariance of object 2, in `L^2`. Finite. `c1 + c2` must be positive definite.

**Result:** A number without unit: the distance in standard deviations. For `r = (3, 4, 0)` and two unit covariances it is `5 / sqrt(2)`, about 3.5355339059.

**It fails when:** a part of `r1`, `r2`, `c1` or `c2` is not finite (the error names the input), or `c1 + c2` is not positive definite (the error names `c2`), or the result is above the largest value of the type.

**Errors:** A failure stops with an error of class `ricemath_error` (fields `kind`, `field`, `reason`).

**Example:**

```r
i <- c(1, 0, 0, 1, 0, 1)
print(mahalanobis_3d(c(0, 0, 0), c(3, 4, 0), i, i), digits = 11)
```

```text
3.5355339059
```

### `mahalanobis_3d_combined`

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

**Call:** `mahalanobis_3d_combined(r, c, single = FALSE)`.

**Inputs:**
- `r`: Relative position, in `L`. Finite.
- `c`: Combined covariance (xx, xy, xz, yy, yz, zz), in `L^2`. Finite and positive definite.

**Result:** A number without unit: the distance in standard deviations. For `r = (3, 4, 0)` and the unit covariance it is 5.

**It fails when:** a part of `r` or `c` is not finite, or `c` is not positive definite (the error names the input), or the result is above the largest value of the type.

**Errors:** A failure stops with an error of class `ricemath_error` (fields `kind`, `field`, `reason`).

**Example:**

```r
print(mahalanobis_3d_combined(c(3, 4, 0), c(1, 0, 0, 1, 0, 1)), digits = 11)
```

```text
5
```

### `mahalanobis_3d_tail`

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

**Call:** `mahalanobis_3d_tail(d, single = FALSE)`.

**Inputs:**
- `d`: Distance in standard deviations, no unit. Finite and at least 0.

**Result:** A number from 0 to 1 without unit: the chance of a length of at least `d`. It is about 0.2614641299 for `d = 2`. It is not a collision probability.

**It fails when:** `d` is not finite or is less than 0 (the error names `d`).

**Errors:** A failure stops with an error of class `ricemath_error` (fields `kind`, `field`, `reason`).

**Example:**

```r
print(mahalanobis_3d_tail(2), digits = 10)
```

```text
0.2614641299
```

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d, mahalanobis_3d_combined, mahalanobis_3d_batch, mahalanobis_3d_tail

The batch form `mahalanobis_3d_batch` is not in this language: the C library has no export that takes a pointer and a length. Call the single form in a loop.

## Release notes

Newest first. The full list is in the [changelog](https://github.com/ricemath/ricemath-conjunction/blob/main/CHANGELOG.md).

- **0.1.1:** the first release of the R package. It has 30 functions, each in double and single precision, and an error class with the kind, the field and the reason.

## Help

If you find a mistake or you have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-conjunction/issues).
The source of this package is in the [source folder](https://github.com/ricemath/ricemath-conjunction/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `pc_monte_carlo`

- **In plain words:** Counts hits from position and velocity draws supplied by you.
- **Call:** `pc_monte_carlo(relative, covariance, r, normals, alpha, single = FALSE)`.
- **Inputs:** Relative state uses L and L/t; covariance contains 36 row-major
  entries ordered rx ry rz vx vy vz with blocks in L², L²/t and L²/t².
  Radius is positive in L. Normals are finite dimensionless standard normal
  draws, six per sample. Alpha is dimensionless and strictly between zero and one.
- **Result:** Named numeric vector hits, samples, pc, lo, hi. Counts are exact
  integers; probabilities and confidence bounds are dimensionless.
- **Errors:** `ricemath_error` names the invalid argument in `field` with kind
  `invalid_input`; `no_value` reports unrepresentable arithmetic. Wrong shapes stop.
- **Example:** Supply a six-component state, 36 covariance entries and a flat
  sequence of draws; select `single = TRUE` for single precision.
- **Method:** Calls the C library's Gaussian sampling and conservative binomial
  bounds. Independent normal draws are required for coverage. No RNG or jitter.
