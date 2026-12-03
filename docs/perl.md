# Perl

## Status

`perl/` contains the private, unpublished `Math::RiceMath::Conjunction`
distribution. It is not on CPAN. It exposes all 30 C calculations in f64 and f32;
nothing is exported by default. No numerical method is reimplemented in Perl.

## Why this route

FFI::Platypus calls the existing C library, which uses the Rust core and its
libm operations. The binding needs no compiled Perl extension. FFI::Platypus
2.00 or later is its only runtime dependency outside the Perl standard library.
Test2::V0 is a test dependency. See [the C API](c-api.md) for ABI details and
[the Rust guide](guide/index.md) for methods and input requirements.

## Setup

Use Perl 5.20 or later, FFI::Platypus 2.00 or later, and the C library built from
this checkout. From the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-conjunction-capi
perl -Iperl/lib perl/examples/example.pl
```

FFI::Platypus must be on Perl's module search path before the example starts.
If the dependencies are installed under `$HOME/perl5`, as in the gate's local
setup, first run:

```sh
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
```

A `Can't locate FFI/Platypus.pm` error means Perl cannot find that runtime
dependency; building the C library does not install it. Use the module path of
your Perl dependency installation, then rerun the example. For a standard Perl
installation whose default search path already includes FFI::Platypus, no
additional module path is needed.

`-Iperl/lib` selects the source module. The first calculation loads the shared
library, by default `target/release/libricemath_conjunction_capi.so` on Linux
or `target/release/libricemath_conjunction_capi.dylib` on macOS, relative to the
checkout. To select another library, set the override before the first call:

```sh
RICEMATH_CONJUNCTION_LIB=/absolute/path/libricemath_conjunction_capi.so perl -Iperl/lib perl/examples/example.pl
```

The override selects the native library; it does not change Perl's module path.
For a local distribution installation, run `perl Makefile.PL`, `make`, and
`make install` inside `perl/` with your usual Perl installation prefix. An
installed module needs the explicit library override because its location is
no longer the source checkout. The tarball contains the Perl binding, not the
Rust core or a prebuilt C library.

## API

Import the functions you need with `use Math::RiceMath::Conjunction qw(pc_foster);`.
Every table row names both optional exports. Unsuffixed functions use f64;
`_f32` functions round inputs to f32 and return those results as Perl numbers.
Arguments are positional. Results are numbers, hash references or array references.

Use one length unit L and one time unit t throughout a call. Positions and radii
use L, velocities use L/t, covariance entries use L squared, and angles use
radians. Probabilities and scale factors are dimensionless. Normal functions
use standard deviations. States and covariances are caller supplied; the
binding does not propagate orbits.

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

Covariance results have `xx, xy, xz, yy, yz, zz`; encounter results have
`xm, zm, sxx, sxz, szz`; state results have `r, v`. Frame axes are array references.
The maximum-result `k` scales standard deviations, so the covariance scales by
`k` squared. Chan and the square method retain their model approximations.
Normal bounds may be infinite; `normal_centred` requires a finite centre and
nonnegative half width. A degenerate geometry can have no defined value.

## Errors

C failures throw objects derived from `Math::RiceMath::Conjunction::Error`.
Catch them with `eval`, save `$@` immediately, and use `->isa` as in the example.
Objects stringify to a readable message. The subclasses are `InvalidInput`,
`NoValue`, `NoConvergence`, `NullPointer`, `Panic`, and `UnknownError`, all under
`Math::RiceMath::Conjunction::Error::`.

Accessors are `status` (full C status), `kind` (low byte), `kind_name`, `field`,
`reason`, and `position` (zero-based C argument position, or undef when absent).
`expected`, `found`, `index`, `expected_value`, and `found_value` return undef
unless their validity bit is set. Each call owns its error detail; a later call
does not replace a caught object's fields. See [C status encoding](c-api.md#status-codes-and-pointer-rules).

`Math::RiceMath::Conjunction::Error::LibraryNotFound` reports the override and
default paths when the selected library file is absent. Incorrect argument
counts and malformed Perl inputs may instead throw ordinary Perl exceptions.
Errors from an incompatible native library can also come from FFI::Platypus.

## Lint and tests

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

## Example

[`perl/examples/example.pl`](../perl/examples/example.pl) uses km and seconds.
It calls geometry, encounter projection, disk probability, normal mass and
screening duration, then catches an invalid radius. Run it with the setup
command above. The test keeps this complete script and its output in sync:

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
