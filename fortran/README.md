# ricemath-conjunction for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#vb)

The `ricemath_conjunction` module is a Fortran package for spacecraft conjunctions. A conjunction is a close pass of two objects in space.
Two objects fly in space. Will they hit each other? This package helps you answer that question.
You give it the position, the speed and the size of the uncertainty of each object.
The package tells you how close they come, when they come closest, and how likely a hit is.
Satellite operators and flight safety engineers use it to decide if a satellite must move away.
The package does not calculate orbits. You supply the states and the covariances.
The module calls the compiled C library of this project through `iso_c_binding`.

## Install

You need `gfortran` (or another Fortran 2008 compiler) and the Fortran package manager `fpm`.
You also need the compiled C library `libricemath_conjunction_capi` (build it with `cargo build --release -p ricemath-conjunction-capi`).

Add the package to the `fpm.toml` of your program:

```toml
[dependencies]
ricemath-conjunction = { git = "https://github.com/ricemath/ricemath-conjunction" }
```

Tell the linker where the library is, and run:

```sh
fpm run --link-flag -L/path/to/library
```

Set `LD_LIBRARY_PATH` to the same folder when you run the program.
In your code, write `use ricemath_conjunction`.

## Quick start

A state is six numbers: `(rx, ry, rz, vx, vy, vz)`. Here the first object is at the origin and moves along x at 1.
The second object is at x = 10, y = 3 and moves along x at -1.

```fortran
program example
  use ricemath_conjunction
  implicit none
  real(dp) :: s1(6), s2(6), out(3)
  type(rm_error) :: err

  s1 = [0.0_dp, 0.0_dp, 0.0_dp, 1.0_dp, 0.0_dp, 0.0_dp]
  s2 = [10.0_dp, 3.0_dp, 0.0_dp, -1.0_dp, 0.0_dp, 0.0_dp]
  call closest_approach(s1, s2, out, err)
  if (err%status /= 0) error stop 'closest_approach failed'
  print '(a,f6.2)', 'time  =', out(1)
  print '(a,f6.2)', 'miss  =', out(2)
  print '(a,f6.2)', 'speed =', out(3)
end program example
```

Output:

```text
time  =  5.00
miss  =  3.00
speed =  2.00
```

## Errors

A function never stops your program. It sets the last argument `err`, a `type(rm_error)`.
When `err%status` is 0, the call worked. When it is not 0, the call failed and the result is set to 0.
The fields of `err`:

- `status`: the number of the status. 0 means success.
- `kind`: the number of the kind of error. The constants are `rm_ok`, `rm_invalid_input`, `rm_no_value`, `rm_no_convergence`, `rm_null_pointer`, `rm_panic` and `rm_unknown_error`.
- `kind_name`: the name of the kind of error, for example `invalid_input`.
- `field`: the name of the input that is wrong. It can be empty.
- `reason`: a short text that tells why.

```fortran
program failing
  use ricemath_conjunction
  implicit none
  real(dp) :: out(2)
  type(rm_error) :: err

  call normal_interval(2.0_dp, 1.0_dp, out, err)
  print '(a)', trim(err%kind_name)
  print '(a)', trim(err%field)
  print '(a)', trim(err%reason)
end program failing
```

Output:

```text
invalid_input
hi
must be at least lo
```

The function `error_kind_name(status)` gives the name of the kind of a status. The function `version()` gives the version of the C library.

## Units and types

Use one unit of length `L` and one unit of time `t`. Speeds are in `L / t`, covariances in `L^2`, angles in radians. Probabilities have no unit.
All numbers are `real(dp)` (double precision). The kind `dp` comes from the module.

- A state is an array of 6 numbers: `(rx, ry, rz, vx, vy, vz)`.
- A covariance is an array of 6 numbers: `(xx, xy, xz, yy, yz, zz)`.
- An encounter `e` is an array of 5 numbers: `(xm, zm, sxx, sxz, szz)`.
- A vector is an array of 3 numbers: `(x, y, z)`.
- A result is written to the array `out`. Its size is given with each function.

## Functions

Every function is a `subroutine`. The last two arguments are `out` and `err`.
The text under **Inputs** and **Result** names records such as `State` or `Encounter`; read each one as the array described above.


### closest_approach

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

**Call:** `call closest_approach(s1, s2, out, err)`. The result array `out` has 3 numbers.

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** An `Approach` with `t` (time of closest approach after the common time, in `t`; negative if the objects already move apart), `miss` (smallest distance, in `L`) and `speed` (relative speed, in `L / t`).

**It fails when:** a number in `s1` or `s2` is not finite (the error names `s1` or `s2`), or both velocities are equal, so there is no single closest time (`NoValue`).

