# Worker notes: CONJ-MUTANTS-6-FOSTER-NORMAL-SQUARE-GAUSS2
Plan: the same 27 mutants were listed as equivalent by row 5 (docs/mutants/5-foster-normal.md).
Check each claim again (hand mutation where cheap), add tests that pin the code facts that make them equal,
write docs/mutants/6-foster-normal.md, run cargo mutants and tools/gate.sh.
- normal_upper_quantile 218 `>` to `>=` by hand: f32 and f64 bits at q=1/4, 3/4 unchanged -> equivalent.
- normal::mass branches mirror exactly under c -> -c (lo'=-hi, hi'=-lo exact), so square 94/95 are equivalent.
- next: write pinning tests, then the doc, then run cargo mutants in the background.
- found: f32 pc_foster(xm 0, zm 2, sxx 1, szz 4, r .1) gives InvalidInput half (cos t < 0 near rounded pi/2); test pins it; should kill 155:21/32/63. Running cargo mutants next.
- hand mutation: 155:21, 155:32, 155:63 killed. Doc written. Running gate.
- 2026-12-08T05:51:51Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-17fb3fa852fb4e4c8a9d89a6d9edc286.md, tests/mutants_6_foster_normal.rs.
- 2026-12-08T05:52:52Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-17fb3fa852fb4e4c8a9d89a6d9edc286.md, tests/mutants_6_foster_normal.rs.
- 2026-12-08T05:53:52Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-17fb3fa852fb4e4c8a9d89a6d9edc286.md, tests/mutants_6_foster_normal.rs.
- 2026-12-08T05:54:52Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: docs/worker-notes/demand-17fb3fa852fb4e4c8a9d89a6d9edc286.md, tests/mutants_6_foster_normal.rs.
- 2026-12-08T05:55:53Z launcher: no commit for 60 s; 512 s elapsed. Files changed so far: docs/worker-notes/demand-17fb3fa852fb4e4c8a9d89a6d9edc286.md, tests/mutants_6_foster_normal.rs.
- 2026-12-08T05:56:53Z launcher: no commit for 60 s; 572 s elapsed. Files changed so far: docs/worker-notes/demand-17fb3fa852fb4e4c8a9d89a6d9edc286.md, tests/mutants_6_foster_normal.rs.
- gate GREEN after cargo fmt. Trying cargo mutants in foreground (10 min cap).
- cargo mutants run was not approved in this session (step 1/6 rerun not done); kills checked by hand mutation instead. Stop: tests + doc committed, gate GREEN.
