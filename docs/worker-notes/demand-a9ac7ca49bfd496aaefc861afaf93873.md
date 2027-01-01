Inspect the retained Python number-form implementation and review failures.
Preserve dispatch signatures and generated inventory coverage while fixing demonstrated gaps.
Run focused tests and lint checks only; the launcher owns the whole gate.
Retained dispatch, wrapper-origin and obsolete-exception fixes are already present; focused regression checks are running. Investigating Refurb diagnostics next.
Refurb reports no diagnostics on the task Python files. Closed the generator inventory stream explicitly with UTF-8 and CSV newline handling; generated content remains unchanged. mw-test is configured for Cargo, so Python files need a direct focused pytest invocation.
