# SVERIF recheck 2: repaired normal-family and Pc verification

Base: db41acdf7af51db46e69ceff1482415b3acd53e3. Date: 2026-12-06.
The current statement table includes the repairs below; later recheck sections are historical observations. All 105 prior statement IDs are retained. A partial check remains SKIPPED when any required proof is missing; passing fixture or wrapper tests are not fresh independent mathematical verification.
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
| D1.12 | yes | repaired: d1_root_types_fields_and_traits_both_types constructs all seven C5 records and every field in both precisions, checks Copy/Clone/Debug/PartialEq; d1_error_and_version_contract checks all three Error variants, Display and core::error::Error. src/error.rs retains #[non_exhaustive]. Units/meaning are read in src/types.rs against PLAN.md C5. |
| D1.13 | yes | Read src/float.rs: private sealed trait implemented only for f32/f64; listed constants and operations are present. float unit tests pass in std and no_std gate runs. |
| D1.14 | yes | repaired: root imports in tests/sverif.rs compile the original fourteen functions, seven records, Error and Float; d1_error_and_version_contract asserts VERSION equals env!("CARGO_PKG_VERSION"), replacing the nonempty-only check. |
| D1.15 | yes | python3 -I tools/check_specs.py: 15 specs, 30 functions, 30 implemented, all consistent. Search of src/ for todo!, unimplemented!, panic! found no matches; implementations execute in the gate. |
| D1.16 | yes | PLAN.md Scope/Design points and src/lib.rs describe linear motion and 2-D short encounters; extension shape spec is implemented. No upstream-comparison claim is made by this recheck. |
| D1.17 | yes | No upstream inventory is available in PROVENANCE.md or supplied inputs; complete upstream coverage remains unverified. No upstream text or external implementation was read. |
| D1.18 | SKIPPED | Partial: Cargo.toml has libm and the owner-authorized num_core dependency, and no dev-dependency; src/lib.rs forbids unsafe, float tests check libm; std/no_std tests and thumb build pass. Allocation search found no Vec/Box/alloc use; full call-path audit remains absent. |
| D2.1 | yes | tests/sverif.rs::d2_geometry_fresh_points_f64/f32 replay fresh closest_approach and encounter_frame rows of fresh_points.tsv (oracle route O, 60 digits), 256 eps. Fix 4: tests/sverif.rs::d2_remaining_apis_fresh_osx_both_types replays fresh exact-input O/S/X rows (osx rows of fresh_points.tsv) with spec k and condition scale, three inputs per API and type (closest_approach k=32, encounter_frame k=64). |
| D2.2 | yes | tests/sverif.rs::d2_geometry_fresh_points_f64/f32 replay fresh principal_2d and mahalanobis_2d rows; small-radius Pc rows are the pc_small_radius_scaled rows of the same file. Fix 4: tests/sverif.rs::d2_remaining_apis_fresh_osx_both_types replays fresh exact-input O/S/X rows (osx rows of fresh_points.tsv) with spec k and condition scale, three inputs per API and type (principal_2d, mahalanobis_2d and pc_small_radius, k=64). |
| D2.3 | yes | tests/sverif.rs::d2_fresh_points_f32/f64 replay 22 fresh mass tuples per type against exact binary-input O, independent density quadrature S and SciPy X, using k=32 and analytic condition scales. Tuple freshness and actual errors are checked and recorded below. |
| D2.4 | yes | Fix 4: tests/sverif.rs::d2_remaining_apis_fresh_osx_both_types replays fresh exact-input O/S/X rows (osx rows of fresh_points.tsv) with spec k and condition scale, three inputs per API and type: encounter_plane, six state/covariance tuples per type, all five fields, k=128. The exactly-zero zm field has scale 0 and the crate gives exactly 0; S keeps only its 60-digit residual. |
| D2.5 | yes | Pc recheck: d4_orientation_scale_major_axis_ratio replays six fresh Foster geometries per precision against principal-axis O, conditional S and tightly toleranced SciPy X, with k=256 condition-scaled bounds. |
| D2.6 | yes | Pc recheck: six fresh Chan cases per precision pass k=128 condition bounds against Poisson/gamma O, Rice-integral S and ncx2 X. These validate the equal-area isotropic model, not the anisotropic disk. |
| D2.7 | yes | Pc recheck: both pc and k of pc_max_small_radius pass six fresh O/S/X cases per precision, k=64 condition-scaled bounds; S locates the log-scale stationary point. |
| D2.8 | yes | Pc recheck: six fresh square cases per precision pass k=128 condition bounds against erfc-product O, density-quadrature S and numpy/SciPy X. |
| D2.9 | yes | tests/sverif.rs::d2_geometry_fresh_points_f64/f32 replay fresh apsis_gap and encounter_duration rows, 256 eps. Fix 4: tests/sverif.rs::d2_remaining_apis_fresh_osx_both_types replays fresh exact-input O/S/X rows (osx rows of fresh_points.tsv) with spec k and condition scale, three inputs per API and type (k=32). |
| D2.10 | yes | RTN extension fresh O/S/X for all frame and covariance components and both types: d234_extensions_both_types; k=64 condition scales, exact binary caller inputs. |
| D2.11 | yes | RTN-encounter fresh O/S/X for all encounter, relative-state and miss-vector components and both types: d234_extensions_both_types; extension per-component power-of-two condition bounds. |
| D2.12 | yes | Ellipsoid fresh O/S/X for both roots and duration, both types, approaching/receding/interior/near-tangent/slow paths: d234_extensions_both_types; k=32 condition bounds. |
| D2.13 | yes | Pc recheck: scaled Pc and both dilution endpoints pass fresh independently rounded O/S/X cases in both types; Lambert-W O, bracketed log-density S, SciPy Lambert-W/brentq X. Extension bounds follow the independent typed numpy mirror rule. |
| D2.14 | yes | Pc recheck: orientation min/max and both fields of both shape maxima pass fresh O/S/X cases in both types. S uses eigsy and numerical stationary points. F4 wording is repaired in spec/pc_shape.yaml; d6_shape_ordering_contract guards the conditional ordering. |
| D2.15 | yes | tests/sverif.rs::d2_fresh_points_f32/f64 replay 33 f32 and 35 f64 tail/inverse tuples with exact binary O, independent S and X, k=32 tail/64 inverse. d2_known_upper_quantile_near_half_f64 is enabled and asserts all six F3 rows; none is excluded. |
| D3.1 | SKIPPED | Repaired nonfinite subset: d3_all_api_nonfinite_and_multifault_matrix replays all argument components of all 30 original APIs in both types (876 rows/type including adjacent multifaults). Allowed infinities remain in normal limit tests. Signed-zero, finite subnormal/normal/extreme and negative-value classification for every component remains unwritten; no complete special-value claim. |
| D3.2 | SKIPPED | Repaired multifault subset: d3_all_api_nonfinite_and_multifault_matrix checks each adjacent NaN pair, first-invalid names, all 30 APIs and both types. RTN covariance passthrough is c as documented. A complete output-overflow matrix remains unwritten. |
| D3.3 | yes | repaired: d3_fallback_smallest_axis_tie_neighbors covers all three pairwise smallest-axis ties, their immediate representable neighbors, both velocity signs and a three-way tie in both types. The independently projected coordinate axis is checked directly; identity-covariance encounter projection checks the consumer. d3_geometry_edges_both_types retains equal-velocity and head-on checks. |
| D3.4 | yes | d3_fresh_geometry_boundary_neighbors checks both signs of the next-representable neighbors of determinant zero using exact-input O, spec k=32 and oracle condition scale, in both types; invalid sides name sxy. Existing principal_rules and eigenvalue tests cover zero diagonals, isotropy and angle conventions. |
| D3.5 | yes | repaired: tests/sverif.rs::d3_pc_both_correlation_signs checks all eleven encounter consumers and all sixteen result fields at both signs of correlation 1-2^-12 (eigenvalue ratio 8191), both caller types, against fresh exact-input O/S/X with existing bounds. Existing field/negative-definite and next-representable boundary matrices retain invalid-input proof. |
| D3.6 | yes | d3_fresh_geometry_boundary_neighbors checks both adjacent sides of all three 2x2 covariance-minor boundaries for each of c1/c2 with exact-input O and spec k=128 in both types. d3_all_api_nonfinite_and_multifault_matrix covers every nonfinite component; existing encounter edge/fixture tests cover negative diagonals and zero covariance. |
| D3.7 | yes | tests/sverif.rs::d3_normal_endpoints_both_types checks the Cartesian ordered/unordered endpoint matrix for both types: infinities, finite extrema, signed zeros, minimum subnormal/normal, NaN; first-invalid lo/hi names, zero mass, half-line/full-line limits and centre/half validation order pass. |
| D3.8 | yes | Fresh adjacent representable samples at h=1/8, |c|h=1 and lo/hi=0 pass O/S/X for both types in d2_fresh_points_f32/f64. d4_normal_branch_neighbors_both_types also checks inverse neighbors around 1/4, 1/2 and 3/4. |
| D3.9 | yes | Fresh normal_interval(1,1.0000001) and normal_centred(2.14,8.6e-5), independently rounded for each type, pass exact-input O and scaled density-quadrature S under k=32 condition bounds; S does not subtract near-equal CDFs. |
| D3.10 | yes | Pc recheck: fresh O/S/X rows cover small/large disks, thin covariance and correlation; d3_pc_errors_thresholds_both_types checks radius errors and finite-input overflow in both types. |
| D3.11 | yes | repaired: tests/sverif.rs::d3_inner_iteration_reachability_bound and docs/sverif/iteration-limits.md bound the lower-gamma tail before 14000 steps and establish input-independent Foster node convergence for both sealed types. Public Chan Poisson-mixture and Foster composite-quadrature NoConvergence witnesses remain active. No limit was changed. |
| D3.12 | SKIPPED | Partly repaired: d3_pc_complete_field_precedence_and_negative_definite checks all encounter fields before radius and extra arguments for all nine Pc APIs in both types, zero/negative diagonals, positive-determinant negative-definite matrices, and determinant failure before invalid radius. d3_pc_errors_thresholds_both_types retains zero-miss, scale/threshold and output errors. A public zero-eigenvalue shape representability witness after successful input validation remains unestablished; no domain change is made. |
| D3.13 | yes | repaired: tests/sverif_dilution.rs::adjacent_thresholds_f64/adjacent_thresholds_f32 check exact adjacent thresholds below/at/above the computed maximum for three dyadic geometries per type. Below-maximum roots agree with independent Lambert-W O and log-density bisection S under k=64 condition bounds; roots straddle the maximum, coincide bitwise at it, and above gives the exact NoValue reason. |
| D3.14 | yes | repaired: tests/sverif_screen.rs::screen_endpoints_f64/screen_endpoints_f32 replay 108 independently generated exact-input O/S rows per precision, covering finite specials for each screen argument, adjacent domain/tangent/apsis branch boundaries, output overflow and extreme-scale central/short chords. tests/screen.rs::duration_representable_extreme_scales failed before the scaled-chord repair and now passes. |
| D3.15 | yes | d234_extensions_both_types checks defined near-collinear and rounded-collinear frames, permitted indefinite covariance rotations, c/s validation precedence for both types; tests/encounter_rtn.rs edge_cases_f32/f64 cover encounter covariance rejection. |
| D3.16 | yes | d234_extensions_both_types checks equal-velocity behavior, rounded-collinear frames and multifault precedence for both types; existing encounter_rtn tests cover self-state and undefined object frames; equal velocities project to zero without a rotating-frame correction. |
| D3.17 | yes | F5 closed (recheck 3 after fixes): tests/sverif.rs::d3_ellipsoid_tangent_repeated_root_bits runs without ignore and passes; both tangent roots have equal bits. Bounded tangent neighbors, stationary/miss behavior, signed receding roots and independent slow-path O/S/X checks pass for both types. |
| D3.18 | yes | repaired: tests/sverif.rs::d3_inverse_iteration_witnesses_both_types checks f64::from_bits(78) and f32::from_bits(3) for both inverse APIs: the public call returns NoValue with the exact eight-step reason, then a midpoint call succeeds. Existing endpoint, branch-neighbor, monotonicity, symmetry and round-trip checks remain active. |
| D3.19 | SKIPPED | RTN/ellipsoid subset now covers caller-rounded collinearity, adjacent tangency and tiny velocity in both types; all-function cross-precision extreme/determinant coverage remains outside this task. |
| D3.20 | SKIPPED | Pc scope complete for all three variants: invalid fields/radii, zero-miss/overflow NoValue, public Chan Poisson and Foster quadrature NoConvergence. Complete all-30-API coverage remains outside this recheck. |
| D4.1 | yes | tests/approach.rs frame_is_orthonormal_and_holds_the_miss_vector: dot/cross, velocity alignment and propagated miss residuals pass. |
| D4.2 | yes | tests/approach.rs shift_and_swap_keep_the_approach and minimum_f32_and_frame_rule pass; minimum is checked at t +/- dt. |
| D4.3 | yes | tests/gauss2.rs eigenvalues_and_rotation and scaling_rules pass; read trace/determinant/rotation and distance-scaling assertions. |
| D4.4 | yes | repaired: d4_all_pc_coordinate_reflections checks all nine Pc APIs, every output field, and all three nontrivial coordinate reflections in both types; reflecting one coordinate also reverses sxz. Existing d3_pc_errors_thresholds_both_types checks unclipped approximation outputs above one. |
| D4.5 | yes | tests/normal.rs mirror_symmetry, masses_add_up and centred_form_agrees pass; bitwise reflection, half-lines, additivity and exact-endpoint comparisons were read. |
| D4.6 | yes | tests/encounter.rs combined_plane_is_positive_semidefinite, isotropic_sum_is_twice_the_scalar, swap_of_covariances_keeps_the_bits and rotation_about_z_keeps_the_plane pass. |
| D4.7 | yes | repaired: d4_foster_propagated_density_limit bounds Pc/(area*density(0)) by exp(+-b), with b=|C^-1 m| r + trace(C)/det(C) r^2/2. The disk log-density bound is derived in the test; rounding adds the existing Foster k=256 and small-radius k=64 budgets. Four shrinking radii in both types satisfy the bound and decreasing discrepancy. Existing Foster tests retain probability bounds/monotonicity and fresh O/S/X cases. |
| D4.8 | yes | The shared typed Pc replay checks equal-determinant/equal-Mahalanobis anisotropic/isotropic Chan pairs and agreement with Foster on the isotropic model in both types, alongside fresh O/S/X rows. |
| D4.9 | yes | Fresh independent O/S/X validates both maximum fields; existing tests/alfano.rs covariance_scaling, maximum_bounds_f64 and maximum_bounds_f32 cover covariance scaling and maximum bounds. |
| D4.10 | yes | tests/square.rs probability_is_in_unit_interval, diagonal_is_the_product_of_two_masses, quarter_turn_keeps_the_probability and probability_rises_with_radius pass. |
| D4.11 | yes | tests/screen.rs apsis_gap_symmetry_and_crossing and encounter_duration_limits_and_scaling pass, including bitwise symmetry and exact speed scaling. |
| D4.12 | yes | d234_extensions_both_types checks both covariance round-trip directions and trace at 256 eps times input trace for modest-condition positive-definite cases in both types; frame components also replay fresh O/S/X. |
| D4.13 | yes | d234_extensions_both_types checks all five encounter components bitwise against explicit inertial composition for both types; existing encounter_rtn properties additionally check miss norm and self-state. |
| D4.14 | yes | d234_extensions_both_types checks ordered root boundary-equation residuals, duration difference and time-unit transformation in both types with explicit operation-count bounds; exact tangent coincidence is separately tracked as F5. |
| D4.15 | yes | Existing scale_properties_f64/f32 plus consolidated Pc checks cover endpoint residuals, straddling and maximum equality. Fresh independent Lambert-W, bracketed-root and SciPy rows pass spec bounds. |
| D4.16 | yes | F4 repaired in spec/pc_shape.yaml and dod.md: both.pc/major.pc = 2 s1/(rho sqrt(E)); ordering is conditional on rho <= 2 s1/sqrt(E). d6_shape_ordering_contract guards the wording; d4_orientation_scale_bounds_major_axis and d4_orientation_scale_major_axis_ratio check the relation and both orderings. |
| D4.17 | yes | tests/sverif.rs::d4_normal_branch_neighbors_both_types checks inverse monotonicity, sign symmetry and upper/lower round trips on both sides of 1/4, 1/2 and 3/4 for f32/f64; bound is the propagated sum of k=64 inverse and k=32 tail condition bounds. |
| D4.18 | SKIPPED | Both-type simultaneous length/time transformations now cover RTN relative/miss/encounter outputs and ellipsoid roots/duration, including position, velocity and projected covariance. Frame and covariance rotations also have separate fresh O/S/X and geometric checks. Whole-library speed/probability transforms remain outside this task. |
| D5.1 | SKIPPED | Present inventory: C 30 functions x 2 precisions (header/symbol gate and C smoke); wasm 30 x 2 (replay.mjs and check-types.mjs); pure Go 30 generic functions (TestEveryRustFunctionHasAGoFunction); cgo 17 x 2 (TestExportedFunctions); Python ctypes 30 x 2 (test_every_function_covered). The 13 core additions have no cgo export. Pending task ids and pyo3/SIMD evidence are unavailable; no REST access is authorized. Absence is not a defect. |
| D5.2 | yes | Gate header/exported-symbol comparison and capi/tests/smoke.c call all 30 functions in both precisions, including extension Pair/Vec3 results. capi/tests/replay.rs::{wide,narrow}::replay additionally compare the original 17-function subset bitwise to core calls. |
| D5.3 | yes | capi/tests/smoke.c::fixed_exports checks status names and a nonempty version; capi/tests/replay.rs::version_matches_core asserts C version equals core VERSION. |
| D5.4 | yes | repaired: capi/tests/sverif.rs public Chan witnesses cover NoConvergence, exact details, null detail, untouched output and recovery; replay.rs covers all pointer positions and all 30 original APIs. The shared boundary helper tests::panic_preserves_output tests panic recovery. All current Error variants are mapped, so unknown status is only a future-variant fallback; no public panic-injection hook exists. See binding-transport.md for the reason absent numeric witnesses cannot be supplied. |
| D5.5 | yes | repaired: capi/tests/replay.rs::{wide,narrow} now inventory all 30 original APIs, replay every output field against core bits and full details, preserve marker outputs on every failure, and use four concurrent callers. nan_gives_the_position checks all 228 components with adjacent multifaults; null_pointer_matrix checks every pointer argument with all readable inputs NaN, including null detail. RTN covariance errors now retain C argument 3/4 and core field/reason. No later API coverage is inferred. |
| D5.6 | yes | smoke.c::layouts_f64/layouts_f32 assert sizes and final-field offsets for State/Cov3/Approach/Frame/Encounter/Principal2/PcMax; rtn_and_ellipsoid_exports and its f32 form now assert Pair and Vec3 size/offsets. fixed_exports asserts every detail field offset. details_f64/details_f32 assert zero masks, named text and full clearing; replay.rs checks field-order output bits for its 17-function subset. |
| D5.7 | yes | wasm/tests/replay.mjs asserts no imports, 30 unique names, Cargo version, both-precision calls, result/error access and status-name exports; every function number must occur in the stream. check-types.mjs compares public wrapper exports and Functions members with declarations. These establish the callable ABI, not independent mathematics. |
| D5.8 | yes | wasm/tests/replay.mjs groups flattened fixture inputs by declared arguments and calls every named base member in both precisions, asserting flattened result bits/status/input against the same native stream as call. Explicit normalInterval, principal2d and pcMaxSmallRadius checks also compare scalar/record result shapes. |
| D5.9 | yes | wasm/tests/replay.mjs uses the same named-member assertion for every extension: pcOrientationBounds, pcMaxMajorAxis, pcMaxOrientationScale, pcSmallRadiusScaled, pcDilutionScales, normalUpperTail/Quantile, normalQuantile, ellipsoidEntryExit/Duration, encounterPlaneRtn, relativeStateRtn and missVectorRtn, both precisions. Pair/Vec3 lists and record results flatten to native field order. |
| D5.10 | yes | repaired: wasm/tests/replay.mjs checks real Chan NoConvergence in both precisions, exact details, cleared result and recovery, plus BAD_CALL and first-invalid fields. Audit of run_with shows no recoverable panic-status producer and module-owned vectors expose no null C output argument; unknown numeric status requires a future core Error variant. See binding-transport.md. Status-name decoding alone is not counted as reachability. |
| D5.11 | yes | repaired: go/approach_test.go::TestClosestApproachReplayF64/F32 replay 698 encounter_rtn O/X rows per type (154 errors, 544 X), covering EncounterPlaneRtn, RelativeStateRtn and MissVectorRtn, plus seed and rtn geometry. TestGauss2ReplayF64/F32 supply the remaining geometry/density contracts. The earlier missing-extension inventory was stale. |
| D5.12 | yes | repaired: go/alfano_test.go::TestPcChanPcMaxSmallRadiusReplayF64/F32 independently check stored O/X for all five shape/dilution additions: 56 dilution rows/type and 290/273 shape rows, including invalid rows and endpoint properties. The existing Foster and square replays cover the other probability methods. The earlier missing-extension inventory was stale. |
| D5.13 | yes | go/normal_test.go::TestNormalIntervalNormalCentredReplayF64/F32 and TestNormalQuantileReplayF64/F32 check O/X for all five normal APIs. go/screen_test.go::TestApsisGapEncounterDurationPcEqualAreaSquareReplay and TestEllipsoidEntryExitEllipsoidDurationReplayOracles check both precisions against generated stored references. These reuse existing oracles and are not fresh O/S/X samples. |
| D5.14 | yes | repaired: go/types_test.go::TestAllPublicRecordsBothPrecisions constructs all seven original records with every field assigned in both float32 and float64, using typed values and checking independent comparable copies. TestStateFloatHelpers checks precision operations and constraints; go/conjunction_test.go::TestVersionAndModule and TestErrors verify version, all three typed error fields, exact error text and wrapped distinctions. |
| D5.15 | SKIPPED | go/cgo/conjunctioncgo_test.go::TestExportedFunctions checks all 17 base declarations and F32 forms; TestFixtureAgreement compares these to pure Go and stored O bounds after input rounding. The 13 later APIs are absent from cgo. Pending task-id/subset evidence is unavailable and remains SKIPPED, not classified as a binding defect. |
| D5.16 | yes | repaired: go/cgo/conjunctioncgo_test.go::TestPublicConvergenceDetails adds real public NoConvergence in both precisions, exact reason, zero failure output, eight simultaneous callers and successful recovery. Existing TestFixtureAgreement/TestConcurrentCallDetails cover the other core kinds. C-only paths preserve full status/reason in the default text error; value signatures cannot supply null C pointers. Public panic/unknown witnesses cannot be produced without manufacturing an internal fault or a new API; see binding-transport.md. |
| D5.17 | yes | repaired: python/tests/test_replay.py::test_native_catalog_complete and ::test_public_keyword_signatures_and_results cover all 34 current native APIs in both precisions (68 plain functions), including parameter names, required positional-or-keyword signatures, keyword calls, exact result classes and bits. Replay no longer skips supported 3D distance APIs. See binding-transport.md for scope. |
| D5.18 | yes | repaired: test_concurrent_error_details now checks all three real numeric error kinds and every detail across eight workers, both precisions. test_real_null_pointer_transport_details observes an actual C null output through the ctypes mapper. test_pyo3_errors.py covers exception mapper parity; reserved panic/unknown statuses have no safe current public numeric trigger. See binding-transport.md; synthetic status parity is not called reachability proof. |
| D5.19 | SKIPPED | C/wasm/Python native bit replay is ABI/precision evidence, not an independent O/S/X route. go/cgo::TestFixtureAgreement independently checks stored O bounds for its 17 functions; pure Go replay helpers check stored O/X as cited in D5.11-13. Full all-surface/domain/validation-order coverage and fresh independent mathematical routes remain unresolved. No fixture was changed and no method substitution is inferred from missing evidence. |
| D6.1 | SKIPPED | Units and covariance domains are described in src/types.rs, module docs and specs; no complete every-item/field/constant documentation inventory was established. |
| D6.2 | SKIPPED | PROVENANCE.md and the read specs declare no source text read and missing locators; complete item-by-item citation audit remains absent. No external source text was read in this recheck. |
| D6.3 | SKIPPED | No complete every-function comparison of documented caller-type versus f64-coefficient evaluation paths was established; fixture agreement is not proof of the precision-policy implementation. |
| D6.4 | SKIPPED | check_fn_docs reports all sections for 30 functions and 29 core doctests pass; this does not establish one executable example for every public type, field and constant. |
| D6.5 | SKIPPED | PLAN.md distinguishes Chan isotropic, Foster disk, square and small-radius approximations; no every-API documentation audit of values above one was established. |
| D6.6 | SKIPPED | F4 contradictory shape wording repaired and guarded by d6_shape_ordering_contract. A complete every-extension doc-to-contract audit remains unwritten; this repair is not that audit. |
| D7.1 | yes | check_fixtures: 4 files match tests/fixtures/MANIFEST. Generator sources were read as oracle definitions, never as crate implementation; fixture headers carry provenance. |
| D7.2 | yes | Normal replay now uses k=32 mass/tail and k=64 inverse with each exact-input analytic condition scale. No tolerance was widened; actual errors include the stored O rounding residual. Other function rows remain outside this repair. |
| D7.3 | no | F1: fresh replay lacks complete O/S/X and all-function P routes; wrapper/native bit agreement is explicitly not counted as an independent mathematical route. |
| D7.4 | SKIPPED | Separate f32/f64 data replay passes; complete generator audit for every independently rounded domain/error row remains incomplete. |
| D7.5 | SKIPPED | Fixture exclusions remain in PLAN.md; fresh all-function D3 coverage beyond those exclusions is absent and is not claimed. |
| D7.6 | SKIPPED | Partial: omission search in tests, capi/tests, wasm/tests, go and python/tests found the two historical sverif ignores, linked to F3/F4. Recheck 3 after fixes: tests/sverif.rs has no `#[ignore]` (24 passed, 0 ignored). Complete build-feature/platform conditional inventory remains incomplete. |
| D7.7 | yes | Normal generator independently rounds f32/f64 inputs, converts binary floats exactly to mpmath, records O/S/X, scale, k, route errors, IEEE input bits and tuple freshness. Rust independently checks full tuple absence in same-type fixtures/data and prints actual errors; per-API measurements are recorded below. |
| D7.8 | SKIPPED | replay_guard passes injected-result/error-name/cancellation checks. It does not mutate each property assertion for both precisions; complete property sensitivity inventory remains absent. |
| D7.9 | yes | Recheck 2: configured tools/gate.sh exits 0 and ends GATE GREEN, with process-local system find and writable /tmp staging. MATLAB test_pkg passes 1/1, replay checks all 5065 records; Excel and XLL checks also pass. Historical failure evidence is retained below. |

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

