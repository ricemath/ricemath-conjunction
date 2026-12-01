# Release 0.1.0: owner checklist

Release preparation publishes nothing. Version 0.1.0 is set in Cargo.toml, Cargo.lock and CITATION.cff;
`publish = false` remains in place. The owner performs the first publish.

## First publish

1. Review the package file list below and decide whether to include `tests/fixtures/` and `tools/`.
   If package contents change, repeat the package inspection and checks.
2. Remove `publish = false` from Cargo.toml.
3. Run `nice -n 10 tools/gate.sh`; require exit 0 and the last line `GATE GREEN`.
4. Run `cargo package --offline --locked --list` from a clean release checkout and inspect the files.
5. Run `cargo publish --dry-run` and review the result.
6. Run `cargo publish` to publish 0.1.0.
7. Tag the published release `v0.1.0`.

## Remaining open points

These points from PLAN.md's "Not measured or not done in the seed" remain open:

- No f32 Python mirror was run. Only Foster, Chan and square tolerance factors had a float64
  Python mirror measurement; the other factors were chosen by function kind. The completed Rust
  fixture replays and validation report now measure all 14 functions for f64 and f32, so the seed's
  missing stub implementations and unmet stub tolerances are resolved.
- No comparison with another conjunction tool or published test cases.
- No build with the declared Rust 1.85 toolchain; clippy checks `incompatible_msrv`.
- No CI workflow file; adding one remains an owner step.
- Speed is not measured.

## Inspected package contents

Command run during preparation: `cargo package --offline --locked --list --allow-dirty` (exit 0).
This lists package contents; it does not perform package compilation or publish anything.
Both `tests/fixtures/` and `tools/` are included. The 3 fixture files total 186,120 bytes
(181.76 KiB of file contents, before compression). The owner decides whether to retain them.
The generated `Cargo.toml.orig` and `.cargo_vcs_info.json` entries are Cargo package metadata.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-85c98d2a993d4cd089519619a5ea2f49.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/alfano.yaml`
- `spec/approach.yaml`
- `spec/chan.yaml`
- `spec/encounter.yaml`
- `spec/foster.yaml`
- `spec/gauss2.yaml`
- `spec/normal.yaml`
- `spec/screen.yaml`
- `spec/square.yaml`
- `src/alfano.rs`
- `src/approach.rs`
- `src/chan.rs`
- `src/encounter.rs`
- `src/error.rs`
- `src/float.rs`
- `src/foster.rs`
- `src/gauss2.rs`
- `src/lib.rs`
- `src/normal.rs`
- `src/screen.rs`
- `src/square.rs`
- `src/types.rs`
- `src/vector.rs`
- `tests/alfano.rs`
- `tests/approach.rs`
- `tests/chan.rs`
- `tests/common/mod.rs`
- `tests/encounter.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/foster.rs`
- `tests/gauss2.rs`
- `tests/normal.rs`
- `tests/replay_guard.rs`
- `tests/screen.rs`
- `tests/square.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
