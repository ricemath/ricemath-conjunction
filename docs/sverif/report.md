# SVERIF recheck 1: verification after the oracle-check row

Base: db41acdf7af51db46e69ceff1482415b3acd53e3. Date: 2026-12-06.
All 105 prior statement IDs are retained. A partial check remains SKIPPED when any required proof is missing; passing fixture or wrapper tests are not fresh independent mathematical verification.
The default isolated Python import still fails (ModuleNotFoundError: mpmath). The supplied oracle environment runs mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 with `-I`; no installation or network was used.

| ID | Result | Evidence |
|---|---|---|
| D1.1 | yes | Existing tests in tests/{approach}.rs compile and replay both float types in the workspace test run; check_specs reports 30 functions consistent with 15 specs. |
| D1.2 | yes | Existing tests in tests/{gauss2}.rs compile and replay both float types in the workspace test run; check_specs reports 30 functions consistent with 15 specs. |
| D1.3 | yes | tests/sverif.rs::d1_normal_signatures_both_types compiles all five normal signatures with explicit Result<T, Error> for f32 and f64; passes. |
| D1.4 | yes | Existing tests in tests/{encounter}.rs compile and replay both float types in the workspace test run; check_specs reports 30 functions consistent with 15 specs. |
| D1.5 | yes | Existing tests in tests/{foster, chan, square, alfano}.rs compile and replay both float types in the workspace test run; check_specs reports 30 functions consistent with 15 specs. |
| D1.6 | yes | Existing tests in tests/{screen}.rs compile and replay both float types in the workspace test run; check_specs reports 30 functions consistent with 15 specs. |
| D1.7 | yes | Existing tests in tests/{rtn}.rs compile and replay both float types in the workspace test run; check_specs reports 30 functions consistent with 15 specs. |
| D1.8 | yes | Existing tests in tests/{encounter_rtn}.rs compile and replay both float types in the workspace test run; check_specs reports 30 functions consistent with 15 specs. |
| D1.9 | yes | Existing tests in tests/{ellipsoid}.rs compile and replay both float types in the workspace test run; check_specs reports 30 functions consistent with 15 specs. |
| D1.10 | yes | Existing tests in tests/{pc_dilution, pc_shape}.rs compile and replay both float types in the workspace test run; check_specs reports 30 functions consistent with 15 specs. |
| D1.11 | yes | tests/sverif.rs::d1_normal_signatures_both_types compiles all five normal signatures with explicit Result<T, Error> for f32 and f64; passes. |
| D1.12 | SKIPPED | Partial: src/types.rs and src/error.rs retain public Copy types and non_exhaustive Error; gate compiles users. Complete trait/field assertion against C5 is absent from tests/sverif.rs. |
| D1.13 | yes | Read src/float.rs: private sealed trait implemented only for f32/f64; listed constants and operations are present. float unit tests pass in std and no_std gate runs. |
| D1.14 | SKIPPED | Partial: src/lib.rs re-exports the original API and VERSION uses CARGO_PKG_VERSION; doctests compile root imports. No explicit seven-type/root-import inventory test in tests/sverif.rs. |
| D1.15 | yes | python3 -I tools/check_specs.py: 15 specs, 30 functions, 30 implemented, all consistent. Search of src/ for todo!, unimplemented!, panic! found no matches; implementations execute in the gate. |
| D1.16 | yes | PLAN.md Scope/Design points and src/lib.rs describe linear motion and 2-D short encounters; extension shape spec is implemented. No upstream-comparison claim is made by this recheck. |
| D1.17 | yes | No upstream inventory is available in PROVENANCE.md or supplied inputs; complete upstream coverage remains unverified. No upstream text or external implementation was read. |
| D1.18 | SKIPPED | Partial: Cargo.toml has only libm and no dev-dependency; src/lib.rs forbids unsafe, float tests check libm; std/no_std tests and thumb build pass. Allocation search found no Vec/Box/alloc use; full call-path audit remains absent. |
| D2.1 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.2 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.3 | SKIPPED | Partial: 8 fresh mass rows replay, but generator parses decimal inputs and replay applies 256 eps |O| instead of k=32 condition scale; density-quadrature S and X for these fresh rows are absent (F1/F3). |
| D2.4 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.5 | yes | Pc recheck: d2_pc_fresh_points_both_types replays six fresh Foster geometries per precision against principal-axis O, conditional S and tightly toleranced SciPy X, with k=256 condition-scaled bounds. |
| D2.6 | yes | Pc recheck: six fresh Chan cases per precision pass k=128 condition bounds against Poisson/gamma O, Rice-integral S and ncx2 X. These validate the equal-area isotropic model, not the anisotropic disk. |
| D2.7 | yes | Pc recheck: both pc and k of pc_max_small_radius pass six fresh O/S/X cases per precision, k=64 condition-scaled bounds; S locates the log-scale stationary point. |
| D2.8 | yes | Pc recheck: six fresh square cases per precision pass k=128 condition bounds against erfc-product O, density-quadrature S and numpy/SciPy X. |
| D2.9 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.10 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.11 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.12 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.13 | yes | Pc recheck: scaled Pc and both dilution endpoints pass fresh independently rounded O/S/X cases in both types; Lambert-W O, bracketed log-density S, SciPy Lambert-W/brentq X. Extension bounds follow the independent typed numpy mirror rule. |
| D2.14 | yes | Pc recheck: orientation min/max and both fields of both shape maxima pass fresh O/S/X cases in both types. S uses eigsy and numerical stationary points. F4 property contradiction remains open. |
| D2.15 | SKIPPED | Partial: read-only --audit-quantiles prints 34 exact binary-input O/X rows at 60 result digits and k=64. Stored replay still uses decimal O and a common relative bound; S and complete error recording are absent (F3). |
| D3.1 | SKIPPED | No per-argument/component matrix of signed zeros, subnormals, extrema, NaNs and infinities for all 30 APIs exists in tests/sverif.rs; passing fixture errors are partial coverage. |
| D3.2 | SKIPPED | Existing Chan/Foster/RTN tests check selected first-invalid fields; no all-function multifault and output-overflow matrix was supplied or run. |
| D3.3 | SKIPPED | approach fallback/zero-speed unit tests and fixture replay pass; fresh probes on both sides of every smallest-axis tie are absent. |
| D3.4 | SKIPPED | principal_rules, eigenvalue properties and fixture replay pass; fresh next-representable PSD-boundary O samples are absent. |
| D3.5 | SKIPPED | Encounter consumer error fixtures pass; every consumer and both near-singular correlation limits lack fresh independent O checks. |
| D3.6 | SKIPPED | tests/encounter.rs bad_covariance_and_zero_velocity and fixtures pass; no fresh full c1/c2 covariance-minor boundary matrix with O. |
| D3.7 | SKIPPED | normal input_rules and sverif error/special-value tests pass; the complete ordered/unordered finite/infinite endpoint matrix is not in the recheck. |
| D3.8 | SKIPPED | normal series_and_erfc_forms_join passes; no fresh adjacent-representable O probes at all three branch switches. |
| D3.9 | SKIPPED | Normal fixture replay and cancellation guards pass; fresh sample uses the wrong tolerance and no independent short-side density integral (F3). |
| D3.10 | yes | Pc recheck: fresh O/S/X rows cover small/large disks, thin covariance and correlation; d3_pc_errors_thresholds_both_types checks radius errors and finite-input overflow in both types. |
| D3.11 | SKIPPED | Partial: new public Chan Poisson-mixture witnesses in f32/f64 and four Foster composite-quadrature witnesses in f64 are observed. Public Legendre-node and Chan lower-gamma iteration-limit witnesses remain unestablished; no claim of unreachable branches. |
| D3.12 | SKIPPED | Partial: all nine Pc APIs reject a nonfinite miss, zero radius and an indefinite covariance in both types; zero miss returns NoValue for maxima/dilution. Exhaustive field precedence and positive-determinant negative-definite rejection remain outside this harness. |
| D3.13 | SKIPPED | Partial: d3_pc_errors_thresholds_both_types checks coincident endpoints at the computed maximum, straddling endpoints below it, residuals, and NoValue above it in both types. Fresh independent endpoint O/S/X bounds pass; adjacent-ULP probes are not retained in this consolidated harness. |
| D3.14 | SKIPPED | screen invalid_eccentricity_and_speed and duration limits pass; no full eccentricity/neighbor endpoint matrix with independent O. |
| D3.15 | SKIPPED | rtn error/rotation fixtures pass; no independent fresh near-collinear and indefinite-covariance validation-order matrix. |
| D3.16 | yes | tests/encounter_rtn.rs edge_cases_f64/f32 and properties_f64/f32 pass for self-state, equal velocity and error propagation. |
| D3.17 | SKIPPED | ellipsoid replay_oracles and equal_axes_and_float_agreement pass; fresh near-tangent/tiny-velocity independent O probes are absent. |
| D3.18 | SKIPPED | sverif normal error/special-value tests pass; endpoint fixtures pass, but inverse iteration-failure witness and complete termination audit are absent. |
| D3.19 | SKIPPED | Independent f32 fixture/data pairs replay; no all-function cross-precision extreme/neighbor matrix for lost separation and determinant rounding. |
| D3.20 | SKIPPED | Pc scope complete for all three variants: invalid fields/radii, zero-miss/overflow NoValue, public Chan Poisson and Foster quadrature NoConvergence. Complete all-30-API coverage remains outside this recheck. |
| D4.1 | yes | tests/approach.rs frame_is_orthonormal_and_holds_the_miss_vector: dot/cross, velocity alignment and propagated miss residuals pass. |
| D4.2 | yes | tests/approach.rs shift_and_swap_keep_the_approach and minimum_f32_and_frame_rule pass; minimum is checked at t +/- dt. |
| D4.3 | yes | tests/gauss2.rs eigenvalues_and_rotation and scaling_rules pass; read trace/determinant/rotation and distance-scaling assertions. |
| D4.4 | SKIPPED | Pc recheck proves unclipped scaled, orientation and maximum outputs above one in both types; a complete all-method mirror inventory remains open. |
| D4.5 | yes | tests/normal.rs mirror_symmetry, masses_add_up and centred_form_agrees pass; bitwise reflection, half-lines, additivity and exact-endpoint comparisons were read. |
| D4.6 | yes | tests/encounter.rs combined_plane_is_positive_semidefinite, isotropic_sum_is_twice_the_scalar, swap_of_covariances_keeps_the_bits and rotation_about_z_keeps_the_plane pass. |
| D4.7 | SKIPPED | Partial: fresh independent O/S/X Foster bounds cover thin/correlated/small/large disks and existing module tests cover bounds and monotonicity. A separate propagated density-limit assertion is not retained in the consolidated harness. |
| D4.8 | yes | The shared typed Pc replay checks equal-determinant/equal-Mahalanobis anisotropic/isotropic Chan pairs and agreement with Foster on the isotropic model in both types, alongside fresh O/S/X rows. |
| D4.9 | yes | Fresh independent O/S/X validates both maximum fields; existing tests/alfano.rs covariance_scaling, maximum_bounds_f64 and maximum_bounds_f32 cover covariance scaling and maximum bounds. |
| D4.10 | yes | tests/square.rs probability_is_in_unit_interval, diagonal_is_the_product_of_two_masses, quarter_turn_keeps_the_probability and probability_rises_with_radius pass. |
| D4.11 | yes | tests/screen.rs apsis_gap_symmetry_and_crossing and encounter_duration_limits_and_scaling pass, including bitwise symmetry and exact speed scaling. |
| D4.12 | SKIPPED | Partial: rtn frame_and_covariance_properties checks handedness, trace and RTN-to-inertial-to-RTN round trip; reverse-direction property and both-type propagated bounds remain incomplete. |
| D4.13 | yes | tests/encounter_rtn.rs properties_f64/f32 pass: bitwise composition, miss norm residual and self-relative zero are asserted for both types. |
| D4.14 | SKIPPED | Partial: ellipsoid equal_axes_and_float_agreement passes both precisions and duration differences; root boundary-equation residuals are not explicitly checked. |
| D4.15 | yes | Existing scale_properties_f64/f32 plus consolidated Pc checks cover endpoint residuals, straddling and maximum equality. Fresh independent Lambert-W, bracketed-root and SciPy rows pass spec bounds. |
| D4.16 | no | F4: d4_orientation_scale_bounds_major_axis fails. At xm=4, zm=0, C=I, r=0.1, both.pc=0.00022992465073215152 < major.pc=0.0007581633246407919. The spec formula and its P claim conflict. |
| D4.17 | SKIPPED | Partial: sverif round-trip/reflection and quantile exact_midpoint tests pass; full monotonicity and independently justified bounds for both types remain incomplete. |
| D4.18 | SKIPPED | No complete simultaneous length/time-unit transformation property covers geometry, covariance, speed, duration and probability; isolated scale properties are partial. |
| D5.1 | SKIPPED | C, wasm, Go, cgo and Python sources/replays exist. No pyo3/SIMD surface was established and no repository task-id evidence for pending functions was supplied; no REST/API access is authorized. |
| D5.2 | yes | Gate compares generated C header to exported symbols and runs C99 smoke test (412 checks); capi/tests/replay.rs compiles both-precision calls against the core API. |
| D5.3 | yes | Gate C99 smoke test passes 412 checks, including utility/error/version calls; header/symbol comparison passes. |
| D5.4 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D5.5 | SKIPPED | Partial: capi/tests/replay.rs compares output bits and detail fields, and concurrent tests pass; complete null-detail/output-on-failure/argument-position matrix was not independently inventoried. |
| D5.6 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D5.7 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D5.8 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D5.9 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D5.10 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D5.11 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D5.12 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D5.13 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D5.14 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D5.15 | SKIPPED | Partial: go/cgo TestFixtureAgreement and TestExportedFunctions pass in the race run. Exact pending-subset/task-id inventory is unavailable; absence is not classified as a binding defect. |
| D5.16 | SKIPPED | Partial: cgo invoke maps all three core kinds and preserves field/reason; TestConcurrentCallDetails passes. Real public NoConvergence transport witness remains absent. |
| D5.17 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D5.18 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D5.19 | SKIPPED | Binding tests are attempted by the gate; wrapper/native agreement alone is not independent O/X. Complete statement-specific ABI/domain/error inventory remains unproven (F1). |
| D6.1 | SKIPPED | Units and covariance domains are described in src/types.rs, module docs and specs; no complete every-item/field/constant documentation inventory was established. |
| D6.2 | SKIPPED | PROVENANCE.md and the read specs declare no source text read and missing locators; complete item-by-item citation audit remains absent. No external source text was read in this recheck. |
| D6.3 | SKIPPED | No complete every-function comparison of documented caller-type versus f64-coefficient evaluation paths was established; fixture agreement is not proof of the precision-policy implementation. |
| D6.4 | SKIPPED | check_fn_docs reports all sections for 30 functions and 29 core doctests pass; this does not establish one executable example for every public type, field and constant. |
| D6.5 | SKIPPED | PLAN.md distinguishes Chan isotropic, Foster disk, square and small-radius approximations; no every-API documentation audit of values above one was established. |
| D6.6 | SKIPPED | Extension specs state domains/conventions, but complete doc-to-contract audit remains incomplete; F4 also exposes contradictory shape-property wording. |
| D7.1 | yes | check_fixtures: 4 files match tests/fixtures/MANIFEST. Generator sources were read as oracle definitions, never as crate implementation; fixture headers carry provenance. |
| D7.2 | no | F3: sverif replay uses 256 eps |O| for all five normal APIs, contrary to k=32/64 condition-scaled bounds. Existing fixture helper uses row bounds; fresh replay remains nonconforming. |
| D7.3 | no | F1/F3: fresh replay lacks complete O/S/X and all-function P routes; wrapper/native bit agreement is explicitly not counted as an independent mathematical route. |
| D7.4 | SKIPPED | Separate f32/f64 data replay passes; complete generator audit for every independently rounded domain/error row remains incomplete. |
| D7.5 | SKIPPED | Fixture exclusions remain in PLAN.md; fresh all-function D3 coverage beyond those exclusions is absent and is not claimed. |
| D7.6 | SKIPPED | Partial: omission search in tests, capi/tests, wasm/tests, go and python/tests finds the two sverif ignores, linked to F3/F4. Complete build-feature/platform conditional inventory remains incomplete. |
| D7.7 | no | F3: fresh normal rows come from mpmath but parse decimal text rather than exact binary input, and omit scale, k, X and actual error columns. Generator excludes a case if any component text matches a fixture cell; this is not a tuple-level freshness proof. |
| D7.8 | SKIPPED | replay_guard passes injected-result/error-name/cancellation checks. It does not mutate each property assertion for both precisions; complete property sensitivity inventory remains absent. |
| D7.9 | yes | Pc recheck: unchanged tools/gate.sh exits 0 with final line GATE GREEN. Process-local writable XDG cache and system find are documented below. MATLAB package staging and every remaining language gate pass; source/spec/dependency/seed fixture paths remain untouched. |

