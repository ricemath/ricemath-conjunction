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

## crates.io package

The `include` list of `Cargo.toml` sets the files of `cargo package`. The gate step
`crates.io package: file list and size` fails on a path outside the list, on a missing required file,
on a failing `cargo`, and on an archive larger than 5000000 bytes. Output line of the step on this
repository:

    crates.io package: 102 files, archive 344909 bytes

Extra paths (outside `src/`, `tests/`, `examples/` and the release files), with the test that reads each:

- `docs/guide/**`: `tests/doc_examples.rs` (guide blocks, index and links).
- `docs/sverif/report.md`: `tests/sverif.rs`.
- `tools/lint/check_fn_docs.py`: `tests/fn_docs.rs`.
- `PLAN.md`, `spec/**`, `docs/validation-report.json`, `docs/c-api.md`, `docs/excel.md`,
  `docs/excel-xll.md`, `docs/go.md`, `docs/matlab.md`, `docs/perl.md`, `docs/python.md`,
  `docs/wasm.md`: `tests/doc_examples.rs`, test `readme_and_guide_links_resolve` (each link target of
  `README.md` and of the guide pages must exist).

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io: crate `ricemath-conjunction`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-conjunction-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: repository settings, Environments: add the environment `crates-io` with required reviewers.
3. Later versions: set `version` in `Cargo.toml`, then push the tag `v<version>`. The workflow
   `.github/workflows/release.yml` publishes nothing for a version that is on crates.io.

Proof (run once, not a gate step). Last line of `cargo package --allow-dirty --offline`:

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.34s

Last line of `cargo test --offline` in a copy of the packed folder
`package/ricemath-conjunction-0.1.0/` outside the repository (the temporary folder was removed):

    test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
