I will inspect the existing Python number forms and retained review failures.
I will preserve the work packet and existing signatures while correcting implementation or checks.
I will run focused tests and lint checks; the full gate is reserved for merge tests.
I will name evidence for each acceptance criterion and record any checks unavailable here.
Checked existing review regressions and generated form coverage; next reproduce focused tests and refurb.
Generator, language coverage and Ruff pass. Refurb returns exit 0 on the number-form implementation and tests; its reported ValueError does not reproduce. Corrected mw-test invocation to use an explicit command.
The focused-test runner defaults to cargo and has rejected Python arguments; inspecting its command syntax before retrying. Existing inventory examples are blank for several structured forms, so fallback samples are intentional.
Added direct all-function plain-float dispatch regression coverage for criterion 3. Refurb passes for the entire Python package and generator.