### encounter_frame

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

**Call:** `call encounter_frame(s1, s2, out, err)`. The result array `out` has 9 numbers.

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** A `Frame` with three unit vectors: `x` (along the miss vector), `y` (along the relative velocity) and `z` (`x` cross `y`). The plane of `x` and `z` is the encounter plane.

**It fails when:** a number in `s1` or `s2` is not finite, both velocities are equal, or a step gives a value that is not finite (`NoValue`).

### encounter_plane

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

**Call:** `call encounter_plane(s1, s2, c1, c2, out, err)`. The result array `out` has 5 numbers.

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. The velocity must not equal the velocity of `s1`.
- `c1`: a `Cov3` for object 1, in `L^2`, in the frame of its state. Each part must be finite, the diagonal must be at least 0, and each 2 x 2 principal minor must be at least 0.
- `c2`: a `Cov3` for object 2, with the same rules as `c1`.

**Result:** An `Encounter`: the miss point `xm`, `zm` and the combined covariance `sxx`, `sxz`, `szz` in the encounter plane.

**It fails when:** a state or a covariance is not valid (the error names `s1`, `s2`, `c1` or `c2`), both velocities are equal, or a result is not finite (`NoValue`). A covariance of zero is accepted here, but the probability functions then reject the result.

### principal_2d

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

**Call:** `call principal_2d(sxx, sxy, syy, out, err)`. The result array `out` has 3 numbers.

**Inputs:**
- `sxx`: variance along the first axis, in `L^2`. It must be finite and at least 0.
- `sxy`: covariance of the two axes, in `L^2`. It must be finite, and `sxy^2` must not be more than `sxx * syy`.
- `syy`: variance along the second axis, in `L^2`. It must be finite and at least 0.

**Result:** A `Principal2` with `var_major` (the larger eigenvalue), `var_minor` (the smaller, at least 0) and `angle` (direction of the long axis, in radians, above -pi/2 and up to pi/2).

**It fails when:** `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy^2` is more than `sxx * syy` (the error names the input), or a result is too large for the number type (`NoValue`). Zero and singular matrices are accepted.

### mahalanobis_2d

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

**Call:** `call mahalanobis_2d(e, out, err)`. The result array `out` has 1 number.

**Inputs:**
- `e`: an `Encounter` (miss point in `L`, covariance in `L^2`). All fields must be finite, `sxx` and `szz` must be greater than 0, and `sxx * szz - sxz^2` must be greater than 0.

**Result:** A number without unit: the distance in standard deviations.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant), or the result is not finite (`NoValue`).

### pc_small_radius

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

**Call:** `call pc_small_radius(e, r, out, err)`. The result array `out` has 1 number.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, the covariance is not positive definite (the error names `sxz`), or `r` is not finite and greater than 0 (the error names `r`). It also fails when the result is not finite (`NoValue`).

### pc_foster

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

**Call:** `call pc_foster(e, r, out, err)`. The result array `out` has 1 number.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number from 0 to 1, without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the smaller standard deviation is zero or a value is not finite (`NoValue`), or the numerical integration does not converge within 10 refinements (`NoConvergence`).

### pc_chan

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

**Call:** `call pc_chan(e, r, out, err)`. The result array `out` has 1 number.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), a value is not finite (`NoValue`), or the series needs more than 100000 terms or the mixture needs more than 2^20 terms (`NoConvergence`).

### pc_equal_area_square

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

**Call:** `call pc_equal_area_square(e, r, out, err)`. The result array `out` has 1 number.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), or the smaller standard deviation is zero or a value is not finite (`NoValue`).

### pc_max_small_radius

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

**Call:** `call pc_max_small_radius(e, r, out, err)`. The result array `out` has 2 numbers.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** A `PcMax` with `pc` (the largest probability of the small-radius estimate) and `k` (the factor of the standard deviations where it happens).

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the miss is zero, or the result is not finite (`NoValue`).

### normal_interval

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

**Call:** `call normal_interval(lo, hi, out, err)`. The result array `out` has 1 number.

**Inputs:**
- `lo`: lower bound, in standard deviations of the standard normal curve. It must not be NaN. It can be minus infinity.
- `hi`: upper bound, in the same units. It must not be NaN and must be at least `lo`. It can be plus infinity.

**Result:** The probability, from 0 to 1. Equal bounds give 0.

**It fails when:** `lo` or `hi` is NaN, or `hi` is less than `lo` (the error names the input).

### normal_centred

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

**Call:** `call normal_centred(centre, half, out, err)`. The result array `out` has 1 number.

**Inputs:**
- `centre`: the middle of the range, in standard deviations. It must be finite.
- `half`: the half width of the range, in standard deviations. It must be finite and at least 0.

