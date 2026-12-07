# Worker notes demand-afdb1d205c384597bdd9b69adbe72c69
Plan: create python/pyo3 cargo package (pyo3 0.30.1 is in the offline cargo cache), exclude it from the root workspace,
define exception classes mirroring python/pyrmconjunction/_errors.py and map Rust errors to them,
add a gate step (build + clippy), and add tests proving the criteria.
- created python/pyo3/Cargo.toml (pyo3 =0.30.1, own workspace with copied lint tables) and root exclude
- 2026-12-07T19:51:00Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-afdb1d205c384597bdd9b69adbe72c69.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T19:52:01Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-afdb1d205c384597bdd9b69adbe72c69.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T19:53:01Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-afdb1d205c384597bdd9b69adbe72c69.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T19:54:02Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-afdb1d205c384597bdd9b69adbe72c69.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_pyo3_errors.py, tools/gate.sh.
