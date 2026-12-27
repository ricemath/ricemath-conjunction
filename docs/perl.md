# Math::RiceMath::Conjunction, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#vb)

Two objects fly in space. Will they hit each other? This library helps you answer that question.
Satellites, rocket stages and pieces of debris move very fast.
A close pass of two of them is a "conjunction".
You give the library the position, the speed and the size of the uncertainty of each object.
The library tells you how close they come, when they come closest, and how likely a hit is.
Satellite operators and flight safety engineers use it to decide if a satellite must move away.
For example, two satellites pass 200 metres apart, and each position is only known to within 100 metres.
The library can tell you that the chance of a hit is small, for example 1 in 10 000. You then decide if that is too high.

`Math::RiceMath::Conjunction` is the Perl module of the library. It calls the C library of this repository through FFI::Platypus. It does not redo any numerical method in Perl.

## Install

Install the prebuilt C library from the [GitHub releases](https://github.com/ricemath/ricemath-conjunction/releases) page. Set `RICEMATH_CONJUNCTION_LIB` to its full path, or install the library in a system library path.

Install the Perl module from [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Conjunction):

```sh
cpanm Math::RiceMath::Conjunction
```

To build the C library from source, run these commands from the repository root:

```sh
cargo build --release -p ricemath-conjunction-capi
perl -Iperl/lib perl/examples/example.pl
```

- **Versions:** Perl 5.20 or newer, and FFI::Platypus 2.00 or newer. Test2::V0 is needed only for the tests.
- **Platforms:** Linux (`libricemath_conjunction_capi.so`) and macOS (`libricemath_conjunction_capi.dylib`), built in `target/release/` of the checkout.
- **Other library path:** set `RICEMATH_CONJUNCTION_LIB=/absolute/path/libricemath_conjunction_capi.so` before the first call.
- **Module path:** if Perl says `Can't locate FFI/Platypus.pm`, add the folder of your FFI::Platypus install to `PERL5LIB`. Building the C library does not install it.
- **Local install:** run `perl Makefile.PL`, `make` and `make install` inside `perl/`. An installed module needs `RICEMATH_CONJUNCTION_LIB`, because the library is not in the checkout path. The tarball holds the Perl module only. It holds no Rust core and no C library.
- **Import line:** nothing is exported by default. Name the functions that you need:

```perl
use Math::RiceMath::Conjunction qw(pc_foster);
```

## Quick start

This program gets results and then shows an error. It runs five calls. At the end, it calls `pc_foster` with a radius of 0. That is not valid, so the call throws an exception. The program catches it with `eval`.

```perl
package main;
use strict;
use warnings;
use Carp                        qw(croak);
use Math::RiceMath::Conjunction qw(closest_approach encounter_plane pc_foster
    normal_interval encounter_duration);

# Positions and radii are in km, times in seconds, covariances in km squared.
my $s1       = { r => [ 7000, 0, 0 ], v => [ 0, 7.5, 0 ] };
my $s2       = { r => [ 7000, 1, 0.2 ], v => [ 0, -7.4, 0 ] };
my $cov      = { xx => 1, xy => 0, xz => 0, yy => 1, yz => 0, zz => 1 };
my $approach = closest_approach( $s1, $s2 );
printf "closest_approach: %.12g %.12g %.12g\n", @{$approach}{qw(t miss speed)};
my $encounter = encounter_plane( $s1, $s2, $cov, $cov );
printf "encounter_plane: %.12g %.12g %.12g %.12g %.12g\n", @{$encounter}{qw(xm zm sxx sxz szz)};
printf "pc_foster: %.12g\n",                               pc_foster( $encounter, 0.1 );
printf "normal_interval: %.12g\n",                         normal_interval( -1, 1 );
printf "encounter_duration: %.12g\n",
    encounter_duration( $approach->{miss}, $approach->{speed}, 1 );

my $success = eval { pc_foster( $encounter, 0 ); 1; };
my $error   = $@;
croak 'Expected InvalidInput for zero radius'
    if $success || !ref $error || !$error->isa('Math::RiceMath::Conjunction::Error::InvalidInput');
printf "error: %d %s %d %s\n", $error->status, $error->kind_name, $error->position, $error->field;

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
closest_approach: 0.0671140939597 0.2 14.9
encounter_plane: 0.2 0 2 0 2
pc_foster: 0.00247206414296
normal_interval: 0.682689492137
encounter_duration: 0.1315162278
error: 513 invalid_input 1 r
```

## Functions

Use one unit of length (L) and one unit of time (t) in all inputs. Speeds are in L/t, variances are in L², angles are in radians. Probabilities have no unit. Every function has an `_f32` twin for single precision.

| Name | Use |
|---|---|
| [`closest_approach`](#closest_approach) | Tells you when two objects come closest and how close they get. |
| [`encounter_frame`](#encounter_frame) | Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. |
| [`rtn_frame`](#rtn_frame) | Gives you three axes that move with one object: one points away from the centre of the planet, one points along the track, and one is at right angles to the orbit plane. |
| [`cov_rtn_to_inertial`](#cov_rtn_to_inertial) | Turns an uncertainty that is given on the radial, transverse and normal axes of one object into the fixed (inertial) axes. |
| [`cov_inertial_to_rtn`](#cov_inertial_to_rtn) | Turns an uncertainty in the fixed (inertial) axes into the radial, transverse and normal axes of one object. |
| [`encounter_plane_rtn`](#encounter_plane_rtn) | Does the same work as `EncounterPlane`, but the two covariances are given on the radial, transverse and normal axes of each object. |
| [`relative_state_rtn`](#relative_state_rtn) | Shows where object 2 is, and how it moves, as seen from object 1 on the radial, transverse and normal axes. |
| [`miss_vector_rtn`](#miss_vector_rtn) | Gives the vector from object 1 to object 2 at the moment of closest approach, on the radial, transverse and normal axes of object 1. |
| [`encounter_plane`](#encounter_plane) | Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. |
| [`principal_2d`](#principal_2d) | Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. |
| [`mahalanobis_2d`](#mahalanobis_2d) | Tells you how far the miss point is from the centre, counted in units of the uncertainty. |
| [`pc_small_radius`](#pc_small_radius) | Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. |
| [`pc_foster`](#pc_foster) | Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. |
| [`pc_chan`](#pc_chan) | Gives the chance of a hit with a series. |
| [`pc_equal_area_square`](#pc_equal_area_square) | Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. |
| [`pc_max_small_radius`](#pc_max_small_radius) | Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. |
| [`pc_orientation_bounds`](#pc_orientation_bounds) | Gives the lowest and the highest chance of a hit that you can get when the uncertainty turns in the plane and keeps its size. |
| [`pc_max_major_axis`](#pc_max_major_axis) | Finds the largest chance of a hit when only the long axis of the uncertainty grows or shrinks. |
| [`pc_max_orientation_scale`](#pc_max_orientation_scale) | Finds the largest chance of a hit when the uncertainty can turn and can also grow or shrink. |
| [`pc_small_radius_scaled`](#pc_small_radius_scaled) | Gives the small-radius chance of a hit when you make the standard deviations `k` times larger or smaller. |
| [`pc_dilution_scales`](#pc_dilution_scales) | Finds the range of uncertainty sizes for which the chance of a hit stays above a level. |
| [`normal_interval`](#normal_interval) | Tells you how much of a bell curve lies between two values. |
| [`normal_centred`](#normal_centred) | Tells you how much of a bell curve lies within a given distance of a centre. |
| [`normal_upper_tail`](#normal_upper_tail) | Gives the chance that a normal value is larger than `x`, counted in standard deviations. |
| [`normal_upper_quantile`](#normal_upper_quantile) | Does the reverse of `NormalUpperTail`: you give a small probability, and it gives the distance in standard deviations that has this chance of being exceeded. |
| [`normal_quantile`](#normal_quantile) | Gives the distance in standard deviations that a normal value stays below with the chance `p`. |
| [`apsis_gap`](#apsis_gap) | Tells you if the orbits of two objects can be at the same height at all. |
| [`encounter_duration`](#encounter_duration) | Tells you how long two objects stay inside a screening sphere around one of them. |
| [`ellipsoid_entry_exit`](#ellipsoid_entry_exit) | Tells when one object enters and leaves an ellipsoid (a stretched sphere) around the other object. |
| [`ellipsoid_duration`](#ellipsoid_duration) | Tells how long a moving object stays inside an ellipsoid (a stretched sphere) around the other object. |

### `closest_approach`

- **In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.
- **Call:** `closest_approach($s1, $s2)` from `Math::RiceMath::Conjunction`. Use `closest_approach_f32($s1, $s2)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of object 1. | All six numbers finite. |
| `s2` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of object 2, at the same time and in the same frame as `s1`. | All six numbers finite. `v` must not equal the `v` of `s1`. |

- **Result:** Hash reference with `t` (time of closest approach after the common time, in t; negative when the objects move apart), `miss` (smallest distance, in L) and `speed` (relative speed, in L/t).
- **Errors:** It fails when a number in `s1` or `s2` is not finite (the error names `s1` or `s2`), or both velocities are equal, so there is no single closest time (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(closest_approach);
    my $s1 = { r => [ 7000, 0, 0 ], v => [ 0, 7.5, 0 ] };
    my $s2 = { r => [ 7000, 1, 0.2 ], v => [ 0, -7.4, 0 ] };
    my $v = closest_approach($s1, $s2);
    printf "%.10g %.10g %.10g\n", @{$v}{qw(t miss speed)};
```

```text
0.06711409396 0.2 14.9
```

- **Method:** It treats both objects as moving on straight lines and finds the time where the distance between them is smallest.

### `encounter_frame`

- **In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.
- **Call:** `encounter_frame($s1, $s2)` from `Math::RiceMath::Conjunction`. Use `encounter_frame_f32($s1, $s2)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of object 1. | All six numbers finite. |
| `s2` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of object 2, at the same time and in the same frame as `s1`. | All six numbers finite. `v` must not equal the `v` of `s1`. |

- **Result:** Hash reference with `x` (along the miss vector), `y` (along the relative velocity) and `z` (`x` cross `y`). Each is an array reference of 3 numbers, no unit.
- **Errors:** It fails when a number in `s1` or `s2` is not finite, both velocities are equal, or a step gives a value that is not finite (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(encounter_frame);
    my $s1 = { r => [ 7000, 0, 0 ], v => [ 0, 7.5, 0 ] };
    my $s2 = { r => [ 7000, 1, 0.2 ], v => [ 0, -7.4, 0 ] };
    my $v = encounter_frame($s1, $s2);
    printf "%.10g %.10g %.10g\n", @{$v->{x}};
    printf "%.10g %.10g %.10g\n", @{$v->{y}};
    printf "%.10g %.10g %.10g\n", @{$v->{z}};
```

```text
0 0 1
0 -1 0
1 0 -0
```

- **Method:** It builds the axes from the relative velocity and the relative position at the closest time.

### `rtn_frame`

- **In plain words:** Gives you three axes that move with one object: one points away from the centre of the planet, one points along the track, and one is at right angles to the orbit plane. Use it to read an uncertainty in the terms that operators know: radial, transverse and normal (RTN).
- **Call:** `rtn_frame($s)` from `Math::RiceMath::Conjunction`. Use `rtn_frame_f32($s)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of one object. | All six numbers finite. The position and the velocity must not be parallel. |

- **Result:** Hash reference with `x` (radial), `y` (transverse) and `z` (normal). Each is an array reference of 3 numbers, no unit.
- **Errors:** It fails when `s` has a number that is not finite (the error names `s`), or the position or the angular momentum is zero (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(rtn_frame);
    my $s = { r => [ 7000, 0, 0 ], v => [ 0, 7.5, 0 ] };
    my $v = rtn_frame($s);
    printf "%.10g %.10g %.10g\n", @{$v->{x}};
    printf "%.10g %.10g %.10g\n", @{$v->{y}};
    printf "%.10g %.10g %.10g\n", @{$v->{z}};
```

```text
1 0 0
0 1 0
0 0 1
```

- **Method:** It builds the normal axis from the position and the velocity, then the other two axes from the position and the normal axis.

### `cov_rtn_to_inertial`

- **In plain words:** Turns an uncertainty that is given on the radial, transverse and normal axes of one object into the fixed (inertial) axes. Use it when a covariance comes in RTN form and the rest of your data is inertial.
- **Call:** `cov_rtn_to_inertial($s, $c)` from `Math::RiceMath::Conjunction`. Use `cov_rtn_to_inertial_f32($s, $c)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of one object. | All six numbers finite. The position and the velocity must not be parallel. |
| `c` | hash `{xx, xy, xz, yy, yz, zz}` | L² | Position covariance of the object, on the axes that the function names. | All parts finite. The diagonal is at least 0. |

- **Result:** Hash reference with `xx`, `xy`, `xz`, `yy`, `yz` and `zz`, in L².
- **Errors:** It fails when `s` or `c` is not valid (the error names it; `c` needs finite entries and variances of at least 0), or the frame of `s` has no value (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(cov_rtn_to_inertial);
    my $s = { r => [ 7000, 0, 0 ], v => [ 0, 7.5, 0 ] };
    my $c = { xx => 1, xy => 0.1, xz => 0, yy => 2, yz => 0, zz => 3 };
    my $v = cov_rtn_to_inertial($s, $c);
    printf "%.10g %.10g %.10g %.10g %.10g %.10g\n", @{$v}{qw(xx xy xz yy yz zz)};
```

```text
1 0.1 0 2 0 3
```

- **Method:** It builds the RTN frame of `s` and rotates the covariance with it.

### `cov_inertial_to_rtn`

- **In plain words:** Turns an uncertainty in the fixed (inertial) axes into the radial, transverse and normal axes of one object. Use it to compare your covariance with a report in RTN form.
- **Call:** `cov_inertial_to_rtn($s, $c)` from `Math::RiceMath::Conjunction`. Use `cov_inertial_to_rtn_f32($s, $c)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of one object. | All six numbers finite. The position and the velocity must not be parallel. |
| `c` | hash `{xx, xy, xz, yy, yz, zz}` | L² | Position covariance of the object, on the axes that the function names. | All parts finite. The diagonal is at least 0. |

- **Result:** Hash reference with `xx`, `xy`, `xz`, `yy`, `yz` and `zz`, in L².
- **Errors:** It fails when `s` or `c` is not valid (the error names it; `c` needs finite entries and variances of at least 0), or the frame of `s` has no value (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(cov_inertial_to_rtn);
    my $s = { r => [ 7000, 0, 0 ], v => [ 0, 7.5, 0 ] };
    my $c = { xx => 1, xy => 0.1, xz => 0, yy => 2, yz => 0, zz => 3 };
    my $v = cov_inertial_to_rtn($s, $c);
    printf "%.10g %.10g %.10g %.10g %.10g %.10g\n", @{$v}{qw(xx xy xz yy yz zz)};
```

```text
1 0.1 0 2 0 3
```

- **Method:** It builds the RTN frame of `s` and rotates the covariance into it.

### `encounter_plane_rtn`

- **In plain words:** Does the same work as `EncounterPlane`, but the two covariances are given on the radial, transverse and normal axes of each object. Use it when your data come from RTN reports.
- **Call:** `encounter_plane_rtn($s1, $s2, $c1_rtn, $c2_rtn)` from `Math::RiceMath::Conjunction`. Use `encounter_plane_rtn_f32($s1, $s2, $c1_rtn, $c2_rtn)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of object 1. | All six numbers finite. |
| `s2` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of object 2, at the same time and in the same frame as `s1`. | All six numbers finite. `v` must not equal the `v` of `s1`. |
| `c1_rtn` | hash `{xx, xy, xz, yy, yz, zz}` | L² | Position covariance of object 1 on the RTN axes of its own state. | All parts finite. The diagonal is at least 0. |
| `c2_rtn` | hash `{xx, xy, xz, yy, yz, zz}` | L² | Position covariance of object 2 on the RTN axes of its own state. | All parts finite. The diagonal is at least 0. |

- **Result:** Hash reference with `xm`, `zm` (the miss point, in L) and `sxx`, `sxz`, `szz` (the covariance in the encounter plane, in L²).
- **Errors:** It fails when a state or a covariance is not valid (the error names it), both velocities are equal, or a result is not finite (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(encounter_plane_rtn);
    my $s1 = { r => [ 7000, 0, 0 ], v => [ 0, 7.5, 0 ] };
    my $s2 = { r => [ 7000, 1, 0.2 ], v => [ 0, -7.4, 0 ] };
    my $c1_rtn = { xx => 1, xy => 0, xz => 0, yy => 1, yz => 0, zz => 1 };
    my $c2_rtn = { xx => 1, xy => 0, xz => 0, yy => 1, yz => 0, zz => 1 };
    my $v = encounter_plane_rtn($s1, $s2, $c1_rtn, $c2_rtn);
    printf "%.10g %.10g %.10g %.10g %.10g\n", @{$v}{qw(xm zm sxx sxz szz)};
```

```text
0.2 0 2 -3.388131789e-21 2
```

- **Method:** It rotates each covariance from its own RTN axes to the inertial axes, then does the steps of `EncounterPlane`.

### `relative_state_rtn`

- **In plain words:** Shows where object 2 is, and how it moves, as seen from object 1 on the radial, transverse and normal axes. Use it to see on which side an object passes.
- **Call:** `relative_state_rtn($s1, $s2)` from `Math::RiceMath::Conjunction`. Use `relative_state_rtn_f32($s1, $s2)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of object 1. | All six numbers finite. |
| `s2` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of object 2, at the same time and in the same frame as `s1`. | All six numbers finite. `v` must not equal the `v` of `s1`. |

- **Result:** Hash reference with `r` (position of object 2 relative to object 1, in L) and `v` (relative velocity, in L/t), both on the RTN axes of `s1`. Each is an array reference of 3 numbers.
- **Errors:** It fails when `s1` or `s2` is not valid (the error names it), or the frame has no value (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(relative_state_rtn);
    my $s1 = { r => [ 7000, 0, 0 ], v => [ 0, 7.5, 0 ] };
    my $s2 = { r => [ 7000, 1, 0.2 ], v => [ 0, -7.4, 0 ] };
    my $v = relative_state_rtn($s1, $s2);
    printf "%.10g %.10g %.10g\n", @{$v->{r}};
    printf "%.10g %.10g %.10g\n", @{$v->{v}};
```

```text
0 1 0.2
0 -14.9 0
```

- **Method:** It subtracts the two states and projects the difference on the RTN axes of `s1`.

### `miss_vector_rtn`

- **In plain words:** Gives the vector from object 1 to object 2 at the moment of closest approach, on the radial, transverse and normal axes of object 1. Use it to see in which direction a miss happens.
- **Call:** `miss_vector_rtn($s1, $s2)` from `Math::RiceMath::Conjunction`. Use `miss_vector_rtn_f32($s1, $s2)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of object 1. | All six numbers finite. |
| `s2` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of object 2, at the same time and in the same frame as `s1`. | All six numbers finite. `v` must not equal the `v` of `s1`. |

- **Result:** Array reference of 3 numbers: the vector from object 1 to object 2 at the closest approach, on the RTN axes of `s1`, in L.
- **Errors:** It fails when `s1` or `s2` is not valid (the error names it), both velocities are equal, or the frame has no value (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(miss_vector_rtn);
    my $s1 = { r => [ 7000, 0, 0 ], v => [ 0, 7.5, 0 ] };
    my $s2 = { r => [ 7000, 1, 0.2 ], v => [ 0, -7.4, 0 ] };
    my $v = miss_vector_rtn($s1, $s2);
    printf "%.10g %.10g %.10g\n", @{$v};
```

```text
0 0 0.2
```

- **Method:** It finds the closest approach, takes the relative position there, and projects it on the RTN axes of `s1`.

### `encounter_plane`

- **In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.
- **Call:** `encounter_plane($s1, $s2, $c1, $c2)` from `Math::RiceMath::Conjunction`. Use `encounter_plane_f32($s1, $s2, $c1, $c2)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of object 1. | All six numbers finite. |
| `s2` | hash `{r, v}` | `r` in L, `v` in L/t | Position and velocity of object 2, at the same time and in the same frame as `s1`. | All six numbers finite. `v` must not equal the `v` of `s1`. |
| `c1` | hash `{xx, xy, xz, yy, yz, zz}` | L² | Position covariance of object 1, in the frame of its state. | All parts finite. The diagonal is at least 0. |
| `c2` | hash `{xx, xy, xz, yy, yz, zz}` | L² | Position covariance of object 2, in the frame of its state. | All parts finite. The diagonal is at least 0. |

- **Result:** Hash reference with `xm`, `zm` (the miss point, in L) and `sxx`, `sxz`, `szz` (the covariance in the encounter plane, in L²).
- **Errors:** It fails when a state or a covariance is not valid (the error names `s1`, `s2`, `c1` or `c2`), both velocities are equal, or a result is not finite (`NoValue`). A covariance of zero is accepted here, but the probability functions then reject the result.
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(encounter_plane);
    my $s1 = { r => [ 7000, 0, 0 ], v => [ 0, 7.5, 0 ] };
    my $s2 = { r => [ 7000, 1, 0.2 ], v => [ 0, -7.4, 0 ] };
    my $c1 = { xx => 1, xy => 0, xz => 0, yy => 1, yz => 0, zz => 1 };
    my $c2 = { xx => 1, xy => 0, xz => 0, yy => 1, yz => 0, zz => 1 };
    my $v = encounter_plane($s1, $s2, $c1, $c2);
    printf "%.10g %.10g %.10g %.10g %.10g\n", @{$v}{qw(xm zm sxx sxz szz)};
```

```text
0.2 0 2 0 2
```

- **Method:** It adds the two covariances, projects them on the encounter plane, and reads the miss point in the axes of the encounter frame.

### `principal_2d`

- **In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.
- **Call:** `principal_2d($sxx, $sxy, $syy)` from `Math::RiceMath::Conjunction`. Use `principal_2d_f32($sxx, $sxy, $syy)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sxx` | number | L² | Variance on the first axis. | Finite and at least 0. |
| `sxy` | number | L² | Covariance of the two axes. | Finite. `sxy²` must not be more than `sxx * syy`. |
| `syy` | number | L² | Variance on the second axis. | Finite and at least 0. |

- **Result:** Hash reference with `var_major` (the larger eigenvalue, in L²), `var_minor` (the smaller eigenvalue, at least 0, in L²) and `angle` (direction of the long axis, in radians, above −π/2 and up to π/2).
- **Errors:** It fails when `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy^2` is more than `sxx * syy` (the error names the input), or a result is too large for the number type (`NoValue`). Zero and singular matrices are accepted.
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(principal_2d);
    my $sxx = 4;
    my $sxy = 1;
    my $syy = 2;
    my $v = principal_2d($sxx, $sxy, $syy);
    printf "%.10g %.10g %.10g\n", @{$v}{qw(var_major var_minor angle)};
```

```text
4.414213562 1.585786438 0.3926990817
```

- **Method:** It solves the eigenvalue problem of the 2 x 2 matrix with a stable closed form.

### `mahalanobis_2d`

- **In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.
- **Call:** `mahalanobis_2d($e)` from `Math::RiceMath::Conjunction`. Use `mahalanobis_2d_f32($e)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | hash `{xm, zm, sxx, sxz, szz}` | `xm`, `zm` in L; `sxx`, `sxz`, `szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |

- **Result:** Number: the distance in standard deviations, no unit.
- **Errors:** It fails when a field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant), or the result is not finite (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(mahalanobis_2d);
    my $e = { xm => 0.2, zm => 0, sxx => 2, sxz => 0, szz => 2 };
    my $v = mahalanobis_2d($e);
    printf "%.10g\n", $v;
```

```text
0.1414213562
```

- **Method:** It computes the square root of the miss vector times the inverse covariance times the miss vector.

### `pc_small_radius`

- **In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.
- **Call:** `pc_small_radius($e, $r)` from `Math::RiceMath::Conjunction`. Use `pc_small_radius_f32($e, $r)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | hash `{xm, zm, sxx, sxz, szz}` | `xm`, `zm` in L; `sxx`, `sxz`, `szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | number | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** Number: the probability of collision, no unit.
- **Errors:** It fails when a field of `e` is not finite, `sxx` or `szz` is 0 or less, the covariance is not positive definite (the error names `sxz`), or `r` is not finite and greater than 0 (the error names `r`). It also fails when the result is not finite (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(pc_small_radius);
    my $e = { xm => 0.2, zm => 0, sxx => 2, sxz => 0, szz => 2 };
    my $r = 0.1;
    my $v = pc_small_radius($e, $r);
    printf "%.10g\n", $v;
```

```text
0.002475124584
```

- **Method:** It multiplies the area of the disk by the Gaussian density at the miss point.

### `pc_foster`

- **In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.
- **Call:** `pc_foster($e, $r)` from `Math::RiceMath::Conjunction`. Use `pc_foster_f32($e, $r)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | hash `{xm, zm, sxx, sxz, szz}` | `xm`, `zm` in L; `sxx`, `sxz`, `szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | number | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** Number: the probability of collision, from 0 to 1, no unit.
- **Errors:** It fails when an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the smaller standard deviation is zero or a value is not finite (`NoValue`), or the numerical integration does not converge within 10 refinements (`NoConvergence`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(pc_foster);
    my $e = { xm => 0.2, zm => 0, sxx => 2, sxz => 0, szz => 2 };
    my $r = 0.1;
    my $v = pc_foster($e, $r);
    printf "%.10g\n", $v;
```

```text
0.002472064143
```

- **Method:** It integrates the Gaussian density over the disk with Gauss-Legendre quadrature, with breaks where the integrand changes fast.

### `pc_chan`

- **In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.
- **Call:** `pc_chan($e, $r)` from `Math::RiceMath::Conjunction`. Use `pc_chan_f32($e, $r)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | hash `{xm, zm, sxx, sxz, szz}` | `xm`, `zm` in L; `sxx`, `sxz`, `szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | number | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** Number: the probability of collision, from 0 to 1, no unit.
- **Errors:** It fails when an input is not valid (the error names the field, `sxz` for the determinant, or `r`), a value is not finite (`NoValue`), or the series needs more than 100000 terms or the mixture needs more than 2^20 terms (`NoConvergence`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(pc_chan);
    my $e = { xm => 0.2, zm => 0, sxx => 2, sxz => 0, szz => 2 };
    my $r = 0.1;
    my $v = pc_chan($e, $r);
    printf "%.10g\n", $v;
```

```text
0.002472064143
```

- **Method:** It replaces the disk by a disk of equal area in a round uncertainty and sums a series for the result.

### `pc_equal_area_square`

- **In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.
- **Call:** `pc_equal_area_square($e, $r)` from `Math::RiceMath::Conjunction`. Use `pc_equal_area_square_f32($e, $r)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | hash `{xm, zm, sxx, sxz, szz}` | `xm`, `zm` in L; `sxx`, `sxz`, `szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | number | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** Number: the probability of collision, from 0 to 1, no unit.
- **Errors:** It fails when an input is not valid (the error names the field, `sxz` for the determinant, or `r`), or the smaller standard deviation is zero or a value is not finite (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(pc_equal_area_square);
    my $e = { xm => 0.2, zm => 0, sxx => 2, sxz => 0, szz => 2 };
    my $r = 0.1;
    my $v = pc_equal_area_square($e, $r);
    printf "%.10g\n", $v;
```

```text
0.002471919961
```

- **Method:** It replaces the disk by a square of equal area and uses the exact normal mass on each side.

### `pc_max_small_radius`

- **In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.
- **Call:** `pc_max_small_radius($e, $r)` from `Math::RiceMath::Conjunction`. Use `pc_max_small_radius_f32($e, $r)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | hash `{xm, zm, sxx, sxz, szz}` | `xm`, `zm` in L; `sxx`, `sxz`, `szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | number | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** Hash reference with `pc` (the largest probability, no unit) and `k` (the scale of the standard deviations where it happens, no unit).
- **Errors:** It fails when an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the miss is zero, or the result is not finite (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(pc_max_small_radius);
    my $e = { xm => 0.2, zm => 0, sxx => 2, sxz => 0, szz => 2 };
    my $r = 0.1;
    my $v = pc_max_small_radius($e, $r);
    printf "%.10g %.10g\n", @{$v}{qw(pc k)};
```

```text
0.09196986029 0.1
```

- **Method:** It scales the covariance by `k^2` and finds the `k` that gives the largest small-radius probability.

### `pc_orientation_bounds`

- **In plain words:** Gives the lowest and the highest chance of a hit that you can get when the uncertainty turns in the plane and keeps its size. Use it when the direction of the uncertainty is not well known.
- **Call:** `pc_orientation_bounds($e, $r)` from `Math::RiceMath::Conjunction`. Use `pc_orientation_bounds_f32($e, $r)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | hash `{xm, zm, sxx, sxz, szz}` | `xm`, `zm` in L; `sxx`, `sxz`, `szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | number | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** Hash reference with `lo` and `hi`: the lowest probability (`lo`) and the highest probability (`hi`) over all turns of the covariance, no unit.
- **Errors:** It fails when `e` or `r` is not valid (the error names the field or `r`), or a value is not finite or an eigenvalue is zero (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(pc_orientation_bounds);
    my $e = { xm => 0.2, zm => 0, sxx => 2, sxz => 0, szz => 2 };
    my $r = 0.1;
    my $v = pc_orientation_bounds($e, $r);
    printf "%.10g %.10g\n", @{$v}{qw(lo hi)};
```

```text
0.002475124584 0.002475124584
```

- **Method:** It keeps the two principal variances and finds the extreme probabilities when the covariance turns.

### `pc_max_major_axis`

- **In plain words:** Finds the largest chance of a hit when only the long axis of the uncertainty grows or shrinks. Use it to see the worst case for an error in the long axis.
- **Call:** `pc_max_major_axis($e, $r)` from `Math::RiceMath::Conjunction`. Use `pc_max_major_axis_f32($e, $r)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | hash `{xm, zm, sxx, sxz, szz}` | `xm`, `zm` in L; `sxx`, `sxz`, `szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | number | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** Hash reference with `pc` (the largest probability, no unit) and `k` (the scale of the standard deviations where it happens, no unit).
- **Errors:** It fails when `e` or `r` is not valid (the error names the field or `r`), or the miss distance is zero so there is no maximum (`NoValue`), or the iteration does not converge (`NoConvergence`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(pc_max_major_axis);
    my $e = { xm => 0.2, zm => 0, sxx => 2, sxz => 0, szz => 2 };
    my $r = 0.1;
    my $v = pc_max_major_axis($e, $r);
    printf "%.10g %.10g\n", @{$v}{qw(pc k)};
```

```text
0.01072204856 0.1414213562
```

- **Method:** It scales the covariance along its major axis and finds the scale with the largest probability.

### `pc_max_orientation_scale`

- **In plain words:** Finds the largest chance of a hit when the uncertainty can turn and can also grow or shrink. Use it for the worst case when you doubt both the direction and the size of the uncertainty.
- **Call:** `pc_max_orientation_scale($e, $r)` from `Math::RiceMath::Conjunction`. Use `pc_max_orientation_scale_f32($e, $r)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | hash `{xm, zm, sxx, sxz, szz}` | `xm`, `zm` in L; `sxx`, `sxz`, `szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | number | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** Hash reference with `pc` (the largest probability, no unit) and `k` (the scale of the standard deviations where it happens, no unit).
- **Errors:** It fails when `e` or `r` is not valid (the error names the field or `r`), or the miss distance is zero so there is no maximum (`NoValue`), or the iteration does not converge (`NoConvergence`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(pc_max_orientation_scale);
    my $e = { xm => 0.2, zm => 0, sxx => 2, sxz => 0, szz => 2 };
    my $r = 0.1;
    my $v = pc_max_orientation_scale($e, $r);
    printf "%.10g %.10g\n", @{$v}{qw(pc k)};
```

```text
0.09196986029 0.1
```

- **Method:** It combines the search over the orientation with the search over the scale.

### `pc_small_radius_scaled`

- **In plain words:** Gives the small-radius chance of a hit when you make the standard deviations `k` times larger or smaller. Use it to see how sensitive the answer is to the size of the uncertainty.
- **Call:** `pc_small_radius_scaled($e, $r, $k)` from `Math::RiceMath::Conjunction`. Use `pc_small_radius_scaled_f32($e, $r, $k)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | hash `{xm, zm, sxx, sxz, szz}` | `xm`, `zm` in L; `sxx`, `sxz`, `szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | number | L | Hard-body radius. | Finite and greater than 0. |
| `k` | number | none | Scale of the standard deviations. The covariance scales by `k²`. | Finite and greater than 0. |

- **Result:** Number: the small-radius probability of collision for the scaled covariance, no unit.
- **Errors:** It fails when `e`, `r` or `k` is not valid (the error names it), or the result is not finite (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(pc_small_radius_scaled);
    my $e = { xm => 0.2, zm => 0, sxx => 2, sxz => 0, szz => 2 };
    my $r = 0.1;
    my $k = 1.5;
    my $v = pc_small_radius_scaled($e, $r, $k);
    printf "%.10g\n", $v;
```

```text
0.001106183797
```

- **Method:** It scales the covariance by `k²` and applies the small-radius formula.

### `pc_dilution_scales`

- **In plain words:** Finds the range of uncertainty sizes for which the chance of a hit stays above a level. The chance of a hit falls when the uncertainty is very large (dilution). Use it to see if a low probability comes from a large uncertainty.
- **Call:** `pc_dilution_scales($e, $r, $threshold)` from `Math::RiceMath::Conjunction`. Use `pc_dilution_scales_f32($e, $r, $threshold)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | hash `{xm, zm, sxx, sxz, szz}` | `xm`, `zm` in L; `sxx`, `sxz`, `szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | number | L | Hard-body radius. | Finite and greater than 0. |
| `threshold` | number | none | Probability level. | Finite and greater than 0. It must not be more than the largest probability. |

- **Result:** Hash reference with `lo` and `hi`: the lower scale (`lo`) and the upper scale (`hi`) of the standard deviations where the probability equals `threshold`.
- **Errors:** It fails when `e`, `r` or `threshold` is not valid (the error names it), `threshold` is more than the largest probability (`NoValue`), or the iteration does not converge (`NoConvergence`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(pc_dilution_scales);
    my $e = { xm => 0.2, zm => 0, sxx => 2, sxz => 0, szz => 2 };
    my $r = 0.1;
    my $threshold = 0.001;
    my $v = pc_dilution_scales($e, $r, $threshold);
    printf "%.10g %.10g\n", @{$v}{qw(lo hi)};
```

```text
0.03641316688 1.577967013
```

- **Method:** It finds the two scales where the small-radius probability crosses the level, one on each side of its maximum.

### `normal_interval`

- **In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.
- **Call:** `normal_interval($lo, $hi)` from `Math::RiceMath::Conjunction`. Use `normal_interval_f32($lo, $hi)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lo` | number | standard deviations | Lower bound of the interval. | Not NaN. Can be `-Inf`. |
| `hi` | number | standard deviations | Upper bound of the interval. | Not NaN. Can be `+Inf`. Must not be less than `lo`. |

- **Result:** Number: the probability mass of the standard normal curve between `lo` and `hi`, from 0 to 1.
- **Errors:** It fails when `lo` or `hi` is NaN, or `hi` is less than `lo` (the error names the input).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(normal_interval);
    my $lo = -1;
    my $hi = 1;
    my $v = normal_interval($lo, $hi);
    printf "%.10g\n", $v;
```

```text
0.6826894921
```

- **Method:** It uses the error function in a stable form, so tails and short intervals keep their digits.

### `normal_centred`

- **In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.
- **Call:** `normal_centred($centre, $half)` from `Math::RiceMath::Conjunction`. Use `normal_centred_f32($centre, $half)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `centre` | number | standard deviations | Centre of the interval. | Finite. |
| `half` | number | standard deviations | Half width of the interval. | At least 0. |

- **Result:** Number: the probability mass of the standard normal curve between `centre - half` and `centre + half`, from 0 to 1.
- **Errors:** It fails when `centre` is not finite, or `half` is not finite or is less than 0 (the error names the input).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(normal_centred);
    my $centre = 0.5;
    my $half = 1.5;
    my $v = normal_centred($centre, $half);
    printf "%.10g\n", $v;
```

```text
0.8185946141
```

- **Method:** It uses the error function in a stable form with the centre and the half width, so it forms no two near-equal bounds.

### `normal_upper_tail`

- **In plain words:** Gives the chance that a normal value is larger than `x`, counted in standard deviations. Use it to turn a distance in standard deviations into a probability.
- **Call:** `normal_upper_tail($x)` from `Math::RiceMath::Conjunction`. Use `normal_upper_tail_f32($x)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | standard deviations | Point on the standard normal curve. | Not NaN. |

- **Result:** Number: the probability that a standard normal value is more than `x`, from 0 to 1.
- **Errors:** It fails when `x` is NaN (the error names `x`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(normal_upper_tail);
    my $x = 1.96;
    my $v = normal_upper_tail($x);
    printf "%.10g\n", $v;
```

```text
0.02499789515
```

- **Method:** It uses the same stable series and tail function as `NormalInterval`, so small tails keep their digits.

### `normal_upper_quantile`

- **In plain words:** Does the reverse of `NormalUpperTail`: you give a small probability, and it gives the distance in standard deviations that has this chance of being exceeded.
- **Call:** `normal_upper_quantile($q)` from `Math::RiceMath::Conjunction`. Use `normal_upper_quantile_f32($q)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | none | Upper-tail probability. | Greater than 0 and less than 1. |

- **Result:** Number: the value `x`, in standard deviations, for which the upper-tail probability is `q`.
- **Errors:** It fails when `q` is not greater than 0 and less than 1 (the error names `q`), or the refinement does not converge in eight steps (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(normal_upper_quantile);
    my $q = 0.025;
    my $v = normal_upper_quantile($q);
    printf "%.10g\n", $v;
```

```text
1.959963985
```

- **Method:** It starts from an approximation of the inverse and refines it with a fixed number of steps.

### `normal_quantile`

- **In plain words:** Gives the distance in standard deviations that a normal value stays below with the chance `p`. Use it to find the size of a confidence interval.
- **Call:** `normal_quantile($p)` from `Math::RiceMath::Conjunction`. Use `normal_quantile_f32($p)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | Cumulative probability. | Greater than 0 and less than 1. |

- **Result:** Number: the value `x`, in standard deviations, for which the probability of a smaller value is `p`.
- **Errors:** It fails when `p` is not greater than 0 and less than 1 (the error names `p`), or the refinement does not converge (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(normal_quantile);
    my $p = 0.975;
    my $v = normal_quantile($p);
    printf "%.10g\n", $v;
```

```text
1.959963985
```

- **Method:** It uses the upper quantile of `1 - p`.

### `apsis_gap`

- **In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.
- **Call:** `apsis_gap($a1, $e1, $a2, $e2)` from `Math::RiceMath::Conjunction`. Use `apsis_gap_f32($a1, $e1, $a2, $e2)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | number | L | Semi-major axis of orbit 1. | Finite and greater than 0. |
| `e1` | number | none | Eccentricity of orbit 1. | Finite, at least 0 and less than 1. |
| `a2` | number | L | Semi-major axis of orbit 2. | Finite and greater than 0. |
| `e2` | number | none | Eccentricity of orbit 2. | Finite, at least 0 and less than 1. |

- **Result:** Number: the signed gap between the apsis distances of the two orbits, in L.
- **Errors:** It fails when an axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more (the error names the input), or the gap is not finite (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(apsis_gap);
    my $a1 = 7000;
    my $e1 = 0.001;
    my $a2 = 7100;
    my $e2 = 0.002;
    my $v = apsis_gap($a1, $e1, $a2, $e2);
    printf "%.10g\n", $v;
```

```text
78.8
```

- **Method:** It subtracts the lowest of the two highest points from the highest of the two lowest points of the orbits.

### `encounter_duration`

- **In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.
- **Call:** `encounter_duration($miss, $speed, $d)` from `Math::RiceMath::Conjunction`. Use `encounter_duration_f32($miss, $speed, $d)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `miss` | number | L | Miss distance. | Finite and at least 0. |
| `speed` | number | L/t | Relative speed. | Finite and greater than 0. |
| `d` | number | L | Radius of the screening sphere. | Finite and greater than 0. |

- **Result:** Number: the time that the path stays inside the sphere, in t. It is 0 when the path does not enter the sphere.
- **Errors:** It fails when `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0 (the error names the input), or the result is not finite (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(encounter_duration);
    my $miss = 0.2;
    my $speed = 14.9;
    my $d = 1;
    my $v = encounter_duration($miss, $speed, $d);
    printf "%.10g\n", $v;
```

```text
0.1315162278
```

- **Method:** It finds the length of the chord of the sphere on a straight path and divides it by the speed.

### `ellipsoid_entry_exit`

- **In plain words:** Tells when one object enters and leaves an ellipsoid (a stretched sphere) around the other object. Use it for a screening volume that is longer in one direction.
- **Call:** `ellipsoid_entry_exit($dr, $dv, $axes)` from `Math::RiceMath::Conjunction`. Use `ellipsoid_entry_exit_f32($dr, $dv, $axes)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dr` | array of 3 numbers | L | Relative position of the two objects. | All three numbers finite. |
| `dv` | array of 3 numbers | L/t | Relative velocity of the two objects. | All three numbers finite. Not all 0. |
| `axes` | array of 3 numbers | L | Semi-axes of the ellipsoid. | All three finite and greater than 0. |

- **Result:** Hash reference with `lo` and `hi`: the time of entry (`lo`) and the time of exit (`hi`), in t, counted from the common time.
- **Errors:** It fails when an input is not valid (the error names it), the relative velocity is 0, or the path misses the ellipsoid (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(ellipsoid_entry_exit);
    my $dr = [ -10, 0.5, 0 ];
    my $dv = [ 10, 0, 0 ];
    my $axes = [ 1, 1, 1 ];
    my $v = ellipsoid_entry_exit($dr, $dv, $axes);
    printf "%.10g %.10g\n", @{$v}{qw(lo hi)};
```

```text
0.9133974596 1.08660254
```

- **Method:** It solves the quadratic equation of a straight path and an ellipsoid.

### `ellipsoid_duration`

- **In plain words:** Tells how long a moving object stays inside an ellipsoid (a stretched sphere) around the other object. Use it to see how long a screening volume is in use.
- **Call:** `ellipsoid_duration($dr, $dv, $axes)` from `Math::RiceMath::Conjunction`. Use `ellipsoid_duration_f32($dr, $dv, $axes)` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dr` | array of 3 numbers | L | Relative position of the two objects. | All three numbers finite. |
| `dv` | array of 3 numbers | L/t | Relative velocity of the two objects. | All three numbers finite. Not all 0. |
| `axes` | array of 3 numbers | L | Semi-axes of the ellipsoid. | All three finite and greater than 0. |

- **Result:** Number: the time inside the ellipsoid, in t. It is 0 for a miss or a tangent path.
- **Errors:** It fails when an input is not valid (the error names it), or the relative velocity is 0 (`NoValue`).
  The exception is an object of a subclass of `Math::RiceMath::Conjunction::Error` (see [Errors](#errors)).
- **Example:**

```perl
    use Math::RiceMath::Conjunction qw(ellipsoid_duration);
    my $dr = [ -10, 0.5, 0 ];
    my $dv = [ 10, 0, 0 ];
    my $axes = [ 1, 1, 1 ];
    my $v = ellipsoid_duration($dr, $dv, $axes);
    printf "%.10g\n", $v;
```

```text
0.1732050808
```

- **Method:** It finds the entry and exit times and gives their difference.

## Measured inputs

Every call above stays as it is. A call with plain numbers has the same arguments, the same errors, the same result type and the same result bits as before.

A function that finds a measured value can also take a record `{ value => ..., std_dev => ... }` in place of a number, in the same argument order. Numbers and records can be mixed. The functions are `principal_2d`, `pc_small_radius`, `pc_foster`, `pc_chan`, `pc_equal_area_square`, `pc_small_radius_scaled`, `pc_max_small_radius`, `pc_max_major_axis`, `pc_max_orientation_scale`, `pc_orientation_bounds`, `pc_dilution_scales`, `normal_interval`, `normal_centred`, `normal_upper_tail`, `normal_upper_quantile`, `normal_quantile`, `apsis_gap` and `encounter_duration`, with their `_f32` twins.

Both calls side by side:

```perl
use Math::RiceMath::Conjunction qw(pc_foster);
my $e = { xm => 1, zm => 0.5, sxx => 4, sxz => 0.5, szz => 2 };

# Plain call: a number.
my $pc = pc_foster( $e, 1.5 );

# Measured call: the same name, a hash reference with value, std_dev and gradient.
my $m = pc_foster(
    {   xm  => { value => 1,   std_dev => 0.01 },
        zm  => 0.5,
        sxx => 4,
        sxz => { value => 0.5, std_dev => 0.001 },
        szz => 2
    },
    { value => 1.5, std_dev => 0.01 }
);
printf "%.6g %.6g\n", $m->{value}, $m->{std_dev};
```

- **Plain calls do not change.** `$m->{value}` has the bits of `$pc`.
- **Independence.** A plain number is exact (`std_dev` 0). The measured inputs are independent of each other: the library adds the variances `gradient[i]**2 * std_dev[i]**2`.
- **Result.** `value`, `std_dev` and `gradient` (one derivative per input, in the order listed in `inputs`, also for the exact ones). A function with two or three outputs gives a hash reference for each key, with the output names of the plain result.
- **Correlated inputs.** If two inputs come from the same source, they are not independent. Use the gradient `g` and the correlation `c` yourself: the variance is the sum over `i` and `j` of `g[i] * g[j] * std_dev[i] * std_dev[j] * c[i][j]`. A RiceMath Uncertain object is refused with an error, because it would lose these correlations.
- **Warnings.** When the interval of two standard deviations around an input crosses a limit of the function, or a nearby seam changes the formula, the result is complete and `carp` writes `near_limit` with the input name. The same fact is in `warnings`.
- **Unavailable outputs.** When an output jumps at a seam, its `value`, `std_dev` and `gradient` are `undef` and the reason is in the `unavailable` hash reference (key: output name). The other outputs stay normal. When no output is available, the call dies.
- **Errors.** A `std_dev` that is negative, infinite or not a number gives an error that names `std_dev`. An invalid `value` keeps the reason of the plain call.

## Errors

A failed call throws an object. Its class is a subclass of `Math::RiceMath::Conjunction::Error`. Catch it with `eval`, save `$@` at once, and test it with `->isa`:

```perl
use Math::RiceMath::Conjunction qw(pc_foster);
my $ok = eval { pc_foster($e, 0); 1 };
my $err = $@;
if (!$ok && ref $err && $err->isa('Math::RiceMath::Conjunction::Error::InvalidInput')) {
    print "input ", $err->field, ": ", $err->reason, "\n";
}
```

| Class (under `Math::RiceMath::Conjunction::Error::`) | Cause | What to do |
|---|---|---|
| `InvalidInput` | An input is wrong. `field` names it. | Correct that input. |
| `NoValue` | The inputs are valid, but the answer is not a finite number. | Check the geometry. |
| `NoConvergence` | An iteration did not finish. | Change the input a little. |
| `NullPointer`, `Panic`, `UnknownError` | A fault in the C library or the binding. | Report it on the issues page. |
| `LibraryNotFound` | The C library file is missing. The message gives the default path and the override path. | Build the C library or set `RICEMATH_CONJUNCTION_LIB`. |

The fields (methods of the object) are:

- `status`: the full status number of the C library. `kind`: its low byte. `kind_name`: the name of the kind, for example `invalid_input`.
- `field`: the name of the input that failed. `reason`: the text of the cause.
- `position`: the zero-based position of the argument, or `undef`.
- `expected`, `found`, `index`, `expected_value`, `found_value`: a value, or `undef` when the C library gives none.

The object turns into a readable message when you print it. Each call keeps its own error detail, so a later call does not change the fields of an object that you caught. A wrong number of arguments or a malformed input can throw an ordinary Perl exception. See [the status codes of the C library](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md#status-codes-and-pointer-rules).

## Number types

All numbers are Perl numbers. The unsuffixed functions use `f64` (double precision). The `_f32` functions round the inputs to single precision, compute in single precision and give Perl numbers.

Input shapes:

- `s`, `s1`, `s2`: state hashes with `r` and `v`, each a three-element array reference.
- `c`, `c1`, `c2`, `c1_rtn`, `c2_rtn`: covariance hashes with `xx, xy, xz, yy, yz, zz`.
  RTN covariances use the radial, transverse and normal axes of their own state.
- `e`: encounter hash with `xm, zm, sxx, sxz, szz` (offsets and plane covariance).
- `dr`, `dv`, `axes`: three-element array references; ellipsoid axes must be positive.
- Other inputs are scalar numbers. Collision radii `r` and scales `k` must be positive.

Results are numbers, hash references or array references. Collision radii `r` and scales `k` must be positive. Normal bounds may be infinite. `normal_centred` needs a finite centre and a half width of at least 0.

## Accuracy

The library was compared with 1500 reference values. Independent software made them: mpmath at 60 digits, and numpy and scipy. The largest error is 0.81 times `EPSILON * scale`. `EPSILON` is the size of one rounding step of the number type, and `scale` grows when the input is hard to compute. This is not a relative error and not a count of last digits.

The Perl module calls the C library, and the C library calls the Rust code. Perl results have the same bits as Rust results. The Perl tests check this on the reference cases. These checks cover the cases that were tested. They are not an error bound for every input.

The batch functions are in the Rust library only.

### `mahalanobis_3d`

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

**Call:** `mahalanobis_3d($r1, $r2, $c1, $c2)`. A position is an array of 3 numbers; a covariance is a hash with `xx xy xz yy yz zz`. Use `mahalanobis_3d_f32` for single precision.

**Inputs:**
- `r1`: Position of object 1, in `L`. Finite.
- `r2`: Position of object 2, in `L`. Finite.
- `c1`: Position covariance of object 1 (xx, xy, xz, yy, yz, zz), in `L^2`. Finite.
- `c2`: Position covariance of object 2, in `L^2`. Finite. `c1 + c2` must be positive definite.

**Result:** A number without unit: the distance in standard deviations. For `r = (3, 4, 0)` and two unit covariances it is `5 / sqrt(2)`, about 3.5355339059.

**It fails when:** a part of `r1`, `r2`, `c1` or `c2` is not finite (the error names the input), or `c1 + c2` is not positive definite (the error names `c2`), or the result is above the largest value of the type.

**Errors:** A failure throws an object of `Math::RiceMath::Conjunction::Error` (`InvalidInput` or `NoValue`); its `field` names the input.

**Example:**

```perl
use Math::RiceMath::Conjunction qw(mahalanobis_3d);
my $i = { xx => 1, xy => 0, xz => 0, yy => 1, yz => 0, zz => 1 };
printf "%.10f\n", mahalanobis_3d( [0,0,0], [3,4,0], $i, $i );
```

```text
3.5355339059
```

### `mahalanobis_3d_combined`

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

**Call:** `mahalanobis_3d_combined($r, $c)`. Use `mahalanobis_3d_combined_f32` for single precision.

**Inputs:**
- `r`: Relative position, in `L`. Finite.
- `c`: Combined covariance (xx, xy, xz, yy, yz, zz), in `L^2`. Finite and positive definite.

**Result:** A number without unit: the distance in standard deviations. For `r = (3, 4, 0)` and the unit covariance it is 5.

**It fails when:** a part of `r` or `c` is not finite, or `c` is not positive definite (the error names the input), or the result is above the largest value of the type.

**Errors:** A failure throws an object of `Math::RiceMath::Conjunction::Error` (`InvalidInput` or `NoValue`); its `field` names the input.

**Example:**

```perl
use Math::RiceMath::Conjunction qw(mahalanobis_3d_combined);
my $i = { xx => 1, xy => 0, xz => 0, yy => 1, yz => 0, zz => 1 };
printf "%.10f\n", mahalanobis_3d_combined( [3,4,0], $i );
```

```text
5
```

### `mahalanobis_3d_tail`

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

**Call:** `mahalanobis_3d_tail($d)`. Use `mahalanobis_3d_tail_f32` for single precision.

**Inputs:**
- `d`: Distance in standard deviations, no unit. Finite and at least 0.

**Result:** A number from 0 to 1 without unit: the chance of a length of at least `d`. It is about 0.2614641299 for `d = 2`. It is not a collision probability.

**It fails when:** `d` is not finite or is less than 0 (the error names `d`).

**Errors:** A failure throws an object of `Math::RiceMath::Conjunction::Error` (`InvalidInput` or `NoValue`); its `field` names the input.

**Example:**

```perl
use Math::RiceMath::Conjunction qw(mahalanobis_3d_tail);
printf "%.10f\n", mahalanobis_3d_tail(2);
```

```text
0.2614641299
```

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d_batch

The batch form `mahalanobis_3d_batch` is not in this language: the C library has no export that takes a pointer and a length. Call the single form in a loop.

## Release notes

Newest first. Only what a Perl user can see.

- **Unreleased:** the C library `capi/` has functions in `f64` and `f32`. It returns status codes and an error detail that the caller owns. The Perl module calls it. Build it from a checkout.
- **Perl, version 0.1.2.** The distribution is on CPAN: `cpanm Math::RiceMath::Conjunction` installs it. The same version is in this repository.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-conjunction/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-conjunction/issues).

## Distance in three dimensions

| Perl names | Inputs | Result |
|---|---|---|
| `mahalanobis_3d`, `mahalanobis_3d_f32` | r1, r2 (array of 3), c1, c2 (hash xx, xy, xz, yy, yz, zz) | Number: distance in standard deviations |
| `mahalanobis_3d_combined`, `mahalanobis_3d_combined_f32` | r (array of 3), c (hash) | Number: distance in standard deviations |
| `mahalanobis_3d_tail`, `mahalanobis_3d_tail_f32` | d | Number: tail chance from 0 to 1 |

## Monte Carlo from supplied draws

| Perl names | Inputs | Result |
|---|---|---|
| `pc_monte_carlo`, `pc_monte_carlo_f32` | relative, covariance, r, normals, alpha | Hash: hits, samples, pc, lo, hi |

The relative state uses L and L/t. The covariance is an array of 36 row-major
values ordered rx ry rz vx vy vz, with blocks in L², L²/t and L²/t². The
radius is positive in L. Normals are a nonempty flat array of dimensionless
standard normal draws, six per sample. Alpha is dimensionless and strictly
between zero and one. Counts are integers; probabilities and bounds have no
unit. Independent normal draws are required for confidence coverage. No RNG
or jitter is used. InvalidInput names the bad argument; NoValue reports
unrepresentable arithmetic. Incorrect array shapes croak before the C call.

## Technical notes

### Status

`perl/` contains the `Math::RiceMath::Conjunction` distribution, version 0.1.2,
which is on CPAN. It exposes all 30 C calculations in f64 and f32;
nothing is exported by default. No numerical method is reimplemented in Perl.

### Why this route

FFI::Platypus calls the existing C library, which uses the Rust core and its
libm operations. The binding needs no compiled Perl extension. FFI::Platypus
2.00 or later is its only runtime dependency outside the Perl standard library.
Test2::V0 is a test dependency. See [the C API](c-api.md) for ABI details and
[the Rust guide](guide/index.md) for methods and input requirements.

### All calls in one table

Input shapes:

- `s`, `s1`, `s2`: state hashes with `r` and `v`, each a three-element array reference.
- `c`, `c1`, `c2`, `c1_rtn`, `c2_rtn`: covariance hashes with `xx, xy, xz, yy, yz, zz`.
  RTN covariances use the radial, transverse and normal axes of their own state.
- `e`: encounter hash with `xm, zm, sxx, sxz, szz` (offsets and plane covariance).
- `dr`, `dv`, `axes`: three-element array references; ellipsoid axes must be positive.
- Other inputs are scalar numbers. Collision radii `r` and scales `k` must be positive.

| Perl functions | Arguments | Result |
|---|---|---|
| `closest_approach`, `closest_approach_f32` | `s1, s2` | hash: t, miss, speed |
| `encounter_frame`, `encounter_frame_f32` | `s1, s2` | hash: x, y, z (three-element arrays) |
| `rtn_frame`, `rtn_frame_f32` | `s` | hash: x, y, z (radial, transverse, normal arrays) |
| `cov_rtn_to_inertial`, `cov_rtn_to_inertial_f32` | `s, c` | covariance hash in inertial axes |
| `cov_inertial_to_rtn`, `cov_inertial_to_rtn_f32` | `s, c` | covariance hash on RTN axes |
| `encounter_plane`, `encounter_plane_f32` | `s1, s2, c1, c2` | encounter hash |
| `encounter_plane_rtn`, `encounter_plane_rtn_f32` | `s1, s2, c1_rtn, c2_rtn` | encounter hash from RTN covariances |
| `relative_state_rtn`, `relative_state_rtn_f32` | `s1, s2` | state hash on the RTN axes of s1 |
| `miss_vector_rtn`, `miss_vector_rtn_f32` | `s1, s2` | three-element array on the RTN axes of s1 |
| `principal_2d`, `principal_2d_f32` | `sxx, sxy, syy` | hash: var_major, var_minor, angle |
| `mahalanobis_2d`, `mahalanobis_2d_f32` | `e` | scalar distance in standard deviations, not its square |
| `pc_small_radius`, `pc_small_radius_f32` | `e, r` | scalar small-radius probability |
| `pc_foster`, `pc_foster_f32` | `e, r` | scalar disk probability by integration |
| `pc_chan`, `pc_chan_f32` | `e, r` | scalar probability of the equal-area isotropic model |
| `pc_equal_area_square`, `pc_equal_area_square_f32` | `e, r` | scalar equal-area square probability |
| `pc_max_small_radius`, `pc_max_small_radius_f32` | `e, r` | hash: pc, k (maximum over covariance scale) |
| `pc_orientation_bounds`, `pc_orientation_bounds_f32` | `e, r` | hash: lo, hi (probability bounds over orientation) |
| `pc_max_major_axis`, `pc_max_major_axis_f32` | `e, r` | hash: pc, k (maximum over major-axis scale) |
| `pc_max_orientation_scale`, `pc_max_orientation_scale_f32` | `e, r` | hash: pc, k (maximum over orientation and scale) |
| `pc_small_radius_scaled`, `pc_small_radius_scaled_f32` | `e, r, k` | scalar small-radius probability at scale k |
| `pc_dilution_scales`, `pc_dilution_scales_f32` | `e, r, threshold` | hash: lo, hi (lower and upper scales) |
| `normal_interval`, `normal_interval_f32` | `lo, hi` | scalar standard normal mass between ordered bounds |
| `normal_centred`, `normal_centred_f32` | `centre, half` | scalar standard normal mass in a centred interval |
| `normal_upper_tail`, `normal_upper_tail_f32` | `x` | scalar standard normal upper-tail probability |
| `normal_upper_quantile`, `normal_upper_quantile_f32` | `q` | scalar upper-tail quantile, 0 < q < 1 |
| `normal_quantile`, `normal_quantile_f32` | `p` | scalar cumulative quantile, 0 < p < 1 |
| `apsis_gap`, `apsis_gap_f32` | `a1, e1, a2, e2` | scalar signed radial gap between elliptic orbits |
| `encounter_duration`, `encounter_duration_f32` | `miss, speed, d` | scalar time inside a screening sphere |
| `ellipsoid_entry_exit`, `ellipsoid_entry_exit_f32` | `dr, dv, axes` | hash: lo, hi (entry and exit times) |
| `ellipsoid_duration`, `ellipsoid_duration_f32` | `dr, dv, axes` | scalar time inside an ellipsoid, zero for a miss or tangency |

### Lint and tests

Run `tools/gate.sh` from the repository root. A successful run ends in
`GATE GREEN`. Its Perl steps are:

- `perl -Iperl/lib -c` on each Perl file, and `podchecker -warnings -warnings` on modules.
- `perlcritic --profile perl/.perlcriticrc` at severity 3, when installed.
- `perltidy --profile=perl/.perltidyrc -st` compared with each original file, when installed.
- `prove -I perl/lib -r perl/t`, with the C library and Rust fixture results supplied by the gate.

The gate adds `$HOME/perl5/bin` and `$HOME/perl5/lib/perl5` to its tool and module
search paths. It reports skips when FFI::Platypus or Test2::V0 is unavailable.
Lint exceptions must name the policy and explain why, using
`## no critic (Policy::Name) -- reason`. No unrestricted exception is accepted.

`perl/t/20-docs.t` checks this document against the complete example script, its
output line by line, and every name in `@EXPORT_OK`. An output mismatch names
the line. `perl/t/21-dist.t` copies the manifest files to a temporary directory
outside the checkout, runs `perl Makefile.PL`, `make distcheck`, and `make dist`,
and checks for a tarball. It skips with a reason when make is missing and leaves
no packaging files in the checkout. The full suite also checks the manifest,
API errors, and fixture results against the Rust core with identical bits.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