## Recheck commands and observations

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 6 passed, 0 failed, 2 ignored; execution 0.00 s. Both ignores name open findings below.
- The same command with `-- --ignored`: 0 passed, 2 failed, 6 filtered out; execution 0.00 s. F3 fails at six stored f64 rows; F4 fails at one shape-order counterexample. Neither is hidden by a successful default run.
- `python -I tools/sverif/fresh_points.py --audit-quantiles` in the supplied oracle environment: 34 rows, exact binary-input O at 60 result digits, analytical condition scale, k=64, independent SciPy ndtri X. This read-only mode writes no fixture or generated file.
- Generator regeneration was captured with `unittest.mock.patch.object(pathlib.Path, 'write_text')`, invoking main with `--date 2026-12-06`: all 60 data rows identical to the tracked TSV; current header reports mpmath 1.4.1/scipy present. Thus installing the packages alone does not repair F3. The tracked TSV is unchanged.
- `python3 -I tools/check_specs.py`: 15 specs, 30 functions, 30 implemented, all consistent. `python3 -I tools/check_fixtures.py`: 4 files match MANIFEST. `python3 -I tools/lint/check_fn_docs.py`: 30 public functions, all sections present.
- `cargo public-api --version`: command not installed. `cargo llvm-cov --version`: 0.9.1 is now available; coverage was not used as mathematical evidence. Missing external source texts remain unavailable; no external implementation was read or compared.
- Gate command: `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh`, after creating both local directories. The second run used the process-local system find described in F2. Rust std/no_std, C (412 checks), Go race, wasm (5065 records), Python (147 tests) and Perl (9074 tests) pass; MATLAB package test fails, exit 1. Later Excel/XLL gate steps were not reached.
- Read-only quantile audit verification: all 34 X values satisfy the printed O bound; largest |X-O|/bound = 0.0078356265. Generation-mode mock capture confirms the 60 data rows remain identical and the tracked TSV hash is unchanged.
- `ruff check --config tools/lint/ruff-baseline.toml tools/sverif/fresh_points.py` and focused clippy with `-D warnings`: pass. No new dependency, source implementation or spec change.

