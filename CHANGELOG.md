# Changelog

Release notes for users of `ricemath-conjunction`.

## Unreleased

- The C library `capi/` (static and shared) has 17 functions in f64 and f32. It returns status codes and a caller-owned error detail. The header is `capi/include/ricemath_conjunction.h`.
- The Python package (ctypes) has 30 functions in f64 and f32. `docs/python.md` has a checked example.
- The WebAssembly module and the JavaScript wrapper have 30 functions in f64 and f32. `docs/wasm.md` has a checked Node example.

## 0.1.1 (Rust 2026-12-08, JavaScript 2026-12-10, Python 2026-12-12)

- Rust: crate `ricemath-conjunction` on crates.io, version 0.1.1.
- JavaScript and TypeScript: npm package `@ricemath/conjunction`, version 0.1.1.
- Python: PyPI package `pyrmathconjunction`, version 0.1.1.

## 0.1.0 (2026-12-07)

First release of the Rust crate on crates.io.

- Conjunction geometry: `closest_approach`, `encounter_frame` and `encounter_plane`.
- Covariance and small-radius probability: `principal_2d`, `mahalanobis_2d` and `pc_small_radius`.
- Stable standard normal masses: `normal_interval` and `normal_centred`.
- Collision probability: `pc_foster`, `pc_chan`, `pc_equal_area_square` and `pc_max_small_radius`.
- Screening filters: `apsis_gap` and `encounter_duration`.
- Each function accepts `f32` and `f64`. The errors are `InvalidInput`, `NoValue` and `NoConvergence`.
- The crate supports `no_std`, needs no allocation and has no unsafe code. `libm` is the only dependency.
- The results agree with independent reference values. The [validation report](docs/validation-report.json) lists the largest errors.
