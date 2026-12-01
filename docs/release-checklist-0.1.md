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