## Findings and disposition

F1 (OPEN, grade B): incomplete verification outside the nine Pc APIs. The Pc recheck below supplies fresh per-field O/S/X replay, edges and properties for Foster, Chan, square and all Alfano scale/dilution/shape APIs. The original five normal APIs still have the F3 harness defect, and the remaining 16 APIs lack fresh complete routes. Public Poisson-mixture and composite-quadrature limits are now witnessed; other internal limit branches remain unestablished, not declared unreachable. Wrapper/native agreement is not an independent mathematical route.

F2 (RESOLVED by environment correction in the Pc recheck): the previous gate failures came from the launcher find wrapper and checkout-local TMPDIR conflicting with the MATLAB staging guard. The unchanged gate now passes with a process-local system find, writable XDG cache under target and default external TMPDIR. MATLAB test_pkg.m passes 1/1, all 5065 replay rows match, and the full run ends GATE GREEN. No MATLAB or gate source change was required.

F3 (OPEN, grade C, verification defect): `d2_known_upper_quantile_near_half_f64` remains ignored and fails when explicitly enabled. The previous report attributed this to lost quantile digits; that library diagnosis is withdrawn. The generator passes `mp.mpf(text)` a decimal rational while the Rust call parses the nearest binary float, and replay uses 256 eps |O| rather than the specified condition scale. This cannot establish a library defect. Correct references must be generated, never hand-entered, and the replay must enforce each API's actual bound before this finding can close.

