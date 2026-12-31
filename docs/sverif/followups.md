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
| F4 | repaired | spec/pc_shape.yaml P and dod.md D4.16 state the conditional ratio/order. tests/sverif.rs::d6_shape_ordering_contract failed before the wording repair; ::d4_orientation_scale_bounds_major_axis and ::d4_orientation_scale_major_axis_ratio prove the relation and both orderings. No formula changed. |
| F5 | repaired previously | tests/sverif.rs::d3_ellipsoid_tangent_repeated_root_bits is active and passes. |

The R4 follow-ups retain these requirements:

- R4-1: nonfinite component coverage is repaired; generate independent classifications
  for signed zero, negatives, smallest/largest subnormals, MIN_POSITIVE and finite
  extrema for every argument. A finite valid input needs an O result/bound or a
  documented representability error, not a status learned from Rust.
- R4-2: adjacent multifault precedence is repaired for all 30 APIs; still add a complete
  output-overflow inventory and public witnesses for every reachable output error.
- R4-3: PSD and c1/c2 minor neighbors are repaired. Smallest-axis tie neighbors are now repaired by
  d3_fallback_smallest_axis_tie_neighbors. Still add both correlation signs for
  every encounter consumer and all screen endpoint neighbors. Preserve spec k; report conditioning or representability failures.
