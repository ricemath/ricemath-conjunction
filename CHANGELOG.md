# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 in `tools/lint/`).
- Shared API: the sealed `Float` trait (f32, f64, libm, with `erf`, `erfc` and `ln_gamma`), `Error` with
  the input checks, the structs `State`, `Cov3`, `Approach`, `Frame`, `Encounter`, `Principal2` and
  `PcMax`, and the vector helpers of `vector`.
- `closest_approach` and `encounter_frame` (`approach`); `principal_2d`, `mahalanobis_2d` and
  `pc_small_radius` (`gauss2`); `normal_interval` and `normal_centred` (`normal`), with unit tests and the
  replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 7 functions; fixtures for all of them with an mpmath oracle, an
  independent mpmath route and numpy or scipy values; fixture and spec checks in the gate.
