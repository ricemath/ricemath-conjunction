# Worker notes demand-afdb1d205c384597bdd9b69adbe72c69
Plan: create python/pyo3 cargo package (pyo3 0.30.1 is in the offline cargo cache), exclude it from the root workspace,
define exception classes mirroring python/pyrmconjunction/_errors.py and map Rust errors to them,
add a gate step (build + clippy), and add tests proving the criteria.
- created python/pyo3/Cargo.toml (pyo3 =0.30.1, own workspace with copied lint tables) and root exclude