- R4-4: repaired f32 witness: `f32::from_bits(3)` reaches the eight-step NoValue error
  for both inverses. The bounded scan examines 518 inputs per type (including duplicates)
  within 64 IEEE bit units of 0, 1/4, 1/2, 3/4 and 1. It finds four f32 failing calls,
  zero f64 failing calls. No f64 witness or unreachability proof is supplied. The
  implementation documents NoValue for inverse failure, so expecting NoConvergence
  for this path would be incorrect. No owner decision is inferred from a finite scan.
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
| D3.5 | New exact-input O neighbors cover mahalanobis_2d and pc_small_radius at positive correlation; the all-API nonfinite matrix also checks every encounter component. Fresh valid near-singular points for every Pc consumer and both correlation signs remain unwritten. |
| D3.11 | Partial: new public Chan Poisson-mixture witnesses in f32/f64 and four Foster composite-quadrature witnesses in f64 are observed. Public Legendre-node and Chan lower-gamma iteration-limit witnesses remain unestablished; no claim of unreachable branches. |
| D3.12 | Partly repaired: d3_pc_complete_field_precedence_and_negative_definite checks all encounter fields before radius and extra arguments for all nine Pc APIs in both types, zero/negative diagonals, positive-determinant negative-definite matrices, and determinant failure before invalid radius. d3_pc_errors_thresholds_both_types retains zero-miss, scale/threshold and output errors. A public zero-eigenvalue shape representability witness after successful input validation remains unestablished; no domain change is made. |
| D3.13 | Partial: d3_pc_errors_thresholds_both_types checks coincident endpoints at the computed maximum, straddling endpoints below it, residuals, and NoValue above it in both types. Fresh independent endpoint O/S/X bounds pass; adjacent-ULP probes are not retained in this consolidated harness. |
| D3.14 | repaired: tests/sverif_screen.rs::screen_endpoints_f64/::screen_endpoints_f32 replay 108 generated rows/type for every screen argument's signed zeros, negative values, smallest/largest subnormals, MIN_POSITIVE, finite extrema and adjacent zero/one/tangency/apsis-selection boundaries. Independent 800-digit O/S routes supply results, analytic condition bounds and output-overflow decisions; tests/screen.rs::duration_representable_extreme_scales exposes and guards the repaired squared-chord underflow/overflow. |
| D3.18 | d3_inverse_bounded_endpoint_scan checks offsets 0..64 IEEE bit units above/below 0, 1/4, 1/2, 3/4, 1 (518 valid inputs/type, duplicates retained), for both inverse APIs. f32 bits 3 is a public eight-step failure returning NoValue, not NoConvergence; four failing calls total. No f64 witness in this finite scan; unreachability is not established. |
| D3.19 | RTN/ellipsoid subset now covers caller-rounded collinearity, adjacent tangency and tiny velocity in both types; all-function cross-precision extreme/determinant coverage remains outside this task. |
| D3.20 | Pc scope complete for all three variants: invalid fields/radii, zero-miss/overflow NoValue, public Chan Poisson and Foster quadrature NoConvergence. Complete all-30-API coverage remains outside this recheck. |
| D4.4 | repaired: d4_all_pc_coordinate_reflections checks all nine Pc APIs, every output field, and all three nontrivial coordinate reflections in both types; reflecting one coordinate also reverses sxz. Existing d3_pc_errors_thresholds_both_types checks unclipped approximation outputs above one. |
| D4.7 | repaired: d4_foster_propagated_density_limit bounds Pc/(area*density(0)) by exp(+-b), with b=|C^-1 m| r + trace(C)/det(C) r^2/2. The disk log-density bound is derived in the test; rounding adds the existing Foster k=256 and small-radius k=64 budgets. Four shrinking radii in both types satisfy the bound and decreasing discrepancy. Existing Foster tests retain probability bounds/monotonicity and fresh O/S/X cases. |
| D4.18 | Both-type simultaneous length/time transformations now cover RTN relative/miss/encounter outputs and ellipsoid roots/duration, including position, velocity and projected covariance. Frame and covariance rotations also have separate fresh O/S/X and geometric checks. Whole-library speed/probability transforms remain outside this task. |
| D5.1 | Present inventory: C 30 functions x 2 precisions (header/symbol gate and C smoke); wasm 30 x 2 (replay.mjs and check-types.mjs); pure Go 30 generic functions (TestEveryRustFunctionHasAGoFunction); cgo 17 x 2 (TestExportedFunctions); Python ctypes 30 x 2 (test_every_function_covered). The 13 core additions have no cgo export. Pending task ids and pyo3/SIMD evidence are unavailable; no REST access is authorized. Absence is not a defect. |
| D5.4 | Partly repaired: capi/tests/sverif.rs::public_chan_convergence_f64/f32 exercise actual public NoConvergence, exact reason, untouched outputs, null detail and successful detail recovery. Existing capi unit test tests::panic_preserves_output injects a panic through the boundary helper and verifies status 5/details/output preservation. Existing smoke tests cover InvalidInput/NoValue/null pointers. No current core variant can produce UnknownError through a public numeric call; that fallback is for a future Error variant. No public panic-injection hook is added. Full transport-path audit remains open. |
| D5.5 | replay.rs::{wide,narrow}::replay preserve marker outputs on failure, compare details, test null detail on error, and run four concurrent callers; nan_gives_the_position checks 127 component positions per precision. smoke.c::details_f64/details_f32 dirty-fill then verify detail clearing. These replay matrices cover 17 functions; a complete 13-extension failure/null/detail matrix remains unresolved. |
| D5.10 | Partly repaired: wasm/tests/replay.mjs now observes a public Chan NoConvergence in both precisions with exact status/code/input/reason, clears a prior successful result and verifies recovery. Existing replay covers first-invalid lo, bad call names/counts/numbers, oversize buffers and status-name decoding. Public panic/unknown-error witnesses and a complete transport-path audit remain absent; numeric status-name decoding alone does not prove reachability. |
| D5.11 | go/encounter_test.go::TestEveryRustFunctionHasAGoFunction inventories all 30 exports. TestClosestApproachReplayF64/F32, TestGauss2ReplayF64/F32 and cgo/TestFixtureAgreement assert original geometry contracts against stored O tolerances; rtn rows also run in the cgo comparison. A statement-complete independent test inventory for EncounterPlaneRtn/RelativeStateRtn/MissVectorRtn remains unresolved. |
| D5.12 | go/alfano_test.go::TestPcChanPcMaxSmallRadiusReplayF64/F32, foster_test.go::TestPcFosterReplayF64AndProbabilityBounds/TestPcFosterReplayF32AndAgreementWithF64 and screen_test.go::TestApsisGapEncounterDurationPcEqualAreaSquareReplay check stored O/X and properties. TestEveryRustFunctionHasAGoFunction proves exports for the five shape/dilution additions; independent replay assertions for those additions remain unresolved. |
| D5.14 | go/conjunction_test.go::TestVersionAndModule/TestErrors and types_test.go::TestStateTypesArePlainData/TestStateFloatHelpers/TestEncounterChecks assert version, error distinctions, representative copyable records and precision/check rules. Constructed NoConvergenceError in TestErrors tests type behavior only; public-call reachability and a complete field/precision inventory remain unresolved. |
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