F1 (OPEN, grade B; normal and Pc portions repaired): the five normal APIs, nine Pc APIs and eight RTN/ellipsoid extension APIs now have exact-input fresh O/S/X and per-field bounds. Normal rows additionally record actual errors and full binary-tuple freshness; Pc coverage and its bound rules are detailed below. The remaining 16 APIs still lack fresh independent O/S/X samples and statement-specific edge/property inventories; wrapper/native agreement alone is not independent mathematical validation. The inverse iteration-failure witness in D3.18 also remains unestablished. All unmet non-normal statements retain their individual dispositions above.

F2 (CLOSED for checkout-local staging in the binding recheck): historical find-shim and external-staging observations remain in the earlier validation record. The retained test_pkg repair stages outside the checkout, still rejects direct and symlink checkout paths, and propagates child errors. The full binding recheck gate now passes with TMPDIR and XDG_CACHE_HOME inside the checkout; test_pkg.m is 1/1 and the final line is GATE GREEN. See Binding evidence recheck for the exact invocation and results.

F3 (CLOSED in recheck 2; formerly grade C, verification defect): `d2_known_upper_quantile_near_half_f64` now runs without ignore and all six rows pass. The old decimal-input references and the blanket 256 eps |O| assertion caused the failures; the previous library lost-digits diagnosis was false and remains withdrawn. References now use exact independently rounded binary inputs, 60-digit O, independent S/X and unchanged spec k/scale bounds. No KNOWN exclusion remains. The before-repair failure was reproduced on all six rows before changing the tests or data.