The read-only exact-input audit and Rust failure output give the following upper-quantile comparisons (the lower inverse has the opposite sign):

| q text | Rust output | Exact-input O (display rounded) | Absolute Rust error | Spec bound | Error / bound |
|---|---|---|---|---|---|
| 0.4999999 | 2.5066282747031063e-7 | 2.5066282747031065134978e-7 | 2.08e-23 | 1.7810665117899868e-14 | 1.17e-9 |
| 0.5000001 | -2.506628273311648e-7 | -2.5066282733116483011619e-7 | 7.58e-24 | 1.7810672242165911e-14 | 4.26e-10 |
| 0.999999997 | -5.816757738666654 | -5.8167577386666543972535 | 3.77e-16 | 7.9216480786974008e-7 | 4.75e-10 |

These are observed audit results, not new fixture values. The audit computes scale = |O| + |q| sqrt(2 pi) exp(O^2/2) at the exact binary input. SciPy X agrees at float64 precision. The original stored-reference error reaches only 0.00741 of the condition-scaled bound at these points, despite failing the old relative replay. The fresh mass APIs still need their own corrected inputs, scales and independent routes.

F4 (OPEN, grade B, contradictory verification property): D4.16 and spec/pc_shape.yaml's P description assert that the orientation-and-scale maximum always bounds the major-axis maximum. Their closed formulas instead give ratio `2 s1 / (rho sqrt(E))`, also explicitly recognized in tests/pc_shape.rs::bounds_enclose_the_pc_and_maxima_order. The new ignored `d4_orientation_scale_bounds_major_axis` proves the universal claim false at C=I, rho=4. It fails in 0.00 s with the values in D4.16. The implementation and formulas are unchanged. A follow-up must reconcile the property with the specified optimization domains and retain this evidence; it must not alter the formulas just to satisfy the invalid ordering.