The packaged-test failure is repaired. Cargo's existing include list packages
`tests/**` but omits `docs/sverif/dod.md` and `docs/sverif/followups.md`.
The links `tests/sverif/dod.md` and `tests/sverif/followups.md` point to those
canonical documents; Cargo stores their contents as regular archive members.
The tests read those packaged paths and retain every original assertion.

Before repair, the unpacked crate failed `d6_shape_ordering_contract` and
`d7_open_findings_have_dispositions` with missing-file errors (27 passed,
2 failed). The repaired crate passes all 29 `sverif` tests. The archive member
contents were compared byte for byte to both canonical documents before replay.
Checkout std and no_std `sverif` pass all 29 tests, and no_std `pc_shape`
passes all 5 tests. The full gate remains a factory check. This packaging
repair does not close the mathematical and audit omissions inventoried above.

## Retained review continuation

Repaired: D1.12, D1.14, D3.3, D4.4 and D4.7, with the test identifiers in
those rows. D5.4/D5.10 now have public NoConvergence witnesses and exact recovery
checks, but retain their other limits. F1 and all other unmarked rows remain open.
The continuation changes verification evidence only; numerical results are unchanged.
Focused commands are `mw-test --full tests/sverif.rs`,
`cargo test --offline --locked -j 2 --no-default-features --test sverif --test pc_shape`,
`cargo test --offline --locked -j 2 -p ricemath-conjunction-capi --test sverif`,
and `node wasm/tests/replay.mjs` after the gate's wasm build and native replay steps.
The full gate remains a factory obligation.

## Closure limits (this continuation)

No code is changed and no numerical result changes. The focused run of `tests/sverif.rs`
and `tests/pc_shape.rs` passes (35 tests, 0 ignored). D6.2 and the external-source
audits cannot be closed in this repository: no source text is present offline.
The other open rows need new matrices or audits that are not written here; they stay open.

## Screen finite-endpoint repair

D3.14 is repaired by `python3 -I tools/sverif/screen_points.py` and
`mw-test --full tests/sverif_screen.rs tests/screen.rs`. The new generator is
independent of the code under test and writes 108 rows per precision. It uses
800 decimal digits to retain differences between finite extrema and subnormals.
Its O route uses conic apsides and a factored chord; S uses conic radii and
normalized quadratic roots. It classifies invalid inputs in signature order and
reports NoValue only when the exact duration or gap exceeds the caller's range.
The k=32 bound uses an analytic condition scale; the apsis max/min tie uses a
conservative bound covering either selected branch. Below the rounding floor,
replay requires exact bits of the independently rounded result.

The red regression returned zero instead of two for a central crossing with
radius and speed equal to MIN_POSITIVE. The repair normalizes chord factors
before square roots and orders the final ratio to retain short chords and
subnormal durations. Rust and pure Go now return two for equal radius/speed at
MIN_POSITIVE, minimum subnormal and maximum finite values. C regressions check
the same result through both ABI precisions. No new ignore or lint exception is
introduced, and original fixture bounds are unchanged.

F1 remains open for all-API finite-special matrices beyond the two screen APIs,
output-error inventory, remaining near-singular Pc and dilution endpoints, and
independent iteration-limit reachability evidence. The D5/D6/D7 inventories above
also remain incomplete. These are concrete continuation requirements, not
repository impossibility claims. This repair assigns no verification grade.
