I will document the first common tasks linked by README, using only repository specifications and validation data.
Each new guide will include a complete public-API example, inputs, errors, accuracy, pitfalls, and related links.
I will mirror each Rust block in tests/doc_examples.rs and run focused tests plus tools/gate.sh.
The task plan and protected implementation, fixture, and tooling files will remain unchanged.
Selected the first four README task groups; reviewed their specs, public rustdoc, and per-function f32/f64 validation metrics. Next I will add a failing guide-presence/example-parity check before writing pages.
- 2026-12-01T18:18:00Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-b1fc57cdda384d92b895f9f21deb3116.md, tests/doc_examples.rs.
The guide-presence check failed before pages existed, as intended. Added four guides and mirrored all four Rust blocks; all seven documentation tests now pass, including block parity and existing README tests. Next: full project gate and final content checks.
Full gate passed formatting, clippy, fixture/spec checks, and lint checks and is running the test suites. All four pages are 56–70 lines; all local links resolve, and every worst-error figure matches docs/validation-report.json. No implementation or protected files changed.
Completed: four README-linked guides, four executable example tests, and a guide/test parity check. Focused tests passed; tools/gate.sh ended GATE GREEN, including no_std tests, rustdoc, and the microcontroller build. Final link, metric, line-count, and whitespace checks passed; no task work remains.
