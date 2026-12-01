//! The maximum probability of collision over a scale factor of the covariance, after Alfano,
//! for the small-radius probability.
//!
//! Status: planned. Row `ALFANO-MAX-PC` writes this module and its test file
//! `tests/alfano.rs`, and sets `status: implemented` in `spec/alfano.yaml`. Nothing else is in
//! this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn pc_max_small_radius<T: Float>(e: Encounter<T>, r: T) -> Result<PcMax<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `pc_max_small_radius`, variants `pc` and `k` (arguments `xm zm sxx sxz szz r`).
//!
//! Inputs, checked first in this order: `crate::error::check_encounter(&e)`, then
//! `crate::error::check_positive("r", r)`.
//!
//! Method (design point C12 of `PLAN.md`): with the covariance `k^2 C` the small-radius
//! probability of `crate::gauss2::pc_small_radius` is
//! `P(k) = r^2 / (2 k^2 sqrt(det)) exp(-d^2 / (2 k^2))`, `d` the Mahalanobis distance of `C`.
//! `dP/dk = 0` at `k^2 = d^2 / 2`, so
//!
//! ```text
//! d   = crate::gauss2::mahalanobis(&e);   d == 0 gives Error::NoValue (no maximum)
//! q   = r / d
//! pc  = q q / (E sqrt(det)),  det = sxx szz - sxz sxz,  E = exp(1) (Float::E)
//! k   = d FRAC_1_SQRT_2
//! ```
//!
//! Each field through `crate::error::value`. The tolerance of the rows is `k = 64` times `eps`
//! times the condition scale of the row.
