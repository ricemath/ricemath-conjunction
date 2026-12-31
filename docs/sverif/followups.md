# Independent verification follow-ups

This is a repair disposition, not a new independent grade. The complete task is still
open: several matrices and audits below can be completed in this repository but are
not supplied by the present repair. They are not claimed impossible. Existing 30-API
coverage does not establish coverage of later additions to the public API.

| Finding | Disposition | Proof or remaining work |
|---|---|---|
| F1 | repaired in part; open | 876 nonfinite/adjacent-multifault rows and 58 exact-input O boundary rows per type; tests/sverif.rs::d3_all_api_nonfinite_and_multifault_matrix and ::d3_fresh_geometry_boundary_neighbors. Finite special values, all output overflows and the remaining property/audit matrices below are still required. |
| F2 | repaired previously | Historical binding recheck records the retained MATLAB staging test and successful gate. No MATLAB change in this repair. |
| F3 | repaired previously | tests/sverif.rs::d2_known_upper_quantile_near_half_f64 is active and passes. |
| F4 | repaired | spec/pc_shape.yaml P, dod.md D4.16 and src/alfano.rs public usage docs state the conditional ratio/order; d6_public_shape_ordering_contract failed on the retained public wording and passes after repair. tests/sverif.rs::d6_shape_ordering_contract failed before the wording repair; ::d4_orientation_scale_bounds_major_axis and ::d4_orientation_scale_major_axis_ratio prove the relation and both orderings. No formula changed. |
| F5 | repaired previously | tests/sverif.rs::d3_ellipsoid_tangent_repeated_root_bits is active and passes. |

The R4 follow-ups retain these requirements:

- R4-1: nonfinite component coverage is repaired; generate independent classifications
  for signed zero, negatives, smallest/largest subnormals, MIN_POSITIVE and finite
  extrema for every argument. A finite valid input needs an O result/bound or a
  documented representability error, not a status learned from Rust.
- R4-2: adjacent multifault precedence is repaired for all 30 APIs; still add a complete
  output-overflow inventory and public witnesses for every reachable output error.
- R4-3: PSD and c1/c2 minor neighbors are repaired. Smallest-axis tie neighbors are now repaired by
  d3_fallback_smallest_axis_tie_neighbors. Both correlation signs for every encounter consumer are repaired by
  d3_pc_both_correlation_signs; screen endpoint neighbors are repaired by sverif_screen. Preserve spec k; report conditioning or representability failures.
- R4-4: repaired: `d3_inverse_iteration_witnesses_both_types` checks
  `f64::from_bits(78)` and `f32::from_bits(3)` for both inverses, the exact
  eight-step NoValue reason, and successful midpoint calls after failure.
  The original 518-input scan remains active; its f64 subset ends at bit 64
  above zero and did not cover this witness. No unreachability claim is made.
- R4-5: repaired; the current task expressly authorizes the spec/doc correction.

No `#[ignore]` remains in tests/sverif.rs. Do not add an ignore for missing evidence.
The focused command is `mw-test --full tests/sverif.rs`; also run the same Rust target
with --no-default-features and tests/pc_shape.rs. Factory validation must run the
unchanged full gate; this session was instructed not to run it.

Every current SKIPPED/no statement is inventoried below. Rows marked repaired now cite the added proof; all other rows remain open for
the specific missing evidence they name. In particular,
external-source audits cannot be completed from unread/unavailable source texts, while
missing repository tests and audits require further work rather than outside input.

