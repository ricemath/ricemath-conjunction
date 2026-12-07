# SVERIF recheck 2: repaired normal-family references

Base: db41acdf7af51db46e69ceff1482415b3acd53e3. Date: 2026-12-06.
All 105 prior statement IDs are retained. A partial check remains SKIPPED when any required proof is missing; passing fixture or wrapper tests are not fresh independent mathematical verification.
Historical recheck 1 environment: the default isolated Python import failed (ModuleNotFoundError: mpmath). The supplied oracle environment runs mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 with `-I`; no installation or network was used.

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
| D2.3 | yes | tests/sverif.rs::d2_fresh_points_f32/f64 replay 22 fresh mass tuples per type against exact binary-input O, independent density quadrature S and SciPy X, using k=32 and analytic condition scales. Tuple freshness and actual errors are checked and recorded below. |
| D2.4 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.5 | yes | Pc recheck: d2_pc_fresh_points_both_types replays six fresh Foster geometries per precision against principal-axis O, conditional S and tightly toleranced SciPy X, with k=256 condition-scaled bounds. |
| D2.6 | yes | Pc recheck: six fresh Chan cases per precision pass k=128 condition bounds against Poisson/gamma O, Rice-integral S and ncx2 X. These validate the equal-area isotropic model, not the anisotropic disk. |
| D2.7 | yes | Pc recheck: both pc and k of pc_max_small_radius pass six fresh O/S/X cases per precision, k=64 condition-scaled bounds; S locates the log-scale stationary point. |
| D2.8 | yes | Pc recheck: six fresh square cases per precision pass k=128 condition bounds against erfc-product O, density-quadrature S and numpy/SciPy X. |
| D2.9 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.10 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.11 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.12 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
<<<<<<< HEAD
| D2.13 | yes | Pc recheck: scaled Pc and both dilution endpoints pass fresh independently rounded O/S/X cases in both types; Lambert-W O, bracketed log-density S, SciPy Lambert-W/brentq X. Extension bounds follow the independent typed numpy mirror rule. |
| D2.14 | yes | Pc recheck: orientation min/max and both fields of both shape maxima pass fresh O/S/X cases in both types. S uses eigsy and numerical stationary points. F4 property contradiction remains open. |
| D2.15 | SKIPPED | Partial: read-only --audit-quantiles prints 34 exact binary-input O/X rows at 60 result digits and k=64. Stored replay still uses decimal O and a common relative bound; S and complete error recording are absent (F3). |
=======
| D2.13 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.14 | SKIPPED | Generator inventory still covers only five normal functions; no fresh independent O/S/X sample exists for this statement. Existing fixture replay passes but does not satisfy the fresh-input requirement (F1). |
| D2.15 | yes | tests/sverif.rs::d2_fresh_points_f32/f64 replay 33 f32 and 35 f64 tail/inverse tuples with exact binary O, independent S and X, k=32 tail/64 inverse. d2_known_upper_quantile_near_half_f64 is enabled and asserts all six F3 rows; none is excluded. |
>>>>>>> origin/dev-001
| D3.1 | SKIPPED | No per-argument/component matrix of signed zeros, subnormals, extrema, NaNs and infinities for all 30 APIs exists in tests/sverif.rs; passing fixture errors are partial coverage. |
| D3.2 | SKIPPED | Existing Chan/Foster/RTN tests check selected first-invalid fields; no all-function multifault and output-overflow matrix was supplied or run. |
| D3.3 | SKIPPED | approach fallback/zero-speed unit tests and fixture replay pass; fresh probes on both sides of every smallest-axis tie are absent. |
| D3.4 | SKIPPED | principal_rules, eigenvalue properties and fixture replay pass; fresh next-representable PSD-boundary O samples are absent. |
| D3.5 | SKIPPED | Encounter consumer error fixtures pass; every consumer and both near-singular correlation limits lack fresh independent O checks. |
| D3.6 | SKIPPED | tests/encounter.rs bad_covariance_and_zero_velocity and fixtures pass; no fresh full c1/c2 covariance-minor boundary matrix with O. |
<<<<<<< HEAD
| D3.7 | SKIPPED | normal input_rules and sverif error/special-value tests pass; the complete ordered/unordered finite/infinite endpoint matrix is not in the recheck. |
| D3.8 | SKIPPED | normal series_and_erfc_forms_join passes; no fresh adjacent-representable O probes at all three branch switches. |
| D3.9 | SKIPPED | Normal fixture replay and cancellation guards pass; fresh sample uses the wrong tolerance and no independent short-side density integral (F3). |
| D3.10 | yes | Pc recheck: fresh O/S/X rows cover small/large disks, thin covariance and correlation; d3_pc_errors_thresholds_both_types checks radius errors and finite-input overflow in both types. |
| D3.11 | SKIPPED | Partial: new public Chan Poisson-mixture witnesses in f32/f64 and four Foster composite-quadrature witnesses in f64 are observed. Public Legendre-node and Chan lower-gamma iteration-limit witnesses remain unestablished; no claim of unreachable branches. |
| D3.12 | SKIPPED | Partial: all nine Pc APIs reject a nonfinite miss, zero radius and an indefinite covariance in both types; zero miss returns NoValue for maxima/dilution. Exhaustive field precedence and positive-determinant negative-definite rejection remain outside this harness. |
| D3.13 | SKIPPED | Partial: d3_pc_errors_thresholds_both_types checks coincident endpoints at the computed maximum, straddling endpoints below it, residuals, and NoValue above it in both types. Fresh independent endpoint O/S/X bounds pass; adjacent-ULP probes are not retained in this consolidated harness. |
=======
| D3.7 | yes | tests/sverif.rs::d3_normal_endpoints_both_types checks the Cartesian ordered/unordered endpoint matrix for both types: infinities, finite extrema, signed zeros, minimum subnormal/normal, NaN; first-invalid lo/hi names, zero mass, half-line/full-line limits and centre/half validation order pass. |
| D3.8 | yes | Fresh adjacent representable samples at h=1/8, |c|h=1 and lo/hi=0 pass O/S/X for both types in d2_fresh_points_f32/f64. d4_normal_branch_neighbors_both_types also checks inverse neighbors around 1/4, 1/2 and 3/4. |
| D3.9 | yes | Fresh normal_interval(1,1.0000001) and normal_centred(2.14,8.6e-5), independently rounded for each type, pass exact-input O and scaled density-quadrature S under k=32 condition bounds; S does not subtract near-equal CDFs. |
| D3.10 | SKIPPED | Pc fixture errors, radius-order tests and properties pass; fresh extreme-radius/thin/strong-correlation O coverage is absent. |
| D3.11 | SKIPPED | No public Foster/Chan iteration-limit witness was established; passing normal convergence cases do not prove limit reachability. |
| D3.12 | SKIPPED | alfano zero_miss_has_no_value and pc_shape zero_miss_has_equal_bounds_and_no_maximum pass; full dilution/zero-eigenvalue precedence matrix remains unproven. |
| D3.13 | SKIPPED | pc_dilution scale_properties passes for both types; no fresh independent O at next-representable thresholds around the maximum. |
>>>>>>> origin/dev-001
| D3.14 | SKIPPED | screen invalid_eccentricity_and_speed and duration limits pass; no full eccentricity/neighbor endpoint matrix with independent O. |
| D3.15 | SKIPPED | rtn error/rotation fixtures pass; no independent fresh near-collinear and indefinite-covariance validation-order matrix. |
| D3.16 | yes | tests/encounter_rtn.rs edge_cases_f64/f32 and properties_f64/f32 pass for self-state, equal velocity and error propagation. |
| D3.17 | SKIPPED | ellipsoid replay_oracles and equal_axes_and_float_agreement pass; fresh near-tangent/tiny-velocity independent O probes are absent. |
| D3.18 | SKIPPED | Partial: both-type endpoint validation and adjacent inverse branch round trips now pass in tests/sverif.rs. The eight-step termination limit is present in src/normal.rs; no inverse iteration-failure witness has been established. That remaining claim is not closed. |
| D3.19 | SKIPPED | Independent f32 fixture/data pairs replay; no all-function cross-precision extreme/neighbor matrix for lost separation and determinant rounding. |
| D3.20 | SKIPPED | Pc scope complete for all three variants: invalid fields/radii, zero-miss/overflow NoValue, public Chan Poisson and Foster quadrature NoConvergence. Complete all-30-API coverage remains outside this recheck. |
| D4.1 | yes | tests/approach.rs frame_is_orthonormal_and_holds_the_miss_vector: dot/cross, velocity alignment and propagated miss residuals pass. |
| D4.2 | yes | tests/approach.rs shift_and_swap_keep_the_approach and minimum_f32_and_frame_rule pass; minimum is checked at t +/- dt. |
| D4.3 | yes | tests/gauss2.rs eigenvalues_and_rotation and scaling_rules pass; read trace/determinant/rotation and distance-scaling assertions. |
<<<<<<< HEAD
| D4.4 | SKIPPED | Pc recheck proves unclipped scaled, orientation and maximum outputs above one in both types; a complete all-method mirror inventory remains open. |
| D4.5 | yes | tests/normal.rs mirror_symmetry, masses_add_up and centred_form_agrees pass; bitwise reflection, half-lines, additivity and exact-endpoint comparisons were read. |
=======
| D4.4 | SKIPPED | Partial: gauss2 scaling_rules proves radius scaling. Full mirror and unclipped values above one across small-radius/maxima APIs remain unproven. |
| D4.5 | yes | tests/normal.rs mirror_symmetry, masses_add_up and centred_form_agrees still pass. tests/sverif.rs adds both-type exact half-lines, reflected centred masses and centre/bounds agreement with summed condition bounds. |
>>>>>>> origin/dev-001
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
| D4.17 | yes | tests/sverif.rs::d4_normal_branch_neighbors_both_types checks inverse monotonicity, sign symmetry and upper/lower round trips on both sides of 1/4, 1/2 and 3/4 for f32/f64; bound is the propagated sum of k=64 inverse and k=32 tail condition bounds. |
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
| D7.2 | yes | Normal replay now uses k=32 mass/tail and k=64 inverse with each exact-input analytic condition scale. No tolerance was widened; actual errors include the stored O rounding residual. Other function rows remain outside this repair. |
| D7.3 | no | F1/F3: fresh replay lacks complete O/S/X and all-function P routes; wrapper/native bit agreement is explicitly not counted as an independent mathematical route. |
| D7.4 | SKIPPED | Separate f32/f64 data replay passes; complete generator audit for every independently rounded domain/error row remains incomplete. |
| D7.5 | SKIPPED | Fixture exclusions remain in PLAN.md; fresh all-function D3 coverage beyond those exclusions is absent and is not claimed. |
| D7.6 | SKIPPED | Partial: omission search in tests, capi/tests, wasm/tests, go and python/tests found the two historical sverif ignores, linked to F3/F4; this repair removes the F3 ignore. Complete build-feature/platform conditional inventory remains incomplete. |
| D7.7 | yes | Normal generator independently rounds f32/f64 inputs, converts binary floats exactly to mpmath, records O/S/X, scale, k, route errors, IEEE input bits and tuple freshness. Rust independently checks full tuple absence in same-type fixtures/data and prints actual errors; per-API measurements are recorded below. |
| D7.8 | SKIPPED | replay_guard passes injected-result/error-name/cancellation checks. It does not mutate each property assertion for both precisions; complete property sensitivity inventory remains absent. |
<<<<<<< HEAD
| D7.9 | yes | Pc recheck: unchanged tools/gate.sh exits 0 with final line GATE GREEN. Process-local writable XDG cache and system find are documented below. MATLAB package staging and every remaining language gate pass; source/spec/dependency/seed fixture paths remain untouched. |
=======
| D7.9 | yes | Recheck 2: configured tools/gate.sh exits 0 and ends GATE GREEN, with process-local system find and writable /tmp staging. MATLAB test_pkg passes 1/1, replay checks all 5065 records; Excel and XLL checks also pass. Historical failure evidence is retained below. |
>>>>>>> origin/dev-001