The retained recheck 1 exact-input audit and Rust failure output give the following upper-quantile comparisons (the lower inverse has the opposite sign):

| q text | Rust output | Exact-input O (display rounded) | Absolute Rust error | Spec bound | Error / bound |
|---|---|---|---|---|---|
| 0.4999999 | 2.5066282747031063e-7 | 2.5066282747031065134978e-7 | 2.08e-23 | 1.7810665117899868e-14 | 1.17e-9 |
| 0.5000001 | -2.506628273311648e-7 | -2.5066282733116483011619e-7 | 7.58e-24 | 1.7810672242165911e-14 | 4.26e-10 |
| 0.999999997 | -5.816757738666654 | -5.8167577386666543972535 | 3.77e-16 | 7.9216480786974008e-7 | 4.75e-10 |

These are observed audit results, not new fixture values. The audit computes scale = |O| + |q| sqrt(2 pi) exp(O^2/2) at the exact binary input. SciPy X agrees at float64 precision. The original stored-reference error reaches only 0.00741 of the condition-scaled bound at these points, despite failing the old relative replay. The normal repair below also supplies corrected mass inputs, scales and independent routes.

F4 (CLOSED in tests, owner decision open on spec wording; grade B, contradictory verification property): D4.16 and spec/pc_shape.yaml's P description assert that the orientation-and-scale maximum always bounds the major-axis maximum. Their closed formulas instead give ratio `2 s1 / (rho sqrt(E))`, also explicitly recognized in tests/pc_shape.rs::bounds_enclose_the_pc_and_maxima_order. The new ignored `d4_orientation_scale_bounds_major_axis` proves the universal claim false at C=I, rho=4. It fails in 0.00 s with the values in D4.16. The implementation and formulas are unchanged. Recheck 3 fix 2 replaced the universal assertion in `d4_orientation_scale_bounds_major_axis` by the proven relation both.pc/major.pc = 2 s1/(rho sqrt(E)) (ratio 0.3032653298563 at C=I, rho=4), which now passes without ignore and also asserts both.pc < major.pc there. Evidence is kept. OWNER DECISION NEEDED: spec/pc_shape.yaml (P note) and D4.16 should say that the orientation-and-scale maximum is the larger one only while rho <= 2 s1/sqrt(E); that file is outside this row and is unchanged, as are the formulas in src/.

