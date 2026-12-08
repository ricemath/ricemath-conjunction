# Notes: CONJ-MUTANTS-8
Plan: run cargo mutants on the four files, write tests for the missed mutants, list equivalents in docs/mutants/8-foster-normal.md, run gate.
- cargo mutants run was not permitted; checked by hand instead.
- two cfg(test) tests in src/foster.rs kill mutants 127:41 and 177:31 (hand check: each fails with the change).
- 22 listed as equivalent; doc written; cargo fmt applied. Next: gate.
