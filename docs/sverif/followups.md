KEY_TAIL: SVERIF-FIX-1-ORACLE-CHECKS
TITLE: Conjunction SVERIF fix 1: run the fresh oracle points and check the SKIPPED statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. Run tools/sverif/fresh_points.py in an environment with mpmath, numpy and scipy, extend it to all 30 functions, and extend tests/sverif.rs for the SKIPPED statements of D1 to D6. It may change tools/sverif/, tests/sverif.rs, tests/sverif/generated/ and docs/sverif/. No ignored test is turned on by this row. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given an environment with mpmath, when tools/sverif/fresh_points.py runs, then tests/sverif/generated/fresh_points.tsv holds fresh rows of all 30 functions with no input equal to a fixture input.
2. Given the tsv, when `cargo test --offline --test sverif` runs, then every replay row of f64 and f32 passes within the route tolerance or has a failing ignored test named in the report.
3. Given the SKIPPED statements of the report, when the row ends, then each is yes, no or SKIPPED with a reason.
