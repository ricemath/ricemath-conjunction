I will repair the reported Python number-form typing findings without changing dispatch behavior.
I will inspect the package rules and the current implementation, then make narrow typing corrections.
I will run focused Python tests and applicable lint checks; the full gate is reserved for the factory.
The indexed forms and C ratio header are present. The first pyright run reproduced the findings; explicit narrowing removes most and exposes a dataclass class-versus-instance case to finish.
Pyright now reports zero errors on both reported files, and the focused number-form, parity, and fixture replay tests are running. Refurb and the required repository lint commands are being checked next.
Focused tests passed: 96 tests in 2.44 seconds, including fixture replay and both backend paths. Cargo fmt, workspace clippy, lint policy/self-test, and generator checks passed. Ruff found one constant-getattr in the test typing adjustment; it is now replaced with a callable annotation and checks are rerunning.
Final verification: 96 focused tests pass; pyright and refurb report no findings on the changed files; package Ruff checks/format, cargo fmt, workspace clippy -D warnings, lint policy/self-test, and number-form generator checks pass. The full gate was not run, as instructed; factory validation remains. All requested post-check corrections are written.
