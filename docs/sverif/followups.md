KEY_TAIL: SVERIF-FIX-R4-1-SPECIAL-VALUE-MATRIX
TITLE: Conjunction SVERIF recheck 4 fix 1: per-argument special-value matrix
SIZE: m
DEPENDS_ON: none
TEXT: F1 (D3.1). No per-argument and per-component matrix of signed zeros, subnormals, extrema, NaNs and infinities exists for the 30 public APIs. Add a generator section in tools/sverif/fresh_points.py that writes, for each API and type, one row per argument component and special value with the expected status (error kind and first-invalid field, or the O value from tools/oracle/ when the result is defined), and a test in tests/sverif.rs that replays all rows in both types in under 5 seconds. Ignored tests it turns on: none (no test is ignored). Do not widen tolerances.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator, when it runs, then fresh_points.tsv holds special-value rows for every argument component of all 30 APIs in f32 and f64.
2. Given those rows, when `cargo test --offline --test sverif` runs, then the new test passes in under 5 seconds with no ignore.
3. Given the report, when D3.1 is read, then it is yes with the rows and the test named, or stays SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R4-2-MULTIFAULT-OVERFLOW
TITLE: Conjunction SVERIF recheck 4 fix 2: multifault and output-overflow matrix
SIZE: m
DEPENDS_ON: none
TEXT: F1 (D3.2). Only selected first-invalid fields of Chan, Foster and RTN are checked. Add a test in tests/sverif.rs that, for every public API in both types, puts two or more invalid fields in one call and asserts the first-invalid field of the spec order, and that drives each output that can overflow to its documented error. Ignored tests it turns on: none (no test is ignored).
Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a call with two invalid fields, when any public API runs in f32 or f64, then the error names the first invalid field in spec order.
2. Given inputs whose result overflows the type, when each API that can overflow runs, then it returns the documented error kind.
3. Given the report, when D3.2 is read, then it is yes with the test named, or stays SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R4-3-GEOMETRY-BOUNDARY-NEIGHBORS
TITLE: Conjunction SVERIF recheck 4 fix 3: fresh boundary neighbors for geometry and screening
SIZE: m
DEPENDS_ON: none
TEXT: F1 (D3.3, D3.4, D3.5, D3.6, D3.14). Fresh O probes are missing on both sides of each smallest-axis tie of closest_approach, at the next representable PSD boundary of principal_2d, at the near-singular correlation limits of each encounter consumer, at the c1/c2 covariance-minor boundaries, and at the eccentricity and duration endpoints of the screen APIs. Add exact-input rows from tools/oracle/ routes and replay them in both types. Ignored tests it turns on: none (no test is ignored).
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each boundary of D3.3 to D3.6 and D3.14, when the generator runs, then rows exist on both adjacent representable sides with O, spec k and scale.
2. Given those rows, when `cargo test --offline --test sverif` runs, then each row meets its bound or its documented error in f32 and f64.
3. Given the report, when D3.3 to D3.6 and D3.14 are read, then each is yes with its rows, or stays SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R4-4-INVERSE-FAILURE-WITNESS
TITLE: Conjunction SVERIF recheck 4 fix 4: inverse iteration-failure witness
SIZE: m
DEPENDS_ON: none
TEXT: F1 (D3.18). src/normal.rs has an eight-step limit on the inverse iteration, but no public input that reaches it is known. Search the f32 and f64 inputs near 0, 1 and the branch points with a bounded scan in a test, and record a witness that returns NoConvergence, or record the scan range and that no input reached the limit. Ignored tests it turns on: none (no test is ignored). If the scan shows that the limit can not be reached, write that as an owner decision in the report; do not change src/.
Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the bounded scan, when it runs in `cargo test --offline --test sverif`, then it finishes in under 5 seconds in both types.
2. Given a witness, when the inverse runs on it, then it returns NoConvergence; given no witness, then the report states the scanned range.
3. Given the report, when D3.18 is read, then it is yes with the witness, or SKIPPED with the scan range as the reason.

KEY_TAIL: SVERIF-FIX-R4-5-SHAPE-SPEC-WORDING
TITLE: Conjunction SVERIF recheck 4 fix 5: correct the shape maxima ordering wording
SIZE: m
DEPENDS_ON: none
TEXT: F4 (D4.16, D6.6). The test `d4_orientation_scale_bounds_major_axis` passes with the ratio both.pc/major.pc = 2 s1/(rho sqrt(E)), but the P note of spec/pc_shape.yaml and D4.16 of docs/sverif/dod.md still say that the orientation-and-scale maximum always bounds the major-axis maximum. Change only that wording to: the orientation-and-scale maximum is the larger one only while rho <= 2 s1/sqrt(E). This row needs the owner decision recorded in F4. Ignored tests it turns on: none (no test is ignored). Do not change the formulas in src/.
Files it may change: spec/pc_shape.yaml, docs/sverif/dod.md, docs/sverif/report.md, docs/sverif/followups.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given spec/pc_shape.yaml, when its P note is read, then it states the ratio condition and no universal order.
2. Given the report, when D4.16 is read after the change, then it is yes with `d4_orientation_scale_bounds_major_axis` as evidence and F4 is closed.
3. Given the head, when `cargo test --offline --test sverif` runs, then all tests pass with none ignored.
