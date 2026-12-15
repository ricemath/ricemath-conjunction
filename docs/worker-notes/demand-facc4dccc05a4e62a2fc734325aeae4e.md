I will inspect the existing normal and Foster Ada port and its tests.
I will reduce the changed line count to the 400-line post-check budget by reusing existing helpers.
I will preserve fixture coverage, error behavior, and the numerical operation order.
I will run the focused Ada tests and the declared project gate.
The prior port has 800 added lines, including its replay and property tests; the baseline Ada suite passes. I am consolidating repeated error and replay paths before measuring the reduction.
I combined erf and erfc range reduction without changing their small-argument or tail evaluation. The remaining reduction needs shared result handling and a smaller replay harness.
The baseline AUnit run passed all 22 tests. I removed the generic replay package and repeated precision-specific setup; one generic procedure now handles both fixture files per precision. The full gate is running.
The gate reached Go linting, then staticcheck could not write its default cache outside the workspace. I will rerun with a writable XDG cache. Foster now uses the standard Ada array sort and one Newton convergence path.
I corrected the standard sort instantiation to use an unconstrained array type. Replay coverage and all numerical checks remain. The first consolidation reduces 800 source lines to about 767, still above the requested 400-line total.
Focused tests exposed validity checks in the new expression wrappers when infinite bounds were passed. I removed those wrappers and call the shared error function directly under the existing IEEE checks; the focused suite is rerunning.
The writable-cache gate passed Go and reached Ada; it found an overlong line in the shared error-function calls. GNATformat corrected it. I restarted the complete gate after formatting and am checking the focused suite again.
The refactored AUnit suite passes all 22 tests, including both fixture precisions. I restored generated object files changed by the initial build; all later builds use target/ada. The source count is 765 lines including specs and test registration, so the 400-line finding remains open.
Only the two numerical bodies, their existing replay test body, and these notes differ from the start of this attempt. No fixture or tolerance changed. Final gate verification is still running.
The gate passed Ada compilation, formatting and all 20 SPARK checks. Its AUnit probe skipped, but the direct AUnit run passed 22 tests. The gate then hit npm's read-only default cache; the final rerun also sets npm_config_cache inside target/.
The remaining work is the size finding: reduce the full row by 365 more lines to reach 400 while retaining the six public functions, every fixture row, and the property checks. This attempt has consolidated the shared range reduction, standard sort, and replay setup without changing fixture tolerances.
The final gate has passed the Ada checks and the WebAssembly documentation examples with writable caches. The direct AUnit suite remains green. I am waiting for the remaining binding and packaging checks.
