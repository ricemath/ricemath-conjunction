Implement the six-file Perl distribution scaffold and append its checks to the project gate.
Read PLAN.md, AGENTS.md and provenance restrictions before writing implementation.
Start with the distribution test failing, then add packaging, lint configuration and module POD.
Run focused Perl checks and the declared project gate; keep changes within the authorized paths plus this required note.
The distribution test failed on the missing module as intended; added the scaffold, packaging, lint profiles and gate steps.
Focused distribution tests pass (10 assertions); adjusted the test to satisfy explicit-package and Carp lint policies without exceptions. Full gate started.
All Perl lint issues resolved without suppressions; POD is clean and focused tests pass. Full gate is running through the existing language checks.
