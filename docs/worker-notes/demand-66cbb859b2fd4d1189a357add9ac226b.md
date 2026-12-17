# Notes
Plan: call the shared platform-tests and platform-wheels workflows at 6cf2475, keep the PyPI publish job, add LF `.gitattributes`, and skip repository-tool tests when Python is missing.
Why: each library had its own platform jobs. The shared workflows already name the inputs (crate, C library, wasm, Python package, replay variable, library stem).
C string checks already compare bytes with `u8` and `c_char`. No workflow names macos-13 or macos-14.
Next: write release-ci.yml, replace the wheels build job, add attributes, and update the tests the gate reads.
Wrote release-ci.yml and wheels.yml callers at 6cf2475, .gitattributes, Python skips, and the workflow tests. Next: rustfmt, the pin check, and focused tests.
Focused tests passed: platform_workflows, fn_docs, the unsigned C-byte test, the two Python workflow tests, the publish check, action pins, and miss_hit. Next: tools/gate.sh.
- 2026-12-17T16:07:27Z launcher: no commit for 62 s; 1112 s elapsed. Files changed so far: .github/workflows/release-ci.yml, .github/workflows/wheels.yml, capi/tests/replay.rs, docs/worker-notes/demand-66cbb859b2fd4d1189a357add9ac226b.md, matlab/tests/test_docs.m, matlab/tests/test_part1.m, matlab/tests/test_pkg.m, python/tests/test_pyo3_wheel.py, python/tests/test_pypi_docs.py, tests/fn_docs.rs, tests/platform_workflows.rs.
- 2026-12-17T16:09:44Z launcher: no commit for 65 s; 1250 s elapsed. Files changed so far: .github/workflows/release-ci.yml, .github/workflows/wheels.yml, capi/tests/replay.rs, docs/worker-notes/demand-66cbb859b2fd4d1189a357add9ac226b.md, matlab/tests/test_docs.m, matlab/tests/test_part1.m, matlab/tests/test_pkg.m, python/tests/test_pyo3_wheel.py, python/tests/test_pypi_docs.py, tests/fn_docs.rs, tests/platform_workflows.rs.
