# Changelog

Release notes for users of `ricemath-conjunction`.

## Unreleased
<!-- parts -->
- Gate: a review that sets `SKYBUILD_REVIEW_BASE` runs only the steps of the languages that the change touches (`tools/gate_scope.py`); a failing step of that shorter gate makes the whole gate run. The merge gate runs every step as before.
- CI: the GitHub gate check runs with corrected tool versions in the updated shared image.

- Pages: Kotlin, PHP, Swift and Visual Basic have a page each (the package is in preparation) and a plain name in the Languages line.
- R package: `r/src/Makevars` links the static library `libricemath_conjunction_capi.a` (with `-ldl -lpthread -lm`) instead of the shared library with an rpath to the build folder. The installed package loads after the build folder of the C library is gone. `r/tests/testthat/test-readme-examples.R` runs the examples of `r/README.md` in order in one new environment and fails when the page is missing or an example stops.

- C library: the shared library now names itself `libricemath_conjunction_capi.so` (Linux) or `@rpath/libricemath_conjunction_capi.dylib` (macOS), not a folder of the build machine, so a program that is linked with it starts on another computer. A program finds the library through the rpath it was linked with, or through the standard library folders.

- Packaging: every wheel of the `wheels.yml` workflow carries `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in its `*.dist-info/licenses/` folder. Each step that runs `maturin build` first copies the three root files into `python/` (`tools/python/stage_licences.sh`), and each wheel job checks its wheels before the upload (`tools/python/check_wheel_licences.py`). The gate does the same for its wheel. `tests/licence_staging.rs` fails when a build step or a wheel job lacks the call.

- CI: the platform jobs of `release-ci.yml` (native, Alpine and the emulated targets) run every test of the C package (`cargo test --release --locked -p ricemath-conjunction-capi`), so `geometry_c`, `measured_c` and `propagate_c` run on each platform too. The Alpine job runs no test of those three files (their source limits them to targets that are not musl); the list `CAPI_TEST_EXCEPTIONS` in the workflow names them with the reason. `tests/platform_workflows.rs` fails when a test file of `capi/tests/` is in no job and in no exception.

- Tests: the gate and the platform runs test the unpacked crate package, as a user gets it. Repository tests (documents, workflows, other languages) are left out of the package by `include`; the README link tests moved to `tests/repo_doc_links.rs`.
- Ada: the gate runs gnatcheck (rules in `ada/gnatcheck.rules`: no goto, no abort, no recursion, complexity 20) and puts the installed tool folder on the PATH; three subprograms are split into private helpers with the same results.

- Rust API change (for release 0.2.0): `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` of `ricemath_conjunction::uncertain` are now the types of the shared number crate `ricemath-core`, which the ricemath libraries share. `Measured::new` returns the shared error, which converts into `UncertainError` with `?` and the same text. `Measured::value` and `Measured::std_dev` take `&self`. `Fraction` is exported, so `Measured::from_fraction` can be used. `WarningKind` has one more variant that this library does not produce. Results, warnings and error texts do not change.

- CI: the GitHub `gate` workflow runs on pushes to `main`, `dev-*` and `release/**` branches, on tags and on pull requests; pushes to `task/...` branches no longer start it.

- Go and Ada: `Mahalanobis3d`, `Mahalanobis3dCombined`, `Mahalanobis3dBatch`, `Mahalanobis3dTail` and `Mahalanobis_3D`, `Mahalanobis_3D_Combined`, `Mahalanobis_3D_Batch`, `Mahalanobis_3D_Tail`: native ports of the three-dimensional miss distance and its tail, tested with the reference files of `tests/data/distance3*.tsv`. WebAssembly and JavaScript (`mahalanobis3d`, `mahalanobis3dCombined`, `mahalanobis3dTail`) and Excel (`MAHALANOBIS_3D`, `MAHALANOBIS_3D_COMBINED`, `MAHALANOBIS_3D_TAIL`) have the single forms; the batch form is not in those languages.
- Gate: when the Ada `gnatcheck` step fails, it prints each finding (source file, line, column and rule text) from `gnatcheck.out` in the Ada object folder, and it deletes the old report before the run; when there is no finding, it prints the path it looked for and the report.
- Gate: the child processes of the gate prerequisite check (`.github/workflows/gate-prerequisites.mjs`) now share one 60 s time limit (`CHILD_LIMIT_MS`), so a busy machine no longer fails the check with `ETIMEDOUT`; a stopped process reports the limit and the command.
- Rust: `mahalanobis_3d`, `mahalanobis_3d_combined`, `mahalanobis_3d_batch` (the miss distance in standard deviations in three dimensions, by a Cholesky factor) and `mahalanobis_3d_tail` (the normal tail probability of that distance; not a collision probability).
- C library, C#, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and Excel XLL: `mahalanobis_3d`, `mahalanobis_3d_combined` and `mahalanobis_3d_tail` (not the batch form).
- Fortran, MATLAB and Octave: measured forms for the 12 geometry functions (`closest_approach`, `encounter_frame`, `rtn_frame`, the two covariance changes, `encounter_plane`, `encounter_plane_rtn`, `relative_state_rtn`, `miss_vector_rtn`, `mahalanobis_2d` in Fortran only because MATLAB had it, `ellipsoid_entry_exit`, `ellipsoid_duration`). Tests replay `tests/data/uncertain_geometry.tsv`; `tools/check_fortran_matlab_uncertain_coverage.py` (in the gate) reads the C header and fails when a form is missing. Plain calls do not change.
- Go: `U` and `Propagate` forms for the 12 geometry functions (`ClosestApproachU`, `EncounterFramePropagate`, and so on), written natively with a five-point central difference as in Rust; the result type is `MultiUncertain` (value, std_dev, covariance, Jacobian, warning). A test reads the C header and fails when a Go form is missing. JavaScript (`wasm/`): the same 12 functions take `{ value, stdDev }` records (`wasm/tests/uncertain.mjs` replays `tests/data/uncertain_geometry.tsv`). Excel (Office.js): `_U` functions for the 12, `CONJUNCTION.CLOSEST_APPROACH_U` and so on (`excel/tests/uncertain.test.ts`). `tools/check_js_uncertain_coverage.py` (in the gate) reads the C header and fails when `wasm/` or `excel/` lacks a form. Ada is not done yet: 12 geometry functions and 6 `pc_*` functions stay in `PENDING` of `tools/check_ada_uncertain_coverage.py`.
- Ada: the package `Geometry_Measured` has the uncertainty form of the 12 geometry functions and of `Pc_Max_Small_Radius`, `Pc_Max_Major_Axis`, `Pc_Max_Orientation_Scale`, `Pc_Orientation_Bounds`, `Pc_Small_Radius_Scaled` and `Pc_Dilution_Scales`, with an optional correlation matrix. The slopes are five-point central differences. Tests replay `tests/data/uncertain_geometry.tsv` and `tests/data/uncertain_reference.tsv`. The list `PENDING` in `tools/check_ada_uncertain_coverage.py` is empty. Go, JavaScript and Excel: see the lines above and below.
- C: `rm_conjunction_<name>_propagate` and `_propagate_f32` for the same 12 geometry functions (`capi/include/ricemath_conjunction_uncertain.h`). A vector result has one deviation and one gradient row for each output; the gradient rows are the Jacobian, and the full output covariance is `J S J^T` from it. A zero miss in a frame function returns status 7. `tools/check_scope_header.py` (in the gate) fails when an in-scope function of `docs/uncertainty-scope.md` has no `_u` or `_propagate` form in the C header. The Java, Ada, Python and WebAssembly layers do not have these forms yet.
- Excel XLL: the gate now checks that each function with an uncertainty form in the C header has a `_U` form in `excel-xll/`, and `docs/pages/excel-xll-examples.md` shows a plain and an uncertain call for each of the 18. No behaviour changes. The 12 geometry functions are listed in `EXEMPT` in `tools/check_xll_uncertain_coverage.py` with the layout reason: they have no `_U` form in Excel yet.
- Rust: `_u` and `_propagate` forms in `ricemath_conjunction::uncertain_geometry` for `closest_approach`, `encounter_frame`, `rtn_frame`, `cov_rtn_to_inertial`, `cov_inertial_to_rtn`, `encounter_plane`, `encounter_plane_rtn`, `relative_state_rtn`, `miss_vector_rtn`, `mahalanobis_2d`, `ellipsoid_entry_exit` and `ellipsoid_duration`. Inputs are flat arrays; the result has the value, the standard deviation and the full covariance of the outputs, and the Jacobian. A zero miss in a frame function is unavailable. Plain calls do not change. 
- Python: the wheel workflow builds a source package (artifact `extra-sdist`, not on PyPI yet) that installs with no built C library, and wheels for free-threaded Python 3.14t (artifacts `extra-freethreaded-*`). The normal wheels do not change.
- C release: archives for Windows on ARM64 (`aarch64-pc-windows-msvc`) and for x86-64-v3 and x86-64-v4 on Linux and Windows, 10 archives in all; the normal archives stay baseline. See `docs/c-api.md`.
- Excel add-in and XLL: a function with `_U` at the end beside each of the 18 functions that the C library propagates (for example `CONJUNCTION.PC_CHAN_U`). The arguments are the inputs, then one standard deviation for each input; the result has one row for each output with value, std_dev and note. Existing formulas do not change. See `docs/excel.md` and `docs/excel-xll.md`.
- MATLAB and Octave: the in-scope functions accept scalar structs with `value` and `std_dev` and return `value`, `std_dev` and `gradient`; plain calls do not change. See `docs/matlab.md`.
- COBOL: the copybook `RMUNC` with an entry ending in `-U` for each of the 18 functions that the C library propagates, the copybooks `RMUNCREC` and `RMUNCTAB`, and the example `cobol/examples/uncertain.cob`. Plain calls do not change.
- Python and R: an uncertain argument now goes to the `_propagate` functions of the C library with a correlation matrix. Each result is the plain nominal value plus the sum of gradient times (input minus nominal), made with the operators of the caller's own type, so correlations survive later calculations. A near limit gives `NearLimitWarning` (Python) or a `ricemath_near_limit` warning (R); an unavailable output is `None` (Python) or `NA` (R); when no output is available the call raises `UnavailableError` (Python) or a `ricemath_error` of kind `unavailable` (R). The C library names status 7 `unavailable`.
- C#: the type `Measured`, the result records `MeasuredResult`, `PcMaxResult`, `PairResult` and `PrincipalResult`, and an overload with the same name and `Measured` arguments for the 18 functions that the C library propagates (for example `Conjunction.PcFoster(MeasuredEncounter, Measured)`), with `Warnings`, `IsAvailable` and the methods with the ending `Propagate` for arrays and a correlation matrix. Plain calls do not change.
- Perl: the in-scope functions accept `{ value => ..., std_dev => ... }` records and return `value`, `std_dev` and `gradient`; plain calls do not change. See `docs/perl.md`.
- Fortran: the type `measured`, the type `measured_result` and the function `note_text`, and measured forms with the same names for the 18 functions that the C library propagates (`pc_foster`, `pc_chan`, `pc_small_radius`, `pc_equal_area_square`, the `pc_max_*` and orientation functions, `pc_small_radius_scaled`, `pc_dilution_scales`, `principal_2d`, the five `normal_*` functions, `apsis_gap` and `encounter_duration`), with gradients, a note for each output and an optional correlation matrix. Plain calls do not change. The other functions in scope have no C propagation function yet.
- Ada: measured overloads with the same names for `Normal_Interval`, `Normal_Centred`, `Normal_Upper_Tail`, `Normal_Upper_Quantile`, `Normal_Quantile`, `Apsis_Gap` and `Encounter_Duration`, and `Pc_Chan` (packages `Uncertain`, `Normal_Measured`, `Screen_Measured`, `Chan_Measured`). Plain calls do not change. Then `Pc_Small_Radius`, `Pc_Foster` (package `Disk_Measured`), `Pc_Equal_Area_Square` and `Principal_2D` (package `Plane_Measured`). The gate runs `tools/check_ada_uncertain_coverage.py`, which fails when a function with an uncertainty form in the C header has none in ada/. Six functions are still to do: `Pc_Max_Small_Radius`, `Pc_Max_Major_Axis`, `Pc_Max_Orientation_Scale`, `Pc_Orientation_Bounds`, `Pc_Small_Radius_Scaled` and `Pc_Dilution_Scales`.

- Ada: the gate runs the AUnit tests and fails when gprbuild or AUnit is missing, or when a test fails; it no longer prints SKIPPED for them. `docs/ada.md` has the example as it is in `ada/examples/` and a section for `Pc_Monte_Carlo`.

- C#: the NuGet package `RiceMath.Conjunction` holds the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64; the workflow `nuget.yml` builds and tests it and uploads the artifact `nuget-package`; it publishes nothing.

- No change for callers: a new test pins the plain signatures and results, a benchmark records the time of plain calls, and `docs/uncertainty-scope.md` lists the functions, limits and seams for uncertain numbers.

- C, Java and the Excel XLL expose caller-draw Monte Carlo collision estimates with hit counts and confidence bounds.

- Rust: `monte_carlo::pc_monte_carlo` samples the full relative-state covariance from caller-supplied normal draws and returns hit counts, probability and conservative binomial confidence bounds.

- The C library `capi/` (static and shared) has 17 functions in f64 and f32. It returns status codes and a caller-owned error detail. The header is `capi/include/ricemath_conjunction.h`. Build it from a checkout.

## Rust and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust: new module `batch` with `apsis_gap_batch`, `encounter_duration_batch` and `batch_kernel`. A batch function computes its function for many inputs in one call. Each result has the same bits as the function for one input, or its error.
- Rust: if a slice has the wrong length, a batch function gives `BatchError` and writes no output.
- Rust: new feature `simd`, off by default. With it, the batch functions use AVX2 code on x86_64 or NEON code on ARM64. The results stay the same. Without it, the crate has no unsafe code.
- No change to the other functions or their results. The Python package has no batch functions.

## Python 0.1.1 (2026-12-12)

- PyPI package `pyrmathconjunction`.
- 30 functions in f64 and f32, called through ctypes. `docs/python.md` has a checked example.

## JavaScript and TypeScript 0.1.1 (2026-12-10)

- npm package `@ricemath/conjunction`.
- A WebAssembly module with a JavaScript wrapper: 30 functions in f64 and f32. `docs/wasm.md` has a checked Node example.

## Rust 0.1.1 (2026-12-08)

- Crate `ricemath-conjunction` on crates.io, version 0.1.1.

## Rust 0.1.0 (2026-12-07)

First release of the Rust crate on crates.io.

- Conjunction geometry: `closest_approach`, `encounter_frame` and `encounter_plane`.
- Covariance and small-radius probability: `principal_2d`, `mahalanobis_2d` and `pc_small_radius`.
- Stable standard normal masses: `normal_interval` and `normal_centred`.
- Collision probability: `pc_foster`, `pc_chan`, `pc_equal_area_square` and `pc_max_small_radius`.
- Screening filters: `apsis_gap` and `encounter_duration`.
- Each function accepts `f32` and `f64`. The errors are `InvalidInput`, `NoValue` and `NoConvergence`.
- The crate supports `no_std`, needs no allocation and has no unsafe code. `libm` is the only dependency.
- The results agree with independent reference values. The [validation report](docs/validation-report.json) lists the largest errors.