**Result:** The probability, from 0 to 1.

**It fails when:** `centre` is not finite, or `half` is not finite or is less than 0 (the error names the input).

### apsis_gap

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

**Call:** `call apsis_gap(a1, e1, a2, e2, out, err)`. The result array `out` has 1 number.

**Inputs:**
- `a1`: semi-major axis of orbit 1 (half the length of the long axis), in `L`. It must be finite and greater than 0.
- `e1`: eccentricity of orbit 1, without unit. It must be at least 0 and less than 1.
- `a2`: semi-major axis of orbit 2, in `L`, with the same rule as `a1`.
- `e2`: eccentricity of orbit 2, with the same rule as `e1`.

**Result:** The gap between the two height ranges of the orbits, in `L`. A positive gap means the orbits never share a height. A gap of 0 or less does not prove a collision.

**It fails when:** an axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more (the error names the input), or the gap is not finite (`NoValue`).

### encounter_duration

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

**Call:** `call encounter_duration(miss, speed, d, out, err)`. The result array `out` has 1 number.

**Inputs:**
- `miss`: the miss distance, in `L`. It must be finite and at least 0.
- `speed`: the relative speed, in `L / t`. It must be finite and greater than 0.
- `d`: the radius of the screening sphere (not the diameter), in `L`. It must be finite and greater than 0.

**Result:** The time inside the sphere, in `t`. It is 0 when `miss` is `d` or more.

**It fails when:** `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0 (the error names the input), or the result is not finite (`NoValue`).

### mahalanobis_3d

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

**Call:** `call mahalanobis_3d(r1, r2, c1, c2, out, err)`. `r1` and `r2` have 3 numbers, `c1` and `c2` have 6; `out` is one `real(dp)`.

**Inputs:**
- `r1`: Position of object 1, in `L`. Finite.
- `r2`: Position of object 2, in `L`. Finite.
- `c1`: Position covariance of object 1 (xx, xy, xz, yy, yz, zz), in `L^2`. Finite.
- `c2`: Position covariance of object 2, in `L^2`. Finite. `c1 + c2` must be positive definite.

**Result:** A number without unit: the distance in standard deviations. For `r = (3, 4, 0)` and two unit covariances it is `5 / sqrt(2)`, about 3.5355339059.

**It fails when:** a part of `r1`, `r2`, `c1` or `c2` is not finite (the error names the input), or `c1 + c2` is not positive definite (the error names `c2`), or the result is above the largest value of the type.

**Errors:** `err%kind` is not 0 on failure (`rm_invalid_input` or `rm_no_value`) and `err%field` names the input; `out` is then 0. The single precision form is not in this package.

**Example:**

```fortran
call mahalanobis_3d([0d0,0d0,0d0], [3d0,4d0,0d0], [1d0,0d0,0d0,1d0,0d0,1d0], [1d0,0d0,0d0,1d0,0d0,1d0], out, err)
print '(f13.10)', out
```

```text
3.5355339059
```

### mahalanobis_3d_combined

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

**Call:** `call mahalanobis_3d_combined(r, c, out, err)`.

**Inputs:**
- `r`: Relative position, in `L`. Finite.
- `c`: Combined covariance (xx, xy, xz, yy, yz, zz), in `L^2`. Finite and positive definite.

**Result:** A number without unit: the distance in standard deviations. For `r = (3, 4, 0)` and the unit covariance it is 5.

**It fails when:** a part of `r` or `c` is not finite, or `c` is not positive definite (the error names the input), or the result is above the largest value of the type.

**Errors:** `err%kind` is not 0 on failure (`rm_invalid_input` or `rm_no_value`) and `err%field` names the input; `out` is then 0. The single precision form is not in this package.

**Example:**

```fortran
call mahalanobis_3d_combined([3d0,4d0,0d0], [1d0,0d0,0d0,1d0,0d0,1d0], out, err)
print '(f13.10)', out
```

```text
5
```

### mahalanobis_3d_tail

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

**Call:** `call mahalanobis_3d_tail(d, out, err)`.

**Inputs:**
- `d`: Distance in standard deviations, no unit. Finite and at least 0.

**Result:** A number from 0 to 1 without unit: the chance of a length of at least `d`. It is about 0.2614641299 for `d = 2`. It is not a collision probability.

**It fails when:** `d` is not finite or is less than 0 (the error names `d`).

**Errors:** `err%kind` is not 0 on failure (`rm_invalid_input` or `rm_no_value`) and `err%field` names the input; `out` is then 0. The single precision form is not in this package.

**Example:**

```fortran
call mahalanobis_3d_tail(2d0, out, err)
print '(f13.10)', out
```

```text
0.2614641299
```

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d, mahalanobis_3d_combined, mahalanobis_3d_batch, mahalanobis_3d_tail

The batch form `mahalanobis_3d_batch` is not in this language: the C library has no export that takes a pointer and a length. Call the single form in a loop.

The batch functions are in the Rust library only. The `f32` functions are not in this package.

## Measured inputs

You can give a function a measured number for each input: a value and its standard deviation.
The same name takes both forms, so you keep your plain calls. A plain call does not change: same arguments, same result bits, same errors.
The measured form takes one `type(measured)` per input, in the order of the plain arguments (an encounter is five measured numbers in an array).
It returns a `type(measured_result)` for each output, and an optional last argument `correlation` (a square matrix, one row per input; no matrix means independent inputs).
The measured form is in the 30 functions that the C library propagates. The 12 geometry functions are `closest_approach`, `encounter_frame`, `rtn_frame`, `cov_rtn_to_inertial`, `cov_inertial_to_rtn`, `encounter_plane`, `encounter_plane_rtn`, `relative_state_rtn`, `miss_vector_rtn`, `mahalanobis_2d`, `ellipsoid_entry_exit` and `ellipsoid_duration`. The other 18 are: `pc_foster`, `pc_chan`, `pc_small_radius`, `pc_equal_area_square`, `pc_max_small_radius`, `pc_max_major_axis`, `pc_max_orientation_scale`, `pc_orientation_bounds`, `pc_small_radius_scaled`, `pc_dilution_scales`, `principal_2d`, `normal_interval`, `normal_centred`, `normal_upper_tail`, `normal_upper_quantile`, `normal_quantile`, `apsis_gap` and `encounter_duration`.

Both calls side by side:

```fortran
program both
  use ricemath_conjunction
  implicit none
  real(dp) :: plain
  type(measured_result) :: res
  type(rm_error) :: err

  ! Plain call.
  call normal_quantile(0.999_dp, plain, err)
  ! Measured call: the same name, a measured p with a standard deviation of 0.001.
  call normal_quantile(measured(0.999_dp, 0.001_dp), res, err)
  if (err%status /= 0) error stop 'normal_quantile failed'
  print '(a,f8.4)', 'plain value  =', plain
  print '(a,f8.4)', 'measured     =', res%value        ! the same bits as the plain value
  print '(a,f8.4)', 'std_dev      =', res%std_dev
  print '(a,f8.4)', 'd value/d p  =', res%gradient(1)
  print '(a)', 'note: ' // note_text(res)              ! near_limit: p