## Grades and limits

| Surface | Grade | Open evidence |
|---|---|---|
| Rust core verification | C | F3; F1 incomplete routes and edges; F4 shape-property contradiction |
| C, wasm, pure Go, cgo, Python ctypes verification | B | F1 statement-specific inventories/independent coverage; successful gate replay alone is insufficient |
| MATLAB package gate | resolved | F2 environment correction: package staging and full replay pass in the green Pc gate retry. |
| Unestablished pyo3/SIMD additions | SKIPPED | No verified pending task-id inventory; no defect inferred |

Overall grade is C, the lowest open finding grade. This is a verification grade, not a claim that every library algorithm is incorrect. Follow-ups are in docs/sverif/followups.md. No implementation fix is made in this recheck.

SVERIF: C 2026-12-06 db41acdf7af51db46e69ceff1482415b3acd53e3

## Pc recheck: collision methods and shape domains

Scope: nine Pc methods only, their fresh-point generator, generated TSV and Rust harness.
No library, dependency, seed fixture, oracle-source or spec change. The pre-existing normal
rows and F3 ignore are preserved. F1 is reduced for this surface, not closed for other APIs.

Given the nine Pc methods, when `tests/sverif.rs::d2_pc_fresh_points_both_types`
replays the new rows, then all 14 result fields have six cases in each precision (168
rows). Inputs are rounded independently to f32/f64, converted to exact binary values in
mpmath, and checked for full-tuple freshness against the seed fixtures and extension data.
O/S use 60 digits; generation rejects discrepancies above 1e-30 times scale and X above
1e-6 times scale. The four original methods use their own k=256/128/64/128 and the
seed condition scale; shape/dilution use their spec's relative scale and power-of-two k
from independent typed numpy mirrors (at least 16, at least four times mirror error).
Every stored field is replayed against O, S and X; each fresh orientation/scale row also checks the shape ratio. Bounds are never calibrated against Rust.
The six geometries cover a correlated ordinary encounter, thin covariance, correlation
0.997, small radius, large radius and F4's counterexample. Chan's S route is the Rice
integral and X is ncx2; equality with anisotropic Foster is not asserted. An additional
property checks equal determinant/equal Mahalanobis pairs and Foster agreement on the
corresponding isotropic model.

