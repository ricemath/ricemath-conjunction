# C library

`capi/` is a thin C layer over the Rust crate. Its 17 computing functions return
exactly the bits of the corresponding Rust result, in f64 (`double`) or f32
(`float`). The library is not published. The generated header is
[`capi/include/ricemath_conjunction.h`](../capi/include/ricemath_conjunction.h).
No calculation method is changed at the boundary; see the [Rust guide](guide/index.md)
for methods and input requirements.

## Build and link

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

## Names, arguments and units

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

## Status codes and pointer rules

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

## Caller-owned error details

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

## Example

[`capi/examples/example.c`](../capi/examples/example.c) uses km and seconds,
unit position covariances, and both precisions. It checks successful statuses,
then prints the radius error with its caller-owned field name. Build and run it
with the static or shared link command above, replacing `prog.c` with
`capi/examples/example.c`. The gate compares both programs with this output:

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