RTN/ellipsoid recheck: `d234_extensions_both_types` shares all 294 exact-binary O/S/X component rows for validation faults, round trips, trace, bitwise encounter composition, root residuals and unit transforms. Existing independent RTN and encounter evaluators are reused; S uses Gram-Schmidt/matrices and ellipsoid routes use quadratic/nearest-point/NumPy roots. Scales use mpmath derivatives at 60 digits. Bounds: round trips 256 eps times trace; boundary residuals 128 eps; duration differences 128 eps times absolute root magnitudes (cancellation); unit transforms 256 eps times max(1, magnitude). Approaching/receding/interior samples verify signed roots. No library, dependency, spec or seed-fixture edit.

F5 (CLOSED in recheck 3 after fixes; formerly grade B): `cargo test --offline --test sverif` passes `d3_ellipsoid_tangent_repeated_root_bits` without ignore (fix row SVERIF-FIX-R3-3: a zero discriminant root returns -b/a for both roots). History: the test reproduces [2, 2.0000000000000004] at dr=[-2,1,0], dv=[1,0,0], axes=[1,1,1], violating exact root coincidence. This sole new ignore awaits an authorized library fix; active tests check roots within 4 eps and zero duration. F3 is closed by the merged normal reference repair; F4 remains open. Validation: focused replay, clippy and ruff pass; full gate exited 0 with `GATE GREEN` using `find() { /usr/bin/find "$@"; }; export -f find; TMPDIR=/tmp XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh`. Historical extension-only focused replay: 7 passed, 3 finding-linked ignores in 0.01 s; the merged normal repair enables F3. Regeneration is deterministic (294 extension rows); explicit F5 replay fails as documented.

