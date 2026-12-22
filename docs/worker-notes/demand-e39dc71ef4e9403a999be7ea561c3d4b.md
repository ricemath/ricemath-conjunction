Implement the authorized Rust Monte Carlo collision probability API after checking the plan and existing APIs.
Write failing Rust tests first, then derive sampling and confidence bounds without external sources.
Generate independent reference data, document the API and remaining language work, and run the project gate.
The initial tests failed on the missing API; implemented full relative-state sampling, semidefinite Cholesky, strict collision counts and a derived conservative binomial interval. Next: independent generator and edge cases.
Focused count/error tests pass for both float types. Added an exact-rational quadratic oracle with independent numpy checks; keep the API module-qualified, as existing post-release APIs do, to avoid requiring unrelated language-page changes.
Added 48 generated O/X reference rows plus short-encounter comparison, singular/indefinite covariance checks, velocity uncertainty and extreme-speed cases. Running focused tests and lint before documentation and full gate.
All six focused tests pass in 0.03 seconds. Completed the spec, API and expansion docs, plan status and changelog; added generated-data integrity checking and started the full project gate.
The first gate stopped on new test-helper complexity limits. Split the helper rather than adding lint exceptions, and formatted the oracle to satisfy Python lint. Restarting validation after those fixes.
Rust clippy and Python lint now pass without exceptions; fixed-date oracle regeneration is byte-identical. The full gate is running again, including existing APIs and cross-language checks.
The gate passed prerequisite checks, packaging, specs, user-page checks, Rust/Python/C/JavaScript lint and has reached the complete test suites. No existing numerical module or original reference file was changed.
Review confirms the API uses all six state components, retains cross-covariances, counts strict hits over all real time, and documents the conservative interval and rare-event sample cost. Waiting for the unchanged full gate to finish.
