# ricemath-conjunction, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#vb)

Two objects fly in space. Will they hit each other? This library helps you answer that question.
Satellites, rocket stages and pieces of debris move very fast.
A close pass of two of them is a "conjunction".
You give the library the position, the speed and the size of the uncertainty of each object.
The library tells you how close they come, when they come closest, and how likely a hit is.
Satellite operators and flight safety engineers use it to decide if a satellite must move away.
For example, two satellites pass 200 metres apart, and each position is only known to within 100 metres.
The library can tell you that the chance of a hit is small, for example 1 in 10 000. You then decide if that is too high.

## Install

This package is not in a package registry, and it is not on Octave Forge or MATLAB File Exchange.
You build it from a checkout of the repository.

- **Octave 8 or later:** build the MEX file, then install the package with `pkg`.
- **MATLAB:** build the MEX file with `mex`. You need a C compiler that MATLAB supports.
- **Platforms:** the checked build runs on Linux. For other systems, change the library names in the `mex` call.
- You need `mkoctfile` (Octave only), a C compiler, Python 3 and the Rust tool chain, because the MEX file links the Rust library.

The import line: the functions are in the namespace `ricemath.conjunction`. Add the folders to the path, then call them.

Requires Octave 8+, `mkoctfile`, C, Python 3 and offline Rust dependencies. From the root, follow `tools/gate.sh`:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-conjunction-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_conjunction_mex.mex
```

```octave
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
run('matlab/examples/example.m');
addpath('matlab/pkg');
archive = build_pkg(fullfile(tempdir(), 'conjunction-package'), ...
                    fullfile(pwd(), 'target/matlab/ricemath_conjunction_mex.mex'));
pkg('install', '-local', archive);
rmpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
       fullfile(pwd(), 'target/matlab'));
clear ricemath_conjunction_mex;
pkg('load', 'ricemath-conjunction');
ricemath.conjunction.version()
```

`build_pkg(out_dir, mex_file)` returns the absolute archive path `ricemath-conjunction-0.1.1.tar.gz`. Use an output directory outside the checkout (also through symlinks); `onCleanup` removes staging. Contents: wrappers, namespace, MEX, DESCRIPTION, INDEX from `gen_mex.py --list`, both licences and combined COPYING. Rebuild for each Octave ABI, operating system and architecture; no package dependencies. Nothing is published. Set `pkg('prefix', prefix, arch_prefix)` and `pkg('local_list', list_file)` before installing privately.

### Build with MATLAB

Build the Rust static library first. On Linux, from MATLAB at the repository root with a configured C compiler:

```matlab
mex('-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'CFLAGS=$CFLAGS -std=c99', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_conjunction_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_conjunction_mex');
```

Add the same paths as for Octave, then run the example. Adjust library names and link libraries for the target platform. MATLAB needs its own `mexext` binary. No MATLAB licence is available to the gate; MATLAB execution and `checkcode` are owner steps (D54).

## Quick start

The first program gets results. Its last lines show an error with the two-output call.
The program is the file [example.m](https://github.com/ricemath/ricemath-conjunction/blob/main/matlab/examples/example.m).
It uses km and seconds, and covariance in km squared.

```matlab
% EXAMPLE Conjunction calls with km, seconds, and covariance in km squared.
% Copyright (c) 2026 Kevin J. Rice
s1 = [7000; 0; 0; 0; 7.5; 0];
s2 = [7000.2; 0.5; 0.1; 0; -7.4; 0.3];
approach = ricemath.conjunction.closest_approach(s1, s2);
fprintf('closest_approach: %.12g %.12g %.12g\n', ...
        approach.t, approach.miss, approach.speed);