## Recheck 2: core geometry and screening (closest_approach, encounter_frame, principal_2d, mahalanobis_2d, apsis_gap, encounter_duration)

- Proven in tests/sverif.rs, both types: D3 NoValue/InvalidInput witnesses and precedence (s1 before s2, equal velocities, singular covariance, sphere tangent, equal orbits) in d3_geometry_edges_both_types; D4 frame orthonormality, projection, Pythagoras distance, unit scaling, 1/speed duration, trace/determinant and perturbed-output failures in d4_geometry_properties_both_types.
- DONE (recheck 3 fix 1): the full generator (`python3 tools/sverif/fresh_points.py --date 2026-12-06`, not --pc-only) wrote geometry rows from the repository oracle (tools/oracle/formulas.py) next to the normal and Pc rows. Rows per type (f32 and f64 each): closest_approach 2, encounter_frame 2, principal_2d 3, mahalanobis_2d 2, apsis_gap 3, encounter_duration 3; encounter_plane 0. d2_geometry_fresh_points_f64 and _f32 no longer carry an ignore and both pass with more than 0 rows and no failure, tolerance 256 eps unchanged. No fixture value was typed.
- OPEN: encounter_plane gets no new independent fresh points here. The RTN/ellipsoid recheck above supplies fresh cov_rtn_to_inertial and cov_inertial_to_rtn points and properties; the geometry recheck adds no further coverage for these functions.

## Recheck 2 normal reference repair

The generator was run with `<oracle-venv>/bin/python -I tools/sverif/fresh_points.py --date 2026-12-06`. Its normal section writes 57 f64 and 55 f32 rows; the merged generator also appends 168 Pc rows and 294 RTN/ellipsoid component rows. Each input is rounded independently to its own type, then converted directly from its binary value to mpmath. Decimal text is only the round-trip API transport. The generated `input_bits` column records big-endian IEEE bits and Rust checks it against the parsed API inputs.

Every normal row in [fresh_points.tsv](../../tests/sverif/generated/fresh_points.tsv) records 60-digit O, the residual O-f64(O), S, X, absolute O/S and O/X discrepancies, scale, k, the complete input tuple and its freshness. O uses erfc/erfinv; S uses density quadrature (normalized near tiny masses) or a log-erfc root independent of erfinv; X uses SciPy ndtr/ndtri, or float64 density quadrature in centre/half coordinates for short widths. These routes never call the Rust library. Analytic derivatives evaluate the specified condition scale without a finite-difference truncation error:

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

Focused normal/quantile/sverif tests: 17 passed, one unrelated F4 ignore, 0 failures; sverif execution 0.02 s. All new tests run well below one minute. Clippy with warnings as errors and Python lint pass. Seed fixtures, oracle sources, library, dependencies, specs and Petri behavior are unchanged. The remaining F1 statements and F4 remain open; D3.18 still lacks an inverse iteration-failure witness.

Final configured gate: `find() { /usr/bin/find "$@"; }; export -f find; TMPDIR=/tmp/conj-normal-runtime XDG_CACHE_HOME=/tmp/conj-normal-cache nice -n 10 bash tools/gate.sh`. Result: exit 0, last line `GATE GREEN`. The gate includes all importing Rust/binding test suites, std/no_std builds, fixture MANIFEST checks, lints and generated-file checks. The final tightened X assertion and direct tail monotonicity checks also pass focused std/no_std sverif runs and clippy. The F4 and F5 ignores remain visible and unchanged in the merged suite.

## Combined normal and RTN/ellipsoid merge validation

