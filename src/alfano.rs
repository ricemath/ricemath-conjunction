//! The maximum probability of collision over a scale factor of the covariance, after Alfano,
//! for the small-radius probability.
//!
//! Row: `ALFANO-MAX-PC`. Spec: `spec/alfano.yaml`. Tests: `tests/alfano.rs`.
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

use crate::error::{Error, check_encounter, check_positive, no_value, value};
use crate::float::Float;
use crate::gauss2::mahalanobis;
use crate::types::{Encounter, PcMax};

/// The maximum small-radius collision probability over covariance scales `k^2 C`.
///
/// # Usage
///
/// Use this to maximize the small-radius approximation over covariance scales `k^2 C`;
/// use [`crate::pc_foster`] for the disk probability at a fixed covariance.
/// `e.xm`, `e.zm` and `r` share a length unit `L`; covariance entries use `L^2`.
/// All fields must be finite, variances positive, `sxx * szz - sxz^2 > 0`, and `r > 0`.
/// The returned `k` scales standard deviations, not variances; zero miss has no maximum.
/// The approximation can exceed 1 when the radius is not small.
///
/// # Errors
///
/// Nonfinite `xm`, `zm` or `sxz`, or nonfinite/nonpositive `sxx` or `szz`,
/// give [`Error::InvalidInput`] named for that field; a determinant that is not
/// positive gives `"sxz"`.
///
/// [`Error::InvalidInput`] with the field name when the encounter is not valid, or
/// `"r"` when the radius is not finite or not greater than zero. The encounter is
/// checked before the radius. [`Error::NoValue`] when the miss distance is zero
/// (no maximum) or either result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::Encounter;
/// use ricemath_conjunction::pc_max_small_radius;
/// let e = Encounter { xm: 1.0_f64, zm: 0.0, sxx: 1.0, sxz: 0.0, szz: 1.0 };
/// let maximum = pc_max_small_radius(e, 0.1).unwrap();
/// assert!((maximum.pc - 0.01 / core::f64::consts::E).abs() < 1e-17);
/// assert!((maximum.k - core::f64::consts::FRAC_1_SQRT_2).abs() < 1e-16);
/// ```
///
/// # See also
///
/// - [`crate::pc_small_radius`]: approximation at the supplied covariance.
/// - [`crate::pc_foster`]: numerical disk probability at the supplied covariance.
/// - [`crate::mahalanobis_2d`]: dimensionless miss distance used to find the scale.
pub fn pc_max_small_radius<T: Float>(e: Encounter<T>, r: T) -> Result<PcMax<T>, Error> {
    check_encounter(&e)?;
    check_positive("r", r)?;
    let d = mahalanobis(&e);
    if d == T::ZERO {
        return Err(no_value("zero miss distance has no maximum"));
    }
    let q = r / d;
    let det = e.sxx * e.szz - e.sxz * e.sxz;
    Ok(PcMax {
        pc: value(q * q / (T::E * det.sqrt()))?,
        k: value(d * T::FRAC_1_SQRT_2)?,
    })
}
