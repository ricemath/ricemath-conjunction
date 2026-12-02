Implement the C replay tests for the 17 named functions using the existing fixture and RTN rows.
Use one function table for both precisions and check output bits, error positions, and complete error details.
Exercise NaN inputs and repeated calls across four threads to detect shared state.
Run the focused tests, both requested mutation checks, and the declared project gate; record evidence here for the launcher commit.
- 2026-12-02T10:48:14Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-a2eebe36a5814712a111b29f4f94dccd.md.
Implemented the shared table, both precision modules, marker/detail comparisons, NaN positions, and scoped threads; running the first full replay.
