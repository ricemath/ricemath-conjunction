Reduce the reported quantile function count to the budget of eight.
Inspect existing implementation and preserve numerical behavior and coverage.
Run the focused quantile tests and the declared project gate.
The existing row has three Rust APIs plus separate oracle and replay helpers; consolidate helper functions without changing formulas or reference rows.
Consolidated five oracle helpers; all three focused tests pass. Ruff found a loop closure capture; bound q explicitly before the full gate.
Finished: oracle functions reduced from seven to two (five removed, reported total 13 to 8); regenerated data are byte-identical. Focused tests pass, the full gate ends GATE GREEN, and protected paths are unchanged.
