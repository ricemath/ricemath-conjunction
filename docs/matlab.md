# MATLAB and Octave

## Status

The `ricemath.conjunction` functions are private and not published. There is no
Octave Forge or MATLAB File Exchange release. The functions call the existing C
library through one MEX gateway; they do not implement numerical methods again.
See [the C API](c-api.md) and [the Rust guide](guide/index.md) for validation rules
and model assumptions. No orbit propagation is performed.

## Build with Octave

Use Octave 8 or later, its development tools (`mkoctfile`), a C compiler, Python 3
for the API list, and Rust with the locked dependencies available offline.
From the repository root, the Linux build commands used by `tools/gate.sh` are:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-conjunction-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_conjunction_mex.mex
```

In Octave, still from the repository root:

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

`build_pkg(out_dir, mex_file)` returns the absolute filename
`ricemath-conjunction-0.1.0.tar.gz`. Its output directory must be outside the
checkout, including through symbolic links. It stages files in a temporary
subdirectory of that directory, removes staging with `onCleanup`, and leaves
only the archive. It copies the source wrapper, generated namespace, prebuilt
MEX file, DESCRIPTION, an INDEX made from `gen_mex.py --list`, and both licence
files. The mandatory COPYING file contains both licences. Building does not
install or publish anything. The archive is specific to the Octave MEX ABI,
operating system, and architecture used to build it; rebuild for another host.
The package has no dependency on another Octave package.

For a private installation location, set `pkg('prefix', prefix, arch_prefix)`
and `pkg('local_list', list_file)` before installing. The package test uses
fresh temporary paths in a separate interpreter, loads and calls the installed
copy, uninstalls it, and removes the temporary files on success or failure.

## Build with MATLAB

Build the same Rust static library first. On Linux, run this from MATLAB at the
repository root with a configured C compiler:

```matlab
mex('-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'CFLAGS=$CFLAGS -std=c99', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_conjunction_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_conjunction_mex');
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
run('matlab/examples/example.m');
```

Use the static-library filename and system link libraries for the target
platform. MATLAB uses its own `mexext` extension; an Octave binary is not a
MATLAB binary. The gate has no MATLAB licence and does not run MATLAB. Under
owner decision D54, MATLAB build execution and `checkcode` are owner steps;
Octave execution and miss_hit checks are automated.

## API

All calls use the `ricemath.conjunction` namespace. In the following table, the
C export is the double form; every computing export also has an `_f32` form.
The same MATLAB function selects single precision if **any** numeric input is
`single`, casting all inputs to that precision. Otherwise it uses double.
Results, including struct fields, retain that precision. `version` returns text.

Inputs must be full real `double` or `single` arrays. Scalar inputs broadcast
with singleton expansion. Packed structs use components in the leading rows:

| Input | Leading rows | Units |
|---|---|---|
| `s`, `s1`, `s2` | `[rx; ry; rz; vx; vy; vz]` | L, L/t |
| `c`, `c1`, `c2`, `c1_rtn`, `c2_rtn` | `[xx; xy; xz; yy; yz; zz]` | L² |
| `e` | `[xm; zm; sxx; sxz; szz]` | L, L² |
| `dr`, `dv`, `axes` | `[x; y; z]` | L, L/t, L respectively |

For batches, use component-by-batch arrays, for example a `6 x N` state.
Results are numeric arrays or scalar structs of arrays. Frame vector fields
have a leading dimension of three. Choose one length unit L and one time unit t
for each call. Angles are radians, probabilities and scale factors have no unit,
and normal-distribution arguments are measured in standard deviations.

| C export (double) | MATLAB call and arguments | Result / fields |
|---|---|---|
| `rm_conjunction_apsis_gap` | `ricemath.conjunction.apsis_gap(a1, e1, a2, e2)` | signed radial gap |
| `rm_conjunction_closest_approach` | `ricemath.conjunction.closest_approach(s1, s2)` | struct: `t, miss, speed` |
| `rm_conjunction_cov_inertial_to_rtn` | `ricemath.conjunction.cov_inertial_to_rtn(s, c)` | struct: `xx, xy, xz, yy, yz, zz` |
| `rm_conjunction_cov_rtn_to_inertial` | `ricemath.conjunction.cov_rtn_to_inertial(s, c)` | struct: `xx, xy, xz, yy, yz, zz` |
| `rm_conjunction_ellipsoid_duration` | `ricemath.conjunction.ellipsoid_duration(dr, dv, axes)` | duration |
| `rm_conjunction_ellipsoid_entry_exit` | `ricemath.conjunction.ellipsoid_entry_exit(dr, dv, axes)` | struct: `lo, hi` (entry and exit times) |
| `rm_conjunction_encounter_duration` | `ricemath.conjunction.encounter_duration(miss, speed, d)` | duration |
| `rm_conjunction_encounter_frame` | `ricemath.conjunction.encounter_frame(s1, s2)` | struct: `x, y, z` (three-component vectors) |
| `rm_conjunction_encounter_plane` | `ricemath.conjunction.encounter_plane(s1, s2, c1, c2)` | struct: `xm, zm, sxx, sxz, szz` |
| `rm_conjunction_encounter_plane_rtn` | `ricemath.conjunction.encounter_plane_rtn(s1, s2, c1_rtn, c2_rtn)` | struct: `xm, zm, sxx, sxz, szz` |
| `rm_conjunction_mahalanobis_2d` | `ricemath.conjunction.mahalanobis_2d(e)` | distance in standard deviations (not squared) |
| `rm_conjunction_miss_vector_rtn` | `ricemath.conjunction.miss_vector_rtn(s1, s2)` | struct: `x, y, z` (scalar components) |
| `rm_conjunction_normal_centred` | `ricemath.conjunction.normal_centred(centre, half)` | probability |
| `rm_conjunction_normal_interval` | `ricemath.conjunction.normal_interval(lo, hi)` | probability |
| `rm_conjunction_normal_quantile` | `ricemath.conjunction.normal_quantile(p)` | standard normal quantile |
| `rm_conjunction_normal_upper_quantile` | `ricemath.conjunction.normal_upper_quantile(q)` | upper-tail quantile |
| `rm_conjunction_normal_upper_tail` | `ricemath.conjunction.normal_upper_tail(x)` | probability |
| `rm_conjunction_pc_chan` | `ricemath.conjunction.pc_chan(e, r)` | probability |
| `rm_conjunction_pc_dilution_scales` | `ricemath.conjunction.pc_dilution_scales(e, r, threshold)` | struct: `lo, hi` (scale bounds) |
| `rm_conjunction_pc_equal_area_square` | `ricemath.conjunction.pc_equal_area_square(e, r)` | probability |
| `rm_conjunction_pc_foster` | `ricemath.conjunction.pc_foster(e, r)` | probability |
| `rm_conjunction_pc_max_major_axis` | `ricemath.conjunction.pc_max_major_axis(e, r)` | struct: `pc, k` |
| `rm_conjunction_pc_max_orientation_scale` | `ricemath.conjunction.pc_max_orientation_scale(e, r)` | struct: `pc, k` |
| `rm_conjunction_pc_max_small_radius` | `ricemath.conjunction.pc_max_small_radius(e, r)` | struct: `pc, k` |
| `rm_conjunction_pc_orientation_bounds` | `ricemath.conjunction.pc_orientation_bounds(e, r)` | struct: `lo, hi` (probability bounds) |
| `rm_conjunction_pc_small_radius` | `ricemath.conjunction.pc_small_radius(e, r)` | probability |
| `rm_conjunction_pc_small_radius_scaled` | `ricemath.conjunction.pc_small_radius_scaled(e, r, k)` | probability |
| `rm_conjunction_principal_2d` | `ricemath.conjunction.principal_2d(sxx, sxy, syy)` | struct: `var_major, var_minor, angle` |
| `rm_conjunction_relative_state_rtn` | `ricemath.conjunction.relative_state_rtn(s1, s2)` | struct: `r, v` (three-component vectors) |
| `rm_conjunction_rtn_frame` | `ricemath.conjunction.rtn_frame(s)` | struct: `x, y, z` (radial, transverse, normal vectors) |
| `rm_conjunction_version` | `ricemath_conjunction_mex('version')` | version string |

The C helpers `rm_conjunction_error_kind` and
`rm_conjunction_error_kind_name` are represented by the returned error details,
not separate MATLAB functions. The wrapper exposes all 30 calculations and
`version`. Covariance inputs are packed arrays even when a previous result is
a struct: repack fields in the row order above before another call.

There are two output forms for computing functions:

- `result = ricemath.conjunction.pc_foster(e, r)` throws on a C failure.
- `[result, err] = ricemath.conjunction.pc_foster(e, r)` returns `err = []` on
  success; on a C failure it returns `result = []` and the error struct.

Exception identifiers are `ricemath:conjunction:invalid_input`,
`ricemath:conjunction:no_value`, `ricemath:conjunction:no_convergence`,
`ricemath:conjunction:null_pointer`, `ricemath:conjunction:panic`, and
`ricemath:conjunction:unknown_error`, following the C kind name. Bad input types,
shapes or argument counts always throw `ricemath:conjunction:invalid_input`,
including in the two-output form. A batched C failure discards the entire result.

The error fields are `status`, `kind_name`, `message`, `code`, `set`, `field`,
and `reason`. `code` equals the full `status`; the low byte gives the kind, and
`floor(status / 256) - 1` gives the zero-based C argument position when present.
`field` retains the core field name. Numeric fields `expected`, `found`, `index`,
`expected_value`, `found_value` are present only when their C `set` bits are set;
the first three are uint64. See [C error details](c-api.md#caller-owned-error-details).
There is no stored last error: each call owns its details.

## Bits

The gateway preserves the Rust result bits through the C ABI. Double calls use
f64; single calls use f32, including the core's libm transcendental operations.
Broadcasting and packing do no additional numerical calculation on results.
`matlab/tests/test_replay.m` compares all native fixture results, both precisions,
status codes, and detail fields with the Rust-emitted fixture stream. Decimal
printing in the example uses `%.12g` and does not replace these bit comparisons.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its MATLAB steps check:

- `python3 -I tools/matlab/gen_mex.py --check` against the C header. Generated
  files must never be edited by hand.
- `mh_style --single matlab/`, `mh_lint --single matlab/`, and
  `mh_metric --ci --single matlab/`, using `matlab/miss_hit.cfg`.
- The gateway C with gcc warnings as errors, clang-tidy, and cppcheck when
  those tools are available.
- The MEX build, followed by every `matlab/tests/test_*.m` through
  `matlab/tests/run_tests.m`, including fixture replay and the documentation
  and package tests. The Octave tests have a budget of under one minute.

MATLAB lint exceptions require `%| pragma Justify(mh_metric, "<metric>", "<reason>");`
or `% mh:ignore_style -- <reason>`. Keep any exception at the smallest scope.
The new package and example need no exceptions.

To run the Octave tests directly after building the MEX gateway:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-conjunction-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_CONJUNCTION_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` compares the script below byte for byte, executes it with `evalc`,
and compares output line by line, reporting the first differing line. It also
checks every function from `--list` appears in the API table. `test_pkg.m` builds
and installs the archive with temporary prefix and registry files, confirms
calls resolve to the installed files, and exercises double and single calls.

## Example

Run [example.m](../matlab/examples/example.m) with the source or installed package
on the path. It uses km and seconds, five calculations from different modules,
and an invalid-radius call in the two-output form.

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
