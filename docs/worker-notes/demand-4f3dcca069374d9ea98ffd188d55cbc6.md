Read the repository plan and rules before changing the existing implementation.
Fix the reported uncertainty-scope generator typing and lint findings with minimal changes.
Run focused plain API checks, regenerate only through the generator if needed, then run the declared gate.
Preserve library behavior, pinned data, and the task's acceptance criteria.
Reproduced all 29 Pyright errors and the Refurb finding; corrected numeric annotations and redundant string conversion, then started focused validation.
Plain API tests passed. Ruff rejects Any annotations, so imported the actual mpf class directly instead; verifying lint and identical generated output while the full gate runs.
The gate passed Rust, C, Java, page and scope tests, then Staticcheck hit a read-only cache path; rerunning with XDG_CACHE_HOME under target. Replaced the unsupported dynamic mpf annotation with a documented untyped numeric alias.
Pyright now reports zero errors, Ruff and Refurb pass, and the generator output is byte-identical. Both focused Rust integration tests pass; full gate rerun is in progress with a writable cache.
