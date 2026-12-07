KEY_TAIL: SVERIF-FIX-R2-1-NORMAL-REFERENCES
TITLE: Conjunction SVERIF recheck fix 1: repair the normal reference replay
SIZE: m
DEPENDS_ON: none
TEXT: F3 and the normal portions of F1 (D2.3/D2.15, D3.7–9/D3.18, D4.5/D4.17, D7.2/D7.7). Generate O from exact independently rounded binary inputs, record each normal API's condition scale and k, S/X and actual errors, and prove tuple-level freshness. Turn on tests/sverif.rs::d2_known_upper_quantile_near_half_f64 after correcting the references and assertions. Preserve the evidence that the old library-accuracy diagnosis was false; do not widen tolerances. Limit implementation writing to this five-function family; retain unmet non-normal statements for their rows.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only. No library, dependency, seed fixture, oracle-source or spec edits. Each new test runs in under one minute; no whole-board reads or Petri changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the five normal APIs, when the generator runs, then exact f32/f64 inputs have independently computed O/S/X, spec k/scale and tuple freshness recorded; tests/sverif.rs::d2_fresh_points_f32 and d2_fresh_points_f64 verify actual errors.
2. Given the six F3 rows, when tests/sverif.rs::d2_known_upper_quantile_near_half_f64 runs without ignore, then all pass their actual spec bounds and no row is excluded by KNOWN.
3. Given normal endpoint and branch-neighbor inputs, when normal tests in tests/sverif.rs run, then named errors, limiting masses, monotonicity and round trips pass for both types within their justified bounds.

KEY_TAIL: SVERIF-FIX-R2-2-CORE-GEOMETRY
TITLE: Conjunction SVERIF recheck fix 2: verify geometry and screening with fresh inputs
SIZE: m
DEPENDS_ON: none
TEXT: F1 for approach, gauss2, encounter and screen: D2.1/D2.2/D2.4/D2.9, their D3 boundaries and D4 geometry/unit properties. Extend the fresh-point harness only for the eight original geometry, covariance and screening APIs. Reuse the repository oracle definitions by calls; never read external implementations. No existing ignored test belongs to this group; name each newly proven statement and retain any unmet statement as open. Establish InvalidInput/NoValue witnesses and independently rounded f32 edge behavior for this group.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only. No library, dependency, seed fixture, oracle-source or spec edits. Each new test runs in under one minute; no whole-board reads or Petri changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given eight geometry/screening APIs, when their fresh O/S/X cases replay in tests/sverif.rs, then both precisions and every result field meet the spec bounds with inputs absent from fixture tuples.
2. Given degenerate motion, covariance boundaries and sphere/orbit endpoints, when the geometry edge tests in tests/sverif.rs run, then named error precedence and valid limiting outputs agree with the domains for both types.
3. Given transformed geometry and units, when property tests in tests/sverif.rs run, then frame, projection, distance and duration identities meet propagated bounds, and perturbed outputs fail the corresponding assertions.

KEY_TAIL: SVERIF-FIX-R2-3-PC-METHODS
TITLE: Conjunction SVERIF recheck fix 3: verify collision methods and explain the shape ordering
SIZE: m
DEPENDS_ON: none
TEXT: F1 for Foster, Chan, square and alfano (including dilution/shape), and F4. Cover D2.5–8/D2.13–14 and their D3/D4 statements. Keep this work to the nine Pc methods and their harness. Seek bounded public NoConvergence witnesses; record unresolved reachability rather than invent one. The ignored tests/sverif.rs::d4_orientation_scale_bounds_major_axis must remain failing and linked to F4 until the contradictory D4.16/spec P claim is resolved by the owner; do not change the task criteria or formulas to make that assertion pass. Add a passing ratio/property test alongside it and document the two optimization domains with oracle evidence.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only. No library, dependency, seed fixture, oracle-source or spec edits. Each new test runs in under one minute; no whole-board reads or Petri changes. Any writing beyond 40 minutes requires a specific dependent continuation.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given nine Pc methods, when fresh independently rounded O/S/X cases replay in tests/sverif.rs, then all result fields satisfy their own spec bounds, with Chan checked against its isotropic model.
2. Given Pc edge and convergence cases, when tests/sverif.rs runs, then errors, thresholds, maxima and unclipped small-radius outputs have observed evidence; unavailable public convergence-limit witnesses remain explicitly open.
3. Given F4's counterexample and fresh shape cases, when ratio checks in tests/sverif.rs run, then both.pc/major.pc agrees with 2*s1/(rho*sqrt(E)), while the original ignored universal-order assertion remains linked to unresolved F4 until owner resolution.

