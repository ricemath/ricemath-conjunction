//! The miss distance in standard deviations in three dimensions (the Mahalanobis distance of the
//! relative position), and the normal tail probability of that distance.
//!
//! Spec: `spec/distance3.yaml`. Signatures:
//!
//! - `mahalanobis_3d(r1, r2, c1, c2)`: `d = sqrt(r^T C^-1 r)`, `r = r2 - r1`, `C = c1 + c2`.
//! - `mahalanobis_3d_combined(r, c)`: the same with one relative position and one covariance.
//! - `mahalanobis_3d_batch(r1, r2, c1, c2, out)`: lane by lane, as the batch functions of the crate.
//! - `mahalanobis_3d_tail(d)`: `erfc(d / sqrt 2) + sqrt(2 / pi) d exp(-d^2 / 2)`.
//!
//! Method: a Cholesky factor `C = L L^T` of the 3 x 3 matrix (no inverse), a forward solve
//! `L y = r`, and `d = sqrt(y1^2 + y2^2 + y3^2)`. A pivot (a diagonal element of the reduced
//! matrix) that is not greater than 0 means that `C` is not positive definite. Lengths are in
//! one unit `L`, covariances in `L^2`, `d` has no unit. The formulas are derived in the spec.
//!
//! The tail is the chance that a three-dimensional normal error with unit variance has a length of
//! at least `d`. It is **not** a collision probability: for one, call [`crate::pc_foster`].

use crate::batch::BatchError;
use crate::error::{Error, check_finite, invalid};
use crate::float::Float;
use crate::types::Cov3;

/// Checks the six parts of a covariance: all finite (the name is the argument name).
fn check_parts<T: Float>(name: &'static str, c: &Cov3<T>) -> Result<(), Error> {
    for v in [c.xx, c.xy, c.xz, c.yy, c.yz, c.zz] {
        check_finite(name, v)?;
    }
    Ok(())
}

/// True when `p` is greater than 0 (false for `NaN`).
fn positive<T: Float>(p: T) -> bool {
    p > T::ZERO
}

/// The distance for a finite relative position and a finite covariance; `name` is the argument
/// name of the covariance in an error.
fn core<T: Float>(r: [T; 3], c: &Cov3<T>, name: &'static str) -> Result<T, Error> {
    let bad = || invalid(name, "the covariance must be positive definite");
    let p1 = c.xx;
    if !positive(p1) {
        return Err(bad());
    }
    let l11 = p1.sqrt();
    let l21 = c.xy / l11;
    let l31 = c.xz / l11;
    let p2 = c.yy - l21 * l21;
    if !positive(p2) {
        return Err(bad());
    }
    let l22 = p2.sqrt();
    let l32 = (c.yz - l31 * l21) / l22;
    let p3 = c.zz - l31 * l31 - l32 * l32;
    if !positive(p3) {
        return Err(bad());
    }
    let l33 = p3.sqrt();
    let [rx, ry, rz] = r;
    let y1 = rx / l11;
    let y2 = (ry - l21 * y1) / l22;
    let y3 = (rz - l31 * y1 - l32 * y2) / l33;
    let d = (y1 * y1 + y2 * y2 + y3 * y3).sqrt();
    if d.is_finite() {
        Ok(d)
    } else {
        Err(Error::NoValue {
            reason: "the distance is above the largest value of the type",
        })
    }
}

/// Computes the miss distance in standard deviations in three dimensions from two positions
/// and their covariances. Use it to screen a pair when you have no encounter frame.
///
/// `d = sqrt(r^T C^-1 r)` with `r = r2 - r1` and `C = c1 + c2` (the objects are independent),
/// by a Cholesky factor of `C`; no inverse is formed. `r1`, `r2` are positions in `L` in one
/// frame, `c1`, `c2` are covariances in `L^2` in the same frame. The result has no unit.
///
/// # Usage
///
/// Call it for a first screening distance. For the miss in the encounter plane use
/// [`crate::mahalanobis_2d`]; that distance is never larger than this one.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `r1`, `r2`, `c1` or `c2` (in this order) for a part that
/// is not finite; with the name `c2` when `c1 + c2` is not positive definite; [`Error::NoValue`]
/// when the result is above the largest value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::{Cov3, mahalanobis_3d};
/// let c = Cov3 { xx: 1.0_f64, xy: 0.0, xz: 0.0, yy: 1.0, yz: 0.0, zz: 1.0 };
/// let d = mahalanobis_3d([0.0, 0.0, 0.0], [3.0, 4.0, 0.0], c, c).unwrap();
/// assert!((d - 5.0 / 2.0_f64.sqrt()).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// It extends [`crate::mahalanobis_2d`] to three dimensions. Turn the distance into a tail
/// with [`mahalanobis_3d_tail`]. For a collision probability call [`crate::pc_foster`].
///
/// # See also
///
/// - [`mahalanobis_3d_combined`]: one combined covariance.
/// - [`mahalanobis_3d_batch`]: many pairs.
pub fn mahalanobis_3d<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    c1: Cov3<T>,
    c2: Cov3<T>,
) -> Result<T, Error> {
    for v in r1 {
        check_finite("r1", v)?;
    }
    for v in r2 {
        check_finite("r2", v)?;
    }
    check_parts("c1", &c1)?;
    check_parts("c2", &c2)?;
    let c = Cov3 {
        xx: c1.xx + c2.xx,
        xy: c1.xy + c2.xy,
        xz: c1.xz + c2.xz,
        yy: c1.yy + c2.yy,
        yz: c1.yz + c2.yz,
        zz: c1.zz + c2.zz,
    };
    let r = [r2[0] - r1[0], r2[1] - r1[1], r2[2] - r1[2]];
    core(r, &c, "c2")
}

