I will inspect the existing lint script, its tests, and the gate integration against the retained review findings.
I will repair only task-related behavior and add concrete evidence for the acceptance criteria.
I will run focused Rust tests and affected lint gate steps; the full gate is reserved for the factory by the session rules.

Inspection: the package guard currently skips a missing script even in a checkout; tests also expose the system PATH and only check boolean failure. Tightening these tests while the all-language lint probe runs.

Focused tests passed (4/4, 0.27 s). The all-language probe failed on Ada test-project discovery and missing standalone Perl/JavaScript search paths; updating the script to use the gate library project and tool environment.

Added regression checks for the package guard and missing checkout script. Isolated PATH tests prove exact status 1 for findings and missing tools. The all-language check is running again after the environment and Ada project corrections.

All language functions reported done without findings on the second probe, but editing the running shell file disrupted its final parse. Re-running the final unchanged script through its exact gate part, plus lint_script tests from the actual unpacked crate with repository tools unavailable.

Seven focused tests pass in 0.25 s; clippy, rustfmt, shell syntax, lint-standard and parts checks pass. Actual crate packaging and its lint_script tests pass with git/node/python3 unavailable. Confirmed and corrected the requested executable bit. Waiting for the final unchanged all-language gate part.

The unpacked-package reproduction passes, and gate_scope_self_test_passes passes. Added direct coverage of a committed one-language change as well as the untracked-file case. The final lint gate part has passed through COBOL so far.

Finished: the exact lint gate part (sh tools/gate.d/60-lint-languages.sh) passed with exit 0 for all 12 languages. All 8 lint_script tests passed in 0.33 s; focused clippy/rustfmt/syntax/lint-standard/parts and gate_scope checks passed. Actual unpacked-crate reproduction passed. Full tools/gate.sh was not run, as the session explicitly reserves it for the factory.