e = [1; 0; 2; 0; 2];
pc = ricemath.conjunction.pc_foster(e, 0.5);
fprintf('pc_foster: %.12g\n', pc);
maximum = ricemath.conjunction.pc_max_small_radius(e, 0.5);
fprintf('pc_max_small_radius: %.12g %.12g\n', maximum.pc, maximum.k);
mass = ricemath.conjunction.normal_centred(single(0), single(1));
fprintf('normal_centred single: %.12g\n', mass);
gap = ricemath.conjunction.apsis_gap(7000, 0.01, 8000, 0.02);
fprintf('apsis_gap: %.12g\n', gap);
[result, err] = ricemath.conjunction.pc_foster(e, 0);
assert(isempty(result));
fprintf('error: %.12g %s %s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
closest_approach: 0.033408374606 0.228275842837 14.9030198282
pc_foster: 0.0475508946981
pc_max_small_radius: 0.0919698602929 0.5
normal_centred single: 0.682689487934
apsis_gap: 770
error: 513 invalid_input r
```

The second program catches an error with `try` and `catch`:

```matlab
e = [1; 0; 2; 0; 2];
try
    ricemath.conjunction.pc_foster(e, 0);
catch err
    disp(err.identifier);
end
```

It prints the identifier `ricemath:conjunction:invalid_input`, because the radius is 0.

## Functions

Every call takes full real `double` or `single` arrays. L is your length unit and t is your time unit. Use the same units in all inputs.
Angles are in radians. A probability or a scale has no unit.
A name in the table links to its section.

| Function | Call | What it does |
| --- | --- | --- |
| [apsis_gap](#apsis_gap) | `ricemath.conjunction.apsis_gap(a1, e1, a2, e2)` | Tells you if the orbits of two objects can be at the same height at all. |
| [closest_approach](#closest_approach) | `ricemath.conjunction.closest_approach(s1, s2)` | Tells you when two objects come closest and how close they get. |
| [cov_inertial_to_rtn](#cov_inertial_to_rtn) | `ricemath.conjunction.cov_inertial_to_rtn(s, c)` | Turns an uncertainty table from inertial axes into the radial, transverse and normal (RTN) axes of one object. |
| [cov_rtn_to_inertial](#cov_rtn_to_inertial) | `ricemath.conjunction.cov_rtn_to_inertial(s, c)` | Turns an uncertainty table from the radial, transverse and normal (RTN) axes of one object into inertial axes. |
| [ellipsoid_duration](#ellipsoid_duration) | `ricemath.conjunction.ellipsoid_duration(dr, dv, axes)` | Tells you how long a straight path stays inside an ellipsoid around an object. |
| [ellipsoid_entry_exit](#ellipsoid_entry_exit) | `ricemath.conjunction.ellipsoid_entry_exit(dr, dv, axes)` | Gives the times when a straight path enters and leaves an ellipsoid around an object. |
| [encounter_duration](#encounter_duration) | `ricemath.conjunction.encounter_duration(miss, speed, d)` | Tells you how long two objects stay inside a screening sphere around one of them. |
| [encounter_frame](#encounter_frame) | `ricemath.conjunction.encounter_frame(s1, s2)` | Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. |
| [encounter_plane](#encounter_plane) | `ricemath.conjunction.encounter_plane(s1, s2, c1, c2)` | Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. |
| [encounter_plane_rtn](#encounter_plane_rtn) | `ricemath.conjunction.encounter_plane_rtn(s1, s2, c1_rtn, c2_rtn)` | Like `encounter_plane`, but each uncertainty table is given in the RTN axes of its own object. |
| [mahalanobis_2d](#mahalanobis_2d) | `ricemath.conjunction.mahalanobis_2d(e)` | Tells you how far the miss point is from the centre, counted in units of the uncertainty. |
| [mahalanobis_3d](#mahalanobis_3d) | `ricemath.conjunction.mahalanobis_3d(r1, r2, c1, c2)` | Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. |
| [mahalanobis_3d_combined](#mahalanobis_3d_combined) | `ricemath.conjunction.mahalanobis_3d_combined(r, c)` | Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. |
| [mahalanobis_3d_tail](#mahalanobis_3d_tail) | `ricemath.conjunction.mahalanobis_3d_tail(d)` | Tells you the chance that a normal error in three dimensions is at least `d` standard deviations long. |
| [miss_vector_rtn](#miss_vector_rtn) | `ricemath.conjunction.miss_vector_rtn(s1, s2)` | Gives the miss vector at the time of the states, on the radial, transverse and normal (RTN) axes of the first object. |
| [normal_centred](#normal_centred) | `ricemath.conjunction.normal_centred(centre, half)` | Tells you how much of a bell curve lies within a given distance of a centre. |
| [normal_interval](#normal_interval) | `ricemath.conjunction.normal_interval(lo, hi)` | Tells you how much of a bell curve lies between two values. |
| [normal_quantile](#normal_quantile) | `ricemath.conjunction.normal_quantile(p)` | Gives the number of standard deviations below which a normal value falls with probability `p`. |
| [normal_upper_quantile](#normal_upper_quantile) | `ricemath.conjunction.normal_upper_quantile(q)` | Gives the number of standard deviations above which a normal value falls with probability `q`. |
| [normal_upper_tail](#normal_upper_tail) | `ricemath.conjunction.normal_upper_tail(x)` | Gives the probability that a normal value is more than `x` standard deviations above the mean. |
| [pc_chan](#pc_chan) | `ricemath.conjunction.pc_chan(e, r)` | Gives the chance of a hit with a series. |
| [pc_dilution_scales](#pc_dilution_scales) | `ricemath.conjunction.pc_dilution_scales(e, r, threshold)` | Gives the two scale factors of the uncertainty at which the collision probability equals a chosen threshold. |
| [pc_equal_area_square](#pc_equal_area_square) | `ricemath.conjunction.pc_equal_area_square(e, r)` | Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. |
| [pc_foster](#pc_foster) | `ricemath.conjunction.pc_foster(e, r)` | Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. |
| [pc_max_major_axis](#pc_max_major_axis) | `ricemath.conjunction.pc_max_major_axis(e, r)` | Gives the largest collision probability when the uncertainty grows along its longest axis. |
| [pc_max_orientation_scale](#pc_max_orientation_scale) | `ricemath.conjunction.pc_max_orientation_scale(e, r)` | Gives the largest collision probability over the turn of the uncertainty and its scale. |
| [pc_max_small_radius](#pc_max_small_radius) | `ricemath.conjunction.pc_max_small_radius(e, r)` | Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. |
| [pc_orientation_bounds](#pc_orientation_bounds) | `ricemath.conjunction.pc_orientation_bounds(e, r)` | Gives the lowest and the highest collision probability when the uncertainty is turned to any direction. |
| [pc_small_radius](#pc_small_radius) | `ricemath.conjunction.pc_small_radius(e, r)` | Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. |
| [pc_small_radius_scaled](#pc_small_radius_scaled) | `ricemath.conjunction.pc_small_radius_scaled(e, r, k)` | Gives the small-radius collision probability when the uncertainty is multiplied by a scale factor. |
| [principal_2d](#principal_2d) | `ricemath.conjunction.principal_2d(sxx, sxy, syy)` | Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. |
| [relative_state_rtn](#relative_state_rtn) | `ricemath.conjunction.relative_state_rtn(s1, s2)` | Gives the position and the velocity of the second object, as seen from the first object, on the radial, transverse and normal (RTN) axes of the first object. |
| [rtn_frame](#rtn_frame) | `ricemath.conjunction.rtn_frame(s)` | Gives the radial, transverse and normal axes of an object. |

A batch uses one column for each case, for example a `6 x N` array of states. A result is then an array or a struct of arrays.
The call `ricemath.conjunction.version()` returns the version text.

### apsis_gap

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

**Call:** `result = ricemath.conjunction.apsis_gap(a1, e1, a2, e2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a1` | `double` or `single`, scalar | `L` | Semi-major axis of orbit 1. | Finite. Above 0. |
| `e1` | `double` or `single`, scalar | none | Eccentricity of orbit 1. | At least 0 and below 1. |
| `a2` | `double` or `single`, scalar | `L` | Semi-major axis of orbit 2. | Finite. Above 0. |
| `e2` | `double` or `single`, scalar | none | Eccentricity of orbit 2. | At least 0 and below 1. |

**Result:** Radial gap between the two orbit shells, in `L`. A positive value means the shells do not overlap.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
result = ricemath.conjunction.apsis_gap(7000, 0.01, 8000, 0.02);
fprintf('%.12g\n', result);
```

```text
770
```

**Method:** It subtracts the lowest of the two highest points from the highest of the two lowest points of the orbits.

### closest_approach

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

**Call:** `result = ricemath.conjunction.closest_approach(s1, s2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s2`. |
| `s2` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s1`. The velocity differs from the velocity of `s1`. |

**Result:** `t` (time of closest approach in `t`; negative if the objects already move apart), `miss` (smallest distance in `L`), `speed` (relative speed in `L/t`).

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
s1 = [7000; 0; 0; 0; 7.5; 0];
s2 = [7000.2; 0.5; 0.1; 0; -7.4; 0.3];
result = ricemath.conjunction.closest_approach(s1, s2);
fprintf('t: %s\n', strtrim(sprintf('%.12g ', result.t)));
fprintf('miss: %s\n', strtrim(sprintf('%.12g ', result.miss)));
fprintf('speed: %s\n', strtrim(sprintf('%.12g ', result.speed)));
```

```text
t: 0.033408374606
miss: 0.228275842837
speed: 14.9030198282
```

**Method:** It treats both objects as moving on straight lines and finds the time where the distance between them is smallest.

### cov_inertial_to_rtn

**In plain words:** Turns an uncertainty table from inertial axes into the radial, transverse and normal (RTN) axes of one object. Use it when you want to see the uncertainty along the orbit.

**Call:** `result = ricemath.conjunction.cov_inertial_to_rtn(s, c)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. For a frame, the position and the angular momentum are not zero. |
| `c` | `double` or `single`, 6 x 1 array | `L^2` | Covariance `[xx; xy; xz; yy; yz; zz]`. | Finite. Variances at least 0. |

**Result:** The six covariance entries `xx, xy, xz, yy, yz, zz` in `L^2`, on the RTN axes.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
s = [7000; 0; 0; 0; 7.5; 0];
c = [0.04; 0; 0; 0.09; 0; 0.01];
result = ricemath.conjunction.cov_inertial_to_rtn(s, c);
fprintf('xx: %s\n', strtrim(sprintf('%.12g ', result.xx)));
fprintf('xy: %s\n', strtrim(sprintf('%.12g ', result.xy)));
fprintf('xz: %s\n', strtrim(sprintf('%.12g ', result.xz)));
fprintf('yy: %s\n', strtrim(sprintf('%.12g ', result.yy)));
fprintf('yz: %s\n', strtrim(sprintf('%.12g ', result.yz)));
fprintf('zz: %s\n', strtrim(sprintf('%.12g ', result.zz)));
```

```text
xx: 0.04
xy: 0
xz: 0
yy: 0.09
yz: 0
zz: 0.01
```

**Method:** It rotates the covariance with the RTN axes that the state defines.

### cov_rtn_to_inertial

**In plain words:** Turns an uncertainty table from the radial, transverse and normal (RTN) axes of one object into inertial axes. Use it when another tool gives the uncertainty in RTN axes.

**Call:** `result = ricemath.conjunction.cov_rtn_to_inertial(s, c)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. For a frame, the position and the angular momentum are not zero. |
| `c` | `double` or `single`, 6 x 1 array | `L^2` | Covariance `[xx; xy; xz; yy; yz; zz]`. | Finite. Variances at least 0. |

**Result:** The six covariance entries `xx, xy, xz, yy, yz, zz` in `L^2`, on the inertial axes.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
s = [7000; 0; 0; 0; 7.5; 0];
c = [0.04; 0; 0; 0.09; 0; 0.01];
result = ricemath.conjunction.cov_rtn_to_inertial(s, c);
fprintf('xx: %s\n', strtrim(sprintf('%.12g ', result.xx)));
fprintf('xy: %s\n', strtrim(sprintf('%.12g ', result.xy)));
fprintf('xz: %s\n', strtrim(sprintf('%.12g ', result.xz)));
fprintf('yy: %s\n', strtrim(sprintf('%.12g ', result.yy)));
fprintf('yz: %s\n', strtrim(sprintf('%.12g ', result.yz)));
fprintf('zz: %s\n', strtrim(sprintf('%.12g ', result.zz)));
```

```text
xx: 0.04
xy: 0
xz: 0
yy: 0.09
yz: 0
zz: 0.01
```

**Method:** It rotates the covariance with the transpose of the RTN axes that the state defines.

### ellipsoid_duration

**In plain words:** Tells you how long a straight path stays inside an ellipsoid around an object. Use it to find the time of an encounter with an uncertainty shape.

**Call:** `result = ricemath.conjunction.ellipsoid_duration(dr, dv, axes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dr` | `double` or `single`, 3 x 1 array | `L` | Relative position `[x; y; z]`. | Finite. |
| `dv` | `double` or `single`, 3 x 1 array | `L/t` | Relative velocity `[x; y; z]`. | Finite. Not zero. |
| `axes` | `double` or `single`, 3 x 1 array | `L` | Semi-axes of the ellipsoid. | Finite. Each above 0. |

**Result:** Time inside the ellipsoid, in `t`. It is zero for a miss or a touch.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
dr = [-10; 0; 0];
dv = [1; 0; 0];
axes = [2; 3; 4];
result = ricemath.conjunction.ellipsoid_duration(dr, dv, axes);
fprintf('%.12g\n', result);
```

```text
4
```

**Method:** It takes the difference of the two times where the straight path meets the ellipsoid surface.

### ellipsoid_entry_exit

**In plain words:** Gives the times when a straight path enters and leaves an ellipsoid around an object. Use it to know when an encounter starts and ends.

**Call:** `result = ricemath.conjunction.ellipsoid_entry_exit(dr, dv, axes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dr` | `double` or `single`, 3 x 1 array | `L` | Relative position `[x; y; z]`. | Finite. |
| `dv` | `double` or `single`, 3 x 1 array | `L/t` | Relative velocity `[x; y; z]`. | Finite. Not zero. |
| `axes` | `double` or `single`, 3 x 1 array | `L` | Semi-axes of the ellipsoid. | Finite. Each above 0. |

**Result:** `lo` (entry time) and `hi` (exit time), in `t`. A time can be negative.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
dr = [-10; 0; 0];
dv = [1; 0; 0];
axes = [2; 3; 4];
result = ricemath.conjunction.ellipsoid_entry_exit(dr, dv, axes);
fprintf('lo: %s\n', strtrim(sprintf('%.12g ', result.lo)));
fprintf('hi: %s\n', strtrim(sprintf('%.12g ', result.hi)));
```

```text
lo: 8
hi: 12
```

**Method:** It solves the quadratic equation of a line and an ellipsoid with the given semi-axes.

### encounter_duration

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

**Call:** `result = ricemath.conjunction.encounter_duration(miss, speed, d)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `miss` | `double` or `single`, scalar | `L` | Miss distance. | Finite. At least 0. |
| `speed` | `double` or `single`, scalar | `L/t` | Relative speed. | Finite. Above 0. |
| `d` | `double` or `single`, scalar | `L` | Radius of the sphere. | Finite. Above 0. |

**Result:** Time inside the sphere, in `t`. It is zero for a touch or a miss.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
result = ricemath.conjunction.encounter_duration(3, 2, 5);
fprintf('%.12g\n', result);
```

```text
4
```

**Method:** It finds the length of the chord of the sphere on a straight path and divides it by the speed.

### encounter_frame

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

**Call:** `result = ricemath.conjunction.encounter_frame(s1, s2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s2`. |
| `s2` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s1`. The velocity differs from the velocity of `s1`. |

**Result:** `x`, `y`, `z`: three unit vectors, each with three components. `x` is along the miss vector, `y` along the relative velocity and `z` is `x` cross `y`.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
s1 = [7000; 0; 0; 0; 7.5; 0];
s2 = [7000.2; 0.5; 0.1; 0; -7.4; 0.3];
result = ricemath.conjunction.encounter_frame(s1, s2);
fprintf('x: %s\n', strtrim(sprintf('%.12g ', result.x)));
fprintf('y: %s\n', strtrim(sprintf('%.12g ', result.y)));
fprintf('z: %s\n', strtrim(sprintf('%.12g ', result.z)));
```

```text
x: 0.876133004324 0.00970412962917 0.481971771582
y: 0 -0.999797368034 0.0201301483497
z: 0.482069454264 -0.0176366873511 -0.875955471771
```

**Method:** It builds the axes from the relative velocity and the relative position at the closest time.

### encounter_plane

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

**Call:** `result = ricemath.conjunction.encounter_plane(s1, s2, c1, c2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s2`. |
| `s2` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s1`. The velocity differs from the velocity of `s1`. |
| `c1` | `double` or `single`, 6 x 1 array | `L^2` | Covariance `[xx; xy; xz; yy; yz; zz]`. | Finite. Variances at least 0. Inertial axes. |
| `c2` | `double` or `single`, 6 x 1 array | `L^2` | Covariance `[xx; xy; xz; yy; yz; zz]`. | Finite. Variances at least 0. Inertial axes. |

**Result:** `xm`, `zm` (miss point in the encounter plane, in `L`) and `sxx`, `sxz`, `szz` (covariance in the plane, in `L^2`).

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
s1 = [7000; 0; 0; 0; 7.5; 0];
s2 = [7000.2; 0.5; 0.1; 0; -7.4; 0.3];
c1 = [0.04; 0; 0; 0.09; 0; 0.01];
c2 = [0.01; 0; 0; 0.04; 0; 0.01];
result = ricemath.conjunction.encounter_plane(s1, s2, c1, c2);
fprintf('xm: %s\n', strtrim(sprintf('%.12g ', result.xm)));
fprintf('zm: %s\n', strtrim(sprintf('%.12g ', result.zm)));
fprintf('sxx: %s\n', strtrim(sprintf('%.12g ', result.sxx)));
fprintf('sxz: %s\n', strtrim(sprintf('%.12g ', result.sxz)));
fprintf('szz: %s\n', strtrim(sprintf('%.12g ', result.szz)));
```

```text
xm: 0.228275842837
zm: 0
sxx: 0.0430386299525
sxz: 0.0126518824207
szz: 0.0270059445635
```

**Method:** It adds the two covariances, projects them on the encounter plane, and reads the miss point in the axes of the encounter frame.

### encounter_plane_rtn

**In plain words:** Like `encounter_plane`, but each uncertainty table is given in the RTN axes of its own object. Use it when your tracking data come in RTN axes.

**Call:** `result = ricemath.conjunction.encounter_plane_rtn(s1, s2, c1_rtn, c2_rtn)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s2`. |
| `s2` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s1`. The velocity differs from the velocity of `s1`. |
| `c1_rtn` | `double` or `single`, 6 x 1 array | `L^2` | Covariance `[xx; xy; xz; yy; yz; zz]`. | Finite. Variances at least 0. RTN axes of object 1. |
| `c2_rtn` | `double` or `single`, 6 x 1 array | `L^2` | Covariance `[xx; xy; xz; yy; yz; zz]`. | Finite. Variances at least 0. RTN axes of object 2. |

**Result:** `xm`, `zm` (miss point in the encounter plane, in `L`) and `sxx`, `sxz`, `szz` (covariance in the plane, in `L^2`).

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
s1 = [7000; 0; 0; 0; 7.5; 0];
s2 = [7000.2; 0.5; 0.1; 0; -7.4; 0.3];
c1_rtn = [0.04; 0; 0; 0.09; 0; 0.01];
c2_rtn = [0.01; 0; 0; 0.04; 0; 0.01];
result = ricemath.conjunction.encounter_plane_rtn(s1, s2, c1_rtn, c2_rtn);
fprintf('xm: %s\n', strtrim(sprintf('%.12g ', result.xm)));
fprintf('zm: %s\n', strtrim(sprintf('%.12g ', result.zm)));
fprintf('sxx: %s\n', strtrim(sprintf('%.12g ', result.sxx)));
fprintf('sxz: %s\n', strtrim(sprintf('%.12g ', result.sxz)));
fprintf('szz: %s\n', strtrim(sprintf('%.12g ', result.szz)));
```

```text
xm: 0.228275842837
zm: 0
sxx: 0.043038738746
sxz: 0.0126517282601
szz: 0.0270061462109
```

**Method:** It turns each covariance to inertial axes, then projects the sum on the encounter plane.

### mahalanobis_2d

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

**Call:** `result = ricemath.conjunction.mahalanobis_2d(e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` or `single`, 5 x 1 array | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |

**Result:** The miss distance in standard deviations (not squared). It has no unit.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
e = [1; 0; 2; 0; 2];
result = ricemath.conjunction.mahalanobis_2d(e);
fprintf('%.12g\n', result);
```

```text
0.707106781187
```

**Method:** It computes the square root of the miss vector times the inverse covariance times the miss vector.

### miss_vector_rtn

**In plain words:** Gives the miss vector at the time of the states, on the radial, transverse and normal (RTN) axes of the first object. Use it to see on which side the second object passes.

**Call:** `result = ricemath.conjunction.miss_vector_rtn(s1, s2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s2`. |
| `s2` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s1`. The velocity differs from the velocity of `s1`. |

**Result:** `x`, `y`, `z`: the three components of the miss vector, in `L`.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
s1 = [7000; 0; 0; 0; 7.5; 0];
s2 = [7000.2; 0.5; 0.1; 0; -7.4; 0.3];
result = ricemath.conjunction.miss_vector_rtn(s1, s2);
fprintf('x: %s\n', strtrim(sprintf('%.12g ', result.x)));
fprintf('y: %s\n', strtrim(sprintf('%.12g ', result.y)));
fprintf('z: %s\n', strtrim(sprintf('%.12g ', result.z)));
```

```text
x: 0.2
y: 0.0022152183701
z: 0.110022512382
```

**Method:** It subtracts the positions and rotates the difference into the RTN axes of object 1.

### normal_centred

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

**Call:** `result = ricemath.conjunction.normal_centred(centre, half)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `centre` | `double` or `single`, scalar | standard deviations | Centre of the interval. | Finite. |
| `half` | `double` or `single`, scalar | standard deviations | Half width of the interval. | Finite. At least 0. |

**Result:** Probability that a standard normal value lies within `half` of `centre`. It has no unit.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
result = ricemath.conjunction.normal_centred(0, 1);
fprintf('%.12g\n', result);
```

```text
0.682689492137
```

**Method:** It uses the error function in a stable form with the centre and the half width, so it forms no two near-equal bounds.

### normal_interval

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

**Call:** `result = ricemath.conjunction.normal_interval(lo, hi)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lo` | `double` or `single`, scalar | standard deviations | Lower bound. | Not NaN. `hi` not below `lo`. Infinity is allowed. |
| `hi` | `double` or `single`, scalar | standard deviations | Upper bound. | Not NaN. Not below `lo`. Infinity is allowed. |

**Result:** Probability that a standard normal value lies between `lo` and `hi`. It has no unit.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
result = ricemath.conjunction.normal_interval(-1, 1);
fprintf('%.12g\n', result);
```

```text
0.682689492137
```

**Method:** It uses the error function in a stable form, so tails and short intervals keep their digits.

### normal_quantile

**In plain words:** Gives the number of standard deviations below which a normal value falls with probability `p`. Use it to turn a probability into a threshold.

**Call:** `result = ricemath.conjunction.normal_quantile(p)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` or `single`, scalar | none | Cumulative probability. | Above 0 and below 1. |

**Result:** The quantile, in standard deviations.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
result = ricemath.conjunction.normal_quantile(0.975);
fprintf('%.12g\n', result);
```

```text
1.95996398454
```

**Method:** It inverts the standard normal cumulative distribution.

### normal_upper_quantile

**In plain words:** Gives the number of standard deviations above which a normal value falls with probability `q`. Use it to turn a small tail probability into a threshold.

**Call:** `result = ricemath.conjunction.normal_upper_quantile(q)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `double` or `single`, scalar | none | Upper-tail probability. | Above 0 and below 1. |

**Result:** The upper-tail quantile, in standard deviations.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
result = ricemath.conjunction.normal_upper_quantile(0.025);
fprintf('%.12g\n', result);
```

```text
1.95996398454
```

**Method:** It inverts the upper tail of the standard normal distribution.

### normal_upper_tail

**In plain words:** Gives the probability that a normal value is more than `x` standard deviations above the mean. Use it for small tail probabilities.

**Call:** `result = ricemath.conjunction.normal_upper_tail(x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `double` or `single`, scalar | standard deviations | Threshold. | Not NaN. Infinity is allowed. |

**Result:** The tail probability. It has no unit.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
result = ricemath.conjunction.normal_upper_tail(1.5);
fprintf('%.12g\n', result);
```

```text
0.0668072012689
```

**Method:** It evaluates the upper tail of the standard normal distribution with the complementary error function.

### pc_chan

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

**Call:** `result = ricemath.conjunction.pc_chan(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` or `single`, 5 x 1 array | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | `double` or `single`, scalar | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** The probability of collision. It has no unit.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
e = [1; 0; 2; 0; 2];
result = ricemath.conjunction.pc_chan(e, 0.5);
fprintf('%.12g\n', result);
```

```text
0.0475508946981
```

**Method:** It replaces the disk by a disk of equal area in a round uncertainty and sums a series for the result.

### pc_dilution_scales

**In plain words:** Gives the two scale factors of the uncertainty at which the collision probability equals a chosen threshold. Use it to see how much the uncertainty must change before the risk crosses the threshold.

**Call:** `result = ricemath.conjunction.pc_dilution_scales(e, r, threshold)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` or `single`, 5 x 1 array | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. The miss is not zero. |
| `r` | `double` or `single`, scalar | `L` | Hard-body radius. | Finite. Above 0. |
| `threshold` | `double` or `single`, scalar | none | Probability threshold. | Finite. Above 0. Not above the maximum probability. |

**Result:** `lo` and `hi`: the low and the high scale, with no unit.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
e = [1; 0; 2; 0; 2];
result = ricemath.conjunction.pc_dilution_scales(e, 0.5, 0.05);
fprintf('lo: %s\n', strtrim(sprintf('%.12g ', result.lo)));
fprintf('hi: %s\n', strtrim(sprintf('%.12g ', result.hi)));
```

```text
lo: 0.313564906134
hi: 0.982147502935
```

**Method:** It solves for the two scales k where the small-radius probability of the scaled covariance k^2 C equals the threshold.

### pc_equal_area_square

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

**Call:** `result = ricemath.conjunction.pc_equal_area_square(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` or `single`, 5 x 1 array | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | `double` or `single`, scalar | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** The probability of collision. It has no unit.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
e = [1; 0; 2; 0; 2];
result = ricemath.conjunction.pc_equal_area_square(e, 0.5);
fprintf('%.12g\n', result);
```

```text
0.0474993931559
```

**Method:** It replaces the disk by a square of equal area and uses the exact normal mass on each side.

### pc_foster

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

**Call:** `result = ricemath.conjunction.pc_foster(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` or `single`, 5 x 1 array | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | `double` or `single`, scalar | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** The probability of collision. It has no unit.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
e = [1; 0; 2; 0; 2];
result = ricemath.conjunction.pc_foster(e, 0.5);
fprintf('%.12g\n', result);
```

```text
0.0475508946981
```

**Method:** It integrates the Gaussian density over the disk with Gauss-Legendre quadrature, with breaks where the integrand changes fast.

### pc_max_major_axis

**In plain words:** Gives the largest collision probability when the uncertainty grows along its longest axis. Use it as a cautious upper bound.

**Call:** `result = ricemath.conjunction.pc_max_major_axis(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` or `single`, 5 x 1 array | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | `double` or `single`, scalar | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** `pc` (largest small-radius probability) and `k` (scale at the maximum, no unit).

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
e = [1; 0; 2; 0; 2];
result = ricemath.conjunction.pc_max_major_axis(e, 0.5);
fprintf('pc: %s\n', strtrim(sprintf('%.12g ', result.pc)));
fprintf('k: %s\n', strtrim(sprintf('%.12g ', result.k)));
```

```text
pc: 0.05361024281
k: 0.707106781187
```

**Method:** It scales the major-axis variance and maximises the small-radius probability.

### pc_max_orientation_scale

**In plain words:** Gives the largest collision probability over the turn of the uncertainty and its scale. Use it as a cautious upper bound when you do not trust the direction of the uncertainty.

**Call:** `result = ricemath.conjunction.pc_max_orientation_scale(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` or `single`, 5 x 1 array | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. The miss is not zero. |
| `r` | `double` or `single`, scalar | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** `pc` (largest small-radius probability) and `k` (scale at the maximum, no unit).

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
e = [1; 0; 2; 0; 2];
result = ricemath.conjunction.pc_max_orientation_scale(e, 0.5);
fprintf('pc: %s\n', strtrim(sprintf('%.12g ', result.pc)));
fprintf('k: %s\n', strtrim(sprintf('%.12g ', result.k)));
```

```text
pc: 0.0919698602929
k: 0.5
```

**Method:** It maximises the small-radius probability over rotations and the scale k.

### pc_max_small_radius

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

**Call:** `result = ricemath.conjunction.pc_max_small_radius(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` or `single`, 5 x 1 array | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. The miss is not zero. |
| `r` | `double` or `single`, scalar | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** `pc` (largest probability) and `k` (scale of the covariance at the maximum, no unit).

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
e = [1; 0; 2; 0; 2];
result = ricemath.conjunction.pc_max_small_radius(e, 0.5);
fprintf('pc: %s\n', strtrim(sprintf('%.12g ', result.pc)));
fprintf('k: %s\n', strtrim(sprintf('%.12g ', result.k)));
```

```text
pc: 0.0919698602929
k: 0.5
```

**Method:** It scales the covariance by `k^2` and finds the `k` that gives the largest small-radius probability.

### pc_orientation_bounds

**In plain words:** Gives the lowest and the highest collision probability when the uncertainty is turned to any direction. Use it when the direction of the uncertainty is not known well.

**Call:** `result = ricemath.conjunction.pc_orientation_bounds(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` or `single`, 5 x 1 array | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | `double` or `single`, scalar | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** `lo` and `hi`: the lowest and the highest small-radius probability.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
e = [1; 0; 2; 0; 2];
result = ricemath.conjunction.pc_orientation_bounds(e, 0.5);
fprintf('lo: %s\n', strtrim(sprintf('%.12g ', result.lo)));
fprintf('hi: %s\n', strtrim(sprintf('%.12g ', result.hi)));
```

```text
lo: 0.048675048942
hi: 0.048675048942
```

**Method:** It evaluates the small-radius probability at the two extreme orientations of the covariance.

### pc_small_radius

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

**Call:** `result = ricemath.conjunction.pc_small_radius(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` or `single`, 5 x 1 array | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | `double` or `single`, scalar | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** An approximate probability of collision. It has no unit and can be more than 1 when the radius is not small.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
e = [1; 0; 2; 0; 2];
result = ricemath.conjunction.pc_small_radius(e, 0.5);
fprintf('%.12g\n', result);
```

```text
0.048675048942
```

**Method:** It multiplies the area of the disk by the Gaussian density at the miss point.

### pc_small_radius_scaled

**In plain words:** Gives the small-radius collision probability when the uncertainty is multiplied by a scale factor. Use it to test how the risk changes if the uncertainty is wrong.

**Call:** `result = ricemath.conjunction.pc_small_radius_scaled(e, r, k)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` or `single`, 5 x 1 array | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | `double` or `single`, scalar | `L` | Hard-body radius. | Finite. Above 0. |
| `k` | `double` or `single`, scalar | none | Scale of the standard deviations. | Finite. Above 0. |

**Result:** The approximate probability at covariance `k^2 C`. It has no unit.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
e = [1; 0; 2; 0; 2];
result = ricemath.conjunction.pc_small_radius_scaled(e, 0.5, 2);
fprintf('%.12g\n', result);
```

```text
0.0146783291065
```

**Method:** It evaluates the small-radius probability with the covariance replaced by k^2 C.

### principal_2d

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

**Call:** `result = ricemath.conjunction.principal_2d(sxx, sxy, syy)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sxx` | `double` or `single`, scalar | `L^2` | Variance in x. | Finite. At least 0. |
| `sxy` | `double` or `single`, scalar | `L^2` | Covariance of x and y. | Finite. `sxy^2` not above `sxx * syy`. |
| `syy` | `double` or `single`, scalar | `L^2` | Variance in y. | Finite. At least 0. |

**Result:** `var_major` and `var_minor` (variances, in `L^2`) and `angle` (direction of the major axis, in radians, in the range from -pi/2 to pi/2).

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
result = ricemath.conjunction.principal_2d(4, 0, 1);
fprintf('var_major: %s\n', strtrim(sprintf('%.12g ', result.var_major)));
fprintf('var_minor: %s\n', strtrim(sprintf('%.12g ', result.var_minor)));
fprintf('angle: %s\n', strtrim(sprintf('%.12g ', result.angle)));
```

```text
var_major: 4
var_minor: 1
angle: 0
```

**Method:** It solves the eigenvalue problem of the 2 x 2 matrix with a stable closed form.

### relative_state_rtn

**In plain words:** Gives the position and the velocity of the second object, as seen from the first object, on the radial, transverse and normal (RTN) axes of the first object. Use it to see the pass in the frame of the first object.

**Call:** `result = ricemath.conjunction.relative_state_rtn(s1, s2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s2`. |
| `s2` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s1`. The velocity differs from the velocity of `s1`. |

**Result:** `r` (relative position, in `L`) and `v` (relative velocity, in `L/t`), each with three components.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
s1 = [7000; 0; 0; 0; 7.5; 0];
s2 = [7000.2; 0.5; 0.1; 0; -7.4; 0.3];
result = ricemath.conjunction.relative_state_rtn(s1, s2);
fprintf('r: %s\n', strtrim(sprintf('%.12g ', result.r)));
fprintf('v: %s\n', strtrim(sprintf('%.12g ', result.v)));
```

```text
r: 0.2 0.5 0.1
v: 0 -14.9 0.3
```

**Method:** It subtracts the states and rotates both differences into the RTN axes of object 1. It makes no correction for the turn of the frame.

### rtn_frame

**In plain words:** Gives the radial, transverse and normal axes of an object. Use it to describe directions along and across the orbit.

**Call:** `result = ricemath.conjunction.rtn_frame(s)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `double` or `single`, 6 x 1 array | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. For a frame, the position and the angular momentum are not zero. |

**Result:** `x` (radial), `y` (transverse), `z` (normal): three unit vectors, each with three components.

**Errors:**

- `ricemath:conjunction:invalid_input` when an input breaks a limit in the table. The field `field` names the input. Correct that input.
- `ricemath:conjunction:no_value` when the inputs are valid but the answer is not a finite number. Change the input values.
- `ricemath:conjunction:no_convergence` when an iteration does not finish. Try other values.

**Example:**

<!-- function example -->
```matlab
% Example: units are km and seconds.
s = [7000; 0; 0; 0; 7.5; 0];
result = ricemath.conjunction.rtn_frame(s);
fprintf('x: %s\n', strtrim(sprintf('%.12g ', result.x)));
fprintf('y: %s\n', strtrim(sprintf('%.12g ', result.y)));
fprintf('z: %s\n', strtrim(sprintf('%.12g ', result.z)));
```

```text
x: 1 0 0
y: 0 1 0
z: 0 0 1
```

**Method:** It builds the axes from the position and the angular momentum of the state.

## Measured inputs

Every call above stays as it is. A call with plain numbers has the same arguments, the same errors, the same result type, the same result bits and the same speed as before. The plain call is always the first form to use:

```matlab
e = [1; 0.5; 4; 0.5; 2];
pc = ricemath.conjunction.pc_foster(e, 1.5);   % a number
```

A function that finds a measured value can also take a scalar struct with the fields `value` and `std_dev` in place of a number, in the same argument order. Numbers and structs can be mixed. A packed argument such as the encounter `e` takes a cell array of five numbers or structs, or one struct whose `value` and `std_dev` are vectors of five. The functions are `principal_2d`, `pc_small_radius`, `pc_foster`, `pc_chan`, `pc_equal_area_square`, `pc_small_radius_scaled`, `pc_max_small_radius`, `pc_max_major_axis`, `pc_max_orientation_scale`, `pc_orientation_bounds`, `pc_dilution_scales`, `normal_interval`, `normal_centred`, `normal_upper_tail`, `normal_upper_quantile`, `normal_quantile`, `apsis_gap` and `encounter_duration`, and the 12 geometry functions: `closest_approach`, `encounter_frame`, `rtn_frame`, `cov_rtn_to_inertial`, `cov_inertial_to_rtn`, `encounter_plane`, `encounter_plane_rtn`, `relative_state_rtn`, `miss_vector_rtn`, `mahalanobis_2d`, `ellipsoid_entry_exit` and `ellipsoid_duration`. A geometry function takes a struct whose `value` and `std_dev` are vectors for each packed argument (a state has 6 numbers, a covariance 6, a vector 3). The result has one field for each output; an array output has numbered fields (`x1`, `x2`, `x3` for a frame). The library finds a struct only after it has seen an argument that is not a number.

Both calls side by side:

```matlab
e = [1; 0.5; 4; 0.5; 2];

% Plain call: a number.
pc = ricemath.conjunction.pc_foster(e, 1.5);

% Measured call: the same name, a struct for the result.
m = ricemath.conjunction.pc_foster( ...
    {struct('value', 1, 'std_dev', 0.01), 0.5, 4, ...
     struct('value', 0.5, 'std_dev', 0.001), 2}, ...
    struct('value', 1.5, 'std_dev', 0.01));
fprintf('%.6g %.6g\n', m.value, m.std_dev);
```

- **Plain calls do not change.** `m.value` has the bits of `pc`.
- **Independence.** A plain number is exact (`std_dev` 0). The measured inputs are independent of each other: the library adds the variances `gradient(i)^2 * std_dev(i)^2`.
- **Result.** A struct with `value`, `std_dev` and `gradient` (one derivative per input, in the order of `inputs`, also for the exact ones). A function with two or three outputs gives a struct for each field, with the output names of the plain result. Single inputs give single results.
- **Correlated inputs.** If two inputs come from the same source, they are not independent. Use the gradient `g` and the correlation `c` yourself: the variance is the sum over `i` and `j` of `g(i) * g(j) * std_dev(i) * std_dev(j) * c(i, j)`.
- **A RiceMath Uncertain handle in a double.** A RiceMath `Uncertain` handle that is stored in a plain double cannot be recognized. The function sees only a number, treats it as exact and cannot warn you about the lost correlations. Pass the value and `std_dev` as a struct, and use the gradient.
- **Warnings.** When the interval of two standard deviations around an input crosses a limit of the function, or a nearby seam changes the formula, the result is complete and `warning` is called with the identifier `ricemath:conjunction:near_limit` and the input name.
- **Unavailable outputs.** When an output jumps at a seam, its `value`, `std_dev` and `gradient` are `NaN` and the reason is in the struct `unavailable` (field: output name). The other outputs stay normal. When no output is available, all of them are `NaN`; there is no error.
- **Errors.** Struct arrays are refused. A `std_dev` that is negative, infinite or not a number gives an error that names `std_dev`. An invalid `value` keeps the reason of the plain call.

## Errors

- `result = ricemath.conjunction.pc_foster(e, r)` throws on a C failure.
- `[result, err] = ricemath.conjunction.pc_foster(e, r)` returns `err = []` on success, or `result = []` and error details.

Identifiers use prefix `ricemath:conjunction:` with `invalid_input`, `no_value`, `no_convergence`, `null_pointer`, `panic` or `unknown_error`. Bad types, shapes or argument counts always throw `invalid_input`, including with two outputs. A batched C failure discards the entire result. Errors contain `status`, `kind_name`, `message`, `code`, `set`, `field`, `reason`; `code = status`. The low byte gives kind; `floor(status / 256) - 1` gives the zero-based C argument position when present. `field` keeps the core name. Optional `expected`, `found`, `index` (uint64), `expected_value`, `found_value` follow C `set` bits. See [C error details](c-api.md#caller-owned-error-details); no last error is stored.

A scalar failure goes in the field `err`. Octave and MATLAB give the same identifiers.

## Number types

Table C exports are double, and the calculations also have `_f32` exports.
Any `single` input selects single precision for all inputs and results, including struct fields. Otherwise the call uses double.
Use full real `double` or `single` arrays. A scalar broadcasts with singleton expansion.
The result has the class of the inputs. Complex numbers, integers, sparse arrays and `gpuArray` are not accepted: they throw `invalid_input`.

**What differs between MATLAB and Octave:**

- Octave builds the MEX file with `mkoctfile` and installs the package with `pkg`. MATLAB builds it with `mex` and uses the path.
- The gate runs Octave only. No MATLAB licence is available to the gate, so the MATLAB steps are owner checks.
- The MEX file must be rebuilt for each Octave ABI, MATLAB release, operating system and architecture.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/validation-report.json) compares the Rust results with reference values from mpmath at 60 digits, with numpy and scipy cross-checks.
The largest error in the report is 0.81. It is the absolute error divided by the machine epsilon times a scale.
It is not a relative error and not an ULP count.
The report covers the 14 functions of the Rust crate root. It does not give an error bound for every input.
The gateway keeps the bits of the Rust results: its test compares each native result with the Rust stream.
The report does not compare the results with another conjunction tool.

The batch functions are in the Rust library only.

### mahalanobis_3d

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

**Call:** `result = ricemath.conjunction.mahalanobis_3d(r1, r2, c1, c2)`. Arguments are 3 x 1 and 6 x 1 arrays; the `single` form follows the type of the inputs.

**Inputs:**
- `r1`: Position of object 1, in `L`. Finite.
- `r2`: Position of object 2, in `L`. Finite.
- `c1`: Position covariance of object 1 (xx, xy, xz, yy, yz, zz), in `L^2`. Finite.
- `c2`: Position covariance of object 2, in `L^2`. Finite. `c1 + c2` must be positive definite.

**Result:** A number without unit: the distance in standard deviations. For `r = (3, 4, 0)` and two unit covariances it is `5 / sqrt(2)`, about 3.5355339059.

**It fails when:** a part of `r1`, `r2`, `c1` or `c2` is not finite (the error names the input), or `c1 + c2` is not positive definite (the error names `c2`), or the result is above the largest value of the type.

**Errors:** A failure throws `ricemath:conjunction:invalid_input` (the field `field` names the input) or `ricemath:conjunction:no_value`. With two outputs, `[result, err]` returns the failure as a struct.

**Example:**

```matlab
I6 = [1;0;0;1;0;1];
result = ricemath.conjunction.mahalanobis_3d([0;0;0], [3;4;0], I6, I6);
fprintf('%.10f\n', result);
```

```text
3.5355339059
```

### mahalanobis_3d_combined

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

**Call:** `result = ricemath.conjunction.mahalanobis_3d_combined(r, c)`.

**Inputs:**
- `r`: Relative position, in `L`. Finite.
- `c`: Combined covariance (xx, xy, xz, yy, yz, zz), in `L^2`. Finite and positive definite.

**Result:** A number without unit: the distance in standard deviations. For `r = (3, 4, 0)` and the unit covariance it is 5.

**It fails when:** a part of `r` or `c` is not finite, or `c` is not positive definite (the error names the input), or the result is above the largest value of the type.

**Errors:** A failure throws `ricemath:conjunction:invalid_input` (the field `field` names the input) or `ricemath:conjunction:no_value`. With two outputs, `[result, err]` returns the failure as a struct.

**Example:**

```matlab
result = ricemath.conjunction.mahalanobis_3d_combined([3;4;0], [1;0;0;1;0;1]);
fprintf('%.10f\n', result);
```

```text
5
```

### mahalanobis_3d_tail

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

**Call:** `result = ricemath.conjunction.mahalanobis_3d_tail(d)`.

**Inputs:**
- `d`: Distance in standard deviations, no unit. Finite and at least 0.

**Result:** A number from 0 to 1 without unit: the chance of a length of at least `d`. It is about 0.2614641299 for `d = 2`. It is not a collision probability.

**It fails when:** `d` is not finite or is less than 0 (the error names `d`).

**Errors:** A failure throws `ricemath:conjunction:invalid_input` (the field `field` names the input) or `ricemath:conjunction:no_value`. With two outputs, `[result, err]` returns the failure as a struct.

**Example:**

```matlab
result = ricemath.conjunction.mahalanobis_3d_tail(2);
fprintf('%.10f\n', result);
```

```text
0.2614641299
```

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d_batch

The batch form `mahalanobis_3d_batch` is not in this language: the C library has no export that takes a pointer and a length. Call the single form in a loop.

## Release notes

This language has no release in a package registry. Its notes are:

- MATLAB and Octave: 30 functions and `version`, in double and single precision, through one MEX gateway.
  Build it from a checkout. It is not on Octave Forge or MATLAB File Exchange.
- Excel: an Office add-in and a native XLL, both from a checkout. Neither is in a store.

Other releases: Rust 0.1.1 (2026-12-08), Python 0.1.1 (2026-12-12), JavaScript 0.1.1 (2026-12-10).
Read the [full change log](https://github.com/ricemath/ricemath-conjunction/blob/main/CHANGELOG.md).

## Help

If something does not work, open an issue at https://github.com/ricemath/ricemath-conjunction/issues.

## Technical notes

### Status

Private; not published on Octave Forge or MATLAB File Exchange. One MEX gateway calls the [C API](c-api.md). See the [Rust guide](guide/index.md) for validation and model assumptions; no orbit propagation.


### Bits

The gateway preserves Rust f64/f32 bits, including libm; packing/broadcasting perform no numerical calculation on results. `test_replay.m` compares every native fixture result, both precisions, status codes and details with the Rust stream. Example printing uses `%.12g`; it does not replace bit comparisons.

### Lint and tests

Run `tools/gate.sh` from the repository root:

- `python3 -I tools/matlab/gen_mex.py --check` against the C header; never edit generated files by hand.
- `mh_style --single matlab/`, `mh_lint --single matlab/`, `mh_metric --ci --single matlab/` with `matlab/miss_hit.cfg`.
- Gateway C checks: gcc warnings as errors, clang-tidy and cppcheck when available.
- MEX build and all `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`, including fixture replay, in under one minute.

Exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>` at smallest scope. `test_docs.m` checks the script, `evalc` output (first differing line) and every `--list` function. `test_pkg.m` builds/installs, calls double/single functions from an isolated temporary prefix, uninstalls and cleans up with `onCleanup`.

A child Octave failure fails the test with its exit status and captured stdout/stderr; a regression checks this before installation.




---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Monte Carlo with supplied draws

`ricemath.conjunction.pc_monte_carlo(relative, covariance, r, normals, alpha)`
returns a struct with uint64 hits and samples, and dimensionless pc, lo, hi.
The relative state uses L and L/t; covariance is 36 row-major entries ordered
rx ry rz vx vy vz in blocks L², L²/t and L²/t². Radius is positive in L;
normals are six finite dimensionless standard normal values per sample;
alpha is a dimensionless failure probability in (0,1). Single inputs select
single precision. One draw sequence produces one result. Independent normal
draws are required for coverage; no RNG or jitter is used. The two-output
form returns named C error details; the one-output form throws invalid_input
or no_value as appropriate. Wrong shapes raise invalid_input.
