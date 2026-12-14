I will inspect the repository plan and arithmetic candidates before choosing the batch API.
I will add failing Rust tests before the scalar lane kernels.
The API will check every length before writing and preserve each scalar result.
I will run focused tests and the declared project gate, without changing fixtures or dependencies.
The new batch test failed on the missing API as expected. Scalar wrappers now validate lengths before running chunks; next I will run the focused tests and lints.
All three focused tests pass in 0.07 seconds. The initial length-error expectation now follows the documented first-input length rule; workspace clippy is running.
Commit message rationale: add scalar batch APIs for three screening and distance functions.
Chosen: apsis_gap has bounded arithmetic and shell comparisons; encounter_duration has bounded arithmetic and a square root; mahalanobis_2d has a fixed Cholesky calculation and hypot. Each returns one scalar value.
Deferred arithmetic candidates: closest_approach, encounter_frame, rtn_frame, cov_rtn_to_inertial, cov_inertial_to_rtn, encounter_plane_rtn, relative_state_rtn, miss_vector_rtn and encounter_plane return geometry records or vectors. This first API prioritizes scalar outputs within the three-function scope and line limit.
Deferred arithmetic candidates: ellipsoid_entry_exit and ellipsoid_duration use more branch cases and scaled path geometry; the simpler sphere filter is selected first. pc_max_small_radius is bounded arithmetic but returns a two-field maximum record, so it is deferred with the geometry records.
Excluded: principal_2d computes atan2. normal_interval, normal_centred and normal_upper_tail use transcendental normal masses. normal_upper_quantile and normal_quantile use iterative refinement and logarithms.
Excluded: pc_small_radius and pc_small_radius_scaled use exp. pc_orientation_bounds, pc_max_major_axis and pc_max_orientation_scale use principal axes with atan2; the bounds also use exp. pc_dilution_scales uses logarithms and iterative Lambert W refinement.
Excluded: pc_foster uses adaptive integration, trigonometry and normal masses. pc_chan sums a series to convergence. pc_equal_area_square uses principal-axis angles and normal masses.
The sealed Float methods are scalar arithmetic infrastructure, not standalone conjunction workloads. VERSION is a constant. The new batch_kernel function reports the active scalar kernel.
Commit validation: tests/batch.rs was written first and failed because the batch API did not exist. Its fixtures use routes O and X through tests/common, with bit and error equivalence as route P.
The gate passed fixtures, specs and function docs, then failed because new root exports require edits to docs/pages/functions.md and nine language/readme pages outside the task scope. I will finish Rust validation and request the required documentation scope.
The no_std batch test passes in 0.09 seconds. The final implementation and test files total 367 lines; full workspace and no_std regression suites are running before the owner question is saved.
Workspace tests reached the expected documentation blocker: tests/doc_examples.rs::readme_has_a_section_for_every_root_function requires a README section for each new export. Numerical tests and batch tests reached so far pass; no protected documentation has been edited.
Stopped for owner scope authorization in NEEDS_OWNER.json. Final checks: batch tests pass for std and no_std; workspace clippy, rustdoc with warnings denied, formatting and function-doc checks pass. Both full Rust suites stop at the missing README section, and the gate stops at missing documentation. Candidate selection rationale is recorded above for the launcher commit message.
