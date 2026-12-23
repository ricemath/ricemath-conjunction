Plan: read src/uncertain.rs and _u API; write C propagate in capi/src for a first function group, header ricemath_conjunction_uncertain.h, C99 test. Commit often.
- 2026-12-23T17:18:30Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-34b40d45ffcd4ffba8a04f1c975844f5.md.
turn ~14: wrote capi/src/uncertain.rs (18 fns x2 precisions); next: build, header generator, C test, gate edit
turn ~26: header gen + propagate.c + propagate_c.rs written; running cargo test -p capi
turn ~46: clippy, C99 test, header check pass; gate.sh itself not runnable here (approval); wrote docs. final.