## Historical recheck 1 commands and observations (before this repair)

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

<<<<<<< HEAD
F1 (OPEN, grade B): incomplete verification outside the nine Pc APIs. The Pc recheck below supplies fresh per-field O/S/X replay, edges and properties for Foster, Chan, square and all Alfano scale/dilution/shape APIs. The original five normal APIs still have the F3 harness defect, and the remaining 16 APIs lack fresh complete routes. Public Poisson-mixture and composite-quadrature limits are now witnessed; other internal limit branches remain unestablished, not declared unreachable. Wrapper/native agreement is not an independent mathematical route.

F2 (RESOLVED by environment correction in the Pc recheck): the previous gate failures came from the launcher find wrapper and checkout-local TMPDIR conflicting with the MATLAB staging guard. The unchanged gate now passes with a process-local system find, writable XDG cache under target and default external TMPDIR. MATLAB test_pkg.m passes 1/1, all 5065 replay rows match, and the full run ends GATE GREEN. No MATLAB or gate source change was required.
=======
F1 (OPEN, grade B; normal portion repaired): the five normal APIs now have exact-input fresh O/S/X, spec condition bounds, actual-error measurements and tuple freshness. The remaining 25 APIs still lack fresh independent O/S/X samples and statement-specific edge/property inventories; wrapper/native agreement alone is not independent mathematical validation. The inverse iteration-failure witness in D3.18 also remains unestablished. All unmet non-normal statements retain their individual dispositions above.

