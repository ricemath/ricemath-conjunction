# Worker notes: deconflict CONJ-SVERIF-FIX-R3-4 against dev-001
- Plan: resolve conflict markers in docs/sverif/followups.md (lines 49-58, nested) and docs/sverif/report.md (lines 270-276), keeping both sides.
- No git commit/merge: the task text says the launcher commits the resolved tree.
- Resolved both files (kept HEAD fix-4 text and dev-001 fix-2/fix-3 text); no markers remain. Next: cargo test --offline --test sverif.
