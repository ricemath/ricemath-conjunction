# Notes
Plan: call the shared platform-tests and platform-wheels workflows at 6cf2475, keep the PyPI publish job, add LF `.gitattributes`, and skip repository-tool tests when Python is missing.
Why: each library had its own platform jobs. The shared workflows already name the inputs (crate, C library, wasm, Python package, replay variable, library stem).
C string checks already compare bytes with `u8` and `c_char`. No workflow names macos-13 or macos-14.
Next: write release-ci.yml, replace the wheels build job, add attributes, and update the tests the gate reads.
Wrote release-ci.yml and wheels.yml callers at 6cf2475, .gitattributes, Python skips, and the workflow tests. Next: rustfmt, the pin check, and focused tests.
