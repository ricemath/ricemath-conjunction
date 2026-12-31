I will inspect the repository rules and existing Python number forms before changing code.
I will reproduce the reported Refurb failure and correct the scoped implementation or lint invocation.
I will run focused Python and generator checks and the required lint steps; the full gate is reserved for the factory.
The number-form index, generated dispatch metadata, C ratio header and tests are present. Refurb runs directly and reports FURB184 in the number-form tests plus three FURB123 findings in the measured-number test helper; I will apply behavior-preserving fixes and verify both.
Applied Refurb fixes without dropping the measured helper's float conversion; Ruff and generated Python metadata checks pass. The focused number-form, replay and measured propagation tests are running; the remaining fluent-interface finding is addressed by chaining NumPy test lookup.
All 132 focused number-form, fixture replay, measured dispatch and propagation tests passed in 1.89 seconds. Refurb is now clean, as are Ruff, cargo fmt, lint standard checks and all three number-form generator checks; workspace and Python-extension Clippy checks are in progress.
