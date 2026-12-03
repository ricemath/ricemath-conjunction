Implement native fixture output, Node type checks and bit replay, then integrate the wasm gate.
Read repository rules and existing fixture mappings first; preserve fixtures and dependencies.
Prove negative checks with temporary mutations, restore them, then run the full gate.
Record row counts and timings here for the launcher commit; git writes are prohibited.
Read fixture formats and wrapper ABI; implementing strict native exporter and Node checks next.
Native exporter runs successfully; Node replay and gate step now written. Focused build and lint next.
Focused checks pass: 5065 equal-bit cases; 3 value exports, 31 Functions members. Documentation added; testing rejection paths next.
Negative proof: removing normalInterval from Functions makes check-types.mjs exit 1; declaration restored.
First swap probe failed to compile because replacement matched two functions; narrowed to dispatcher. Swapping normal_interval arguments only on wasm32 then makes replay exit 1; source restored.
Both deliberate mutations rejected; restored source and declarations, rebuilt module, and both scripts pass. Full gate started.
Replay edge probes reject wrong END, missing function, duplicate case, missing END, and a changed result bit; each finishes below 1 second.
Gate WebAssembly block tested with absent node and absent target: both print SKIPPED and finish GATE GREEN. Native counts {'f64': 2565, 'f32': 2500}, total 5065; exporter 9.190 s.
Gate Rust workspace tests pass; no_std tests now running. Skip branches pass in injected dependency probes.
no_std Rust tests and rustdoc checks pass; C checks pass so far. Full gate continues through Go checks.
['target/debug/examples/fixture_results']: 0.172 s; END 5065
['node', 'wasm/tests/check-types.mjs']: 0.089 s; types check: 3 value exports, 31 Functions members
['node', 'wasm/tests/replay.mjs']: 0.258 s; wasm replay: 5065 fixture rows with equal bits
Full gate reached Go staticcheck but failed on its default read-only cache. Rerunning unchanged gate with writable process-only cache environment under target/.
Gate still running, 40.0 s elapsed with writable caches.
Gate still running, 80.0 s elapsed with writable caches.
Gate still running, 120.1 s elapsed with writable caches.
Full gate exit 0, 141.583 seconds; last line: GATE GREEN.
COMPLETE: gate exits 0 with last line GATE GREEN (141.583 s). Replay: 5065 cases (2565 f64, 2500 f32), all 30 functions per precision; 3 value exports and 31 Functions members. Both requested negative probes fail and are restored. Launcher commit evidence: exporter 0.172 s, types 0.089 s, replay 0.258 s; no git writes performed.