The merged generator retains 112 normal rows in the repaired 14-column format and
294 RTN/ellipsoid component rows in the extension 9-column format. Each replay
selects its own format, so both independent validation routes run in the same suite.
The merged focused run passes 10 tests with zero failures and the two existing
F4/F5 finding-linked ignores; the six F3 regression rows remain enabled.

A captured generation run with the supplied oracle environment reproduces all
112 normal rows and every extension O/S value, condition scale and bound exactly.
Twelve extension NumPy X components differ at float64 rounding precision from the
tracked values; both sets satisfy the existing independent X bounds. The tracked
reference values are retained. The read-only quantile audit checks 50 normal
inverse rows and leaves the generated TSV unchanged. All 105 statement IDs occur
exactly once, and no conflict marker remains in the four resolved files.

The combined full gate exits 0 and ends with `GATE GREEN`, using the system
`find` function, `TMPDIR=/tmp` and the existing target cache. This includes
std/no_std replay, clippy, all binding suites, MATLAB package/replay checks,
and the XLL harness with zero differences.

## Binding evidence recheck

This inventory is limited to the present C, wasm, pure Go, cgo and Python ctypes surfaces. It adds assertions to existing test streams; it implements no binding and changes no dependencies, shared fixtures, mathematical routes or ignored Rust tests. A `yes` in D5 reports only the specified ABI or existing-reference claim, not fresh independent verification. Missing additions remain inventory gaps, not inferred defects. No pending-task service was accessed.

The retained MATLAB `test_pkg` selects `/tmp` staging when `tempname()` is inside the checkout. The child still asserts `build_pkg:location` for a direct checkout path and a symlink into it, installs outside the checkout, removes checkout paths, calls the installed double/single API and uninstalls. Child failures propagate through `run_octave`; the intentional child-error assertion prevents a false package-test pass. This is the existing F2 repair, not a relaxation of forbidden staging.

Validation: `find() { /usr/bin/find "$@"; }; export -f find; TMPDIR="$PWD/target/task-tmp" XDG_CACHE_HOME="$PWD/target/task-cache" nice -n 10 bash tools/gate.sh` exited 0; last line `GATE GREEN`. The process-local find function uses the system find to avoid the historical launcher shim, without changing the gate. Both environment directories were created inside the checkout before invoking the gate.

- C replay: 5 tests passed, 0.20 s; C99 smoke: 420 checks passed.
- Go race run: pure Go 1.357 s; cgo 1.217 s; zero failures.
- Wasm: 5065 native records, equal bits, generic and all named members; transport/recovery assertions pass.
- Python: focused replay 4 tests in 0.69 s; full suite 148 tests in 4.77 s, including concurrent detail isolation.
- MATLAB: `test_pkg.m` 1/1 and `test_replay.m` 2/2 passed; full replay 5065 checked, zero differences. Generation, lint, build and all MATLAB tests completed in 36 s (package staging remains outside the checkout).
- Remaining configured gate steps passed, including Excel 19 tests and XLL 5065 records, zero differences.

The first gate attempt found a lint-only exception-message issue in the new Python test; assigning its message to a local variable repaired it before the successful full rerun. No product code was changed. The two retained mechanical criteria were also checked directly: `git diff --name-only 84584efe06cbaac9e1424e85ef2fae61a15c8760 01abfef419dd8ee370950e647aefcc193560ec20` and `git diff --name-only aab227a0124c8150e9e0a36035a3979bf2c2219c 10550545c80b6c18a10e51f343d3d6289f1ef58d` each return only `matlab/tests/test_pkg.m`.

## Grades and limits

| Surface | Grade | Open evidence |
|---|---|---|
| Rust core verification | B | F1 D3.1/D3.2 matrices and inverse-failure witness (D3.18); F4 spec wording owner decision (D4.16, D6.6); F5 closed |
| C, wasm, pure Go, cgo, Python ctypes verification | B | D5 inventory now names assertions and specific remaining gaps; public NoConvergence/transport witnesses and independent coverage remain incomplete; successful gate replay alone is insufficient |
| MATLAB package gate | pass | Retained test stages outside checkout while rejecting direct/symlink checkout paths; checkout-local gate recheck recorded above; historical F2 environment observations retained |
| Unestablished pyo3/SIMD additions | SKIPPED | No verified pending task-id inventory; no defect inferred |

Overall grade is B, the lowest open finding grade after closing F3. This is a verification grade, not a claim that every library algorithm is incorrect. Follow-ups are in docs/sverif/followups.md. No implementation fix is made in this recheck.

## Pc recheck: collision methods and shape domains

F1 remains open outside the five normal APIs and these nine Pc methods. Given fresh typed inputs, when `tests/sverif.rs::d4_orientation_scale_major_axis_ratio` runs, then all 14 result fields meet their own spec bounds on six geometries per precision (168 O/S/X rows). The geometries cover ordinary correlation, thin covariance, correlation 0.997, small/large radii and F4. Inputs are independently rounded to f32/f64 and converted exactly to mpmath; full input tuples differ from seed fixtures and extension data.

O/S use 60 digits, agreeing within 1e-30 scale; X agrees within 1e-6 scale. Original-method bounds reuse spec k and condition scales. Extension bounds use |O| and power-of-two k >=16 and >=4 times independent typed numpy mirror error. No bound uses Rust outputs. Chan's S Rice integral and X ncx2 check its isotropic model; the replay also checks equal-determinant/equal-Mahalanobis pairs and isotropic Foster agreement.

Given Pc edges, when `d3_pc_errors_thresholds_both_types` runs, then both types demonstrate invalid miss/radius/covariance/scale/threshold, zero-miss and overflow NoValue, exact endpoints at the maximum, straddling and endpoint residuals below it, rejection above it, and unclipped small-radius outputs above one. These bounded examples do not prove exhaustive error precedence or conditioning coverage.

`d3_pc_chan_public_convergence_limit` observes the public Poisson-mixture NoConvergence at miss (1500,0), unit covariance, radius 0.1 in both types. `d3_pc_foster_bounded_convergence_search` checks 12 f64 cases at miss (0.37,-0.013), covariance diag(1,v), v in {1e-12,1e-6,1,1e6}, radius in {1e-4,1,1e4}. Four hit composite-quadrature limits: (v,r)=(1e-12,1), (1e-12,1e4), (1e-6,1e4), (1,1e4); eight succeed. Public Legendre-node, lower-gamma and Lambert-W iteration-limit witnesses remain OPEN; bounded searches cannot establish unreachability.

F4 test side CLOSED: `d4_orientation_scale_bounds_major_axis` now asserts the ratio relation and passes without ignore; the spec P wording awaits owner decision. Given F4 and fresh shape cases, when `d4_orientation_scale_major_axis_ratio` runs, then both precisions check `both.pc/major.pc = 2*s1/(rho*sqrt(E))` and both orderings. O/S/X also check both maximizing scale fields.

For principal deviations s1>=s2>0 and miss distance rho, orientation-and-scale varies `Q diag((k*s1)^2,(k*s2)^2) Q^T` over rotation Q and k>0, preserving aspect ratio. It aligns the major axis with the miss and peaks at k=rho/(sqrt(2)*s1). The major-axis family varies `diag((k*s1)^2,s2^2)` with the varied axis aligned with the miss, holding the second deviation fixed; its stationary point is k=rho/s1. Neither domain contains the other. The ratio is below one when rho>2*s1/sqrt(E); the fixed-shape scale maximum remains bounded by orientation-and-scale.

