Implement the C replay tests for the 17 named functions using the existing fixture and RTN rows.
Use one function table for both precisions and check output bits, error positions, and complete error details.
Exercise NaN inputs and repeated calls across four threads to detect shared state.
Run the focused tests, both requested mutation checks, and the declared project gate; record evidence here for the launcher commit.
- 2026-12-02T10:48:14Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-a2eebe36a5814712a111b29f4f94dccd.md.
Implemented the shared table, both precision modules, marker/detail comparisons, NaN positions, and scoped threads; running the first full replay.
Focused replay passed: f64 1293/439 errors and RTN 201/167/168; f32 1251/445 errors and RTN 193/157/158. All four tests including 127 NaNs per type and threaded replay finished in 0.24 seconds. Checking formatting and lints next.
Mutation check: Foster dispatch rejected (exit 101); both replay tests fail and diagnostics name pc_foster. Original C source restored.
Mutation check: Encounter field position rejected (exit 101); both replay and NaN tests fail for both precisions. Original C source restored.
Both required mutations were detected and reverted: wrong Foster dispatch failed both replay tests; mapping encounter fields to r failed all four tests. The gate is running; reviewing independence of expected input/output conversion before final validation.
Review found shared C conversion implementations in the expected path. Added independent field-copy mirrors in the test so C input/output conversion defects cannot be reproduced by the expected path; no production change.
Independent conversion review complete; test file is 332 lines with no lint exceptions or dependency changes. First gate has passed workspace tests and is checking no_std; final gate will validate the conversion refinement too.
Gate workspace and no_std tests, documentation, and microcontroller build passed. Awaiting final C smoke/static-library checks, then rerun the gate with the independent conversion refinement.
Final focused test passed all four tests in 0.30 seconds with unchanged exact counts. Final gate passed clippy, lint checks, workspace tests (replay 0.17 seconds), and no_std tests; documentation and C packaging checks are finishing.
COMPLETE: final tools/gate.sh exited 0 with last line GATE GREEN. Added capi/tests/replay.rs (332 lines); no production correction, fixture edit, dependency, or lint exception needed. Commit evidence: f64 1293 rows/439 errors (RTN 201/167/168), f32 1251/445 (RTN 193/157/158); focused suite 0.30 seconds, gate suite 0.17 seconds. Both requested mutations failed as expected and were reverted.
