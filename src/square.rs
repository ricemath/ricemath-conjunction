//! The probability of collision over the square of equal area: the disk of radius `r` replaced
//! by the square of side `r sqrt(pi)` on the principal axes, a product of two normal masses.
//!
//! Row: `EQUAL-AREA-SQUARE-PC`. Spec: `spec/square.yaml`.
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

use crate::error::{Error, check_encounter, check_positive, no_value, value};
use crate::float::Float;
use crate::gauss2::principal_2d;
use crate::normal::normal_centred;
use crate::types::Encounter;

/// The probability that the miss point lies in the square of side `r sqrt(pi)` (the area of the
/// disk of radius `r`) centred on the origin and aligned with the principal axes.
///
/// ```text
/// a = r sqrt(pi) / 2
/// P = N((-a - xp) / s1, (a - xp) / s1) N((-a - zp) / s2, (a - zp) / s2)
/// ```
///
/// `(xp, zp)` is the miss point on the principal axes and `s1`, `s2` are the principal standard
/// deviations. Each factor is [`normal_centred`] at the centre `-xp / s1` (respectively
/// `-zp / s2`) with half width `a / s1` (respectively `a / s2`). The encounter is checked
/// first, then `r` must be finite and greater than 0. Method in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the field name when the encounter is not valid (see
/// [`Encounter`]), `"r"` when `r` is not finite or not greater than 0;
/// [`Error::NoValue`] when the smaller principal standard deviation is 0, or when a result is
/// not a finite value of the type.
///
/// # Example
///
/// ```
/// use ricemath_conjunction::Encounter;
/// use ricemath_conjunction::square::pc_equal_area_square;
/// // Side `sqrt(pi)` on deviations of `0.01`: each factor is 1 in `f64`, so `P` is 1.
/// let e = Encounter {
///     xm: 0.0_f64,
///     zm: 0.0,
///     sxx: 1.0e-4,
///     sxz: 0.0,
///     szz: 1.0e-4,
/// };
/// assert_eq!(
///     pc_equal_area_square(e, 1.0).unwrap().to_bits(),
///     1.0_f64.to_bits()
/// );
/// ```
pub fn pc_equal_area_square<T: Float>(e: Encounter<T>, r: T) -> Result<T, Error> {
    check_encounter(&e)?;
    check_positive("r", r)?;
    let axes = principal_2d(e.sxx, e.sxz, e.szz)?;
    let s1 = axes.var_major.sqrt();
    let s2 = axes.var_minor.sqrt();
    if s2 == T::ZERO {
        return Err(no_value("the minor standard deviation is 0"));
    }
    let cos_a = axes.angle.cos();
    let sin_a = axes.angle.sin();
    let xp = e.xm * cos_a + e.zm * sin_a;
    let zp = -e.xm * sin_a + e.zm * cos_a;
    let a = r * T::PI.sqrt() * T::HALF;
    let on_major = normal_centred(-xp / s1, a / s1)?;
    let on_minor = normal_centred(-zp / s2, a / s2)?;
    value(on_major * on_minor)
}