KEY_TAIL: SVERIF-FIX-R2-4-RTN-ELLIPSOID
TITLE: Conjunction SVERIF recheck fix 4: verify RTN composition and ellipsoid crossings
SIZE: m
DEPENDS_ON: none
TEXT: F1 for the eight RTN, RTN-encounter and ellipsoid APIs: D2.10–12, D3.15–17/D3.19 and D4.12–14/D4.18. Extend only these fresh-point evaluators and their edge/property tests. No existing ignored test belongs to this group; add finding-linked ignores only for newly demonstrated failures. Preserve exact caller-type input rounding and the no-rotating-velocity convention.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only. No library, dependency, seed fixture, oracle-source or spec edits. Each new test runs in under one minute; no whole-board reads or Petri changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given eight extension APIs, when fresh O/S/X samples replay in tests/sverif.rs, then both types and every result component satisfy their extension-specific bounds.
2. Given near-collinear states, indefinite permitted covariances and tangent/stationary/receding paths, when extension edge tests in tests/sverif.rs run, then validation order and signed roots match the contracts.
3. Given rotations and crossing roots, when tests/sverif.rs property checks run, then both covariance round-trip directions, trace, bitwise encounter composition, root boundary residuals and unit transforms satisfy justified bounds.

KEY_TAIL: SVERIF-FIX-R2-5-BINDING-EVIDENCE
TITLE: Conjunction SVERIF recheck fix 5: complete the present binding evidence inventory
SIZE: m
DEPENDS_ON: none
TEXT: F1 for D5.1–19 and F2, the MATLAB package test that rejects staging under the required checkout-local TMPDIR. Inventory only C, wasm, pure Go, cgo and Python ctypes surfaces and their existing tests; distinguish native bit agreement from independent mathematical routes. Read pending-task evidence only by known task id when access is separately authorized; otherwise keep it SKIPPED. No existing ignored Rust test belongs to this group. Prioritize missing ABI/error/precision assertions; reuse existing replay streams and tests rather than implementing bindings or changing shared fixtures.
Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, wasm/tests/replay.mjs, go/cgo/conjunctioncgo_test.go, python/tests/test_replay.py, matlab/tests/test_pkg.m, docs/sverif/report.md.
Limits: tests only. No implementation or dependency changes. Each new test runs in under one minute; no whole-board reads, log reads or Petri changes. No live-service/REST access without separate authorization.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given present surfaces, when the C, Node, Go and existing Python replay tests in the named files run, then the report maps every D5 statement to an actual passing assertion or a specific unresolved item; missing additions are not inferred to be defects.
2. Given success, invalid input and transport errors, when the named binding replay tests run, then result layout/precision, unchanged failed outputs, detail fields and concurrent call isolation satisfy the ABI contracts.
3. Given checkout-local TMPDIR and XDG_CACHE_HOME, when matlab/tests/test_pkg.m runs through tools/gate.sh, then the installed-package test passes while forbidden checkout staging is still rejected and the gate ends GATE GREEN.
4. Given a missing public NoConvergence witness or pending-task id, when docs/sverif/report.md is read, then the relevant D5 gap remains explicit and is not closed using a simulated core error or native-only agreement.

KEY_TAIL: SVERIF-FIX-R2-6-DOC-EVIDENCE
TITLE: Conjunction SVERIF recheck fix 6: audit public documentation and verification omissions
SIZE: m
DEPENDS_ON: none
TEXT: F1 for D1.12/D1.14/D1.18, D6.1–6 and remaining D7 evidence/omission statements. Audit public-item units, ranges, precision choices, citations and executable examples using repository sources; do not invent missing upstream locators or comparisons. No existing ignored test belongs to this group; preserve F3/F4 until their evidence is resolved. Reuse existing documentation and mutation checks, adding only missing assertion coverage. Limit writing to the evidence inventory and its tests; report implementation/documentation defects for subsequent authorized rows.
Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md.
Limits: tests only. No library, dependency, seed fixture, oracle-source, original criterion or spec edits. Each new test runs in under one minute; no whole-board reads or Petri changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given public types, fields, constants and functions, when documentation and compile checks in tests/sverif.rs run, then each D1/D6 obligation has a named passing assertion or a precise unresolved finding.
2. Given fixture exclusions, skip/cfg gates and property assertions, when tests/sverif.rs audit checks run, then omitted domains and both-type mutation coverage are explicitly inventoried without counting omissions as agreement.
3. Given missing upstream text or an unresolved finding, when docs/sverif/report.md is read, then no unread citation locator, full-coverage claim or grade A is asserted; the last line reflects the lowest open finding grade.