Given Pc edge cases, when `d3_pc_errors_thresholds_both_types`,
`d4_orientation_scale_major_axis_ratio` run, then observed evidence includes nonfinite
miss inputs, invalid radius/scale/threshold, determinant rejection,
zero miss, finite-input overflow, exact equality at the computed maximum, endpoint
residuals, and
unclipped small-radius outputs above one. These are bounded examples, not an exhaustive
all-input error or conditioning proof.

Public convergence-limit evidence is now concrete. `d3_pc_chan_public_convergence_limit`
passes for f32 and f64 at miss (1500,0), unit covariance and radius 0.1, returning
`NoConvergence` with reason `the Chan Poisson mixture` (2^20 terms). In the bounded
12-case f64 Foster sweep at miss (0.37,-0.013), covariance diag(1,variance), variances
{1e-12,1e-6,1,1e6}, radii {1e-4,1,1e4}, eight calls succeed and four return
`Foster composite quadrature`: (variance,radius) = (1e-12,1), (1e-12,1e4),
(1e-6,1e4), (1,1e4). The sweep asserts this observed count. The entire focused harness runs in about
one second in this attempt. Public Legendre-node,
Chan lower-gamma and Lambert-W iteration-limit witnesses remain OPEN. Passing probes
and bounded loops do not establish that a particular limit branch is unreachable.