F2 (historical environment finding; current invocation passes): the first recheck gate exited 2 at Perl syntax checks because the launcher find shim injected truncation text into the NUL-separated file list. A process-local `find() { /usr/bin/find "$@"; }; export -f find` supplied the system enumerator to the unchanged gate. That rerun exited 1 at MATLAB: test_pkg.m 0/1 passed; test_replay.m checked 5065 records with zero differences. Direct `test_pkg()` invocation reports child status 1: `Output directory must be outside the checkout`, from build_pkg line 15 called by test_pkg line 30. The required local TMPDIR makes tempname choose checkout-local staging, which the package builder rejects. Thus the original MATLAB finding is reproduced, not closed. A direct test_pkg() control run with external temporary storage exits 0, confirming the local-TMPDIR conflict. No gate or binding implementation was edited; follow-up R2-5 includes the package-test correction. Recheck 2 uses writable /tmp staging and the system find function; the unchanged full gate now exits 0, including test_pkg and all 5065 MATLAB replay records. No MATLAB or gate source change was needed.
>>>>>>> origin/dev-001

F3 (CLOSED in recheck 2; formerly grade C, verification defect): `d2_known_upper_quantile_near_half_f64` now runs without ignore and all six rows pass. The old decimal-input references and the blanket 256 eps |O| assertion caused the failures; the previous library lost-digits diagnosis was false and remains withdrawn. References now use exact independently rounded binary inputs, 60-digit O, independent S/X and unchanged spec k/scale bounds. No KNOWN exclusion remains. The before-repair failure was reproduced on all six rows before changing the tests or data.

