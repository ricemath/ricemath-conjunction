# ricemath-conjunction, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conjunction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conjunction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conjunction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conjunction/blob/main/vb/README.md)

Two objects fly in space. Will they hit each other? This library helps you answer that question.
Satellites, rocket stages and pieces of debris move very fast.
A close pass of two of them is a "conjunction".
You give the library the position, the speed and the size of the uncertainty of each object.
The library tells you how close they come, when they come closest, and how likely a hit is.
Satellite operators and flight safety engineers use it to decide if a satellite must move away.
For example, two satellites pass 200 metres apart, and each position is only known to within 100 metres.
The library can tell you that the chance of a hit is small, for example 1 in 10 000. You then decide if that is too high.

The C library `capi/` is a thin C layer over the Rust crate. It has 30 computing functions, each in f64 (`double`) and in f32 (`float`). It returns exactly the bits of the Rust result. The header `capi/include/ricemath_conjunction.h` also works in C++: it has `extern "C"` guards.

## Install

Install the Rust crate with `cargo add ricemath-conjunction@0.1.2`. If the registry does not have this version, build the C library from the source with Rust (Cargo):

```sh
cargo build --release -p ricemath-conjunction-capi
```

- It makes `target/release/libricemath_conjunction_capi.a` (static) and `target/release/libricemath_conjunction_capi.so` (shared).
- The header is [`capi/include/ricemath_conjunction.h`](https://github.com/ricemath/ricemath-conjunction/blob/main/capi/include/ricemath_conjunction.h). The code needs a C99 compiler. Linux is the checked platform. The version is the text from `rm_conjunction_version()` (today 0.1.2).
- A firmware build for a microcontroller (`no_std`, static library only) is in the technical notes.

Link a program statically on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_conjunction_capi -o prog
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" ./prog
```

Include line:

```c
#include "ricemath_conjunction.h"
```

## Quick start

This program gets a result:

```c
#include "ricemath_conjunction.h"
#include <stdio.h>

int main(void)
{
    const rm_conjunction_state s1 = {{0, 0, 0}, {0, 0, 0}};
    const rm_conjunction_state s2 = {{3, 4, 0}, {-1, 0, 0}};
    rm_conjunction_approach a;
    if (rm_conjunction_closest_approach(&s1, &s2, &a, NULL) != RM_CONJUNCTION_OK) { return 1; }
    (void)printf("%.12g %.12g %.12g\n", a.t, a.miss, a.speed);
    return 0;
}
```

```text
3 4 1
```

This program shows an error. Position 1 is the argument `r`, so the status is `1 + 256 * 2 = 513`:

```c
#include "ricemath_conjunction.h"
#include <stdio.h>

int main(void)
{
    const rm_conjunction_encounter e = {1, 0, 2, 0, 2};
    rm_conjunction_error_detail detail;
    double pc;
    int32_t code = rm_conjunction_pc_foster(&e, -1, &pc, &detail);
    (void)printf("%d %d %s %d %s\n", (int)code, (int)rm_conjunction_error_kind(code),
                 rm_conjunction_error_kind_name(code), (int)(code / 256 - 1), detail.field);
    return code == RM_CONJUNCTION_OK ? 1 : 0;
}
```

```text
513 1 invalid_input 1 r
```

A longer program, [`capi/examples/example.c`](https://github.com/ricemath/ricemath-conjunction/blob/main/capi/examples/example.c), uses km and seconds and both precisions. It prints:

<!-- expected output of capi/examples/example.c -->
```text
closest_approach: 0.0338135974786 0.214615663305 14.9030198282
encounter_plane: 0.214615663305 0 2 0 2
rtn_frame y: 0 1 0
pc_foster: 0.0389405834299
pc_chan: 0.0389405834299
pc_equal_area_square: 0.0389051728449
pc_max_small_radius: 0.132436598822 0.353553390593
pc_foster_f32: 0.0389406
error: 513 1 invalid_input 1 r
```

## Functions

The name of each function is `rm_conjunction_<function>` for f64. Add `_f32` for f32. The arguments are the inputs in the order of the table, then `out` (the result), then `detail` (the error detail). Each function returns an `int32_t` status: 0 is success.
Choose one length unit `L` and one time unit `t` for the whole call, for example kilometres and seconds. Positions, radii and semi-major axes use `L`. Velocities use `L/t`. Covariance entries use `L^2`. Angles use radians. Probabilities, factors and unit axes have no unit.

The structs are in the header. Every struct has an f64 form and an `_f32` form with `float` fields:

| C type | Fields | Meaning |
| --- | --- | --- |
| `rm_conjunction_state` | `double r[3], v[3]` | position `L`, velocity `L/t` |
| `rm_conjunction_cov3` | `double xx, xy, xz, yy, yz, zz` | symmetric position covariance, `L^2` |
| `rm_conjunction_encounter` | `double xm, zm, sxx, sxz, szz` | miss point `L` and covariance `L^2` in the encounter plane |
| `rm_conjunction_approach` | `double t, miss, speed` | time, distance, speed |
| `rm_conjunction_frame` | `double x[3], y[3], z[3]` | three unit axes |
| `rm_conjunction_principal2` | `double var_major, var_minor, angle` | principal variances and angle |
| `rm_conjunction_pc_max` | `double pc, k` | largest Pc and its factor |
| `rm_conjunction_pair` | `double lo, hi` | two ordered values |
| `rm_conjunction_vec3` | `double x, y, z` | a vector |

RTN means radial, transverse and normal: the axes that move with an object.

Memory: the caller owns every struct that is passed to a function and every `out` and `detail`. The library keeps no state and allocates nothing. Pointers need to be aligned, and the objects must not change while the call runs. A function writes `*out` only on success.

Each example below is the body of `main` in a program that starts with `#include "ricemath_conjunction.h"` and `#include <stdio.h>`.

| Function | What it does |
| --- | --- |
| [`closest_approach`](#closest_approach) | Tells you when two objects come closest and how close they get. |
| [`encounter_frame`](#encounter_frame) | Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. |
| [`rtn_frame`](#rtn_frame) | Gives the three axes that move with one object: one points away from the centre of the planet, one points along the path, and one points at right angles to the orbit plane. |
| [`cov_rtn_to_inertial`](#cov_rtn_to_inertial) | Turns an uncertainty that you know in the RTN axes of an object into the fixed inertial axes. |
| [`cov_inertial_to_rtn`](#cov_inertial_to_rtn) | Turns an uncertainty that you know in the fixed inertial axes into the RTN axes of an object. |
| [`encounter_plane`](#encounter_plane) | Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. |
| [`principal_2d`](#principal_2d) | Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. |
| [`mahalanobis_2d`](#mahalanobis_2d) | Tells you how far the miss point is from the centre, counted in units of the uncertainty. |
| [`pc_small_radius`](#pc_small_radius) | Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. |
| [`normal_interval`](#normal_interval) | Tells you how much of a bell curve lies between two values. |
| [`normal_centred`](#normal_centred) | Tells you how much of a bell curve lies within a given distance of a centre. |
| [`pc_foster`](#pc_foster) | Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. |
| [`pc_chan`](#pc_chan) | Gives the chance of a hit with a series. |
| [`pc_equal_area_square`](#pc_equal_area_square) | Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. |
| [`pc_max_small_radius`](#pc_max_small_radius) | Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. |
| [`apsis_gap`](#apsis_gap) | Tells you if the orbits of two objects can be at the same height at all. |
| [`encounter_duration`](#encounter_duration) | Tells you how long two objects stay inside a screening sphere around one of them. |
| [`pc_orientation_bounds`](#pc_orientation_bounds) | Gives the smallest and the largest chance of a hit that you get when the uncertainty turns around. |
| [`pc_max_major_axis`](#pc_max_major_axis) | Gives the worst chance of a hit when only the long axis of the uncertainty can change its size. |
| [`pc_max_orientation_scale`](#pc_max_orientation_scale) | Gives the worst chance of a hit when the uncertainty can turn and can change its size. |
| [`pc_small_radius_scaled`](#pc_small_radius_scaled) | Gives the small-radius chance of a hit when you make the uncertainty bigger or smaller by a factor. |
| [`pc_dilution_scales`](#pc_dilution_scales) | Gives the two sizes of uncertainty at which the chance of a hit equals a limit that you choose. |
| [`normal_upper_tail`](#normal_upper_tail) | Tells you how much of a bell curve lies above a value. |
| [`normal_upper_quantile`](#normal_upper_quantile) | Gives the value that has a given part of a bell curve above it. |
| [`normal_quantile`](#normal_quantile) | Gives the value that has a given part of a bell curve below it. |
| [`ellipsoid_entry_exit`](#ellipsoid_entry_exit) | Gives the time when a straight path enters an ellipsoid and the time when it leaves it. |
| [`ellipsoid_duration`](#ellipsoid_duration) | Gives how long a straight path stays inside an ellipsoid. |
| [`encounter_plane_rtn`](#encounter_plane_rtn) | Does the same work as `encounter_plane`, for uncertainties that you know in the RTN axes of each object. |
| [`relative_state_rtn`](#relative_state_rtn) | Gives the position and the velocity of object 2 as seen from object 1, on the RTN axes of object 1. |
| [`miss_vector_rtn`](#miss_vector_rtn) | Gives the vector from object 1 to object 2 on the RTN axes of object 1. |

### `closest_approach`

- **In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.
- **Call:** `int32_t rm_conjunction_closest_approach(const rm_conjunction_state *s1, const rm_conjunction_state *s2, rm_conjunction_approach *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_closest_approach_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s1` | `const rm_conjunction_state *` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. Pointer: not null; read only. |
  | `s2` | `const rm_conjunction_state *` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. Pointer: not null; read only. |
  | `out` | `rm_conjunction_approach *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_approach` written to `*out`. An `Approach` with `t` (time of closest approach after the common time, in `t`; negative if the objects already move apart), `miss` (smallest distance, in `L`) and `speed` (relative speed, in `L / t`).
  - `t` (unit: t): Time of closest approach after the common time (negative if the objects already move apart).
  - `miss` (unit: L): Smallest distance.
  - `speed` (unit: L/t): Relative speed.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A number in `s1` or `s2` is not finite (the error names `s1` or `s2`). Give finite numbers.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): Both velocities are equal, so there is no single closest time. Give two different velocities.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_state s1 = {{0, 0, 0}, {0, 0, 0}};
  const rm_conjunction_state s2 = {{3, 4, 0}, {-1, 0, 0}};
  rm_conjunction_approach out;
  if (rm_conjunction_closest_approach(&s1, &s2, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g %.12g\n", out.t, out.miss, out.speed);
  ```
  ```text
  3 4 1
  ```

- **Method:** It treats both objects as moving on straight lines and finds the time where the distance between them is smallest.

### `encounter_frame`

- **In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.
- **Call:** `int32_t rm_conjunction_encounter_frame(const rm_conjunction_state *s1, const rm_conjunction_state *s2, rm_conjunction_frame *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_encounter_frame_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s1` | `const rm_conjunction_state *` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. Pointer: not null; read only. |
  | `s2` | `const rm_conjunction_state *` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. Pointer: not null; read only. |
  | `out` | `rm_conjunction_frame *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_frame` written to `*out`. Unit vectors: `x` along the miss vector, `y` along the relative velocity, `z` is `x` cross `y`.
  - `x[3]`, `y[3]`, `z[3]` (unit: none).
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A number in `s1` or `s2` is not finite (the error names `s1` or `s2`). Give finite numbers.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): Both velocities are equal, so there is no single closest time. Give two different velocities.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_state s1 = {{0, 0, 0}, {0, 0, 0}};
  const rm_conjunction_state s2 = {{3, 4, 0}, {-1, 0, 0}};
  rm_conjunction_frame out;
  if (rm_conjunction_encounter_frame(&s1, &s2, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g %.12g %.12g %.12g %.12g %.12g %.12g %.12g\n", out.x[0], out.x[1], out.x[2], out.y[0], out.y[1], out.y[2], out.z[0], out.z[1], out.z[2]);
  ```
  ```text
  0 1 0 -1 0 0 0 -0 1
  ```

- **Method:** It builds the axes from the relative velocity and the relative position at the closest time.

### `rtn_frame`

- **In plain words:** Gives the three axes that move with one object: one points away from the centre of the planet, one points along the path, and one points at right angles to the orbit plane. Use it to say "ahead", "above" and "to the side" of an object.
- **Call:** `int32_t rm_conjunction_rtn_frame(const rm_conjunction_state *s, rm_conjunction_frame *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_rtn_frame_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `const rm_conjunction_state *` | L, L/t | State of the object: position `r` and velocity `v`. | All six numbers must be finite. The position must not be zero and must not be parallel to the velocity. Pointer: not null; read only. |
  | `out` | `rm_conjunction_frame *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_frame` written to `*out`. Unit vectors: `x` radial (along the position), `y` transverse (`z` cross `x`), `z` normal (position cross velocity).
  - `x[3]`, `y[3]`, `z[3]` (unit: none).
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A number in `s` is not finite. Give finite numbers.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The position is zero or parallel to the velocity, so the RTN axes do not exist. Give a state with a position that is not zero and a velocity that is not parallel to it.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_state s = {{7000, 0, 0}, {0, 7.5, 0}};
  rm_conjunction_frame out;
  if (rm_conjunction_rtn_frame(&s, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g %.12g %.12g %.12g %.12g %.12g %.12g %.12g\n", out.x[0], out.x[1], out.x[2], out.y[0], out.y[1], out.y[2], out.z[0], out.z[1], out.z[2]);
  ```
  ```text
  1 0 0 0 1 0 0 0 1
  ```

- **Method:** It takes the radial axis along the position, the normal axis along position cross velocity, and the transverse axis as normal cross radial.

### `cov_rtn_to_inertial`

- **In plain words:** Turns an uncertainty that you know in the RTN axes of an object into the fixed inertial axes. Use it when your uncertainty comes in RTN form and the rest of your data is inertial.
- **Call:** `int32_t rm_conjunction_cov_rtn_to_inertial(const rm_conjunction_state *s, const rm_conjunction_cov3 *c, rm_conjunction_cov3 *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_cov_rtn_to_inertial_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `const rm_conjunction_state *` | L, L/t | State of the object: position `r` and velocity `v`. | All six numbers must be finite. The position must not be zero and must not be parallel to the velocity. Pointer: not null; read only. |
  | `c` | `const rm_conjunction_cov3 *` | L^2 | Position covariance of the object, in the same axes as the output. | All parts finite; diagonal at least 0; each 2 x 2 principal minor at least 0. Pointer: not null; read only. |
  | `out` | `rm_conjunction_cov3 *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_cov3` written to `*out`. The covariance in inertial axes.
  - `xx` (unit: L^2): Covariance entry.
  - `xy` (unit: L^2): Covariance entry.
  - `xz` (unit: L^2): Covariance entry.
  - `yy` (unit: L^2): Covariance entry.
  - `yz` (unit: L^2): Covariance entry.
  - `zz` (unit: L^2): Covariance entry.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A state or a covariance is not valid (the error names the input). Give finite numbers, a diagonal of at least 0 and minors of at least 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The position is zero or parallel to the velocity, so the RTN axes do not exist. Give a state with a position that is not zero and a velocity that is not parallel to it.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_state s = {{7000, 0, 0}, {0, 7.5, 0}};
  const rm_conjunction_cov3 c = {4, 0, 0, 1, 0, 2};
  rm_conjunction_cov3 out;
  if (rm_conjunction_cov_rtn_to_inertial(&s, &c, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g %.12g %.12g %.12g %.12g\n", out.xx, out.xy, out.xz, out.yy, out.yz, out.zz);
  ```
  ```text
  4 0 0 1 0 2
  ```

- **Method:** It rotates the covariance matrix with the RTN axes of the state.

### `cov_inertial_to_rtn`

- **In plain words:** Turns an uncertainty that you know in the fixed inertial axes into the RTN axes of an object. Use it when you want to say how uncertain a position is ahead, above and to the side of the object.
- **Call:** `int32_t rm_conjunction_cov_inertial_to_rtn(const rm_conjunction_state *s, const rm_conjunction_cov3 *c, rm_conjunction_cov3 *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_cov_inertial_to_rtn_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `const rm_conjunction_state *` | L, L/t | State of the object: position `r` and velocity `v`. | All six numbers must be finite. The position must not be zero and must not be parallel to the velocity. Pointer: not null; read only. |
  | `c` | `const rm_conjunction_cov3 *` | L^2 | Position covariance of the object, in the same axes as the output. | All parts finite; diagonal at least 0; each 2 x 2 principal minor at least 0. Pointer: not null; read only. |
  | `out` | `rm_conjunction_cov3 *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_cov3` written to `*out`. The covariance in RTN axes.
  - `xx` (unit: L^2): Covariance entry.
  - `xy` (unit: L^2): Covariance entry.
  - `xz` (unit: L^2): Covariance entry.
  - `yy` (unit: L^2): Covariance entry.
  - `yz` (unit: L^2): Covariance entry.
  - `zz` (unit: L^2): Covariance entry.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A state or a covariance is not valid (the error names the input). Give finite numbers, a diagonal of at least 0 and minors of at least 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The position is zero or parallel to the velocity, so the RTN axes do not exist. Give a state with a position that is not zero and a velocity that is not parallel to it.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_state s = {{7000, 0, 0}, {0, 7.5, 0}};
  const rm_conjunction_cov3 c = {4, 0, 0, 1, 0, 2};
  rm_conjunction_cov3 out;
  if (rm_conjunction_cov_inertial_to_rtn(&s, &c, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g %.12g %.12g %.12g %.12g\n", out.xx, out.xy, out.xz, out.yy, out.yz, out.zz);
  ```
  ```text
  4 0 0 1 0 2
  ```

- **Method:** It rotates the covariance matrix into the RTN axes of the state.

### `encounter_plane`

- **In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.
- **Call:** `int32_t rm_conjunction_encounter_plane(const rm_conjunction_state *s1, const rm_conjunction_state *s2, const rm_conjunction_cov3 *c1, const rm_conjunction_cov3 *c2, rm_conjunction_encounter *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_encounter_plane_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s1` | `const rm_conjunction_state *` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. Pointer: not null; read only. |
  | `s2` | `const rm_conjunction_state *` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. Pointer: not null; read only. |
  | `c1` | `const rm_conjunction_cov3 *` | L^2 | Position covariance of object 1, in the inertial axes of its state. | All parts finite; diagonal at least 0; each 2 x 2 principal minor at least 0. Pointer: not null; read only. |
  | `c2` | `const rm_conjunction_cov3 *` | L^2 | Position covariance of object 2, in the inertial axes of its state. | Same limits as `c1`. Pointer: not null; read only. |
  | `out` | `rm_conjunction_encounter *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_encounter` written to `*out`. An `Encounter`: the miss point `xm`, `zm` and the combined covariance `sxx`, `sxz`, `szz` in the encounter plane.
  - `xm` (unit: L): Miss point, first axis.
  - `zm` (unit: L): Miss point, second axis.
  - `sxx` (unit: L^2): Variance along the first axis.
  - `sxz` (unit: L^2): Covariance of the axes.
  - `szz` (unit: L^2): Variance along the second axis.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A state or a covariance is not valid (the error names `s1`, `s2`, `c1` or `c2`). Give finite states, a diagonal of at least 0 and minors of at least 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): Both velocities are equal, so there is no single closest time. Give two different velocities.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): A result is not finite. Check the size of the numbers.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_state s1 = {{7000, 0, 0}, {0, 7.5, 0}};
  const rm_conjunction_state s2 = {{7000.1, 0.5, -0.2}, {0, -7.4, 0.3}};
  const rm_conjunction_cov3 c1 = {1, 0, 0, 1, 0, 1};
  const rm_conjunction_cov3 c2 = {1, 0, 0, 1, 0, 1};
  rm_conjunction_encounter out;
  if (rm_conjunction_encounter_plane(&s1, &s2, &c1, &c2, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g %.12g %.12g %.12g\n", out.xm, out.zm, out.sxx, out.sxz, out.szz);
  ```
  ```text
  0.214615663305 0 2 0 2
  ```

- **Method:** It adds the two covariances, projects them on the encounter plane, and reads the miss point in the axes of the encounter frame.

### `principal_2d`

- **In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.
- **Call:** `int32_t rm_conjunction_principal_2d(double sxx, double sxy, double syy, rm_conjunction_principal2 *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_principal_2d_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `sxx` | `double` | L^2 | Variance along the first axis. | Finite and at least 0. |
  | `sxy` | `double` | L^2 | Covariance of the two axes. | Finite; `sxy^2` must not be more than `sxx * syy`. |
  | `syy` | `double` | L^2 | Variance along the second axis. | Finite and at least 0. |
  | `out` | `rm_conjunction_principal2 *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_principal2` written to `*out`. A `Principal2` with `var_major` (the larger eigenvalue), `var_minor` (the smaller, at least 0) and `angle` (direction of the long axis, in radians, above -pi/2 and up to pi/2).
  - `var_major` (unit: L^2): The larger eigenvalue.
  - `var_minor` (unit: L^2): The smaller eigenvalue, at least 0.
  - `angle` (unit: radians): Direction of the long axis, above -pi/2 and up to pi/2.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy^2` is more than `sxx * syy` (the error names the input). Correct the covariance. Zero and singular matrices are accepted.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): A result is too large for the number type. Use smaller numbers.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  rm_conjunction_principal2 out;
  if (rm_conjunction_principal_2d(4, 0, 1, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g %.12g\n", out.var_major, out.var_minor, out.angle);
  ```
  ```text
  4 1 0
  ```

- **Method:** It solves the eigenvalue problem of the 2 x 2 matrix with a stable closed form.

### `mahalanobis_2d`

- **In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.
- **Call:** `int32_t rm_conjunction_mahalanobis_2d(const rm_conjunction_encounter *e, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_mahalanobis_2d_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `const rm_conjunction_encounter *` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. Pointer: not null; read only. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). A number without unit: the distance in standard deviations.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The result is not finite. Check that the numbers are in a sensible range.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_encounter e = {1, 0, 2, 0, 2};
  double out;
  if (rm_conjunction_mahalanobis_2d(&e, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  0.707106781187
  ```

- **Method:** It computes the square root of the miss vector times the inverse covariance times the miss vector.

### `pc_small_radius`

- **In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.
- **Call:** `int32_t rm_conjunction_pc_small_radius(const rm_conjunction_encounter *e, double r, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_pc_small_radius_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `const rm_conjunction_encounter *` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. Pointer: not null; read only. |
  | `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The probability of collision, a number without unit.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The result is not finite. Check that the numbers are in a sensible range.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_encounter e = {1, 0, 2, 0, 2};
  double out;
  if (rm_conjunction_pc_small_radius(&e, 0.5, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  0.048675048942
  ```

- **Method:** It multiplies the area of the disk by the Gaussian density at the miss point.

### `normal_interval`

- **In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.
- **Call:** `int32_t rm_conjunction_normal_interval(double lo, double hi, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_normal_interval_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lo` | `double` | standard deviations | Lower bound. Can be minus infinity. | Not NaN. |
  | `hi` | `double` | standard deviations | Upper bound. Can be plus infinity. | Not NaN; at least `lo`. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The probability, from 0 to 1. Equal bounds give 0.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `lo` or `hi` is NaN, or `hi` is less than `lo` (the error names the input). Give ordered numbers.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  double out;
  if (rm_conjunction_normal_interval(-1, 1, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  0.682689492137
  ```

- **Method:** It uses the error function in a stable form, so tails and short intervals keep their digits.

### `normal_centred`

- **In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.
- **Call:** `int32_t rm_conjunction_normal_centred(double centre, double half, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_normal_centred_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `centre` | `double` | standard deviations | Middle of the range. | Finite. |
  | `half` | `double` | standard deviations | Half width of the range. | Finite and at least 0. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The probability, from 0 to 1.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `centre` is not finite, or `half` is not finite or is less than 0 (the error names the input). Give finite numbers and a half width of at least 0.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  double out;
  if (rm_conjunction_normal_centred(0, 1, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  0.682689492137
  ```

- **Method:** It uses the error function in a stable form with the centre and the half width, so it forms no two near-equal bounds.

### `pc_foster`

- **In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.
- **Call:** `int32_t rm_conjunction_pc_foster(const rm_conjunction_encounter *e, double r, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_pc_foster_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `const rm_conjunction_encounter *` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. Pointer: not null; read only. |
  | `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The probability of collision, a number from 0 to 1, without unit.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The smaller standard deviation is zero, or a value is not finite. Check the covariance.
  - Status kind `no_convergence` (`RM_CONJUNCTION_NO_CONVERGENCE`): The numerical integration does not converge within 10 refinements. Try `pc_chan` to get a second answer.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_encounter e = {1, 0, 2, 0, 2};
  double out;
  if (rm_conjunction_pc_foster(&e, 0.5, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  0.0475508946981
  ```

- **Method:** It integrates the Gaussian density over the disk with Gauss-Legendre quadrature, with breaks where the integrand changes fast.

### `pc_chan`

- **In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.
- **Call:** `int32_t rm_conjunction_pc_chan(const rm_conjunction_encounter *e, double r, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_pc_chan_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `const rm_conjunction_encounter *` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. Pointer: not null; read only. |
  | `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The probability of collision, a number without unit.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): A value is not finite. Check the numbers.
  - Status kind `no_convergence` (`RM_CONJUNCTION_NO_CONVERGENCE`): The series needs more than 100000 terms, or the mixture needs more than 2^20 terms. Try `pc_foster`.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_encounter e = {1, 0, 2, 0, 2};
  double out;
  if (rm_conjunction_pc_chan(&e, 0.5, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  0.0475508946981
  ```

- **Method:** It replaces the disk by a disk of equal area in a round uncertainty and sums a series for the result.

### `pc_equal_area_square`

- **In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.
- **Call:** `int32_t rm_conjunction_pc_equal_area_square(const rm_conjunction_encounter *e, double r, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_pc_equal_area_square_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `const rm_conjunction_encounter *` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. Pointer: not null; read only. |
  | `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The probability of collision, a number without unit.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The smaller standard deviation is zero, or a value is not finite. Check the covariance.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_encounter e = {1, 0, 2, 0, 2};
  double out;
  if (rm_conjunction_pc_equal_area_square(&e, 0.5, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  0.0474993931559
  ```

- **Method:** It replaces the disk by a square of equal area and uses the exact normal mass on each side.

### `pc_max_small_radius`

- **In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.
- **Call:** `int32_t rm_conjunction_pc_max_small_radius(const rm_conjunction_encounter *e, double r, rm_conjunction_pc_max *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_pc_max_small_radius_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `const rm_conjunction_encounter *` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. Pointer: not null; read only. |
  | `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |
  | `out` | `rm_conjunction_pc_max *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_pc_max` written to `*out`. The largest small-radius probability and the factor `k` where it happens.
  - `pc` (unit: none): The largest probability.
  - `k` (unit: none): The factor of the standard deviations where it happens.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The miss is zero, or a result is not finite. Give an encounter with a miss that is not zero.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_encounter e = {1, 0, 2, 0, 2};
  rm_conjunction_pc_max out;
  if (rm_conjunction_pc_max_small_radius(&e, 0.5, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g\n", out.pc, out.k);
  ```
  ```text
  0.0919698602929 0.5
  ```

- **Method:** It scales the covariance by `k^2` and finds the `k` that gives the largest small-radius probability.

### `apsis_gap`

- **In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.
- **Call:** `int32_t rm_conjunction_apsis_gap(double a1, double e1, double a2, double e2, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_apsis_gap_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a1` | `double` | L | Semi-major axis of orbit 1 (half the long axis). | Finite and greater than 0. |
  | `e1` | `double` | none | Eccentricity of orbit 1. | At least 0 and less than 1. |
  | `a2` | `double` | L | Semi-major axis of orbit 2. | Same limits as `a1`. |
  | `e2` | `double` | none | Eccentricity of orbit 2. | Same limits as `e1`. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The gap between the two height ranges of the orbits, in `L`. A positive gap means the orbits never share a height. A gap of 0 or less does not prove a collision.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): An axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more (the error names the input). Correct the orbit.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The gap is not finite. Check the numbers.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  double out;
  if (rm_conjunction_apsis_gap(7000, 0.001, 7500, 0.002, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  478
  ```

- **Method:** It subtracts the lowest of the two highest points from the highest of the two lowest points of the orbits.

### `encounter_duration`

- **In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.
- **Call:** `int32_t rm_conjunction_encounter_duration(double miss, double speed, double d, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_encounter_duration_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `miss` | `double` | L | Miss distance. | Finite and at least 0. |
  | `speed` | `double` | L/t | Relative speed. | Finite and greater than 0. |
  | `d` | `double` | L | Radius of the screening sphere (not the diameter). | Finite and greater than 0. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The time inside the sphere, in `t`. It is 0 when `miss` is `d` or more.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0 (the error names the input). Correct the input.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The result is not finite. Check the numbers.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  double out;
  if (rm_conjunction_encounter_duration(3, 2, 5, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  4
  ```

- **Method:** It finds the length of the chord of the sphere on a straight path and divides it by the speed.

### `pc_orientation_bounds`

- **In plain words:** Gives the smallest and the largest chance of a hit that you get when the uncertainty turns around. Use it when you do not know the direction of the uncertainty.
- **Call:** `int32_t rm_conjunction_pc_orientation_bounds(const rm_conjunction_encounter *e, double r, rm_conjunction_pair *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_pc_orientation_bounds_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `const rm_conjunction_encounter *` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. Pointer: not null; read only. |
  | `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |
  | `out` | `rm_conjunction_pair *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_pair` written to `*out`. The smallest probability, then the largest, without unit. JavaScript gives an array of two numbers; C gives `lo` then `hi`.
  - `lo` (first value) and `hi` (second value); see above for the unit.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): A covariance eigenvalue is zero. Give a covariance that is positive definite.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_encounter e = {1, 0, 2, 0, 2};
  rm_conjunction_pair out;
  if (rm_conjunction_pc_orientation_bounds(&e, 0.5, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g\n", out.lo, out.hi);
  ```
  ```text
  0.048675048942 0.048675048942
  ```

- **Method:** It puts the miss along the shorter axis of the uncertainty for the smallest Pc, and along the longer axis for the largest Pc.

### `pc_max_major_axis`

- **In plain words:** Gives the worst chance of a hit when only the long axis of the uncertainty can change its size. Use it for a careful answer when the long axis is the least certain.
- **Call:** `int32_t rm_conjunction_pc_max_major_axis(const rm_conjunction_encounter *e, double r, rm_conjunction_pc_max *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_pc_max_major_axis_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `const rm_conjunction_encounter *` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. Pointer: not null; read only. |
  | `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |
  | `out` | `rm_conjunction_pc_max *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_pc_max` written to `*out`. The largest probability and the factor `k` of the long axis where it happens.
  - `pc` (unit: none): The largest probability.
  - `k` (unit: none): The factor of the standard deviations where it happens.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The miss is zero, or a result is not finite. Give an encounter with a miss that is not zero.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_encounter e = {1, 0, 2, 0, 2};
  rm_conjunction_pc_max out;
  if (rm_conjunction_pc_max_major_axis(&e, 0.5, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g\n", out.pc, out.k);
  ```
  ```text
  0.05361024281 0.707106781187
  ```

- **Method:** It scales the long axis of the covariance and finds the scale that gives the largest small-radius Pc.

### `pc_max_orientation_scale`

- **In plain words:** Gives the worst chance of a hit when the uncertainty can turn and can change its size. Use it for the most careful answer.
- **Call:** `int32_t rm_conjunction_pc_max_orientation_scale(const rm_conjunction_encounter *e, double r, rm_conjunction_pc_max *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_pc_max_orientation_scale_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `const rm_conjunction_encounter *` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. Pointer: not null; read only. |
  | `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |
  | `out` | `rm_conjunction_pc_max *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_pc_max` written to `*out`. The largest probability and the factor `k` where it happens.
  - `pc` (unit: none): The largest probability.
  - `k` (unit: none): The factor of the standard deviations where it happens.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The miss is zero, or a result is not finite. Give an encounter with a miss that is not zero.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_encounter e = {1, 0, 2, 0, 2};
  rm_conjunction_pc_max out;
  if (rm_conjunction_pc_max_orientation_scale(&e, 0.5, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g\n", out.pc, out.k);
  ```
  ```text
  0.0919698602929 0.5
  ```

- **Method:** It finds the largest small-radius Pc over the direction of the covariance and a scale of the covariance.

### `pc_small_radius_scaled`

- **In plain words:** Gives the small-radius chance of a hit when you make the uncertainty bigger or smaller by a factor. Use it to see how the chance changes if your uncertainty is wrong.
- **Call:** `int32_t rm_conjunction_pc_small_radius_scaled(const rm_conjunction_encounter *e, double r, double k, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_pc_small_radius_scaled_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `const rm_conjunction_encounter *` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. Pointer: not null; read only. |
  | `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |
  | `k` | `double` | none | Factor for the standard deviations (the covariance is multiplied by `k^2`). | Finite and greater than 0. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The probability of collision, a number without unit.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `k` is not finite or is 0 or less (the error names `k`). Give a finite factor greater than 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The result is not finite. Check that the numbers are in a sensible range.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_encounter e = {1, 0, 2, 0, 2};
  double out;
  if (rm_conjunction_pc_small_radius_scaled(&e, 0.5, 2, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  0.0146783291065
  ```

- **Method:** It multiplies the covariance by `k^2` and then uses the small-radius formula.

### `pc_dilution_scales`

- **In plain words:** Gives the two sizes of uncertainty at which the chance of a hit equals a limit that you choose. Use it to see how far a bigger uncertainty can lower the chance of a hit.
- **Call:** `int32_t rm_conjunction_pc_dilution_scales(const rm_conjunction_encounter *e, double r, double threshold, rm_conjunction_pair *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_pc_dilution_scales_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `const rm_conjunction_encounter *` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. Pointer: not null; read only. |
  | `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |
  | `threshold` | `double` | none | Probability limit. | Finite and greater than 0, and not more than the largest Pc of the encounter. |
  | `out` | `rm_conjunction_pair *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_pair` written to `*out`. The lower factor, then the upper factor, without unit. JavaScript gives an array of two numbers; C gives `lo` then `hi`.
  - `lo` (first value) and `hi` (second value); see above for the unit.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `threshold` is not finite or is 0 or less (the error names `threshold`). Give a finite limit greater than 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The miss is zero, the threshold is more than the largest Pc, or a result is not finite. Lower the threshold.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_encounter e = {1, 0, 2, 0, 2};
  rm_conjunction_pair out;
  if (rm_conjunction_pc_dilution_scales(&e, 0.5, 0.01, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g\n", out.lo, out.hi);
  ```
  ```text
  0.22859443217 2.44841047345
  ```

- **Method:** It solves the small-radius Pc formula for the two scales where Pc equals the threshold, with the Lambert W function.

### `normal_upper_tail`

- **In plain words:** Tells you how much of a bell curve lies above a value. Use it to find the chance of a very large value.
- **Call:** `int32_t rm_conjunction_normal_upper_tail(double x, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_normal_upper_tail_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `double` | standard deviations | The value above which the tail is counted. | Not NaN. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The probability, from 0 to 1.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `x` is NaN. Give a number.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  double out;
  if (rm_conjunction_normal_upper_tail(1.96, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  0.0249978951482
  ```

- **Method:** It uses a stable form of the error function, so small tails keep their digits.

### `normal_upper_quantile`

- **In plain words:** Gives the value that has a given part of a bell curve above it. Use it to turn a chance into a distance in standard deviations.
- **Call:** `int32_t rm_conjunction_normal_upper_quantile(double q, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_normal_upper_quantile_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | `double` | none | Probability above the wanted value. | Greater than 0 and less than 1. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The value, in standard deviations.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `q` is not greater than 0 and less than 1 (the error names `q`). Give a probability between 0 and 1.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  double out;
  if (rm_conjunction_normal_upper_quantile(0.025, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  1.95996398454
  ```

- **Method:** It inverts the upper tail of the standard normal distribution.

### `normal_quantile`

- **In plain words:** Gives the value that has a given part of a bell curve below it. Use it to turn a chance into a distance in standard deviations.
- **Call:** `int32_t rm_conjunction_normal_quantile(double p, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_normal_quantile_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `double` | none | Probability below the wanted value. | Greater than 0 and less than 1. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The value, in standard deviations.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `p` is not greater than 0 and less than 1 (the error names `p`). Give a probability between 0 and 1.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  double out;
  if (rm_conjunction_normal_quantile(0.975, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  1.95996398454
  ```

- **Method:** It inverts the distribution function of the standard normal distribution.

### `ellipsoid_entry_exit`

- **In plain words:** Gives the time when a straight path enters an ellipsoid and the time when it leaves it. Use it when the screening volume is an ellipsoid, not a sphere.
- **Call:** `int32_t rm_conjunction_ellipsoid_entry_exit(const rm_conjunction_vec3 *dr, const rm_conjunction_vec3 *dv, const rm_conjunction_vec3 *axes, rm_conjunction_pair *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_ellipsoid_entry_exit_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dr` | `const rm_conjunction_vec3 *` | L | Relative position of the two objects. | Three finite numbers. Pointer: not null; read only. |
  | `dv` | `const rm_conjunction_vec3 *` | L/t | Relative velocity of the two objects. | Three finite numbers; not all zero. Pointer: not null; read only. |
  | `axes` | `const rm_conjunction_vec3 *` | L | Lengths of the three semi-axes of the ellipsoid. | Three finite numbers greater than 0. Pointer: not null; read only. |
  | `out` | `rm_conjunction_pair *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_pair` written to `*out`. The entry time, then the exit time, in `t`. A time can be negative. JavaScript gives an array of two numbers; C gives `lo` then `hi`.
  - `lo` (first value) and `hi` (second value); see above for the unit.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `dr` or `dv` is not finite, or `axes` is not finite and greater than 0 (the error names the input). Correct the input.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The relative velocity is zero, or the path misses the ellipsoid. Give a moving path that crosses the ellipsoid.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_vec3 dr = {-10, 0, 0};
  const rm_conjunction_vec3 dv = {1, 0, 0};
  const rm_conjunction_vec3 axes = {2, 1, 1};
  rm_conjunction_pair out;
  if (rm_conjunction_ellipsoid_entry_exit(&dr, &dv, &axes, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g\n", out.lo, out.hi);
  ```
  ```text
  8 12
  ```

- **Method:** It scales the path by the axes, then solves a quadratic equation for the two times where the path meets the unit sphere.

### `ellipsoid_duration`

- **In plain words:** Gives how long a straight path stays inside an ellipsoid. Use it to find the length of an encounter with a screening ellipsoid.
- **Call:** `int32_t rm_conjunction_ellipsoid_duration(const rm_conjunction_vec3 *dr, const rm_conjunction_vec3 *dv, const rm_conjunction_vec3 *axes, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_ellipsoid_duration_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dr` | `const rm_conjunction_vec3 *` | L | Relative position of the two objects. | Three finite numbers. Pointer: not null; read only. |
  | `dv` | `const rm_conjunction_vec3 *` | L/t | Relative velocity of the two objects. | Three finite numbers; not all zero. Pointer: not null; read only. |
  | `axes` | `const rm_conjunction_vec3 *` | L | Lengths of the three semi-axes of the ellipsoid. | Three finite numbers greater than 0. Pointer: not null; read only. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out` (`float` for `_f32`). The time inside the ellipsoid, in `t`. It is 0 when the path misses.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `dr` or `dv` is not finite, or `axes` is not finite and greater than 0 (the error names the input). Correct the input.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The relative velocity is zero. Give a moving path.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_vec3 dr = {-10, 0, 0};
  const rm_conjunction_vec3 dv = {1, 0, 0};
  const rm_conjunction_vec3 axes = {2, 1, 1};
  double out;
  if (rm_conjunction_ellipsoid_duration(&dr, &dv, &axes, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", out);
  ```
  ```text
  4
  ```

- **Method:** It uses the same quadratic equation as `ellipsoid_entry_exit` and gives the time between the two roots.

### `encounter_plane_rtn`

- **In plain words:** Does the same work as `encounter_plane`, for uncertainties that you know in the RTN axes of each object. Use it when your covariances come in RTN form.
- **Call:** `int32_t rm_conjunction_encounter_plane_rtn(const rm_conjunction_state *s1, const rm_conjunction_state *s2, const rm_conjunction_cov3 *c1_rtn, const rm_conjunction_cov3 *c2_rtn, rm_conjunction_encounter *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_encounter_plane_rtn_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s1` | `const rm_conjunction_state *` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. Pointer: not null; read only. |
  | `s2` | `const rm_conjunction_state *` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. Pointer: not null; read only. |
  | `c1_rtn` | `const rm_conjunction_cov3 *` | L^2 | Position covariance of object 1, in the RTN axes of `s1`. | Same limits as `c1`. Pointer: not null; read only. |
  | `c2_rtn` | `const rm_conjunction_cov3 *` | L^2 | Position covariance of object 2, in the RTN axes of `s2`. | Same limits as `c1`. Pointer: not null; read only. |
  | `out` | `rm_conjunction_encounter *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_encounter` written to `*out`. The encounter: miss point and combined covariance in the encounter plane.
  - `xm` (unit: L): Miss point, first axis.
  - `zm` (unit: L): Miss point, second axis.
  - `sxx` (unit: L^2): Variance along the first axis.
  - `sxz` (unit: L^2): Covariance of the axes.
  - `szz` (unit: L^2): Variance along the second axis.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A state or a covariance is not valid (the error names the input). Give finite numbers, a diagonal of at least 0 and minors of at least 0.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): Both velocities are equal, so there is no single closest time. Give two different velocities.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The position is zero or parallel to the velocity, so the RTN axes do not exist. Give a state with a position that is not zero and a velocity that is not parallel to it.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_state s1 = {{7000, 0, 0}, {0, 7.5, 0}};
  const rm_conjunction_state s2 = {{7000.1, 0.5, -0.2}, {0, -7.4, 0.3}};
  const rm_conjunction_cov3 c1_rtn = {1, 0, 0, 1, 0, 1};
  const rm_conjunction_cov3 c2_rtn = {1, 0, 0, 1, 0, 1};
  rm_conjunction_encounter out;
  if (rm_conjunction_encounter_plane_rtn(&s1, &s2, &c1_rtn, &c2_rtn, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g %.12g %.12g %.12g\n", out.xm, out.zm, out.sxx, out.sxz, out.szz);
  ```
  ```text
  0.214615663305 0 2 0 2
  ```

- **Method:** It rotates each covariance to inertial axes with the RTN axes of its own state, and then follows the method of `encounter_plane`.

### `relative_state_rtn`

- **In plain words:** Gives the position and the velocity of object 2 as seen from object 1, on the RTN axes of object 1. Use it to say where the second object is ahead, above or beside the first.
- **Call:** `int32_t rm_conjunction_relative_state_rtn(const rm_conjunction_state *s1, const rm_conjunction_state *s2, rm_conjunction_state *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_relative_state_rtn_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s1` | `const rm_conjunction_state *` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. Pointer: not null; read only. |
  | `s2` | `const rm_conjunction_state *` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. Pointer: not null; read only. |
  | `out` | `rm_conjunction_state *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_state` written to `*out`. The relative position and the relative velocity on the RTN axes of `s1`.
  - `r[3]` (unit: L), `v[3]` (unit: L/t).
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A number in `s1` or `s2` is not finite (the error names `s1` or `s2`). Give finite numbers.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The position is zero or parallel to the velocity, so the RTN axes do not exist. Give a state with a position that is not zero and a velocity that is not parallel to it.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_state s1 = {{7000, 0, 0}, {0, 7.5, 0}};
  const rm_conjunction_state s2 = {{7000.1, 0.5, -0.2}, {0, -7.4, 0.3}};
  rm_conjunction_state out;
  if (rm_conjunction_relative_state_rtn(&s1, &s2, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g %.12g %.12g %.12g %.12g\n", out.r[0], out.r[1], out.r[2], out.v[0], out.v[1], out.v[2]);
  ```
  ```text
  0.1 0.5 -0.2 0 -14.9 0.3
  ```

- **Method:** It subtracts the two states and writes the difference on the RTN axes of the first object.

### `miss_vector_rtn`

- **In plain words:** Gives the vector from object 1 to object 2 on the RTN axes of object 1. Use it to see on which side the miss happens.
- **Call:** `int32_t rm_conjunction_miss_vector_rtn(const rm_conjunction_state *s1, const rm_conjunction_state *s2, rm_conjunction_vec3 *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_miss_vector_rtn_f32`. It takes `float` for `double` and the `_f32` types of the structs.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s1` | `const rm_conjunction_state *` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. Pointer: not null; read only. |
  | `s2` | `const rm_conjunction_state *` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. Pointer: not null; read only. |
  | `out` | `rm_conjunction_vec3 *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `rm_conjunction_vec3` written to `*out`. The relative position, in `L`, on the RTN axes of `s1`. JavaScript gives an array of three numbers.
  - `x`, `y`, `z` (unit: L).
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A number in `s1` or `s2` is not finite (the error names `s1` or `s2`). Give finite numbers.
  - Status kind `no_value` (`RM_CONJUNCTION_NO_VALUE`): The position is zero or parallel to the velocity, so the RTN axes do not exist. Give a state with a position that is not zero and a velocity that is not parallel to it.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_state s1 = {{7000, 0, 0}, {0, 7.5, 0}};
  const rm_conjunction_state s2 = {{7000.1, 0.5, -0.2}, {0, -7.4, 0.3}};
  rm_conjunction_vec3 out;
  if (rm_conjunction_miss_vector_rtn(&s1, &s2, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g %.12g %.12g\n", out.x, out.y, out.z);
  ```
  ```text
  0.1 -0.00382260243134 -0.189855920756
  ```

- **Method:** It subtracts the two positions and writes the difference on the RTN axes of the first object.

### `mahalanobis_3d`

- **In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.
- **Call:** `int32_t rm_conjunction_mahalanobis_3d(const rm_conjunction_vec3 *r1, const rm_conjunction_vec3 *r2, const rm_conjunction_cov3 *c1, const rm_conjunction_cov3 *c2, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_mahalanobis_3d_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | `const rm_conjunction_vec3 *` | L | Position of object 1. | All three numbers must be finite. Pointer: not null; read only. |
  | `r2` | `const rm_conjunction_vec3 *` | L | Position of object 2, in the same frame. | All three numbers must be finite. Pointer: not null; read only. |
  | `c1` | `const rm_conjunction_cov3 *` | L^2 | Position covariance of object 1. | All six numbers must be finite. Pointer: not null; read only. |
  | `c2` | `const rm_conjunction_cov3 *` | L^2 | Position covariance of object 2. `c1 + c2` must be positive definite. | All six numbers must be finite. Pointer: not null; read only. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out`: the distance `sqrt(r^T C^-1 r)` with `r = r2 - r1` and `C = c1 + c2`. It has no unit.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A part of `r1`, `r2`, `c1` or `c2` is not finite (the error names it, in this order), or `c1 + c2` is not positive definite (the error names `c2`). Give finite numbers and covariances that are positive definite.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_vec3 r1 = {0, 0, 0};
  const rm_conjunction_vec3 r2 = {3, 4, 0};
  const rm_conjunction_cov3 c = {1, 0, 0, 1, 0, 1};
  double d;
  if (rm_conjunction_mahalanobis_3d(&r1, &r2, &c, &c, &d, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", d);
  ```
  ```text
  3.53553390593
  ```

- **Method:** It makes a Cholesky factor of `C`, solves with it and takes the length of the result. It forms no inverse.

### `mahalanobis_3d_combined`

- **In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.
- **Call:** `int32_t rm_conjunction_mahalanobis_3d_combined(const rm_conjunction_vec3 *r, const rm_conjunction_cov3 *c, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_mahalanobis_3d_combined_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | `const rm_conjunction_vec3 *` | L | Miss vector. | All three numbers must be finite. Pointer: not null; read only. |
  | `c` | `const rm_conjunction_cov3 *` | L^2 | Combined covariance. It must be positive definite. | All six numbers must be finite. Pointer: not null; read only. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out`: `sqrt(r^T C^-1 r)`. It has no unit.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): A part of `r` or `c` is not finite, or `c` is not positive definite (the error names `r` or `c`).
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  const rm_conjunction_vec3 r = {2, 0, 0};
  const rm_conjunction_cov3 c = {4, 0, 0, 1, 0, 1};
  double d;
  if (rm_conjunction_mahalanobis_3d_combined(&r, &c, &d, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", d);
  ```
  ```text
  1
  ```

- **Method:** It is `mahalanobis_3d` for one combined covariance.

### `mahalanobis_3d_tail`

- **In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.
- **Call:** `int32_t rm_conjunction_mahalanobis_3d_tail(double d, double *out, rm_conjunction_error_detail *detail);`
  Single precision: `rm_conjunction_mahalanobis_3d_tail_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `double` | none | Distance in standard deviations. | Finite and at least 0. |
  | `out` | `double *` | see Result | The place for the result. | Pointer: not null; the caller owns it; written only on success. |
  | `detail` | `rm_conjunction_error_detail *` | none | The place for the error detail. | Pointer: can be `NULL`; the caller owns it. |
- **Result:** one `double` written to `*out`, from 0 to 1. It has no unit.
  - On an error `*out` is not changed.
- **Errors:**
  - Status kind `invalid_input` (`RM_CONJUNCTION_INVALID_INPUT`): `d` is not finite or is less than 0 (the error names `d`). Give a finite `d` of 0 or more.
  - Status kind `null_pointer` (`RM_CONJUNCTION_NULL_POINTER`): an input or `out` is `NULL`. Pass a valid pointer. Only `detail` can be `NULL`.
- **Example:**

  ```c
  double p;
  if (rm_conjunction_mahalanobis_3d_tail(2.0, &p, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.12g\n", p);
  ```
  ```text
  0.261464129949
  ```

- **Method:** `erfc(d / sqrt 2) + sqrt(2 / pi) d exp(-d^2 / 2)`.

### `pc_monte_carlo`

- **In plain words:** Counts hits in the possible close passes that you supply. It gives the fraction of hits and a range for the chance of a hit.
- **Call:** `int32_t rm_conjunction_pc_monte_carlo(const rm_conjunction_state * relative, const double * covariance, double r, const double * normals, uint64_t normals_len, double alpha, rm_conjunction_monte_carlo * out, rm_conjunction_error_detail * detail);`
  Single precision: `rm_conjunction_pc_monte_carlo_f32` uses float fields and arrays.
- **Inputs:** The caller supplies the relative state in `L` and `L/t`, a row-major
  6 by 6 covariance ordered `rx ry rz vx vy vz`, a positive radius in `L`, and
  `normals_len` finite standard normal values, six per sample. The covariance
  must be symmetric and permit Cholesky elimination with nonnegative pivots.
  `normals_len` must be positive and a multiple of six. Sample counts must fit
  the exact integer range of the floating type. `alpha` is strictly between 0 and 1.
  Input and output pointers must be valid; `detail` may be `NULL`.
- **Result:** The caller-owned result holds hits, samples, their ratio `pc`, and
  dimensionless confidence limits `lo` and `hi`. An error leaves it unchanged.
- **Errors:** Invalid states, covariance, radius, draws or alpha give invalid input.
  Arithmetic overflow gives no value. Required null pointers give null pointer.
- **Example:** Deterministic draws illustrate the call; independent normal draws
  are required for a statistical confidence guarantee.

  ```c
  const rm_conjunction_state relative = {{0, 0, 0}, {0, 1, 0}};
  const double covariance[36] = {0};
  const double normals[12] = {0};
  rm_conjunction_monte_carlo out;
  if (rm_conjunction_pc_monte_carlo(&relative, covariance, 1.0, normals, 12, 0.05, &out, NULL) != RM_CONJUNCTION_OK) { return 1; }
  printf("%.0f\n", out.pc);
  ```
  ```text
  1
  ```

- **Method:** Transform caller draws with a Cholesky factor, find each sampled
  closest approach, count strict hits, and bound the hit fraction with a Hoeffding interval.

## Measured calls

The optional header `capi/include/ricemath_conjunction_uncertain.h` adds, for the 18 functions that have an uncertainty form, a `_u` call (f64) and a `_f32_u` call (f32). Each real input is an `rm_measured` (`value`, `std_dev`) passed by value in the order of the plain function. An encounter is a pointer to `rm_measured_encounter`. The result goes to `rm_measured_out` (`value`, `std_dev`, `int32_t note`), or to a struct of them for functions with several results. The functions with no uncertainty form (frames, covariance changes, ellipsoid and RTN functions, Monte Carlo) have no `_u` call.

The example `capi/examples/measured_example.c` shows a measured call and reads `note`. Always read `note`, also when the status is 0. Zero is a clean result. A non-zero note means a near limit (kind 1) or an unavailable result (kind 2, with NaN value and deviation). The layouts are fixed: `rm_measured` is 16 bytes, `rm_measured_out` is 24 bytes with `note` at offset 16 (f32: 8 and 12 bytes, `note` at offset 8). The header `capi/include/ricemath_measured_types.h` declares the same type groups with the same guards, so both headers can be included in any order in C and C++. After any non-zero status the output memory is not changed.

## Errors

Success is 0. An error has the code `kind + 256 * (position + 1)`, where `position` is the zero-based place of the wrong argument in the C argument list. A code with no position is only the kind. The low byte (`code & 255`) is the kind.

| Kind | Constant | Name | Meaning |
| --- | --- | --- | --- |
| 0 | `RM_CONJUNCTION_OK` | `ok` | The call worked. |
| 1 | `RM_CONJUNCTION_INVALID_INPUT` | `invalid_input` | An input is wrong. |
| 2 | `RM_CONJUNCTION_NO_VALUE` | `no_value` | The inputs are valid, but the answer is not a finite number. |
| 3 | `RM_CONJUNCTION_NO_CONVERGENCE` | `no_convergence` | A series or an iteration did not finish. |
| 4 | `RM_CONJUNCTION_NULL_POINTER` | `null_pointer` | A required pointer is `NULL`. |
| 5 | `RM_CONJUNCTION_PANIC` | `panic` | An internal error was caught. |
| 6 | `RM_CONJUNCTION_UNKNOWN_ERROR` | `unknown_error` | An error of an unknown kind. |

Three more functions help you to read a status:

- `int32_t rm_conjunction_error_kind(int32_t code)` gives the kind (the low byte).
- `const char * rm_conjunction_error_kind_name(int32_t code)` gives the name of the kind, or `unknown`.
- `const char * rm_conjunction_version(void)` gives the version of the package.

The returned strings are static and end with a NUL byte. Do not free them.

### Error detail

Pass `NULL` as `detail` to leave out the detail. Or pass a writable `rm_conjunction_error_detail`. Use one for each call in progress. It must not overlap another argument. The library writes the whole struct on success (all fields are zero) and on failure.

- `code`: the full status of the call.
- `field`: the name of the wrong core input, or an empty string. It is a NUL-terminated UTF-8 string of at most 32 bytes.
- `reason`: the cause in words, or an empty string. It is a NUL-terminated UTF-8 string of at most 128 bytes.
- `set`, `expected`, `found`, `index`, `expected_value`, `found_value`: numeric details. `set` is always 0 today.

A `NULL` input gives `null_pointer`, and `field` holds the C argument name. A caught panic gives kind 5 with no position.

## Number types

The plain functions take `double`. The `_f32` functions take and return `float`,
including the fields of their `_f32` structs. They run the native f32 core.
The `_ratio` functions take `rm_ratio { int64_t num; int64_t den; }` for each real
input. A denominator of zero is an error. The `_i64` functions take `int64_t`;
an `int32_t` converts to this input without loss.

Use `_i64` for integer inputs because C silently converts `int64_t` to `double`,
including values above 2^53. Rounded forms reject integers that double cannot
represent, including 9007199254740993, also when supplied as a ratio with denominator 1.
Other ratios round once to double. All ratio forms currently in the index are
rounded: they return the plain function's double or result struct. An exact form,
when present in the index, requires a checked `rm_ratio` result; there are none now.

For example, each call below returns status 0 and writes 0.5 to its output:

```c
float single;
double plain, ratio, integer;
rm_conjunction_normal_upper_tail(0.0, &plain, NULL);
rm_conjunction_normal_upper_tail_f32(0.0f, &single, NULL);
rm_conjunction_normal_upper_tail_ratio((rm_ratio){0, 1}, &ratio, NULL);
rm_conjunction_normal_upper_tail_i64(INT64_C(0), &integer, NULL);
printf("%.1f %.1f %.1f %.1f\n", plain, (double)single, ratio, integer);
```

```text
0.5 0.5 0.5 0.5
```

The standard header includes `ricemath_conjunction_numbers.h`. Encounter inputs
use caller-owned `rm_conjunction_encounter_ratio` or `rm_conjunction_encounter_i64`
structs, with the five fields in the same order as the plain encounter. No call
allocates memory. The output and detail-pointer rules are the same as the plain calls;
errors leave outputs unchanged. Native f32 overflow returns an error.

The [C number-form coverage](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-number-forms.md) names every function without a form
and explains the missing structured, pointer or array adapter. A dash in the shared
index creates no C form. The generator check rejects a missing supported form.
All calls keep their state in caller-owned memory and can run on any thread.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/validation-report.json) compares 14 functions of the Rust core with reference values.
The reference values come from mpmath at 60 digits, with numpy and scipy cross-checks where recorded.
The report has 757 rows in f64 and 743 rows in f32.
The error of a row is the absolute error divided by `EPSILON * scale`. `EPSILON` is the gap between 1 and the next larger number of the type.
The largest error is 0.7193 in f64 and 0.8101 in f32.
The C library gives the same results as the Rust core.
The report does not give an error bound for every input. It does not compare the results with another conjunction tool.

## Prebuilt archives

Prebuilt archives are on the [releases page](https://github.com/ricemath/ricemath-conjunction/releases).
A release has ten archives.
The name of a normal archive is `ricemath-conjunction-capi-<version>-<target>.tar.gz`.
The name of an archive for a fixed processor level is `ricemath-conjunction-capi-<version>-<target>-<level>.tar.gz`.
On Windows, the name ends in `.zip`.
Each archive holds the headers, the shared library, the static library and the licence files.

| Archive | Target | Level | Use |
| --- | --- | --- | --- |
| `ricemath-conjunction-capi-<version>-x86_64-unknown-linux-gnu` | Linux, x86-64 | baseline | Normal. Recommended. |
| `ricemath-conjunction-capi-<version>-aarch64-unknown-linux-gnu` | Linux, ARM64 | baseline | Normal. Recommended. |
| `ricemath-conjunction-capi-<version>-x86_64-apple-darwin` | macOS, Intel | baseline | Normal. Recommended. |
| `ricemath-conjunction-capi-<version>-aarch64-apple-darwin` | macOS, Apple silicon | baseline | Normal. Recommended. |
| `ricemath-conjunction-capi-<version>-x86_64-pc-windows-msvc` | Windows, x86-64 | baseline | Normal. Recommended. |
| `ricemath-conjunction-capi-<version>-aarch64-pc-windows-msvc` | Windows, ARM64 | baseline | Normal. Recommended. |
| `ricemath-conjunction-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | Linux, x86-64 | x86-64-v3 | Only for a processor with this level. |
| `ricemath-conjunction-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | Linux, x86-64 | x86-64-v4 | Only for a processor with this level. |
| `ricemath-conjunction-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | Windows, x86-64 | x86-64-v3 | Only for a processor with this level. |
| `ricemath-conjunction-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | Windows, x86-64 | x86-64-v4 | Only for a processor with this level. |

Use the normal archive unless you have a reason to use another one.
The level archives are built with fused multiply-add off, so they give the same result bits as the normal archive.
Before the release packs an archive, it runs the test results through the library of that archive and checks that every bit is equal.
If the build machine has no processor with the x86-64-v4 level, the archive is built and not run.
The release text then has a line `<target> <level>: built and not run`.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`.
The end of the output lists the levels, for example `x86-64-v3 (supported, searched)`.
A program stops on a processor below the level of its archive.
If the processor has no level line for the archive, use the normal archive.

The supported targets are:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

Each release also has a `SHA256SUMS.txt` file.
Put it in the same folder as the archives.
Then run `sha256sum -c SHA256SUMS.txt`.
Use the archive only if the check says OK.

The batch functions are in the Rust library only.

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d_batch

The batch form `mahalanobis_3d_batch` is not in this language: the C library has no export that takes a pointer and a length. Call the single form in a loop.

## Release notes

Newest first. Only changes that a C user can see are here. Install the Rust crate with `cargo add ricemath-conjunction@0.1.2`; build the C library from a checkout as described above.

### Unreleased

- The C library `capi/` (static and shared) has 30 functions in f64 and f32. It returns status codes and a caller-owned error detail. The header is `capi/include/ricemath_conjunction.h`.

Read the [full change log](https://github.com/ricemath/ricemath-conjunction/blob/main/CHANGELOG.md).

## Help

To report a problem or to ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-conjunction/issues).

## Uncertainty propagation

`capi/include/ricemath_conjunction_uncertain.h` (generated by `tools/gen_capi_uncertain.py`) adds
`rm_conjunction_<name>_propagate` and `_propagate_f32` for the 17 functions that have a Rust `_propagate`
form. Inputs are `value[n]` and `std_dev[n]` in plain parameter order, an optional row-major
`correlation`, outputs `out_value[m]`, `out_std_dev[m]`, `note[m]` and an optional `gradient` (m by n).
A note is `kind + 256 * position`: kind 1 is `near_limit`, kind 2 is an unavailable output (NaN).
`rm_conjunction_note_text` returns static text. Status 7 means every output is unavailable; no output
buffer is written after any non-zero status.

## Numbers with an uncertainty

The plain calls above stay as they are. The optional header `ricemath_conjunction_uncertain.h` (it includes the plain header) adds a call for a number that has an uncertainty. A release archive holds both headers and `ricemath_measured_types.h` in `include/`.

Plain call and measured call, side by side:

```c
/* plain */
double p;
int32_t status = rm_conjunction_normal_upper_tail(2.0, &p, NULL);

/* measured: value 2.0, standard deviation 0.1 */
rm_measured x = {2.0, 0.1};
rm_measured_out q;
status = rm_conjunction_normal_upper_tail_u(x, &q, NULL);
/* q.value equals p; q.std_dev is the standard deviation of the result; read q.note. */
```

### Units of the standard deviation

`std_dev` is a standard deviation in the unit of its value (km for a distance, km/s for a speed). It is not a percentage. It is a difference, not an absolute level: a spread of 0.5 K is the same as a spread of 0.5 degrees Celsius, so a temperature's `std_dev` is always a temperature difference. A `std_dev` of 0 is an exact input and adds nothing to the result.

### Notes, warnings, unavailable outputs and errors

- Read `note` after every call, also when the status is 0. Note 0 is a clean result.
- `near_limit` (kind 1): a corner or input limit lies within 2 standard deviations of the input. The status is 0 and the value is usable, but the straight-line deviation may be too small. `rm_conjunction_note_text(note)` gives the text.
- Unavailable (kind 2): one output of several has a jump, so only that output has NaN value and deviation. The status is 0 and the other outputs are good. When the only output is unavailable, or all are, the status is 7.
- Error: a bad `std_dev` (negative or not finite), a nominal value outside the range, or a jump of the only output gives a non-zero status that names the reason. The output memory is unchanged, and `detail` holds the field and reason.

### Linked inputs: the propagation form

When inputs are linked (a shared correlation), use the lower-level form on arrays:

```c
const double value[1] = {2.0}, std_dev[1] = {0.1};
double out_value[1], out_std_dev[1];
int32_t note[1];
status = rm_conjunction_normal_upper_tail_propagate(value, std_dev, NULL /* correlation */,
             out_value, out_std_dev, NULL /* gradient */, note, NULL);
```

Pass a row-major `correlation` (n by n) for linked inputs, or NULL for independent inputs. `gradient` (m by n) is optional. The section "Uncertainty propagation" above lists the notes and the status codes of this form.

## Technical notes

The text below is for maintainers. It is the earlier text of this page.

`capi/` is a thin C layer over the Rust crate. Its 30 computing functions return
exactly the bits of the corresponding Rust result, in f64 (`double`) or f32
(`float`). The generated header is
[`capi/include/ricemath_conjunction.h`](https://github.com/ricemath/ricemath-conjunction/blob/main/capi/include/ricemath_conjunction.h).
No calculation method is changed at the boundary; see the [Rust guide](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/guide/index.md)
for methods and input requirements.

### Build and link

From the repository root:

```sh
cargo build --release -p ricemath-conjunction-capi
```

On Linux, link a C99 program statically:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_conjunction_capi -o prog
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" ./prog
```

The gate builds the `no_std` static library for an installed microcontroller target:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-conjunction-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

This target produces a static library only. Link one Rust static library in a
firmware image. The `no_std` build has no unwinding; its panic handler loops.
Regenerate the header with `python3 -I tools/gen_capi.py`; do not edit it by hand.

### Names, arguments and units

`rm_conjunction_<function>` uses f64; append `_f32` for f32. Arguments follow the
Rust function's order, with each input struct passed by `const` pointer. Each
computing function then takes a writable `out` pointer and, last, an optional
`rm_conjunction_error_detail *detail`. Its return type is `int32_t` status.
The three fixed functions described below have no `out` or `detail` argument.

Choose one length unit `L` and one time unit `t` for the whole call. Positions,
radii and semimajor axes use `L`, velocities use `L/t`, and covariance entries
use `L²`. Angles use radians. Probabilities, scale factors and unit axes are
dimensionless. Normal interval inputs are dimensionless coordinates measured in
standard deviations of a standard normal.

In the table, names omit `rm_conjunction_`. The arguments column lists inputs;
append `out, detail` to every row. Scalar inputs are `double` (or `float` for
`_f32`); struct inputs are pointers to the types in the next table. The result
column gives the type pointed to by `out`.

| Function | C input arguments | Result | Result units |
|---|---|---|---|
| `closest_approach` | `s1, s2` (state) | approach | `t`, `L`, `L/t` |
| `encounter_frame` | `s1, s2` (state) | frame | dimensionless |
| `rtn_frame` | `s` (state) | frame | dimensionless |
| `cov_rtn_to_inertial` | `s` (state), `c` (cov3) | cov3 in inertial axes | `L²` |
| `cov_inertial_to_rtn` | `s` (state), `c` (cov3) | cov3 in RTN axes | `L²` |
| `encounter_plane` | `s1, s2` (state), `c1, c2` (cov3) | encounter | offsets `L`, covariance `L²` |
| `principal_2d` | `sxx, sxy, syy` (`L²`) | principal2 | variances `L²`, angle radians |
| `mahalanobis_2d` | `e` (encounter) | scalar distance in standard deviations | dimensionless |
| `pc_small_radius` | `e` (encounter), `r` (`L`) | scalar probability | dimensionless |
| `normal_interval` | `lo, hi` | scalar probability | dimensionless |
| `normal_centred` | `centre, half` | scalar probability | dimensionless |
| `pc_foster` | `e` (encounter), `r` (`L`) | scalar probability | dimensionless |
| `pc_chan` | `e` (encounter), `r` (`L`) | scalar probability | dimensionless |
| `pc_equal_area_square` | `e` (encounter), `r` (`L`) | scalar probability | dimensionless |
| `pc_max_small_radius` | `e` (encounter), `r` (`L`) | pc_max | dimensionless |
| `apsis_gap` | `a1` (`L`), `e1`, `a2` (`L`), `e2` | scalar signed gap | `L` |
| `encounter_duration` | `miss` (`L`), `speed` (`L/t`), `d` (`L`) | scalar duration | `t` |
| `pc_orientation_bounds` | `e` (encounter), `r` (`L`) | pair, smallest then largest | dimensionless |
| `pc_max_major_axis` | `e` (encounter), `r` (`L`) | pc_max | dimensionless |
| `pc_max_orientation_scale` | `e` (encounter), `r` (`L`) | pc_max | dimensionless |
| `pc_small_radius_scaled` | `e` (encounter), `r` (`L`), `k` | scalar probability | dimensionless |
| `pc_dilution_scales` | `e` (encounter), `r` (`L`), `threshold` | pair, lower then upper scale | dimensionless |
| `normal_upper_tail` | `x` | scalar probability | dimensionless |
| `normal_upper_quantile` | `q` | scalar quantile | dimensionless |
| `normal_quantile` | `p` | scalar quantile | dimensionless |
| `ellipsoid_entry_exit` | `dr` (`L`), `dv` (`L/t`), `axes` (`L`) (vec3) | pair, entry then exit | `t` |
| `ellipsoid_duration` | `dr` (`L`), `dv` (`L/t`), `axes` (`L`) (vec3) | scalar duration | `t` |
| `encounter_plane_rtn` | `s1, s2` (state), `c1_rtn, c2_rtn` (cov3 in RTN axes) | encounter | offsets `L`, covariance `L²` |
| `relative_state_rtn` | `s1, s2` (state) | state on RTN axes of `s1` | `L`, `L/t` |
| `miss_vector_rtn` | `s1, s2` (state) | vec3 on RTN axes of `s1` | `L` |

Eccentricities `e1, e2` are dimensionless. The Mahalanobis result is the distance,
not its square. Chan and the equal-area square retain the Rust model approximations.

Every numeric struct below has both the listed f64 name and an `_f32` name;
replace all `double` fields with `float` for the latter. Fields are in declaration
order, with C layout. The error detail struct is shared by both precisions.

| C type | Fields in order | Meaning |
|---|---|---|
| `rm_conjunction_state` | `double r[3], v[3]` | position `L`, velocity `L/t` |
| `rm_conjunction_cov3` | `double xx, xy, xz, yy, yz, zz` | symmetric position covariance, `L²` |
| `rm_conjunction_approach` | `double t, miss, speed` | time, separation, relative speed |
| `rm_conjunction_frame` | `double x[3], y[3], z[3]` | orthonormal axes |
| `rm_conjunction_encounter` | `double xm, zm, sxx, sxz, szz` | plane offsets and covariance |
| `rm_conjunction_principal2` | `double var_major, var_minor, angle` | principal variances and major-axis angle |
| `rm_conjunction_pc_max` | `double pc, k` | maximum small-radius Pc and standard-deviation scale |
| `rm_conjunction_pair` | `double lo, hi` | ordered pair of values |
| `rm_conjunction_vec3` | `double x, y, z` | vector of three values |

`encounter_frame` puts `y` along relative velocity, `z` along the cross product
of relative position with `y`, and `x` along the miss vector. The Rust core defines
the fallback axes for zero miss. `encounter_plane` uses its `x,z` plane and combines
the two position covariances.

`rtn_frame` returns radial `x`, normal `z` along position cross velocity, and
transverse `y = z cross x`. Its rows project inertial vectors into RTN components.
`cov_inertial_to_rtn` rotates an inertial covariance into these axes;
`cov_rtn_to_inertial` performs the inverse rotation for the same inertial state.
Zero position or zero angular momentum gives `no_value`.

### Status codes and pointer rules

Success is 0. An error with a known C argument position has code
`kind + 256 * (position + 1)`. Position is zero-based in the full C parameter list;
inputs, lengths (if present), and outputs count. A kind alone identifies no
argument. The low byte, `code & 255`, is the kind.

| Kind | Header constant suffix (`RM_CONJUNCTION_`) | Name |
|---|---|---|
| 0 | `OK` | `ok` |
| 1 | `INVALID_INPUT` | `invalid_input` |
| 2 | `NO_VALUE` | `no_value` |
| 3 | `NO_CONVERGENCE` | `no_convergence` |
| 4 | `NULL_POINTER` | `null_pointer` |
| 5 | `PANIC` | `panic` |
| 6 | `UNKNOWN_ERROR` | `unknown_error` |

For example, `rm_conjunction_pc_foster(&e, 0, &out, &detail)` rejects `r` at
position 1: its code is `1 + 256 * 2 = 513`. The kind is 1 and the position is
`code / 256 - 1 = 1`; `detail.field` is `r`.

A bad state or covariance component has the position of its pointer argument.
A bad encounter field has the position of `e`, while `detail.field` retains the
core name, such as `sxx`. For `principal_2d`, `sxx` and `sxy` are separate C
arguments and have their own positions.

The fixed functions are:

- `int32_t rm_conjunction_error_kind(int32_t code)`: extracts the low byte.
- `const char *rm_conjunction_error_kind_name(int32_t code)`: takes the full code
  and returns its kind name; an unrecognized kind returns `unknown`.
- `const char *rm_conjunction_version(void)`: returns the package version.

Returned strings are static, NUL-terminated and must not be freed. Core error
texts reach the caller only in its own detail struct; the library keeps no state.
A status code stays correct when a task moves to another thread.

Null input and output pointers give `null_pointer`, even for an array of length
zero. Only `detail` may be null. Null checks precede input reads and core checks.
Non-null inputs must be readable and aligned; outputs must be writable and
aligned. Objects must remain live and free of concurrent writes during the call.
The result at `out` is written only on success and remains unchanged on error.
With `std`, a caught panic gives kind 5 (`panic`), with no argument position.
The `no_std` panic behavior is described under Build and link.

### Caller-owned error details

Pass `NULL` to omit details, or pass a writable, aligned
`rm_conjunction_error_detail`. Use one struct for each call in progress, and do
not overlap it with any other argument. No error state is stored between calls.
The whole struct is written on success or failure; on success every field is zero.
The layout is 208 bytes, with these byte offsets:

| Offset | Declaration | Meaning |
|---|---|---|
| 0 | `int32_t code` | full status returned by the call |
| 4 | `uint32_t set` | validity bits for numeric details |
| 8 | `uint64_t expected` | expected integer |
| 16 | `uint64_t found` | found integer |
| 24 | `uint64_t index` | index |
| 32 | `double expected_value` | expected floating value |
| 40 | `double found_value` | found floating value |
| 48 | `char field[32]` | core input name, or empty if unavailable |
| 80 | `char reason[128]` | core reason, or empty if unavailable |

Numeric fields are zero unless the corresponding `set` bit is set:

| Macro | Bit value | Field |
|---|---|---|
| `RM_CONJUNCTION_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_CONJUNCTION_DETAIL_FOUND` | 2 | `found` |
| `RM_CONJUNCTION_DETAIL_INDEX` | 4 | `index` |
| `RM_CONJUNCTION_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_CONJUNCTION_DETAIL_FOUND_VALUE` | 16 | `found_value` |

No core error of this crate has a number today, so `set` is currently always 0.
`field` and `reason` are NUL-terminated UTF-8; truncation preserves complete
characters. `reason` carries the core error's explanation. A null pointer uses
the C argument name in `field` and `the pointer is null` in `reason`. A caught
panic has an empty `field` and reason `the library had an internal error`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
