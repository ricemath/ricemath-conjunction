I will inspect the existing lint script, its tests, and the gate integration against the retained review findings.
I will repair only task-related behavior and add concrete evidence for the acceptance criteria.
I will run focused Rust tests and affected lint gate steps; the full gate is reserved for the factory by the session rules.

Inspection: the package guard currently skips a missing script even in a checkout; tests also expose the system PATH and only check boolean failure. Tightening these tests while the all-language lint probe runs.