| Statement | Proof, remaining work or repository limit |
|---|---|
| D1.12 | repaired: d1_root_types_fields_and_traits_both_types constructs all seven C5 records and every field in both precisions, checks Copy/Clone/Debug/PartialEq; d1_error_and_version_contract checks all three Error variants, Display and core::error::Error. src/error.rs retains #[non_exhaustive]. Units/meaning are read in src/types.rs against PLAN.md C5. |
| D1.14 | repaired: root imports in tests/sverif.rs compile the original fourteen functions, seven records, Error and Float; d1_error_and_version_contract asserts VERSION equals env!("CARGO_PKG_VERSION"), replacing the nonempty-only check. |
| D1.18 | Partial: Cargo.toml has libm and the owner-authorized num_core dependency, and no dev-dependency; src/lib.rs forbids unsafe, float tests check libm; std/no_std tests and thumb build pass. Allocation search found no Vec/Box/alloc use; full call-path audit remains absent. |
| D3.1 | Repaired nonfinite subset: d3_all_api_nonfinite_and_multifault_matrix replays all argument components of all 30 original APIs in both types (876 rows/type including adjacent multifaults). Allowed infinities remain in normal limit tests. Signed-zero, finite subnormal/normal/extreme and negative-value classification for every component remains unwritten; no complete special-value claim. |
| D3.2 | Repaired multifault subset: d3_all_api_nonfinite_and_multifault_matrix checks each adjacent NaN pair, first-invalid names, all 30 APIs and both types. RTN covariance passthrough is c as documented. A complete output-overflow matrix remains unwritten. |
| D3.3 | repaired: d3_fallback_smallest_axis_tie_neighbors covers all three pairwise smallest-axis ties, their immediate representable neighbors, both velocity signs and a three-way tie in both types. The independently projected coordinate axis is checked directly; identity-covariance encounter projection checks the consumer. d3_geometry_edges_both_types retains equal-velocity and head-on checks. |
| D3.5 | repaired: tests/sverif.rs::d3_pc_both_correlation_signs checks all eleven encounter consumers and all sixteen result fields at both signs of correlation 1-2^-12 (eigenvalue ratio 8191), both caller types, against fresh exact-input O/S/X with existing bounds. Existing field/negative-definite and next-representable boundary matrices retain invalid-input proof. |
| D3.11 | repaired: tests/sverif.rs::d3_inner_iteration_reachability_bound and docs/sverif/iteration-limits.md bound the lower-gamma tail before 14000 steps and establish input-independent Foster node convergence for both sealed types. Public Chan Poisson-mixture and Foster composite-quadrature NoConvergence witnesses remain active. No limit was changed. |
| D3.12 | Partly repaired: d3_pc_complete_field_precedence_and_negative_definite checks all encounter fields before radius and extra arguments for all nine Pc APIs in both types, zero/negative diagonals, positive-determinant negative-definite matrices, and determinant failure before invalid radius. d3_pc_errors_thresholds_both_types retains zero-miss, scale/threshold and output errors. A public zero-eigenvalue shape representability witness after successful input validation remains unestablished; no domain change is made. |
| D3.13 | repaired: tests/sverif_dilution.rs::adjacent_thresholds_f64/adjacent_thresholds_f32 check exact adjacent thresholds below/at/above the computed maximum for three dyadic geometries per type. Below-maximum roots agree with independent Lambert-W O and log-density bisection S under k=64 condition bounds; roots straddle the maximum, coincide bitwise at it, and above gives the exact NoValue reason. |
| D3.14 | repaired: tests/sverif_screen.rs::screen_endpoints_f64/::screen_endpoints_f32 replay 108 generated rows/type for every screen argument's signed zeros, negative values, smallest/largest subnormals, MIN_POSITIVE, finite extrema and adjacent zero/one/tangency/apsis-selection boundaries. Independent 800-digit O/S routes supply results, analytic condition bounds and output-overflow decisions; tests/screen.rs::duration_representable_extreme_scales exposes and guards the repaired squared-chord underflow/overflow. |
| D3.18 | repaired: tests/sverif.rs::d3_inverse_iteration_witnesses_both_types checks f64::from_bits(78) and f32::from_bits(3) for both inverse APIs: the public call returns NoValue with the exact eight-step reason, then a midpoint call succeeds. Existing endpoint, branch-neighbor, monotonicity, symmetry and round-trip checks remain active. |
| D3.19 | RTN/ellipsoid subset now covers caller-rounded collinearity, adjacent tangency and tiny velocity in both types; all-function cross-precision extreme/determinant coverage remains outside this task. |
| D3.20 | Pc scope complete for all three variants: invalid fields/radii, zero-miss/overflow NoValue, public Chan Poisson and Foster quadrature NoConvergence. Complete all-30-API coverage remains outside this recheck. |
| D4.4 | repaired: d4_all_pc_coordinate_reflections checks all nine Pc APIs, every output field, and all three nontrivial coordinate reflections in both types; reflecting one coordinate also reverses sxz. Existing d3_pc_errors_thresholds_both_types checks unclipped approximation outputs above one. |
| D4.7 | repaired: d4_foster_propagated_density_limit bounds Pc/(area*density(0)) by exp(+-b), with b=|C^-1 m| r + trace(C)/det(C) r^2/2. The disk log-density bound is derived in the test; rounding adds the existing Foster k=256 and small-radius k=64 budgets. Four shrinking radii in both types satisfy the bound and decreasing discrepancy. Existing Foster tests retain probability bounds/monotonicity and fresh O/S/X cases. |
| D4.18 | Both-type simultaneous length/time transformations now cover RTN relative/miss/encounter outputs and ellipsoid roots/duration, including position, velocity and projected covariance. Frame and covariance rotations also have separate fresh O/S/X and geometric checks. Whole-library speed/probability transforms remain outside this task. |
| D5.1 | Present inventory: C 30 functions x 2 precisions (header/symbol gate and C smoke); wasm 30 x 2 (replay.mjs and check-types.mjs); pure Go 30 generic functions (TestEveryRustFunctionHasAGoFunction); cgo 17 x 2 (TestExportedFunctions); Python ctypes 30 x 2 (test_every_function_covered). The 13 core additions have no cgo export. Pending task ids and pyo3/SIMD evidence are unavailable; no REST access is authorized. Absence is not a defect. |
| D5.4 | Partly repaired: capi/tests/sverif.rs::public_chan_convergence_f64/f32 exercise actual public NoConvergence, exact reason, untouched outputs, null detail and successful detail recovery. Existing capi unit test tests::panic_preserves_output injects a panic through the boundary helper and verifies status 5/details/output preservation. Existing smoke tests cover InvalidInput/NoValue/null pointers. No current core variant can produce UnknownError through a public numeric call; that fallback is for a future Error variant. No public panic-injection hook is added. Full transport-path audit remains open. |
| D5.5 | repaired: capi/tests/replay.rs::{wide,narrow} now inventory all 30 original APIs, replay every output field against core bits and full details, preserve marker outputs on every failure, and use four concurrent callers. nan_gives_the_position checks all 228 components with adjacent multifaults; null_pointer_matrix checks every pointer argument with all readable inputs NaN, including null detail. RTN covariance errors now retain C argument 3/4 and core field/reason. No later API coverage is inferred. |
| D5.10 | Partly repaired: wasm/tests/replay.mjs now observes a public Chan NoConvergence in both precisions with exact status/code/input/reason, clears a prior successful result and verifies recovery. Existing replay covers first-invalid lo, bad call names/counts/numbers, oversize buffers and status-name decoding. Public panic/unknown-error witnesses and a complete transport-path audit remain absent; numeric status-name decoding alone does not prove reachability. |
| D5.11 | repaired: go/approach_test.go::TestClosestApproachReplayF64/F32 replay 698 encounter_rtn O/X rows per type (154 errors, 544 X), covering EncounterPlaneRtn, RelativeStateRtn and MissVectorRtn, plus seed and rtn geometry. TestGauss2ReplayF64/F32 supply the remaining geometry/density contracts. The earlier missing-extension inventory was stale. |
| D5.12 | repaired: go/alfano_test.go::TestPcChanPcMaxSmallRadiusReplayF64/F32 independently check stored O/X for all five shape/dilution additions: 56 dilution rows/type and 290/273 shape rows, including invalid rows and endpoint properties. The existing Foster and square replays cover the other probability methods. The earlier missing-extension inventory was stale. |
| D5.14 | repaired: go/types_test.go::TestAllPublicRecordsBothPrecisions constructs all seven original records with every field assigned in both float32 and float64, using typed values and checking independent comparable copies. TestStateFloatHelpers checks precision operations and constraints; go/conjunction_test.go::TestVersionAndModule and TestErrors verify version, all three typed error fields, exact error text and wrapped distinctions. |
| D5.15 | go/cgo/conjunctioncgo_test.go::TestExportedFunctions checks all 17 base declarations and F32 forms; TestFixtureAgreement compares these to pure Go and stored O bounds after input rounding. The 13 later APIs are absent from cgo. Pending task-id/subset evidence is unavailable and remains SKIPPED, not classified as a binding defect. |
| D5.16 | go/cgo/conjunctioncgo_test.go::TestFixtureAgreement checks invalid kind/name; TestConcurrentCallDetails now compares full error text (including reason) as well as identity/result bits across eight workers in both precisions. A real public NoConvergence witness and C-only transport failures through cgo remain unresolved; no simulated core error closes them. |
| D5.17 | python/tests/test_replay.py::test_fixture_rows_replay/test_every_function_covered check all 30 APIs and _f32 forms against native status/field/result bits and match the public export set. test_part1.py::test_public_stubs checks declared parameters for its function inventory; full all-60 keyword/signature/type inventory remains unresolved. Existing scalar/dataclass/vector replay verifies flattened results, not every declared return type. |
| D5.18 | python/tests/test_part1.py::test_error_details and test_part2.py::test_error_details compare real InvalidInput/NoValue fields to C. test_replay.py::test_concurrent_error_details now compares all public detail attributes for real InvalidInput/NoValue failures across eight workers. test_threads.py::test_concurrent_calls_equal_serial_bits covers the full stream. Public NoConvergence and actual null/panic/unknown transport exception witnesses remain unresolved. |
| D5.19 | C/wasm/Python native bit replay is ABI/precision evidence, not an independent O/S/X route. go/cgo::TestFixtureAgreement independently checks stored O bounds for its 17 functions; pure Go replay helpers check stored O/X as cited in D5.11-13. Full all-surface/domain/validation-order coverage and fresh independent mathematical routes remain unresolved. No fixture was changed and no method substitution is inferred from missing evidence. |
| D6.1 | Units and covariance domains are described in src/types.rs, module docs and specs; no complete every-item/field/constant documentation inventory was established. |
| D6.2 | PROVENANCE.md and the read specs declare no source text read and missing locators; complete item-by-item citation audit remains absent. No external source text was read in this recheck. |
| D6.3 | No complete every-function comparison of documented caller-type versus f64-coefficient evaluation paths was established; fixture agreement is not proof of the precision-policy implementation. |
| D6.4 | check_fn_docs reports all sections for 30 functions and 29 core doctests pass; this does not establish one executable example for every public type, field and constant. |
| D6.5 | PLAN.md distinguishes Chan isotropic, Foster disk, square and small-radius approximations; no every-API documentation audit of values above one was established. |
| D6.6 | F4 contradictory shape wording repaired and guarded by d6_shape_ordering_contract. A complete every-extension doc-to-contract audit remains unwritten; this repair is not that audit. |
| D7.3 | F1: fresh replay lacks complete O/S/X and all-function P routes; wrapper/native bit agreement is explicitly not counted as an independent mathematical route. |
| D7.4 | Separate f32/f64 data replay passes; complete generator audit for every independently rounded domain/error row remains incomplete. |
| D7.5 | Fixture exclusions remain in PLAN.md; fresh all-function D3 coverage beyond those exclusions is absent and is not claimed. |
| D7.6 | Partial: omission search in tests, capi/tests, wasm/tests, go and python/tests found the two historical sverif ignores, linked to F3/F4. Recheck 3 after fixes: tests/sverif.rs has no `#[ignore]` (24 passed, 0 ignored). Complete build-feature/platform conditional inventory remains incomplete. |
| D7.8 | replay_guard passes injected-result/error-name/cancellation checks. It does not mutate each property assertion for both precisions; complete property sensitivity inventory remains absent. |

