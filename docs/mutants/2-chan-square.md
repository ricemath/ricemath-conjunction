Previously uncaught (task report): 15; killed by this row: 12; equivalent: 3.

The locations below refer to the current source; the original report used older line numbers.
Production code is unchanged. Tests use existing oracle data, independent disk quadrature,
closed limiting probabilities, covariance boundaries, and a gamma/Poisson recurrence.

| Equivalent location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/gauss2.rs:79`, `principal_2d` | `var_major > 0` to `>= 0` | The extra branch occurs only for zero major variance, where the zero determinant divided by zero is NaN and `Float::max(NaN, ZERO)` returns the same positive zero as the original else branch. |
| `src/square.rs:94`, `pc_equal_area_square` | Delete the minus on `xp` | `normal_centred` is even in its centre: the series uses only even Hermite terms and the reflected erfc/erf paths subtract the same two values in the same order. |
| `src/square.rs:95`, `pc_equal_area_square` | Delete the minus on `zp` | The same evenness of `normal_centred` preserves the minor-axis factor, including zero, underflow, and validation errors. |

| Killed location | Mutation | Regression test |
|---|---|---|
| `src/chan.rs:91` | `<` to `<=` | `chan_gamma_switch_preserves_the_rounded_central_limit` |
| `src/chan.rs:94` | Inner `+` to `-` | `chan_large_disks_agree_with_disk_quadrature` |
| `src/chan.rs:94` | `m * log_y` to `m / log_y` | `chan_large_disks_agree_with_disk_quadrature` |
| `src/chan.rs:94` | Gamma subtraction to addition | `chan_large_disks_agree_with_disk_quadrature` |
| `src/chan.rs:100` | `2 * x` to `2 + x` | `chan_iteration_cap_precedes_a_late_stop_boundary` |
| `src/chan.rs:100` | `2 * x` to `2 / x` | `chan_gamma_switch_preserves_the_rounded_central_limit` |
| `src/chan.rs:100` | `EPSILON * sum` to `EPSILON / sum` | `chan_small_probability_matches_rounded_fixture` |
| `src/chan.rs:100` | Final `/ 2` to `* 2` | `chan_saturated_disk_rounds_to_one` |
| `src/chan.rs:119`, `lower_gamma` | `EPSILON * sum` to `EPSILON / sum` | Unit test `chan::tests::lower_gamma_integer_shape_recurrence` |
| `src/encounter.rs:46`, `check_cov` | `xz * xz` to `xz + xz` | `encounter_xz_minor_boundary_is_checked_for_both_objects` |
| `src/normal.rs:44`, `series` | `EPSILON * abs(sum)` to `EPSILON / abs(sum)` | `normal_short_interval_does_not_stop_at_a_nearly_zero_coefficient` |
| `src/screen.rs:90`, `apsis_gap` | Final `* 2` to `/ 2` | `contained_eccentric_shell_gap_is_its_negative_width` |

The public regressions are in `tests/mutants_2_chan_square.rs`; the private-helper
regression is in the test module of `src/chan.rs`.

The normal stopping-rule mutant is not equivalent: near a vanishing coefficient,
its looser threshold can skip a subsequent nonzero term. The regression uses an
independent erf difference on an interval where that difference is well conditioned.

Validation: cargo-mutants 27.1.0, targeted checks of the reported mutations:
12 caught, 3 missed (exactly the equivalent entries above), no timeouts.

Existing correctness finding (not changed in this tests-only row):
`src/normal.rs:44` stops on a zero coefficient at
`normal_centred(1.0_f64, 0.125)`, although subsequent even coefficients are nonzero.
An independent erf difference gives a mass about 4.06 parts per million lower.
This finding is separate from the regression input, where the original threshold
correctly continues and the mutation stops prematurely.

The unchanged project gate completed successfully with `GATE GREEN`; writable
static-analysis caches were supplied under `target/` through environment variables.

Additional survivors generated from the current head, outside the historical set
of 15, are listed separately below; they do not change the first-line counts.

| Location | Mutation | Code fact or regression |
|---|---|---|
| `src/normal.rs:218`, `normal_upper_quantile` | `>` to `==` | This changes the initial-guess branch from the near-midpoint region to equality with one quarter; `upper_quantile_preserves_near_midpoint_thresholds` checks the independent erfc inverse identity. |
| `src/normal.rs:218`, `normal_upper_quantile` | `/` to `*` | The initial-guess threshold becomes four, so every valid tail uses the square-root starter; `upper_quantile_preserves_near_midpoint_thresholds` checks the independent erfc inverse identity. |
| `src/normal.rs:218`, `normal_upper_quantile` | `>` to `>=` | The changed starter is used only at a tail probability of one quarter; all four affected cases (q = 1/4 or 3/4 in f32 or f64) were enumerated and retain identical result bits, establishing equivalence. |
| `src/normal.rs:227`, `normal_upper_quantile` | `>` to `==` | This selects the erf residual only at a tail probability of one quarter instead of throughout the near-midpoint region; `upper_quantile_preserves_near_midpoint_thresholds` distinguishes its changed rounded result. |
| `src/normal.rs:227`, `normal_upper_quantile` | `>` to `>=` | `upper_quantile_quarter_tail_rounds_to_the_nearest_f32` checks the quarter-tail result against independent erfc bisection. |
| `src/normal.rs:227`, `normal_upper_quantile` | `/` to `*` | `upper_quantile_preserves_near_midpoint_thresholds` distinguishes the changed residual path. |
| `src/normal.rs:237`, `normal_upper_quantile` | `>` to `>=` | Equivalent: q = 1/2 returns zero before entering the loop, so the changed return-sign boundary is unreachable. |

The seven additional survivors comprise five killed by the two quantile tests
and two equivalents (the starter and return-sign boundaries). The focused
quantile rerun checked 10 generated mutations: 7 caught, 1 equivalent survivor,
2 unviable; the return-sign equivalent is established by the earlier midpoint return.

The contained eccentric-shell test checks both argument orders; the second-branch
mutation at `src/screen.rs:90` was verified separately after the broader sweep identified it.

Full-selection validation was resource limited: the initial run established 167
caught/unviable results; its final-test rerun checked 366 of 410 remaining
mutations before the session limit, with 3 timeouts in other generated Chan
mutations. All observed survivors are accounted for above; the complete full-selection
rerun remains pending. Focused checks establish the reported-site results.

The focused second-branch cargo-mutants run could not build its unmutated copy:
the linker terminated with a bus error. Its arithmetic mutation was also checked
in memory on valid inputs: the exact gap is -5, whereas division by two gives -1.25.

The last gate retry also supplies TMPDIR/GOTMPDIR under `target/` because the
default temporary filesystem filled during the broad mutation run.
