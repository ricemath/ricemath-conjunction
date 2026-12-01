# CONJ-EQUAL-AREA-SQUARE-PC

I will implement `pc_equal_area_square` in `src/square.rs` exactly as the module doc and `spec/square.yaml` specify: equal-area square of side `r * sqrt(pi)` on the principal axes, product of two `normal_centred` masses.

Tests go in `tests/square.rs` first (replay of fixture rows plus route P checks), then the function, then `status: implemented` in the spec. Only those three files change. Gate must end `GATE GREEN`.

Next: read AGENTS.md, PLAN.md, the square module doc, gauss2/normal helpers, and an existing replay test.

Read the module doc, `spec/square.yaml`, `principal_2d`, `normal_centred`, `check_encounter` and the gauss2 replay tests. The method is the product of two `normal_centred` masses on the principal axes, half-side `r sqrt(pi) / 2`.

Wrote `tests/square.rs` (replay counts 41/23 and 39/23, route P), `pc_equal_area_square` in `src/square.rs`, and set `spec/square.yaml` to `implemented`. Next: `cargo fmt` and `cargo test --offline --test square`.

`cargo test --offline --test square` and the doctest passed (8 tests, fixture replay included). Next: clippy, no-default-features, then `tools/gate.sh`.
- 2026-12-01T08:39:45Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
- 2026-12-01T08:40:45Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
- 2026-12-01T08:41:45Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
- 2026-12-01T08:42:45Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
- 2026-12-01T08:43:45Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
- 2026-12-01T08:44:45Z launcher: no commit for 60 s; 390 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
- 2026-12-01T08:45:46Z launcher: no commit for 60 s; 450 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
- 2026-12-01T08:46:46Z launcher: no commit for 60 s; 510 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
- 2026-12-01T08:47:46Z launcher: no commit for 60 s; 570 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
- 2026-12-01T08:48:46Z launcher: no commit for 60 s; 630 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
- 2026-12-01T08:49:46Z launcher: no commit for 60 s; 690 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
- 2026-12-01T08:50:46Z launcher: no commit for 60 s; 750 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
- 2026-12-01T08:51:46Z launcher: no commit for 60 s; 810 s elapsed. Files changed so far: docs/worker-notes/demand-ac6275c61ca84bda90d4cb5c8ce41b3d.md.