end program both
```

Rules of the measured form:

- A geometry function takes one `type(measured)` array for each plain argument (a state is 6 numbers, a covariance is 6 numbers) and gives an array of `type(measured_result)`, one for each output (for `rtn_frame`, 9). `res(k)%gradient` has up to 24 entries.

- A `std_dev` of zero means exact. A negative, infinite or NaN `std_dev` sets `err` with `field` equal to `std_dev`.
- A nominal value out of range gives the same error as the plain call.
- `res%value` equals the plain result. `res%gradient(i)` is the derivative with respect to input `i`; `res%std_dev` uses all of them and the matrix.
- Read the note with `note_text(res)`. It is empty for a clean result. `near_limit: p` means that the interval of two standard deviations of input `p` leaves its range, or that a seam of the formula is near.
- Near a jump the C library gives no single linear uncertainty for the affected output. That output has `res%available` false, NaN for value and std_dev, and a note that starts with `unavailable`. The other outputs stay usable. When no output is available, the call fails with status 7.

## Release notes

Newest first. The full list is in the [changelog](https://github.com/ricemath/ricemath-conjunction/blob/main/CHANGELOG.md).

- **0.1.1:** the first release of the Fortran package. It has 30 functions in double precision and an error record for each call.

## Help

If you find a mistake or you have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-conjunction/issues).
The source of this package is in the [fortran folder](https://github.com/ricemath/ricemath-conjunction/tree/main/fortran).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### pc_monte_carlo

The relative state uses L and L/t; the 36 covariance values are row-major,
ordered rx ry rz vx vy vz, with blocks in L², L²/t and L²/t². The radius
uses L. Normals are supplied by the caller, six dimensionless finite values
per sample. Alpha is a dimensionless failure probability in (0,1). Integer
hits and samples accompany dimensionless pc, lo and hi. Independent normal
draws are required for coverage. No RNG or covariance jitter is used.
InvalidInput names the first invalid argument; NoValue reports unrepresentable
arithmetic. The replay test reads the same draws as Rust and checks all bits.

Call: `call pc_monte_carlo(relative, covariance, r, normals, alpha, out, err)`; `out` is `rm_monte_carlo`.
