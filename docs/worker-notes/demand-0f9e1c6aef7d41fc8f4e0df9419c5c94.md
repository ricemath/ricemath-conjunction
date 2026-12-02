Implement optional cgo wrappers over the existing C ABI; keep pure Go types and errors.
Write fixture agreement and concurrency tests first, then implement wrappers.
Document measured benchmarks and run the declared gate; preserve protected paths.
Header has 17 computing functions per precision, not 20; wrapping every declared computing function. CodeGraph returned no source from its empty index.
Fixture tests written first; initial build checks missing wrappers. Added explicit C struct conversions without unsafe or lint exceptions.
Initial tests failed on missing wrappers as expected. Static library built; running agreement and race tests for both precisions.
Fixed Go 1.24 compatibility in concurrency test and exhaustive reflection lint; lint cache redirected to writable /tmp.
Agreement and 8-goroutine race tests pass (0.11 s and <0.01 s). Strengthened row coverage and removed benchmark boxing before recording timings.
Focused lint clean. Benchmarks recorded: closest Go/cgo 135.9/361.4 ns, principal Go/cgo 19.00/209.3 ns. Updated docs; running full gate.
Commit summary data: equal-bit successful rows values f64=391, values f32=387, RTN f64=432, RTN f32=399 (totals 823 and 786). All oracle and pairwise bounds pass.
Full gate reached Go lint; staticcheck could not write its default cache. Rerunning unchanged gate with XDG_CACHE_HOME in /tmp.
Gate now passes all Rust/C checks, Go lint, race tests, and all four benchmarks; cross builds are running. Scope audit shows only three cgo files, docs/go.md, and required worker notes.
Complete: tools/gate.sh exited 0 with final line GATE GREEN; host CGO_ENABLED=0 build also passed. No property-test ports were requested or omitted. Launcher owns commits; equal-bit counts above are ready for its commit message.
