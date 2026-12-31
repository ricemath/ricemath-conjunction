Repair retained review failures without changing the task plan or existing API behavior.
Inspect API-name coverage and the generated C header dependency, then make the smallest source fixes.
Run focused regression tests and relevant lint commands; leave the full gate to factory merge tests.
API-name suffix coverage is already fixed on this head. Both C headers must remain standalone; test the include-cycle lint before adding conditional cross-includes in their generators.
Reproduced the include-cycle lint failure before editing. Both generators now guard the cross-include; the same lint passes for both header entry points. Added a regression test and started focused Rust/C tests and lint checks. mw-test requires --full here because its affected selector passes an unsupported cargo option.
Focused tests pass: API names (3), edge inputs (6), unchanged plain API (3), C number forms (3), and C fixture replay (6). Fixed one Python string-concatenation lint finding. Formatting, workspace clippy, lint checker/self-test, ruff, both standalone C/C++ header checks, and C/PHP/Kotlin/Swift generator checks now pass.
