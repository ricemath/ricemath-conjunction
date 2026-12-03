Will complete the WebAssembly guide and add a short runnable Node example.
Will compare example output with the documented output in the existing gate.
Will prove the comparison rejects a changed number, then restore the document.
Will run the project gate and leave changes on disk for the launcher.
Added the comparison step first; the initial isolated harness lacked gate helpers, corrected before the failure check. The local target is installed; next add and run the example.
The isolated example step failed for the missing example before implementation. Added the 18-line example, guide sections, and the three requested release-document additions; building wasm next.
Focused checks pass: Node syntax, shell syntax, and exact output comparison. Changed documented closestApproach t from 3 to 2: the actual gate step returned 1 with a diff. Restored the document and reran successfully. Commit-message evidence: changed-number negative check passed.
Full gate is running; lint checks passed and Rust tests are compiling. Compared changes against starting base: only the six task files plus the required worker notes; README, CHANGELOG, and PLAN contain only requested additions.
- 2026-12-03T10:40:24Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, README.md, docs/wasm.md, docs/worker-notes/demand-2ab81325e0184fb5b4a1b84dfa1dfdf5.md, tools/gate.sh, wasm/js/example.mjs.
Rust workspace tests, no_std tests, documentation, microcontroller builds, C smoke checks, and C examples passed. Gate has reached Go checks; waiting for its final WebAssembly replay and example comparison.
Gate stopped at Go staticcheck because its default home cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE redirected under target/ to fit the sandbox.
With writable cache paths, the rerun cleared Go staticcheck and golangci-lint with zero issues. Go race tests and cross builds remain before the final WebAssembly checks.
- 2026-12-03T10:42:56Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, README.md, docs/wasm.md, docs/worker-notes/demand-2ab81325e0184fb5b4a1b84dfa1dfdf5.md, tools/gate.sh, wasm/js/example.mjs.
Go race tests and benchmarks passed; gate is running the prescribed cross builds. No implementation changes needed after focused validation.
Cross builds are still running without reported failures; retaining the same gate process and waiting for completion.
Gate rerun stopped during Go cross-build vetting with no space left on device in temporary build files. Checking writable storage and running the remaining WebAssembly steps directly; no task code failure reported.
/tmp is full, while the checkout filesystem has 47 GB free. Rerunning the full gate with TMPDIR under target/tmp as well as the writable cache paths; this changes only the invocation environment.
COMPLETE: full tools/gate.sh exited 0 and ended GATE GREEN with TMPDIR=target/tmp, XDG_CACHE_HOME=target/cache, and GOLANGCI_LINT_CACHE=target/cache/golangci-lint (absolute paths). All 5,065 wasm fixture calls and the documented example passed. Negative-check evidence for launcher commit message: changing documented t from 3 to 2 failed the comparison; restoring it passed. Changes left on disk for launcher; no git writes or publishing performed.