The retained recheck 1 exact-input audit and Rust failure output give the following upper-quantile comparisons (the lower inverse has the opposite sign):

| q text | Rust output | Exact-input O (display rounded) | Absolute Rust error | Spec bound | Error / bound |
|---|---|---|---|---|---|
| 0.4999999 | 2.5066282747031063e-7 | 2.5066282747031065134978e-7 | 2.08e-23 | 1.7810665117899868e-14 | 1.17e-9 |
| 0.5000001 | -2.506628273311648e-7 | -2.5066282733116483011619e-7 | 7.58e-24 | 1.7810672242165911e-14 | 4.26e-10 |
| 0.999999997 | -5.816757738666654 | -5.8167577386666543972535 | 3.77e-16 | 7.9216480786974008e-7 | 4.75e-10 |

These are observed audit results, not new fixture values. The audit computes scale = |O| + |q| sqrt(2 pi) exp(O^2/2) at the exact binary input. SciPy X agrees at float64 precision. The original stored-reference error reaches only 0.00741 of the condition-scaled bound at these points, despite failing the old relative replay. The fresh mass APIs still need their own corrected inputs, scales and independent routes.

F4 (OPEN, grade B, contradictory verification property): D4.16 and spec/pc_shape.yaml's P description assert that the orientation-and-scale maximum always bounds the major-axis maximum. Their closed formulas instead give ratio `2 s1 / (rho sqrt(E))`, also explicitly recognized in tests/pc_shape.rs::bounds_enclose_the_pc_and_maxima_order. The new ignored `d4_orientation_scale_bounds_major_axis` proves the universal claim false at C=I, rho=4. It fails in 0.00 s with the values in D4.16. The implementation and formulas are unchanged. A follow-up must reconcile the property with the specified optimization domains and retain this evidence; it must not alter the formulas just to satisfy the invalid ordering.

