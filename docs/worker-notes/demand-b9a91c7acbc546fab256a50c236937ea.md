Start: inspect capi for uncertainty header from C-ABI-1; check whether dependency exists in this branch.
Plan: add Rust export_measured! wrappers in capi/src/uncertain.rs (reuse compute), extend tools/gen_capi_uncertain.py to emit types+decls and a small shared types header, add C99 test + Rust runner in capi/tests, update example.c and docs.
Scope limit: only functions with a core _u/propagate in the crate are covered (frames/covariance etc. have no core propagation).
Rust export_measured! added (18 funcs x2); next generator+header+C test
