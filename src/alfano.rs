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
use crate::gauss2::{mahalanobis, principal_2d};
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
/// positive gives `"sxz"`. A nonfinite or nonpositive radius gives `"r"`.
/// The encounter is checked before the radius. [`Error::NoValue`] means zero
/// Mahalanobis distance (no maximum) or a nonfinite computed `pc` or `k`.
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

/// The small-radius probability at the Mahalanobis distance `t` along the principal axes
/// `s1`, `s2` (standard deviations); crate-internal helper of the shape functions.
fn pc_at<T: Float>(r: T, s1: T, s2: T, t: T) -> Result<T, Error> {
    value((r / s1) * (r / s2) * T::HALF * (-(t * t) * T::HALF).exp())
}

/// The principal standard deviations `[s1, s2]` and the miss distance `rho` of a checked
/// encounter; `l2 = 0` gives [`Error::NoValue`].
fn shape_axes<T: Float>(e: &Encounter<T>) -> Result<[T; 3], Error> {
    let p = principal_2d(e.sxx, e.sxz, e.szz)?;
    let (s1, s2) = (p.var_major.sqrt(), p.var_minor.sqrt());
    if s2 == T::ZERO {
        return Err(no_value("a covariance eigenvalue is zero"));
    }
    Ok([s1, s2, e.xm.hypot(e.zm)])
}

/// The smallest and largest small-radius collision probability over rotations of the
/// covariance about its centre, with the eigenvalues kept.
///
/// # Usage
///
/// Use this to bound the small-radius probability when the covariance orientation is
/// uncertain; use [`crate::pc_small_radius`] at a known orientation.
/// `e.xm`, `e.zm` and `r` share a length unit `L`; covariance entries use `L^2`.
/// The result is `[min, max]`: the miss along the minor axis (`min`) or the major axis (`max`).
/// All fields must be finite, variances positive, `sxx * szz - sxz^2 > 0`, and `r > 0`.
///
/// # Errors
///
/// Input errors are as for [`pc_max_small_radius`]: the encounter is checked before the
/// radius. [`Error::NoValue`] means a zero eigenvalue or a nonfinite computed bound.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::Encounter;
/// use ricemath_conjunction::alfano::pc_orientation_bounds;
/// let e = Encounter { xm: 1.0_f64, zm: 0.0, sxx: 4.0, sxz: 0.0, szz: 1.0 };
/// let [lo, hi] = pc_orientation_bounds(e, 0.1).unwrap();
/// assert!(lo < hi);
/// ```
///
/// # See also
///
/// - [`crate::pc_small_radius`]: approximation at the supplied orientation.
/// - [`pc_max_major_axis`]: maximum over the major standard deviation.
pub fn pc_orientation_bounds<T: Float>(e: Encounter<T>, r: T) -> Result<[T; 2], Error> {
    check_encounter(&e)?;
    check_positive("r", r)?;
    let [s1, s2, rho] = shape_axes(&e)?;
    Ok([pc_at(r, s1, s2, rho / s2)?, pc_at(r, s1, s2, rho / s1)?])
}

/// The maximum small-radius collision probability over the major standard deviation, with the
/// major axis along the miss vector and the minor variance kept.
///
/// # Usage
///
/// Use this when only the major-axis size is uncertain; `k` is the factor of the given
/// major standard deviation where the maximum occurs. Zero miss has no maximum.
/// `e.xm`, `e.zm` and `r` share a length unit `L`; covariance entries use `L^2`.
/// All fields must be finite, variances positive, `sxx * szz - sxz^2 > 0`, and `r > 0`.
///
/// # Errors
///
/// Input errors are as for [`pc_max_small_radius`]. [`Error::NoValue`] means zero miss
/// distance, a zero eigenvalue or a nonfinite computed field.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::Encounter;
/// use ricemath_conjunction::alfano::pc_max_major_axis;
/// let e = Encounter { xm: 2.0_f64, zm: 0.0, sxx: 4.0, sxz: 0.0, szz: 1.0 };
/// let m = pc_max_major_axis(e, 0.1).unwrap();
/// assert!((m.k - 1.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`pc_orientation_bounds`]: bounds over the orientation.
/// - [`pc_max_orientation_scale`]: maximum over orientation and scale.
pub fn pc_max_major_axis<T: Float>(e: Encounter<T>, r: T) -> Result<PcMax<T>, Error> {
    check_encounter(&e)?;
    check_positive("r", r)?;
    let [s1, s2, rho] = shape_axes(&e)?;
    if rho == T::ZERO {
        return Err(no_value("zero miss distance has no maximum"));
    }
    Ok(PcMax {
        pc: value((r / rho) * (r / s2) * T::HALF / T::E.sqrt())?,
        k: value(rho / s1)?,
    })
}

/// The maximum small-radius collision probability over the covariance orientation and the
/// scale `k` of [`pc_max_small_radius`] together.
///
/// # Usage
///
/// Use this for the largest value of the approximation over a rotation and a scale of the
/// covariance; it is at least [`pc_max_small_radius`] and [`pc_max_major_axis`].
/// `e.xm`, `e.zm` and `r` share a length unit `L`; covariance entries use `L^2`.
/// All fields must be finite, variances positive, `sxx * szz - sxz^2 > 0`, and `r > 0`.
///
/// # Errors
///
/// Input errors are as for [`pc_max_small_radius`]. [`Error::NoValue`] means zero miss
/// distance, a zero eigenvalue or a nonfinite computed field.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::Encounter;
/// use ricemath_conjunction::alfano::pc_max_orientation_scale;
/// let e = Encounter { xm: 1.0_f64, zm: 0.0, sxx: 1.0, sxz: 0.0, szz: 1.0 };
/// let m = pc_max_orientation_scale(e, 0.1).unwrap();
/// assert!((m.pc - 0.01 / core::f64::consts::E).abs() < 1e-17);
/// ```
///
/// # See also
///
/// - [`pc_max_small_radius`]: maximum over the scale only.
/// - [`pc_max_major_axis`]: maximum over the major standard deviation.
pub fn pc_max_orientation_scale<T: Float>(e: Encounter<T>, r: T) -> Result<PcMax<T>, Error> {
    check_encounter(&e)?;
    check_positive("r", r)?;
    let [s1, s2, rho] = shape_axes(&e)?;
    if rho == T::ZERO {
        return Err(no_value("zero miss distance has no maximum"));
    }
    let q = r / rho;
    Ok(PcMax {
        pc: value(q * q * (s1 / s2) / T::E)?,
        k: value(rho / s1 * T::FRAC_1_SQRT_2)?,
    })
}
