Will reduce the existing cgo row to the enforced 400-line budget.
Preserve wrappers, fixture agreement, error isolation, and benchmarks.
Run focused Go checks, then the declared project gate; no git writes.
Inspected current 723-line cgo package; excess is duplicated precision and call plumbing. Refactoring shared boundary helpers while retaining fixture coverage.
Using typed input aggregates and shared C trampolines to remove repeated marshaling in both precisions. Existing agreement tests will run before and after the refactor.
Baseline race test passed. First trampoline build exposed static C function-address linking; corrected linkage, retaining call-local detail records.
Refactored wrappers pass fixture and concurrent race tests. Continuing line reduction and checking lint before the full gate.
Shared factories now cover every C entry point and precision; reducing fixture harness duplication while keeping all required outcomes.
Fixture agreement, race tests, and golangci-lint now pass after consolidating factories. Preparing final benchmark documentation and gate run.
Package reduced to 350 lines before docs; all lint checks passed. Benchmark rerun recorded 150.3/497.0 ns closest approach and 19.91/369.6 ns principal axes (Go/cgo). Running declared gate now.
Gate is in progress; grouped callable bindings keep all signatures while avoiding repeated wrapper bodies. Fixture equal-bit counts: f64 823/854, f32 786/806 successful value rows.
Gate passed Rust, C, docs, and Go formatting; staticcheck could not write its default cache outside the sandbox. Rerunning with XDG_CACHE_HOME under /tmp; no source change needed.
Finished: 350 Go lines; docs section 30 lines, plus status row and this 13-line work record, remain below 400 total row lines. Full gate exited 0 with GATE GREEN, including race tests, all four benchmarks, and five cross builds; no tests omitted.
