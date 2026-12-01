//! The probability of collision by the Chan series: the probability of the equal-area
//! isotropic model, a series of Poisson weights and regularized incomplete gamma functions.
//!
//! Status: planned. Row `CHAN-PC` writes this module and its test file `tests/chan.rs`, and sets
//! `status: implemented` in `spec/chan.yaml`. Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn pc_chan<T: Float>(e: Encounter<T>, r: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `pc_chan`
//! (variant `-`; arguments `xm zm sxx sxz szz r`).
//!
//! Inputs, checked first in this order: `crate::error::check_encounter(&e)`, then
//! `crate::error::check_positive("r", r)`.
//!
//! Method (design point C11 of `PLAN.md`): `det = sxx szz - sxz sxz`,
//! `y = r r / (2 sqrt(det))` (that is `u / 2`), `x = d d / 2` with
//! `d = crate::gauss2::mahalanobis(&e)` (that is `v / 2`).
//!
//! ```text
//! P = sum_{m >= 0} w_m G_m,   w_m = exp(-x) x^m / m!,   G_m = P(m + 1, y) (regularized
//!                                                          lower incomplete gamma)
//! x == 0:  P = -expm1(-y)
//! w_m   = exp(-x + m ln x - ln_gamma(m + 1))
//! y <  m + 2:  G_m = exp(-y + (m + 1) ln y - ln_gamma(m + 2)) * sum_{j >= 0} t_j,
//!              t_0 = 1, t_j = t_(j-1) y / (m + 1 + j); stop when t_j <= EPSILON * sum
//!              (at most 100000 terms, then Error::NoConvergence)
//! y >= m + 2:  G_m = 1 - Q_m,  Q_m = sum_{k=0..m} exp(-y + k ln y - ln_gamma(k + 1)),
//!              kept as a running sum over m (one new term for each m)
//! ```
//!
//! Sum `m = 0, 1, 2, ...`; stop after the first `m` with `m + 1 >= 2 x` and
//! `w_m G_m <= EPSILON * sum / 2` (then the omitted terms fall at least by half each step);
//! at most `2^20` terms, then `Error::NoConvergence`. The result is `min(P, 1)` through
//! `crate::error::value`. Each term is computed from logarithms, so no term overflows or
//! underflows before the product. The series is converged, not cut after a fixed number of
//! terms. The tolerance of the rows is `k = 128` times `eps` times the condition scale.
