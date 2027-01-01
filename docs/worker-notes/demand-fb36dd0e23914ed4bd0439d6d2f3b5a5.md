Continue the retained implementation and repair the generated-number-forms review failure.
Check repository instructions and current task changes before editing.
Run focused checks through mw-test; the launcher reserves the whole gate for merge tests.
Preserve the three distance3 uncertainty decisions and their regression test.
The retained reasons pass the Rust forms check; the C generator reports only docs/c-number-forms.md stale. Regenerated that page without changing bindings or checks. Initial mw-test selection added an unsupported cargo option; retry with --full and explicit test files.
Focused validation passed: C number forms 3/3, distance3 7 passed and 1 existing ignored, uncertainty marks 1/1. Complete forms, bibliography, lint standard, lint self-test and generator Ruff checks passed.
Finished: regenerated only the stale C number-forms page; no core API, fixtures, generators, or checks changed. Whole gate is reserved for merge tests by the run instructions.
