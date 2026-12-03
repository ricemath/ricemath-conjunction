# Changelog

## Unreleased

- Unpublished Python ctypes package: 30 functions in f64 and f32, equal-bit fixture and thread replay, and a checked example in `docs/python.md`.

- Private, unpublished WebAssembly module and JavaScript wrapper: 30 functions in f64 and f32, fixture replay, and a gate-checked Node example in `docs/wasm.md`.

- C library `capi/` (static and shared, 17 functions in f64 and f32, stateless status codes and caller-owned error details; generated header `capi/include/ricemath_conjunction.h`; not published).

## 0.1.0 (not yet published)

- Conjunction geometry: `closest_approach`, `encounter_frame` and `encounter_plane`.
- Covariance and small-radius probability: `principal_2d`, `mahalanobis_2d` and `pc_small_radius`.
- Stable standard normal masses: `normal_interval` and `normal_centred`.
- Collision probability: `pc_foster`, `pc_chan`, `pc_equal_area_square` and `pc_max_small_radius`.
- Screening filters: `apsis_gap` and `encounter_duration`.
- All 14 functions are re-exported at the crate root for f64 and f32, with independent oracle,
  cross-check and property tests. The deterministic [validation report](docs/validation-report.json)
  records the largest route O errors in units of `EPSILON * scale`; the gate compares its regenerated output.
- Shared API: the sealed `Float` trait backed by libm, input errors, and the `State`, `Cov3`,
  `Approach`, `Frame`, `Encounter`, `Principal2` and `PcMax` structs. Supports `no_std` without
  allocation or unsafe code; libm is the only dependency.
- Release documentation and owner checklist are ready. `publish = false` remains until the owner
  performs the first publish.
