//! The probability of collision over the square of equal area: the disk of radius `r` replaced
//! by the square of side `r sqrt(pi)` on the principal axes, a product of two normal masses.
//!
//! Status: planned. Row `EQUAL-AREA-SQUARE-PC` writes this module and its test file
//! `tests/square.rs`, and sets `status: implemented` in `spec/square.yaml`. Nothing else is in
//! this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn pc_equal_area_square<T: Float>(e: Encounter<T>, r: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `pc_equal_area_square` (variant `-`; arguments `xm zm sxx sxz szz r`).
//!
//! Inputs, checked first in this order: `crate::error::check_encounter(&e)`, then
//! `crate::error::check_positive("r", r)`.
//!
//! Method (design point C13 of `PLAN.md`):
//!
//! ```text
//! p  = crate::gauss2::principal_2d(e.sxx, e.sxz, e.szz)?
//! s1 = sqrt(p.var_major),  s2 = sqrt(p.var_minor)        (s2 == 0 gives Error::NoValue)
//! xp = e.xm cos(p.angle) + e.zm sin(p.angle),  zp = -e.xm sin(p.angle) + e.zm cos(p.angle)
//! a  = r sqrt(pi) / 2                                   (half the side)
//! P  = normal_centred(-xp / s1, a / s1) * normal_centred(-zp / s2, a / s2)
//! ```
//!
//! with `crate::normal::normal_centred` (no erf cancellation in the tails, and the short side
//! is given as a half width, not as the difference of two near bounds). The result through
//! `crate::error::value`. The textbook form with
//! `erf((a - xp) / (s1 sqrt 2)) - erf((-a - xp) / (s1 sqrt 2))` cancels far from the miss point
//! and for a small side. The tolerance of the rows is `k = 128` times `eps` times the
//! condition scale of the row.