Independent S evidence uses eigsy and numerical stationary points of log density, beside closed O and numpy X. Generated F4 f64 rows give both.pc approximately 0.0002299246507321515, major.pc approximately 0.0007581633246407919, ratio approximately 0.3032653298563; the ordinary correlated case has the opposite ordering. Full 60-digit O/S values and both k fields remain in the TSV.

Generate with the oracle Python: `-I tools/sverif/fresh_points.py --date 2026-12-06 --pc-only` (preserves normal rows). Validation uses `nice -n 10 cargo test --offline --locked -j 2 --test sverif`, also with `--no-default-features`, and the unchanged `tools/gate.sh`. No library, dependency, seed fixture, oracle-source or spec changes. F3 remains ignored.

Budget repair validation: the unchanged full gate exits 0 with last line `GATE GREEN`; historical Pc-only focused std/no_std runs each passed 10 tests with F3/F4 ignored. The merged normal repair enables F3; only F4 remains ignored. Final clippy, rustfmt, ruff, pyright, vulture and refurb pass. Duplicate replay and repeated report prose were removed; all 168 Pc rows and the failing F4 assertion remain.

## Merge validation

The combined generator retains 112 exact-input normal rows and 168 Pc rows. All normal rows and all Pc O/S references, scales and k values reproduce unchanged; regeneration on this environment refreshes seven float64 route X values by a few last-place digits within the existing X agreement bound. The TSV is generated output, with separate normal and Pc column headers retained.

The combined `tests/sverif.rs` passes 13 tests in each of std and no_std modes; the existing F4 universal-order assertion remains ignored. All 105 statement IDs are retained and F3 stays closed. Formatting, clippy, Python lint, fixture MANIFEST and lint-standard checks pass. The unchanged full gate exits 0 and ends `GATE GREEN` with process-local system find and writable `/tmp` staging. The refreshed X rows are also checked by the final focused std/no_std replay.

## Recheck 3

Base commit b8b0079. Given the head, when `cargo test --offline --test sverif -- --include-ignored` runs, then 19 tests pass and 4 fail, the same four ignored tests as before. F4 stays OPEN: `d4_orientation_scale_bounds_major_axis` fails with both.pc 0.00022992465073215152 and major.pc 0.0007581633246407919. F5 stays OPEN: `d3_ellipsoid_tangent_repeated_root_bits` gives bits 4611686018427387904 and 4611686018427387905. The tests `d2_geometry_fresh_points_f64` and `d2_geometry_fresh_points_f32` stay ignored: tests/sverif/generated/fresh_points.tsv holds 0 geometry rows (the --pc-only runs keep none, and the full generator was not run in this recheck). F1 stays OPEN for the remaining APIs. No finding is closed in this recheck. No statement changes from SKIPPED: `python3 -I -c 'import mpmath'` fails here, and the oracle Python could not be run in this session, so no new reference was made. No line of src/ is changed. Follow-ups are in docs/sverif/followups.md (four rows, SVERIF-FIX-R3-1 to R3-4).

Recheck 3 fix 2: F4 test closed. Given C=I and rho=4, `d4_orientation_scale_bounds_major_axis` asserts both.pc/major.pc = 2 s1/(rho sqrt(E)) and passes without ignore (`cargo test --offline --test sverif`: 20 passed, 3 ignored). Owner decision still needed: the wording of spec/pc_shape.yaml P note and D4.16 (see F4). No src/ line changed.

## Recheck 3 fix 4 (SVERIF-FIX-R3-4)

Given tools/sverif/fresh_points.py (full run, oracle Python, date 2026-12-06), when it runs, then fresh_points.tsv holds 174 `osx` rows (11 columns: type function args field O S X scale k fresh osx) for the eight public APIs that had no fresh independent O/S/X sample: closest_approach, encounter_frame, encounter_plane, principal_2d, mahalanobis_2d, pc_small_radius, apsis_gap and encounter_duration. Counted per precision, these are the 16 API/type pairs of F1. Inputs are rounded to each type first and passed to mpmath exactly. O, S and X are the routes of tools/oracle/formulas.py, called and not copied. k is the spec k of tools/oracle/gen_fixtures.py, and scale is its condition scale. Every full input tuple is absent from tests/fixtures and tests/data. An X value off by more than 1e-6 scale is written as `-`; only the exactly-zero encounter_plane zm field is affected. Given those rows, when `cargo test --offline --test sverif` runs, then d2_remaining_apis_fresh_osx_both_types passes (O within k eps scale, S within k eps scale + |s-o|, X within k eps scale + |x-o|), with at least three rows per API and type. The sverif test target takes about 1 s. The other rows of the file were regenerated in the same run; they change only in trailing digits. F1 stays OPEN for the D3.1 per-argument special-value matrix and the D3.2 multifault/overflow matrix: both stay SKIPPED, because no generator for them exists yet and they are not O/S/X samples. D3.18 stays SKIPPED: no public input that makes the inverse iteration fail is known.

Previous grade line of recheck 3: `SVERIF: B 2026-12-06 b8b0079`.

## Recheck 3 after the fix rows (CONJ-SVERIF-4-RECHECK-3)

Base commit 2cd1053 (fix rows R3-1 to R3-4 merged). Evidence, as command and output:

- `grep -n ignore tests/sverif.rs`: no match. No ignored test is left to turn on.
- `cargo test --offline --test sverif`: 24 passed, 0 failed, 0 ignored; finished in 0.82 s.
- `python3 -I -c 'import mpmath'` exits 0 here. `python3 -I tools/sverif/fresh_points.py --date 2026-12-06` rewrites tests/sverif/generated/fresh_points.tsv byte for byte (`git diff --stat` is empty after the run), so the oracle rows (O, S, X) of all families reproduce.

Findings:

- F1 OPEN, grade B. Normal, Pc, RTN/ellipsoid, geometry and the eight remaining APIs have fresh O/S/X rows that pass (D2.1, D2.2, D2.4, D2.9 yes). Still open: D3.1 per-argument special-value matrix and D3.2 multifault/output-overflow matrix (SKIPPED: no generator and no test exist; they are not O/S/X samples), and D3.18 (SKIPPED: no public input that makes the inverse iteration fail is known). D3.3 to D3.6 and D3.14 stay SKIPPED: no fresh boundary-neighbor matrices exist. D7.3 stays no.
- F4 OPEN, grade B, test side closed: `d4_orientation_scale_bounds_major_axis` passes with the ratio 2 s1/(rho sqrt(E)). D4.16 stays no and D6.6 SKIPPED until the owner changes the P note of spec/pc_shape.yaml (outside this row).
- F5 CLOSED: `d3_ellipsoid_tangent_repeated_root_bits` passes without ignore; D3.17 is now yes.

Other SKIPPED statements (D1, D5, D6, D7 audits and binding inventories) need tests or audits that this row may not add within its limits; they stay SKIPPED with their reasons above. No line of src/ or other limited folders is changed; no code defect was found. Follow-ups are in docs/sverif/followups.md (SVERIF-FIX-R4 rows).

SVERIF: B 2026-12-07 2cd1053

## Open-finding repair evidence

