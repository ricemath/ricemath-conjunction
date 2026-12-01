//! Screening filters: the radial gap of two orbits (the apsis filter) and the time that a
//! straight relative path stays inside a screening sphere.
//!
//! Status: planned. Row `SCREENING-FILTERS` writes this module and its test file
//! `tests/screen.rs`, and sets `status: implemented` in `spec/screen.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn apsis_gap<T: Float>(a1: T, e1: T, a2: T, e2: T) -> Result<T, Error>
//! pub fn encounter_duration<T: Float>(miss: T, speed: T, d: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, functions `apsis_gap` and
//! `encounter_duration` (variant `-`).
//!
//! Inputs, checked first in the order of the arguments: `apsis_gap`: `a1` finite and greater
//! than 0 (`crate::error::check_positive`), `e1` finite, at least 0 and less than 1
//! (`crate::error::invalid("e1", ..)`), then `a2`, `e2` in the same way.
//! `encounter_duration`: `miss` finite and at least 0 (`crate::error::check_non_negative`),
//! `speed` and `d` finite and greater than 0 (`crate::error::check_positive`).
//!
//! Method (design point C14 of `PLAN.md`):
//!
//! ```text
//! apsis_gap:           q_i = a_i (1 - e_i),  Q_i = a_i (1 + e_i)
//!                      gap = max(q1, q2) - min(Q1, Q2)
//!                      (gap > 0: the radial shells of the two orbits do not overlap; a pair
//!                       with gap greater than the screening distance cannot meet)
//! encounter_duration:  miss >= d: 0
//!                      else 2 sqrt((d - miss) (d + miss)) / speed
//! ```
//!
//! Each result through `crate::error::value`. The tolerance of the rows is `k = 32` times
//! `eps` times the condition scale of the row.
