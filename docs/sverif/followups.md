KEY_TAIL: SVERIF-FIX-R3-1-GEOMETRY-ROWS
TITLE: Conjunction SVERIF recheck 3 fix 1: restore geometry rows in fresh points
SIZE: m
DEPENDS_ON: none
TEXT: F1 (core geometry, screening and covariance APIs: D2.1/D2.2/D2.4/D2.9, D3.3-D3.6, D3.14) and the ignored tests d2_geometry_fresh_points_f64 and d2_geometry_fresh_points_f32. The tracked tests/sverif/generated/fresh_points.tsv holds 0 geometry rows, although tools/sverif/fresh_points.py writes them in a full run. Run the full generator (not --pc-only) with the oracle Python, keep all normal and Pc rows, then remove the two ignores and record the result. Do not widen tolerances.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the full generator, when it runs, then fresh_points.tsv holds geometry rows for f32 and f64 next to the normal and Pc rows.
2. Given those rows, when tests/sverif.rs::d2_geometry_fresh_points_f64 and d2_geometry_fresh_points_f32 run without ignore, then each replays more than 0 rows with no failure.
3. Given the report, when it is read, then D2.1, D2.2, D2.4 and D2.9 name the rows that prove them, or stay SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R3-2-PC-SHAPE-ORDER
TITLE: Conjunction SVERIF recheck 3 fix 2: reconcile the shape maxima ordering property
SIZE: m
DEPENDS_ON: none
TEXT: F4 and the ignored test d4_orientation_scale_bounds_major_axis. D4.16 and the P note of spec/pc_shape.yaml claim that the orientation-and-scale maximum bounds the major-axis maximum. At C=I, rho=4 the test gives both.pc 0.00022992465073215152 and major.pc 0.0007581633246407919, so the claim is false. Replace the universal assertion by the proven ratio 2*s1/(rho*sqrt(E)) on the stated domains, and keep the evidence. Do not change the formulas in src/. The spec file is outside this row: put the wording change in the report as an owner decision.
Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given C=I and rho=4, when the replaced test runs, then it asserts the ratio relation and passes without ignore.
2. Given the report, when F4 is read, then it is closed with the evidence or names the owner decision still needed.

KEY_TAIL: SVERIF-FIX-R3-3-ELLIPSOID-TANGENT
TITLE: Conjunction SVERIF recheck 3 fix 3: make tangent ellipsoid roots coincide
SIZE: m
DEPENDS_ON: none
TEXT: F5 and the ignored test d3_ellipsoid_tangent_repeated_root_bits. For dr=[-2,1,0], dv=[1,0,0], axes=[1,1,1] ellipsoid_entry_exit returns bits 4611686018427387904 and 4611686018427387905 (2 and 2.0000000000000004); the roots must be bit-identical at a tangent. This row needs a library fix, so it needs an owner decision on the rule (clamp a discriminant within a few ulp of zero).
Files it may change: src/screen.rs, tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the tangent input above, when d3_ellipsoid_tangent_repeated_root_bits runs without ignore, then both roots have equal bits.
2. Given non-tangent crossings, when the existing ellipsoid tests run, then they still pass.

KEY_TAIL: SVERIF-FIX-R3-4-REMAINING-FRESH-O-S-X
TITLE: Conjunction SVERIF recheck 3 fix 4: fresh references for the remaining APIs
SIZE: m
DEPENDS_ON: none
TEXT: F1 for the 16 APIs without fresh independent O/S/X samples and the D3.1/D3.2 matrices. Add fresh rows and tests for as many of them as the 5-second test limit allows; leave the others SKIPPED with the reason. The inverse iteration-failure witness of D3.18 stays open until a public input is found.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a remaining API, when the generator runs, then exact-input O/S/X rows exist with spec k and scale.
2. Given those rows, when cargo test --offline --test sverif runs, then each passes within its bound.

STATUS SVERIF-FIX-R3-4 (2026-12-06): fresh O/S/X rows and d2_remaining_apis_fresh_osx_both_types added for the eight remaining APIs in both types (D2.1, D2.2, D2.4, D2.9). Still open: the D3.1 and D3.2 matrices and the D3.18 inverse iteration-failure witness.
STATUS SVERIF-FIX-R3-2-PC-SHAPE-ORDER: test replaced and enabled; F4 closed in tests. Owner decision open: change the P note of spec/pc_shape.yaml to the ratio 2 s1/(rho sqrt(E)) wording.

RESOLVED (fix 3): F5 closed. When the discriminant root is exactly zero, ellipsoid_entry_exit returns -b/a for both roots (identical bits). No ulp clamp, because the test d234 needs a 1-ulp-inside crossing to keep positive duration. d3_ellipsoid_tangent_repeated_root_bits is no longer ignored.
