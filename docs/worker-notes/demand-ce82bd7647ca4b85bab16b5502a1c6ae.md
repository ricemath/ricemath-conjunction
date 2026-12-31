I will inspect the existing lint script, its tests, and the gate integration against the retained review findings.
I will repair only task-related behavior and add concrete evidence for the acceptance criteria.
I will run focused Rust tests and affected lint gate steps; the full gate is reserved for the factory by the session rules.

Inspection: the package guard currently skips a missing script even in a checkout; tests also expose the system PATH and only check boolean failure. Tightening these tests while the all-language lint probe runs.

Focused tests passed (4/4, 0.27 s). The all-language probe failed on Ada test-project discovery and missing standalone Perl/JavaScript search paths; updating the script to use the gate library project and tool environment.

Added regression checks for the package guard and missing checkout script. Isolated PATH tests prove exact status 1 for findings and missing tools. The all-language check is running again after the environment and Ada project corrections.