## Recheck 2 normal reference repair

The generator was run with `/home/kevin/.venvs/sverif/bin/python -I tools/sverif/fresh_points.py --date 2026-12-06`. It writes 57 f64 and 55 f32 rows. Each input is rounded independently to its own type, then converted directly from its binary value to mpmath. Decimal text is only the round-trip API transport. The generated `input_bits` column records big-endian IEEE bits and Rust checks it against the parsed API inputs.

Every row in [fresh_points.tsv](../../tests/sverif/generated/fresh_points.tsv) records 60-digit O, the residual O-f64(O), S, X, absolute O/S and O/X discrepancies, scale, k, the complete input tuple and its freshness. O uses erfc/erfinv; S uses density quadrature (normalized near tiny masses) or a log-erfc root independent of erfinv; X uses SciPy ndtr/ndtri, or float64 density quadrature in centre/half coordinates for short widths. These routes never call the Rust library. Analytic derivatives evaluate the specified condition scale without a finite-difference truncation error:

- Tail: `|O| + |x| phi(x)`, k=32.
- Either inverse: `|O| + |p|/phi(O)`, k=64 (p denotes that API's probability argument).
- Interval: `|O| + |lo phi(lo)| + |hi phi(hi)|`, k=32.
- Centred: `|O| + |c (phi(c+h)-phi(c-h))| + |h (phi(c+h)+phi(c-h))|`, k=32.

The generator asserts `|O-S| <= 1e-50 scale` and `|O-X| <= 1e-6 scale`; no X row is dropped. Rust replays every row against `k eps scale`, also checks S/X, and computes actual error as `abs((y-f64(O))-(O-f64(O)))`, retaining the reference-rounding residual instead of reporting zero for a sub-ulp error. The X replay uses the spec triangle bound `|y-X| <= k eps scale + |X-O|`. The following maxima are measured directly by `nice -n 10 cargo test --offline --locked -j 2 --test sverif d2_fresh_points -- --nocapture`; maximum absolute error and maximum error/bound need not occur on the same tuple.

| Type | API | Rows | Maximum actual absolute error | Maximum error / spec bound |
|---|---|---|---|---|
| f32 | normal_centred | 11 | 2.304761048451703e-8 | 1.1175963173057562e-2 |
| f32 | normal_interval | 11 | 9.10050649672784e-9 | 1.2356459558671243e-2 |
| f32 | normal_quantile | 12 | 1.3557243131491782e-7 | 6.031404934382535e-3 |
| f32 | normal_upper_quantile | 12 | 1.3557243131491782e-7 | 6.031404934382535e-3 |
| f32 | normal_upper_tail | 9 | 2.4152296051142134e-8 | 1.4807724267502312e-2 |
| f64 | normal_centred | 11 | 3.379867520106801e-17 | 2.4012416234183806e-2 |
| f64 | normal_interval | 11 | 4.465918299080004e-17 | 1.2343882862641662e-2 |
| f64 | normal_quantile | 13 | 1.1287355586852622e-15 | 1.0210254630211515e-2 |
| f64 | normal_upper_quantile | 13 | 1.1287355586852622e-15 | 1.0210254630211515e-2 |
| f64 | normal_upper_tail | 9 | 4.178033251731845e-17 | 1.577974044397269e-2 |

Freshness compares complete `(function, binary argument tuple)` keys against every normal row in same-type `tests/fixtures/*.tsv` and `tests/data/*.tsv`, not individual cells. Rust independently reconstructs that set and rejects a reused or duplicated tuple; the generated freshness marker alone is never trusted. Existing seed neighbors at the inverse midpoint are excluded from the fresh set because their complete tuples already exist; `d4_normal_branch_neighbors_both_types` still tests both adjacent midpoint values. All six former F3 tuples remain in the fresh set and run both in ordinary replay and in the enabled regression test.

`d3_normal_endpoints_both_types` covers named errors, tail monotonicity and limiting masses in both precisions. Fresh O/S/X probes straddle the series half-width cap, the centre-times-width cap, and positive/negative/cross-zero erfc/erf branches. `d4_normal_branch_neighbors_both_types` checks inverse monotonicity and upper/lower round trips at neighbors of 1/4, 1/2 and 3/4, plus bitwise reflection and centred/bounds agreement. Round-trip bounds propagate the inverse and tail conditions: `96 eps (p+|x|phi(x))`. Centre/bounds comparisons sum the two mass condition bounds, conservatively using `phi <= 1/2`. No common relative tolerance replaces the spec bounds.

Focused normal/quantile/sverif tests: 17 passed, one unrelated F4 ignore, 0 failures; sverif execution 0.02 s. All new tests run well below one minute. Clippy with warnings as errors and Python lint pass. Seed fixtures, oracle sources, library, dependencies, specs and Petri behavior are unchanged. The non-normal F1 statements and F4 remain open; D3.18 still lacks an inverse iteration-failure witness.

Final configured gate: `find() { /usr/bin/find "$@"; }; export -f find; TMPDIR=/tmp/conj-normal-runtime XDG_CACHE_HOME=/tmp/conj-normal-cache nice -n 10 bash tools/gate.sh`. Result: exit 0, last line `GATE GREEN`. The gate includes all importing Rust/binding test suites, std/no_std builds, fixture MANIFEST checks, lints and generated-file checks. The final tightened X assertion and direct tail monotonicity checks also pass focused std/no_std sverif runs and clippy. The unrelated F4 ignore remains visible and unchanged.

## Grades and limits

| Surface | Grade | Open evidence |
|---|---|---|
| Rust core verification | B | F1 non-normal routes/edges and remaining inverse-failure witness; F4 shape-property contradiction |
| C, wasm, pure Go, cgo, Python ctypes verification | B | F1 statement-specific inventories/independent coverage; successful gate replay alone is insufficient |
<<<<<<< HEAD
| MATLAB package gate | resolved | F2 environment correction: package staging and full replay pass in the green Pc gate retry. |
=======
| MATLAB package gate | pass | Full configured gate passes with writable /tmp staging; historical F2 environment observations retained |
>>>>>>> origin/dev-001
| Unestablished pyo3/SIMD additions | SKIPPED | No verified pending task-id inventory; no defect inferred |

Overall grade is B, the lowest open finding grade after closing F3. This is a verification grade, not a claim that every library algorithm is incorrect. Follow-ups are in docs/sverif/followups.md. No implementation fix is made in this recheck.

<<<<<<< HEAD
SVERIF: C 2026-12-06 db41acdf7af51db46e69ceff1482415b3acd53e3

## Pc recheck: collision methods and shape domains

F1 remains open outside these nine Pc methods. Given fresh typed inputs, when `tests/sverif.rs::d4_orientation_scale_major_axis_ratio` runs, then all 14 result fields meet their own spec bounds on six geometries per precision (168 O/S/X rows). The geometries cover ordinary correlation, thin covariance, correlation 0.997, small/large radii and F4. Inputs are independently rounded to f32/f64 and converted exactly to mpmath; full input tuples differ from seed fixtures and extension data.

O/S use 60 digits, agreeing within 1e-30 scale; X agrees within 1e-6 scale. Original-method bounds reuse spec k and condition scales. Extension bounds use |O| and power-of-two k >=16 and >=4 times independent typed numpy mirror error. No bound uses Rust outputs. Chan's S Rice integral and X ncx2 check its isotropic model; the replay also checks equal-determinant/equal-Mahalanobis pairs and isotropic Foster agreement.

Given Pc edges, when `d3_pc_errors_thresholds_both_types` runs, then both types demonstrate invalid miss/radius/covariance/scale/threshold, zero-miss and overflow NoValue, exact endpoints at the maximum, straddling and endpoint residuals below it, rejection above it, and unclipped small-radius outputs above one. These bounded examples do not prove exhaustive error precedence or conditioning coverage.

`d3_pc_chan_public_convergence_limit` observes the public Poisson-mixture NoConvergence at miss (1500,0), unit covariance, radius 0.1 in both types. `d3_pc_foster_bounded_convergence_search` checks 12 f64 cases at miss (0.37,-0.013), covariance diag(1,v), v in {1e-12,1e-6,1,1e6}, radius in {1e-4,1,1e4}. Four hit composite-quadrature limits: (v,r)=(1e-12,1), (1e-12,1e4), (1e-6,1e4), (1,1e4); eight succeed. Public Legendre-node, lower-gamma and Lambert-W iteration-limit witnesses remain OPEN; bounded searches cannot establish unreachability.

F4 remains OPEN: `d4_orientation_scale_bounds_major_axis` retains its ignored universal-order assertion, fails when enabled and awaits owner resolution of D4.16/spec P. Given F4 and fresh shape cases, when `d4_orientation_scale_major_axis_ratio` runs, then both precisions check `both.pc/major.pc = 2*s1/(rho*sqrt(E))` and both orderings. O/S/X also check both maximizing scale fields.

For principal deviations s1>=s2>0 and miss distance rho, orientation-and-scale varies `Q diag((k*s1)^2,(k*s2)^2) Q^T` over rotation Q and k>0, preserving aspect ratio. It aligns the major axis with the miss and peaks at k=rho/(sqrt(2)*s1). The major-axis family varies `diag((k*s1)^2,s2^2)` with the varied axis aligned with the miss, holding the second deviation fixed; its stationary point is k=rho/s1. Neither domain contains the other. The ratio is below one when rho>2*s1/sqrt(E); the fixed-shape scale maximum remains bounded by orientation-and-scale.

Independent S evidence uses eigsy and numerical stationary points of log density, beside closed O and numpy X. Generated F4 f64 rows give both.pc approximately 0.0002299246507321515, major.pc approximately 0.0007581633246407919, ratio approximately 0.3032653298563; the ordinary correlated case has the opposite ordering. Full 60-digit O/S values and both k fields remain in the TSV.

Generate with the oracle Python: `-I tools/sverif/fresh_points.py --date 2026-12-06 --pc-only` (preserves normal rows). Validation uses `nice -n 10 cargo test --offline --locked -j 2 --test sverif`, also with `--no-default-features`, and the unchanged `tools/gate.sh`. No library, dependency, seed fixture, oracle-source or spec changes. F3 remains ignored.

Budget repair validation: the unchanged full gate exits 0 with last line `GATE GREEN`; final focused std/no_std runs each pass 10 tests with F3/F4 ignored. Final clippy, rustfmt, ruff, pyright, vulture and refurb pass. Duplicate replay and repeated report prose were removed; all 168 Pc rows and the failing F4 assertion remain.
=======
SVERIF: B 2026-12-06 db41acdf7af51db46e69ceff1482415b3acd53e3
>>>>>>> origin/dev-001