/// Computes the miss distance in standard deviations in three dimensions from one relative
/// position and one combined covariance.
///
/// `d = sqrt(r^T C^-1 r)`; `r` in `L`, `c` in `L^2`; the result has no unit.
///
/// # Usage
///
/// Call it when you already added the two covariances.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `r` or `c` for a part that is not finite, and with the
/// name `c` when `c` is not positive definite; [`Error::NoValue`] above the largest value.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::{Cov3, distance3::mahalanobis_3d_combined};
/// let c = Cov3 { xx: 4.0_f64, xy: 0.0, xz: 0.0, yy: 1.0, yz: 0.0, zz: 1.0 };
/// assert_eq!(mahalanobis_3d_combined([2.0, 0.0, 0.0], c).unwrap(), 1.0);
/// ```
///
/// # How it fits
///
/// [`mahalanobis_3d`] adds the covariances and calls the same code.
///
/// # See also
///
/// - [`mahalanobis_3d`]: two positions and two covariances.
pub fn mahalanobis_3d_combined<T: Float>(r: [T; 3], c: Cov3<T>) -> Result<T, Error> {
    for v in r {
        check_finite("r", v)?;
    }
    check_parts("c", &c)?;
    core(r, &c, "c")
}

/// Computes [`mahalanobis_3d`] for many pairs in one call. Each lane has the result of the
/// scalar function.
///
/// The caller gives the output memory. All slices must have the length of `r1`.
///
/// # Usage
///
/// Use it to screen a catalogue.
///
/// # Errors
///
/// Returns [`BatchError`] for the first length mismatch, before any output is written.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::{Cov3, distance3::mahalanobis_3d_batch};
/// let c = Cov3 { xx: 1.0_f64, xy: 0.0, xz: 0.0, yy: 1.0, yz: 0.0, zz: 1.0 };
/// let mut out = [Ok(0.0)];
/// mahalanobis_3d_batch(&[[0.0; 3]], &[[0.0, 0.0, 2.0]], &[c], &[c], &mut out).unwrap();
/// assert!((out[0].unwrap() - 2.0_f64.sqrt()).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// It is the lane-by-lane form of [`mahalanobis_3d`], in the way of
/// [`crate::apsis_gap_batch`]. It uses no SIMD.
///
/// # See also
///
/// - [`mahalanobis_3d`]: the scalar function.
pub fn mahalanobis_3d_batch<T: Float>(
    r1: &[[T; 3]],
    r2: &[[T; 3]],
    c1: &[Cov3<T>],
    c2: &[Cov3<T>],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    let expected = r1.len();
    for (argument, actual) in [
        ("r2", r2.len()),
        ("c1", c1.len()),
        ("c2", c2.len()),
        ("out", out.len()),
    ] {
        if actual != expected {
            return Err(BatchError {
                argument,
                expected,
                actual,
            });
        }
    }
    for ((((a, b), p), q), o) in r1.iter().zip(r2).zip(c1).zip(c2).zip(out.iter_mut()) {
        *o = mahalanobis_3d(*a, *b, *p, *q);
    }
    Ok(())
}

/// Computes the chance that a three-dimensional normal error is at least `d` standard
/// deviations long. Use it to read a screening distance as a tail probability.
///
/// `erfc(d / sqrt 2) + sqrt(2 / pi) d exp(-d^2 / 2)`, the upper tail of the chi distribution
/// with three degrees of freedom. `d` has no unit and must be finite and at least 0; the result
/// is in `[0, 1]`.
///
/// **This is not a collision probability.** It does not use a hard-body radius or the relative
/// velocity. For a collision probability call [`crate::pc_foster`].
///
/// # Usage
///
/// Call it with the result of [`mahalanobis_3d`].
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `d` when `d` is not finite or is less than 0.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::distance3::mahalanobis_3d_tail;
/// let p = mahalanobis_3d_tail(2.0_f64).unwrap();
/// assert!((p - 0.261464129949111).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// It turns the distance of [`mahalanobis_3d`] into a probability; see [`crate::pc_foster`] for
/// the collision probability.
///
/// # See also
///
/// - [`mahalanobis_3d`]: the distance.
pub fn mahalanobis_3d_tail<T: Float>(d: T) -> Result<T, Error> {
    if !(d.is_finite() && d >= T::ZERO) {
        return Err(invalid("d", "must be finite and at least 0"));
    }
    let sqrt_2_over_pi = T::FRAC_2_SQRT_PI * T::FRAC_1_SQRT_2;
    let p = (d * T::FRAC_1_SQRT_2).erfc() + sqrt_2_over_pi * d * (-(d * d) * T::HALF).exp();
    Ok(p.min(T::ONE))
}

#[rustfmt::skip]
#[path = "generated/distance3.rs"]
mod forms;
pub use forms::*;

/// Measured form of [`mahalanobis_3d_tail`] with analytic first-order propagation.
pub use crate::uncertain::mahalanobis_3d_tail_u;
