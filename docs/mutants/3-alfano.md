Previously uncaught: 32; killed by this row: 32; equivalent: 0.

Production code is unchanged. Locations refer to the production lines in the task report,
which retain their line numbers. Every listed mutation changes an observable result; none
is classified as equivalent.

| Location | Mutation | Distinguishing test and code fact |
|---|---|---|
| `src/alfano.rs:152:24` | `-` to `+` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:152:24` | `-` to `/` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:154:26` | `<` to `<=` | `half_ratio_matches_inversion_series`: changing the starter at ratio one half changes the W0 result bits relative to independent Lagrange inversion. |
| `src/alfano.rs:154:26` | `<` to `==` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:154:26` | `<` to `>` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:155:25` | `*` to `+` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:157:20` | `+` to `*` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:157:20` | `+` to `-` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:157:24` | `*` to `+` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:157:41` | `+` to `*` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:157:41` | `+` to `-` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:157:55` | `*` to `/` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:157:59` | `*` to `+` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:157:59` | `*` to `/` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:157:63` | `*` to `/` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:160:11` | `+` to `-` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:165:39` | `<` to `<=` | `half_root_residual_rounding`: choosing the exponential residual at u = one half loses the f32 predecessor selected by independent log-equation bisection. |
| `src/alfano.rs:167:48` | `-` to `+` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:167:48` | `-` to `/` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:167:58` | `*` to `+` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:167:58` | `*` to `/` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:170:60` | `*` to `+` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:170:60` | `*` to `/` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:172:31` | `-` to `+` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:172:54` | `/` to `*` | `binary_root_rounding`: the changed starter or refinement changes the recovered bits of an exact binary rational root. |
| `src/alfano.rs:213:30` | `>` to `<` | `near_maximum_preserves_branch_separation`: subtracting rounded logarithms loses the separation of the two roots near the maximum. |
| `src/alfano.rs:213:30` | `>` to `==` | `near_maximum_preserves_branch_separation`: subtracting rounded logarithms loses the separation of the two roots near the maximum. |
| `src/alfano.rs:213:30` | `>` to `>=` | `underflowed_ratio_preserves_finite_endpoints`: the logarithmic fallback must retain both finite endpoints when the ratio underflows to zero. |
| `src/alfano.rs:216:24` | `-` to `+` | `underflowed_ratio_preserves_finite_endpoints`: the logarithmic fallback must retain both finite endpoints when the ratio underflows to zero. |
| `src/alfano.rs:216:24` | `-` to `/` | `underflowed_ratio_preserves_finite_endpoints`: the logarithmic fallback must retain both finite endpoints when the ratio underflows to zero. |
| `src/alfano.rs:221:23` | `<` to `<=` | `epsilon_ratio_boundary`: the logarithmic high-scale limit loses several ulps at ratio exactly epsilon. |
| `src/alfano.rs:221:23` | `<` to `==` | `underflowed_ratio_preserves_finite_endpoints`: the logarithmic fallback must retain both finite endpoints when the ratio underflows to zero. |

The private-helper tests are in the `#[cfg(test)]` module of `src/alfano.rs`.
Public regressions are in `tests/mutants_3_alfano.rs`. The tests use exact binary
rational roots, a Lagrange inversion series, double-precision bisection, the
near-double-root asymptotic bound, and the logarithm of the defining normal density.
No fixture values were added or changed.

Validation: a direct Rust test harness applied each of the 32 substitutions
separately to copies of the two affected functions and ran the actual seven new
test bodies. The unmodified baseline passed all seven; all 32 mutated copies
failed at least one test (no timeouts; 0.05 seconds for 231 tests). Validation
helpers for the harness accepted the valid encounters used by these tests;
probability maxima and forward probabilities came from the unmodified crate.
The temporary harness and probes are under `target/` and are not deliverables.

Cargo-mutants 27.1.0 was also run with the complete 207-mutant selection. Those
runs were interrupted because rebuilding unrelated test binaries was too slow;
the focused boundary run independently caught five changes, including the
`u < 1/2` to `<=` mutation and both positive-ratio comparison changes. No
survivors were reported before interruption. A final full-selection attempt
reused the existing maximum, shape, and dilution regression modules through
the new integration binary; it also passed baseline and reported no survivors
before being stopped to leave resources for the required project gate.
The project gate passed Rust/std/no_std tests, doctests, documentation, cross-target
core/C builds, C smoke tests, and Go build/vet/format checks, then stopped because
staticcheck could not write its default cache on the read-only filesystem. An
environment-only retry placed analysis caches under `target/` and repeated the
Rust/std/no_std, documentation, cross-target, and C checks successfully. The hard
session limit prevented completion of the remaining binding matrix; `GATE GREEN`
was not observed. Full cargo-mutants and gate completion remain unverified.

Existing correctness finding (unchanged in this tests-only row):
`src/alfano.rs:146`, `pc_small_radius_scaled`, multiplies a large prefactor by an exponential that can
underflow independently. For the identity covariance, miss `(1, 0)`, radius
`1e150`, and the low dilution endpoint at threshold `1e-100`, the forward call
returns zero although the log density is finite and agrees with the threshold.
`underflowed_ratio_preserves_finite_endpoints` therefore checks the defining
density in log space rather than calling that forward function at this endpoint.

The initial unrestricted cargo-mutants attempt reported one timeout outside the
historical set: `src/alfano.rs:51:44`, deleting the minus in `pc_at`. It exceeded
the auto-selected 20-second test timeout and is not classified as equivalent.