## Packaged verification repair

Repaired: tests/sverif/dod.md and tests/sverif/followups.md link to the canonical
documents, which Cargo stores as regular members under its existing tests/**
include. Before repair the unpacked crate had two missing-document failures;
after repair all 29 sverif tests passed. Archive contents matched both canonical
documents byte for byte; checkout std/no_std replays and five pc_shape tests passed.
This packaging repair leaves the mathematical/audit omissions above open.

## Screen finite-endpoint repair

D3.14 is repaired: `python3 -I tools/sverif/screen_points.py` writes 108 O/S
records per precision; `mw-test --full tests/sverif_screen.rs tests/screen.rs`
replays them. The generated file groups each precision on one physical line,
with pipe-separated records. O uses conic apsides and a factored chord; S uses
conic radii and normalized quadratic roots, both at 800 digits. Classification
follows signature order. The k=32 analytic condition bound covers max/min ties;
below the rounding floor replay requires the independently rounded result bits.

The red regression returned zero instead of two at MIN_POSITIVE radius and equal
speed. Normalized chord factors and ordered division repair underflow/overflow.
Rust, C and pure Go extreme-scale regressions now pass. Original fixture bounds
and iteration limits are unchanged; no ignore or lint exception is added.

F1 remains open for non-screen finite matrices and output-error inventory.
The later continuation below repairs the Pc/dilution boundaries and inner iteration reachability. D5/D6/D7 omissions
remain as inventoried above. These require further repository work; they are not
impossibility claims. No new grade is assigned. The full gate is a factory check.

## C transport and public documentation continuation

Repaired D5.5: `mw-test --full capi/tests/replay.rs capi/tests/sverif.rs -p
ricemath-conjunction-capi --lib` passes the C unit, replay and public witness
checks. The new inventory assertion first failed with 17 versus 30 functions.
The expanded argument matrix then exposed RTN covariance error codes lacking
argument positions. Both precision suites now require argument 3/4, preserving
core `c`, `c1` or `c2` field names and reasons. Null checks run before malformed
input reads; failures preserve all output marker bits. Native comparison is
transport evidence and is not counted as an independent mathematical route.

F4 public wording is repaired by `d6_public_shape_ordering_contract` and the
existing numerical shape-order tests. Generated number forms were refreshed
through their generator. D5.11/D5.12 are repaired evidence inventories: existing
Go extension replays already exercise their independently generated O/X rows;
no missing Go implementation was inferred or added.

The invalid-point generator now packs records by precision, using the same
pipe-separated convention as screen points. It retains exactly 876 nonfinite
and adjacent-multifault records per precision; replay requires that exact count.
No reference, domain classification or tolerance is removed by packing.

F1 and the other statements still marked partial/open above require further
repository work. In particular: finish non-screen finite-special matrices and
overflow witnesses, remaining
binding transport/signature audits, and item-by-item documentation and evidence
audits. The continuation below repairs the Pc correlation/dilution boundaries
and fixed inner iteration reachability. Those are unfinished work,
not claims that the repository cannot support them. Full gate validation is
reserved for the factory; no new grade or full-gate result is assigned here.

The same nested RTN covariance status mapping is repaired in wasm, which
supplies the Python native replay stream. `wasm/tests/sverif.rs` first failed
in both precisions (code 1 instead of 769). Its active tests now require the
owning C argument for each covariance component and negative diagonal, retain
field `c`, and require empty output after failure.


## Correlation, dilution and iteration continuation

Repaired D3.5: `python3 -I tools/sverif/correlation_points.py` generates 64
fresh O/S/X field rows, rounded separately for f32/f64, with both correlation
signs and eigenvalue ratio 8191. It calls the existing oracle routes and bound
construction. No core result is used to choose a bound. The new regression
first failed because this evidence file was absent, then passed after generation.
Seed fixtures, their manifest and tolerances are unchanged.

Repaired D3.13: `python3 -I tools/sverif/dilution_neighbors.py` generates 18
neighbor rows. The at/above classifications explicitly refer to the caller-type
computed maximum; below-maximum roots use 100-digit Lambert W and independent
log-density bisection. Their condition scale is |k| + sum |a_i dk/da_i|, with
k=64. Both Rust tests first failed without the generated evidence and now pass.
The independent generator does not call the crate.

Repaired D3.11: `d3_inner_iteration_reachability_bound` checks the premises and
the tail bound derived in iteration-limits.md. The inner gamma and Legendre
failure branches cannot be selected by a public input under the fixed limits;
the two reachable outer iteration failures retain public regression witnesses.
This replaces the prior missing-witness claim with its reason, without changing
an iteration count or adding a test hook.

Repaired the Chan method page's error sentence: it incorrectly said NoValue for
series exhaustion. `d6_chan_method_iteration_error` failed on that sentence and
passes after it names NoConvergence. The test includes the method through a
packaged tests/sverif link, following the existing document packaging convention.
The complete D6 audits remain open; this sentence fix does not close them.

Focused validation: std/no_std sverif, dilution and shape tests, changed-target
clippy, Python lint and the fixture/lint/document gate steps. Full gate remains
reserved for the factory. No new grade is assigned. Remaining repository work:
non-screen finite-special matrices, output-overflow inventory, all-function
cross-precision extremes, remaining
binding signatures/transport/tolerance audits, and item-by-item D6/D7 audits.
These are unfinished repository work, not claims of impossibility.

## Inverse iteration reachability repair

Repaired D3.18/R4-4: the f64 public witness is `f64::from_bits(78)`, beyond
what the original scan examined. `d3_inverse_iteration_witnesses_both_types`
asserts both inverses' exact NoValue reason in both precisions and successful
midpoint recovery. `d7_inverse_iteration_disposition_matches_witnesses` first
failed on the obsolete SKIPPED statement and passes after this repair.
Reproduce with `cargo test --offline --locked -j 2 --test sverif`, also with
`--no-default-features`. No algorithm or iteration limit changed. Other finite
matrices and binding/document/evidence audits above remain unfinished work.

## Go public-record inventory repair

Repaired D5.14: `TestAllPublicRecordsBothPrecisions` constructs all seven
original public records with every field assigned in both precisions and
checks value copying. Scalar assignments are explicitly T-typed, so a field
silently changed to a concrete precision cannot compile. The existing error
and version tests check all three error records, exact messages, wrapping,
version and precision helpers. `d7_go_type_inventory_disposition` failed on
the old SKIPPED statement before its correction. This is binding type/transport
evidence; it is not an independent mathematical oracle route.

## Author post-check report limitation

The supplied `changed-files` post-check reports `Structured report unavailable:
ValueError`, with no repository path or traceback. Focused Rust clippy, rustfmt,
Ruff and lint-standard checks pass; no source lint failure was reproduced.
This does not establish that the external report-generation failure is repaired.
The factory must rerun that check with its structured diagnostics available.

This continuation's validation: 54 focused Rust tests in std mode, 42 sverif
tests in no_std mode, 40 C tests, two wasm tests and the focused Go type/error/
version and screen tests pass. The fixture manifest, spec, bibliography, public
function documentation and lint-standard checks pass. The full project gate
remains reserved for the factory, as required for this session.