F4 wording and the conditional shape contract are repaired. The generator adds
876 domain-error and 58 boundary rows per precision for the original 30 APIs.
Reproduce them with `python3 -I tools/sverif/fresh_points.py --date 2026-12-31 --invalid-only`.
The matrix and boundary regression tests failed before generation; the shape and
disposition tests failed before the documentation repair. No numerical code was
changed by that earlier repair. The inverse scan supplies an f32 NoValue witness;
a bounded f64 scan does not prove unreachability. F1 remains open in followups.md.
Earlier focused std/no_std replays passed 29 tests, plus five pc_shape tests;
the fixture MANIFEST, spec/docs and lint checks passed. The full gate is reserved
for the factory; no new grade or gate result is assigned here.

## Retained review continuation: direct contract evidence

D1.12, D1.14, D3.3, D4.4 and D4.7 have direct assertions. Earlier focused
std/no_std sverif runs passed 35 tests, pc_shape five, C convergence two, and wasm
5929 records with equal bits. The Foster density bound is derived in the test.
C/wasm public Chan failures check recovery; D5.4/D5.10 retain their other limits.
There is no public panic/future-Error injection hook. F1 and the binding/doc audits
remain open; followups.md distinguishes repository work from unavailable sources.

## Screen finite-endpoint continuation

D3.14 is repaired: 108 generated O/S records per precision pass. The initial
central-chord regression returned zero instead of two; scaled chord evaluation
repairs it and intermediate overflow. C and pure Go regressions pass. Original
fixtures and bounds are unchanged. Other omissions remain in followups.md;
previous closure-limits paragraphs are historical. No new grade is assigned.

## C transport and public wording repair

D5.5 now has full original-30-API C replay, all 228 argument components,
adjacent multifaults, every pointer null path before invalid input reads, output
preservation and concurrent detail checks in both precisions. The new inventory
failed at 17 versus 30 before expansion. The expanded matrix exposed missing
C argument positions for RTN covariance errors; the repair retains core names
and reasons and reports the owning C argument. C unit/replay/public-witness
checks pass. This is transport evidence, not an O/S/X mathematical route.

The F4 universal ordering also survived in src/alfano.rs public usage docs.
d6_public_shape_ordering_contract failed before correcting that text to the
same conditional ratio already present in the repaired spec. D5.11/D5.12 now
cite the existing Go geometry and shape/dilution O/X extension replays, which
pass in both precisions. Remaining evidence gaps are listed in followups.md.
No grade is assigned by this repair; full gate validation remains a factory step.

The same nested RTN covariance status mapping is repaired in wasm, which
supplies the Python native replay stream. `wasm/tests/sverif.rs` first failed
in both precisions (code 1 instead of 769). Its active tests now require the
owning C argument for each covariance component and negative diagonal, retain
field `c`, and require empty output after failure.


## Correlation, dilution and inner-limit proof continuation

D3.5, D3.11 and D3.13 have current proof in the statement table. New generators
supply 64 both-sign O/S/X field rows and 18 adjacent dilution-threshold rows.
All reference values come from independent oracle definitions. The inner-limit
reachability argument and its checked assumptions are in iteration-limits.md.
The Chan method page now correctly identifies series exhaustion as NoConvergence;
its documentation regression failed before the sentence correction.

The new evidence regressions failed before generation and pass after it. No
core algorithm, iteration bound, seed fixture or tolerance changed. Other open
statements remain inventoried in followups.md; no new grade or full-gate result
is assigned. Full gate execution is reserved for the factory.

## Inverse iteration witness continuation

D3.18 is repaired by `d3_inverse_iteration_witnesses_both_types`. The previous
518-input scan per precision stops 64 bit units above zero and misses the f64
witness at bit pattern 78. A supplementary bounded scan of the first 16,384
positive f64 subnormals observed 46 failing inverse calls (23 probabilities,
both inverse APIs). The permanent regression uses one witness per precision;
it asserts the documented NoValue reason and successful midpoint recovery.
This establishes reachability, not numerical accuracy or unreachability elsewhere.

`d7_inverse_iteration_disposition_matches_witnesses` failed on the old SKIPPED
statement before this documentation repair. The public numerical algorithm,
iteration limit, fixtures and tolerances are unchanged. Remaining F1 and audit
gaps remain explicit in followups.md. No new grade is assigned.

## Go type inventory continuation

D5.14 is repaired by `TestAllPublicRecordsBothPrecisions`, together with
`TestStateFloatHelpers`, `TestErrors` and `TestVersionAndModule`. The new test
compiles each field with its caller type for all seven original records in
both precisions; copies remain independent comparable values. The disposition
regression `d7_go_type_inventory_disposition` failed on the old SKIPPED row.
This closes the original type inventory, without claiming mathematical route
coverage or completeness for later public additions.

## Recheck 5 after the last fixes (CONJ-SVERIF-5-RECHECK-AFTER-THE-LAST-FIXES)

Base commit dab6f64. Each statement marked SKIPPED or no was checked by a command, not by the word `repaired`. Evidence, as command and output:

- `python3 -I -c 'import mpmath'` exits 0, so the system interpreter serves as the oracle.
- `cargo test --offline --test sverif`: 43 passed, 0 failed, 0 ignored.
- `cargo test --offline --test pc_shape`: 5 passed, 0 failed, 0 ignored.
- `grep -c ignore tests/sverif.rs` -> 0: no ignored test.
- `python3 -I tools/sverif/fresh_points.py --date 2026-12-06` leaves `git status --short` empty: the oracle rows (O, S, X) reproduce byte for byte.

Statement table (changes since recheck 3):

| Statement | Result | Evidence |
|---|---|---|
| Statement D3.18 inverse iteration failure | closed (witness exists) | `d3_inverse_iteration_witnesses_both_types` and `d7_inverse_iteration_disposition_matches_witnesses` pass |
| D5.14 Go type inventory | closed | `d7_go_type_inventory_disposition` passes; Go tests are run by the factory gate, not here |
| D4.16 / D6.6 shape ordering | closed | `d4_orientation_scale_bounds_major_axis`, `d4_orientation_scale_major_axis_ratio`, `d6_shape_ordering_contract` pass; tests/pc_shape.rs passes |
| D3.17 repeated root bits | closed | `d3_ellipsoid_tangent_repeated_root_bits` passes |
| D3.1, D3.2, D3.12, D3.19, D3.20, D4.18, D1.18, D5.1, D5.15, D5.19, D7.3 | still SKIPPED or no | only a subset has a test (nonfinite and multifault rows, Pc scope); the finite special-value matrix, the output-overflow inventory and the all-API cross-precision statements have no test |

Findings:

- F1 OPEN, grade B. Open: D3.1 finite special-value matrix, D3.2 output-overflow inventory, and the SKIPPED statements named in the table. This task does not correct code. Not closed by any test run here.
- F2, F3, F5 CLOSED (tests pass, see above).
- F4 CLOSED: the spec wording, the ratio test and the public contract test pass.
- Limit L1: D1.17 and the upstream inventory part of D1.1 cannot be closed. They need upstream texts that AGENTS.md does not allow us to read. They keep grade B and the reason is the source rule.
- Whole gate: not run in this session; the factory runs it on the head.

The grade is the lowest grade of the open findings (F1: B).

SVERIF: B 2026-12-31 dab6f64
