# MATLAB and Octave

## Status

Private, not published on Octave Forge or MATLAB File Exchange. One MEX gateway calls the C library.
See [the C API](c-api.md) and [the Rust guide](guide/index.md) for validation and model assumptions; no orbit propagation.

## Build with Octave

Requires Octave 8+, `mkoctfile`, a C compiler, Python 3 and Rust with offline dependencies.
From the repository root, use the Linux build commands from `tools/gate.sh`:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-conjunction-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_conjunction_mex.mex
```

In Octave, from the repository root:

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

`build_pkg(out_dir, mex_file)` returns the absolute path of `ricemath-conjunction-0.1.0.tar.gz`.
Output must be outside the checkout, including through symlinks; `onCleanup` removes temporary staging.
The archive contains source wrappers, generated namespace, MEX, DESCRIPTION, INDEX from `gen_mex.py --list`,
both licences and mandatory COPYING. Rebuild for each Octave MEX ABI, operating system and architecture.
No other Octave package is required. Building does not install or publish anything.
For private installation, set `pkg('prefix', prefix, arch_prefix)` and `pkg('local_list', list_file)` first.

## Build with MATLAB

Build the Rust static library first. On Linux, from MATLAB at the repository root with a configured C compiler:

```matlab
mex('-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'CFLAGS=$CFLAGS -std=c99', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_conjunction_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_conjunction_mex');
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
run('matlab/examples/example.m');
```

Adjust library names and link libraries for the target platform. MATLAB needs its own `mexext` binary.
The gate has no MATLAB licence. Under D54, MATLAB execution and `checkcode` are owner steps.

## API

Calls use `ricemath.conjunction`. Table C exports are double; calculations also have `_f32` exports.
Any `single` numeric input selects single precision for all inputs and results, including struct fields;
otherwise calls use double. `version` returns text. Inputs must be full real `double` or `single` arrays.
Scalars broadcast with singleton expansion. Pack components in leading rows:

| Input | Leading rows | Units |
|---|---|---|
| `s`, `s1`, `s2` | `[rx; ry; rz; vx; vy; vz]` | L, L/t |
| `c`, `c1`, `c2`, `c1_rtn`, `c2_rtn` | `[xx; xy; xz; yy; yz; zz]` | L² |
| `e` | `[xm; zm; sxx; sxz; szz]` | L, L² |
| `dr`, `dv`, `axes` | `[x; y; z]` | L, L/t, L respectively |

Batches use component-by-batch arrays, e.g. `6 x N` states. Results are arrays or scalar structs of arrays;
frame vectors have three leading components. Use consistent L and t units, radians for angles,
standard deviations for normal arguments; probabilities and scale factors are dimensionless.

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
| `rm_conjunction_version` | `ricemath.conjunction.version()` | version string |

The C helpers `rm_conjunction_error_kind` and `rm_conjunction_error_kind_name` appear in error details.
All 30 calculations and `version` are exposed. Repack covariance result fields into the input row order.

- `result = ricemath.conjunction.pc_foster(e, r)` throws on a C failure.
- `[result, err] = ricemath.conjunction.pc_foster(e, r)` returns `err = []` on success, or `result = []` and error details.

Identifiers use prefix `ricemath:conjunction:` with `invalid_input`, `no_value`, `no_convergence`,
`null_pointer`, `panic` or `unknown_error`. Bad types, shapes or argument counts always throw `invalid_input`,
including with two outputs. A batched C failure discards the entire result.
Error fields: `status`, `kind_name`, `message`, `code`, `set`, `field`, `reason`. `code` equals `status`;
the low byte gives kind, and `floor(status / 256) - 1` gives the zero-based C argument position when present.
`field` keeps the core name. Optional `expected`, `found`, `index` (uint64), `expected_value`, `found_value`
appear when their C `set` bits are set. See [C error details](c-api.md#caller-owned-error-details).
Each call owns its details; no last error is stored.

## Bits

The gateway preserves Rust f64/f32 result bits through the C ABI, including libm operations.
Packing and broadcasting perform no numerical calculation on results. `test_replay.m` compares every native
fixture result, both precisions, status codes and detail fields with the Rust-emitted stream.
Example printing uses `%.12g`; it does not replace bit comparisons.

## Lint and tests

Run `tools/gate.sh` from the repository root. MATLAB steps include:

- `python3 -I tools/matlab/gen_mex.py --check` against the C header; never edit generated files by hand.
- `mh_style --single matlab/`, `mh_lint --single matlab/`, `mh_metric --ci --single matlab/` with `matlab/miss_hit.cfg`.
- Gateway C checks: gcc warnings as errors, clang-tidy and cppcheck when available.
- MEX build and all `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`, including fixture replay, in under one minute.

Exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>` at smallest scope.
The package and example need no exceptions. For direct Octave tests after the MEX build:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-conjunction-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_CONJUNCTION_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` checks script equality, runs it with `evalc`, reports the first differing output line,
and checks every `--list` function. `test_pkg.m` builds, installs and calls double/single functions from
a temporary prefix with isolated registries, then uninstalls and removes temporary files with `onCleanup`.

## Example

Run [example.m](../matlab/examples/example.m) with the source or installed package on the path. It uses km and seconds,
five calculations from different modules, and an invalid-radius call in the two-output form.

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
