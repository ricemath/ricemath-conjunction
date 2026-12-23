Start: inspect capi for uncertainty header from C-ABI-1; check whether dependency exists in this branch.
Plan: add Rust export_measured! wrappers in capi/src/uncertain.rs (reuse compute), extend tools/gen_capi_uncertain.py to emit types+decls and a small shared types header, add C99 test + Rust runner in capi/tests, update example.c and docs.
Scope limit: only functions with a core _u/propagate in the crate are covered (frames/covariance etc. have no core propagation).
Rust export_measured! added (18 funcs x2); next generator+header+C test
- 2026-12-23T22:59:17Z launcher: no commit for 60 s; 244 s elapsed. Files changed so far: capi/include/ricemath_conjunction_uncertain.h, capi/include/ricemath_measured_types.h, capi/src/uncertain.rs, docs/pages/functions.md, docs/uncertainty-scope.md, docs/worker-notes/demand-b9a91c7acbc546fab256a50c236937ea.md, go/README.md, go/encounter_test.go, spec/uncertain_square.yaml, src/square.rs, tests/data/uncertain_reference.tsv, tests/uncertain_reference.rs.
wrote measured.c, compat files, measured_c.rs; running tests
gate: fmt fix; rerun
- 2026-12-23T23:06:20Z launcher: no commit for 60 s; 667 s elapsed. Files changed so far: capi/examples/example.c, capi/include/ricemath_conjunction_uncertain.h, capi/include/ricemath_measured_types.h, capi/src/uncertain.rs, capi/tests/measured.c, capi/tests/measured_c.rs, capi/tests/measured_compat.c, capi/tests/measured_compat.cpp, capi/tests/propagate.c, docs/c-api.md, docs/pages/functions.md, docs/uncertainty-scope.md.
- 2026-12-23T23:07:20Z launcher: no commit for 60 s; 727 s elapsed. Files changed so far: capi/examples/example.c, capi/include/ricemath_conjunction_uncertain.h, capi/include/ricemath_measured_types.h, capi/src/uncertain.rs, capi/tests/measured.c, capi/tests/measured_c.rs, capi/tests/measured_compat.c, capi/tests/measured_compat.cpp, capi/tests/propagate.c, docs/c-api.md, docs/pages/functions.md, docs/uncertainty-scope.md.
gate near green: example doc line added; rerun gate
