Implement the authorized Go fixture replay helper and three gauss2 functions.
Read the plan and Rust definitions, then write tests before implementation.
Match fixture tolerance rules and input errors exactly; verify mutation detection.
Run focused Go tests and the project gate; leave commits to the launcher.
- 2026-12-02T17:48:45Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-64cc552bb1d14affb06f17dfe153a6f4.md.
Read Rust formulas, replay rules and Go helpers; wrote replay adapters and all requested property/input tests before implementation. Focused baseline run started; next implement the missing functions.
Baseline focused tests failed because Principal2d, Mahalanobis2d and PcSmallRadius did not exist. Implemented the Rust operation order with explicit product rounding; running race-enabled replays and mutation guards next.
