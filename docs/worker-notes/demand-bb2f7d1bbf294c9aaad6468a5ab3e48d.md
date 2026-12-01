Repair attempt: inspect existing quantile changes and generator diagnostics.
Refactor generator and trim changed code to the 400-line budget.
Preserve numerical behavior and generated fixtures; verify focused tests and full gate.
Baseline: focused Rust tests pass; pyright reproduces three unresolved oracle imports.
Budget diagnostic counts 236 generated data lines despite the task excluding tests/data; non-data additions total 337 lines.
Refactored generator into row validation and condition-scale helpers; dependencies load through importlib without suppressions.
Moved route P checks into fixture replay for every inverse row, replacing sparse duplicate property loops.
Focused tests now pass with route P on every inverse row; pyright, ruff, vulture and refurb report no findings.
Full gate running; checking generator reproducibility and protected paths against original base next.