F4 remains OPEN. `d4_orientation_scale_bounds_major_axis` retains its original ignored
universal-order assertion and still fails when explicitly enabled. Its contradictory
D4.16/spec P claim requires owner resolution. The passing adjacent ratio test checks
both orderings across all six fresh geometries, including F4, in both precisions.
Independent O/S/X rows also check both maximizing scale fields.

The two optimization domains are different. Write s1 >= s2 > 0 for the original
principal deviations and rho for the Euclidean miss distance. The orientation-and-scale
family is `Q diag((k s1)^2,(k s2)^2) Q^T`, with k>0 and arbitrary rotation Q: the
aspect ratio stays fixed and both axes change. Its optimum aligns the original major
axis with the miss and uses k=rho/(sqrt(2) s1). The major-axis family aligns the varied
axis with the miss and uses `diag((k s1)^2,s2^2)`: the second deviation stays fixed and
the aspect ratio changes. Its closed-form stationary point is k=rho/s1. Neither
family contains the other. Their formulas give
`both.pc/major.pc = 2 s1/(rho sqrt(E))`; the ratio is below one exactly when
rho>2 s1/sqrt(E). This does not affect the valid bound of the fixed-shape scale
maximum by the orientation-and-scale maximum.

Oracle evidence uses eigsy and numerical derivatives of log density for the independent
S stationary points, as well as the closed O and numpy X routes. At F4's exact binary
inputs, the generated f64 rows give both.pc approximately 0.0002299246507321515 and
major.pc approximately 0.0007581633246407919, with ratio approximately 0.3032653298563.
The same rows retain 60-digit O/S values and both k fields; the fresh ordinary correlated
case exhibits the opposite ordering. These observations support the ratio and distinct
domains while leaving the original universal assertion unresolved.

Pc recheck commands: `nice -n 10 cargo test --offline --locked -j 2 --test sverif`
passes 11 tests with the two original ignores (observed 0.96 s total).
`cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`, ruff,
fixture MANIFEST and lint-standard checks pass. Explicitly selecting
`d4_orientation_scale_bounds_major_axis -- --ignored --exact` still fails at F4's
original counterexample. Fresh rows are generated with the supplied oracle Python using
`-I tools/sverif/fresh_points.py --date 2026-12-06 --pc-only`; normal rows are preserved.
The first unchanged gate attempt stopped at Go staticcheck because its default user
cache was read-only. The retry uses process-local `XDG_CACHE_HOME=$PWD/target/sverif-cache`
and the previously documented `/usr/bin/find` shell function, leaving TMPDIR at its
normal external temporary directory so the MATLAB staging contract remains intact.

Post-check repair: the harness shares one typed O/S/X replay and ratio check, and
condition bounds reuse `tools/oracle/gen_fixtures.py::scales` and its method metadata.
The fixed-length module-return annotation is eliminated; copies and scoped precision
pass pyright, vulture and refurb. All 168 generated Pc rows remain covered.


Final Pc gate result: the unchanged `tools/gate.sh` exits **0** and its last line is
**GATE GREEN**. The retry includes the final Pc harness: std/no_std Rust, workspace
clippy, fixture/spec checks, C, Go race/cross builds, WebAssembly, Python, Perl,
MATLAB, Excel and XLL checks all pass. F4 stays ignored and fails when explicitly
selected; F3 and the remaining F1 surfaces stay open. No gate checks were skipped.

Post-check validation: pyright, vulture, refurb and ruff pass. The unchanged full gate
exits 0 with `GATE GREEN`; the original F4 ignore still fails when explicitly enabled.
The consolidated Rust/Python source adds 398 lines against the task base (limit 400).
Final 60-digit regeneration preserves normal data and produces 168 Pc rows. Final
std/no_std focused runs each pass 11 tests with the two existing ignores.
