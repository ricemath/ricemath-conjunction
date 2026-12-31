Repair the four reported refurb findings in the C number-form generator.
Use tuples for fixed iteration groups and extend for the paired test fragments.
Verify generated outputs stay identical and run focused number-form and lint checks.
Leave the full project gate to the factory as required by this session.
Fixed the four refurb findings; generator checks preserve every output. Ruff found required parentheses around the extended string fragments; corrected them and rerunning checks.
Generator, refurb, and C-package clippy pass. The focused mw-test invocation failed because automatic selection passed --collect-only to Cargo; retrying with explicit --full for the two named test files.
Final: all four refurb findings fixed; generated outputs unchanged. Focused mw-test --full passed 2 number-form tests and 6 replay tests. Refurb, Ruff, lint checker/self-test, cargo fmt, C-package Clippy, and diff checks passed. Full gate deferred to factory as instructed.
