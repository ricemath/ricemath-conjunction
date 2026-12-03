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
