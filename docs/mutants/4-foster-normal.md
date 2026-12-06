15 previously missed mutants; 6 killed by this row; 9 equivalent mutants.

Locations below use the current source; old locations identify the supplied mutation list.
All source additions are inside existing `#[cfg(test)]` modules.
References are existing fixtures and exact mathematics; no fixture was changed.

| Location | Mutation | Regression test |
|---|---|---|
| `foster.rs:64:42`, quadrature | `-` to `/` | `tests/mutants_4_foster_normal.rs::isotropic_disk_matches_closed_form_within_two_ulps` |
| `foster.rs:64:52`, quadrature | `*` to `+` | Same closed-form test. |
| `foster.rs:173:19` (old 112), breakpoints | Delete the minus on `-8` | `foster::tests::break_points_eighth_negative_offset_reaches_centre` |
| `foster.rs:175:31` (old 114), breakpoints | `<` to `<=` | `foster::tests::break_points_zero_offset_preserves_positive_zero` |
| `foster.rs:176:30` (old 115), breakpoints | `+` to `-` | Same signed-zero breakpoint test. |
| `vector.rs:48:35`, norm | Second `||` to `&&` in the NaN guard | `vector::tests::norm_nan_dominates_infinity_in_every_position` |

The isotropic test uses the exact radial mass `1 - exp(-r²/2)` at radii
`17/8` and `11/4`, evaluated with `libm::expm1`; the original is one ULP from
that reference and either seed mutation is three ULPs away.
Both seed mutations give the same starting cosine argument for integers 1 through 10.
They change one f64 node and weight, so they are not equivalent despite satisfying
older, looser integration bounds.
The eighth-offset case has exactly one interior breakpoint, zero.
The signed-zero case distinguishes `+0` from `-0` in the returned breakpoint array.
The norm cases require a single NaN to dominate infinity in every component position,
for both float widths.

| Equivalent location | Mutation | Code fact that makes it equivalent |
|---|---|---|
| `foster.rs:175:31` (old 114), breakpoints | `<` to `>` | Reversing all nonzero offset signs permutes the symmetric offset set before sorting, while the zero offset stays positive zero. |
| `foster.rs:177:33` (old 116), breakpoints | `<` to `<=` | The extra `asin(1)` equals the positive half-pi padding it replaces, and the 40 slots cannot fill with the nine offsets. |
| `foster.rs:182:36` (old 121), breakpoints | `+` to `-` | Subtraction permutes the symmetric offsets of the nonnegative absolute chord centre, with zero excluded by the strict lower bound. |
| `foster.rs:276:24` (old 221), `pc_foster` | Delete centre negation | Both `normal_centred` and the cached chord series are even in the centre, and breakpoint placement still uses the unchanged absolute miss. |
| `gauss2.rs:79:34`, `principal_2d` | `>` to `>=` | At zero major variance, zero determinant divided by zero gives NaN and `Float::max(NaN, ZERO)` returns the same positive zero as the original branch. |
| `normal.rs:218:25`, upper quantile | `>` to `>=` | Only quarter tails change seed, and direct checks of `q=1/4,3/4` in both sealed float types give identical converged result bits. |
| `normal.rs:237:31`, upper quantile | `>` to `>=` | The earlier midpoint return excludes the only input, `q=1/2`, on which these comparisons differ. |
| `square.rs:94:35`, square probability | Delete major-centre negation | `normal_centred` is even in its centre, including the series and reflected erfc branches. |
| `square.rs:95:35`, square probability | Delete minor-centre negation | The second independent normal mass has the same even-centre property. |

`quarter_tail_boundary_and_reflection` and `zero_covariance_has_exact_zero_axes`
in `tests/mutants_4_foster_normal.rs` exercise the quantile and covariance boundaries.
The vector module also checks exact zero and infinity norm results; the Foster module
checks distinct positive f32 quadrature nodes and their unit total weight.

Verification uses cargo-mutants 27.1.0. The first broad sweep was interrupted after
its successful baseline to keep the requested 15 sites and the gate within the
session limit. A 15-site in-place audit exposed the signed-zero and NaN regressions;
its surviving eighth-offset and seed mutations led to the final tests above.

The final 15-site cargo-mutants run confirmed **6 caught, 9 missed**, with every
survivor in the equivalent table above. It selected the listed locations using
`--re`, limited workers to two, and passed `--lib` and
`--test=mutants_4_foster_normal` as cargo arguments for both build and test phases.
The focused run passed 29 unit tests and all three new integration tests;
the integration test binary finished in less than 0.01 seconds.

The second broad sweep also passed its unmutated baseline, but was interrupted
to leave time for the project gate within the 40-minute session limit.
The full 598-mutant sweep remains incomplete; the six/nine result above is
for the complete requested 15-site selection.

The project gate passed workspace and no_std host tests, documentation, lint and
fixture checks, microcontroller builds, C checks, Go static analysis, race tests,
and benchmarks. Its first attempt encountered a read-only staticcheck cache;
a rerun with writable caches under `target/` passed that stage. The session
cutoff interrupted the rerun during Go cross builds, before the remaining
binding checks and `GATE GREEN`. Full gate completion remains unverified.
