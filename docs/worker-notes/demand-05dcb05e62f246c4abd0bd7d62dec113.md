# Notes: CONJ-MUTANTS-8
Plan: run cargo mutants on the four files, write tests for the missed mutants, list equivalents in docs/mutants/8-foster-normal.md, run gate.
- cargo mutants run was not permitted; checked by hand instead.
- two cfg(test) tests in src/foster.rs kill mutants 127:41 and 177:31 (hand check: each fails with the change).
- 22 listed as equivalent; doc written; cargo fmt applied. Next: gate.
- 2026-12-08T21:16:48Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/mutants/8-foster-normal.md, docs/worker-notes/demand-05dcb05e62f246c4abd0bd7d62dec113.md, src/foster.rs.
- 2026-12-08T21:17:49Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/mutants/8-foster-normal.md, docs/worker-notes/demand-05dcb05e62f246c4abd0bd7d62dec113.md, src/foster.rs.
- 2026-12-08T21:18:49Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/mutants/8-foster-normal.md, docs/worker-notes/demand-05dcb05e62f246c4abd0bd7d62dec113.md, src/foster.rs.
- 2026-12-08T21:19:49Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/mutants/8-foster-normal.md, docs/worker-notes/demand-05dcb05e62f246c4abd0bd7d62dec113.md, src/foster.rs.
- 2026-12-08T21:20:50Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/mutants/8-foster-normal.md, docs/worker-notes/demand-05dcb05e62f246c4abd0bd7d62dec113.md, src/foster.rs.
- 2026-12-08T21:21:51Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: docs/mutants/8-foster-normal.md, docs/worker-notes/demand-05dcb05e62f246c4abd0bd7d62dec113.md, src/foster.rs.
- 2026-12-08T21:22:52Z launcher: no commit for 60 s; 605 s elapsed. Files changed so far: docs/mutants/8-foster-normal.md, docs/worker-notes/demand-05dcb05e62f246c4abd0bd7d62dec113.md, src/foster.rs.
- 2026-12-08T21:23:57Z launcher: no commit for 63 s; 670 s elapsed. Files changed so far: docs/mutants/8-foster-normal.md, docs/worker-notes/demand-05dcb05e62f246c4abd0bd7d62dec113.md, src/foster.rs.
- 2026-12-08T21:25:00Z launcher: no commit for 60 s; 732 s elapsed. Files changed so far: docs/mutants/8-foster-normal.md, docs/worker-notes/demand-05dcb05e62f246c4abd0bd7d62dec113.md, src/foster.rs.
- Last line: tools/gate.sh ended GATE GREEN; both hand checks still fail their tests after the lint fix. Done.
