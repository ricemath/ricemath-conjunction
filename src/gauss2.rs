//! The two-dimensional Gaussian of the encounter plane: principal axes, the Mahalanobis
//! distance of the miss point, and the small-radius probability of collision.
//!
//! Row: seed. Spec: `spec/gauss2.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `principal_2d`, `mahalanobis_2d` and `pc_small_radius`.
//!
//! ```text
//! principal_2d:   h = sxx/2 - syy/2,  d = hypot(h, sxy)
//!                 var_major = sxx/2 + syy/2 + d
//!                 var_minor = (sxx syy - sxy sxy) / var_major   (0 when var_major = 0)
//!                 angle     = atan2(sxy, h) / 2;  sxy = 0: 0 when sxx >= syy, else pi/2
//! mahalanobis_2d: d = hypot(xm / sqrt(sxx), (zm - sxz (xm / sxx)) / sqrt(det / sxx)),
//!                 det = sxx szz - sxz sxz         (the Cholesky form: two squares, no sum
//!                                                  of terms of both signs)
//! pc_small_radius: r^2 / (2 sqrt(det)) exp(-d^2 / 2)   (pi r^2 times the density at the
//!                 centre of the disk: the limit for a radius small against the deviations)
//! ```
//!
//! The textbook form `var_minor = sxx/2 + syy/2 - d` cancels for a thin ellipse; the quotient
//! form does not (design point C8 of `PLAN.md`). The angle is in `(-pi/2, pi/2]`; when the two
//! eigenvalues are equal it is 0 by the rule above.

use crate::error::{Error, check_encounter, check_finite, check_non_negative, check_positive};
use crate::error::{invalid, value};
use crate::float::Float;
use crate::types::{Encounter, Principal2};

/// The Mahalanobis distance of the miss point (no input check; the crate-internal helper of
/// [`mahalanobis_2d`] for the row modules, which check the encounter first).
pub(crate) fn mahalanobis<T: Float>(e: &Encounter<T>) -> T {
    let det = e.sxx * e.szz - e.sxz * e.sxz;
    let a = e.xm / e.sxx.sqrt();
    let b = (e.zm - e.sxz * (e.xm / e.sxx)) / (det / e.sxx).sqrt();
    a.hypot(b)
}

/// Finds the longest and the shortest direction of an uncertainty in a plane, and how large the
/// uncertainty is along each. Use it when you want to see the shape of the uncertainty ellipse.
///
/// The eigenvalues and the angle of the major axis of the symmetric positive semidefinite
/// matrix `[[sxx, sxy], [sxy, syy]]`.
///
/// # Usage
///
/// Use this to obtain covariance eigenvalues and orientation; use
/// [`crate::mahalanobis_2d`] for a miss distance measured in standard deviations.
/// `sxx`, `sxy`, `syy` are finite variances/covariance in one squared length unit `L^2`.
/// Require `sxx >= 0`, `syy >= 0`, and `sxy^2 <= sxx * syy`.
/// Eigenvalues use `L^2`; the angle is in radians in `(-pi/2, pi/2]`.
/// Singular and zero matrices are accepted here, unlike inputs to Pc functions.
/// Do not supply standard deviations instead of variances.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"sxx"` or `"syy"` when it is not finite or less than 0, `"sxy"`
/// when it is not finite or when `sxy sxy > sxx syy` (not positive semidefinite);
/// [`Error::NoValue`] when a result is above the largest value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::principal_2d;
/// let p = principal_2d(2.0_f64, 0.0, 1.0).unwrap();
/// assert_eq!((p.var_major, p.var_minor, p.angle), (2.0, 1.0, 0.0));
/// let q = principal_2d(1.0_f64, 0.5, 1.0).unwrap();
/// assert!((q.angle - core::f64::consts::FRAC_PI_4).abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// [`crate::pc_foster`] and [`crate::pc_equal_area_square`] call this function to find the axes of
/// the uncertainty. Call [`crate::mahalanobis_2d`] to turn a miss into units of this uncertainty.
/// The method solves an [eigenvalue
/// problem](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) of a 2 x 2 matrix.
///
/// # See also
///
/// - [`crate::mahalanobis_2d`]: covariance-normalized miss distance.
/// - [`crate::pc_foster`]: uses principal axes for disk integration.
pub fn principal_2d<T: Float>(sxx: T, sxy: T, syy: T) -> Result<Principal2<T>, Error> {
    check_non_negative("sxx", sxx)?;
    check_finite("sxy", sxy)?;
    check_non_negative("syy", syy)?;
    if sxy * sxy > sxx * syy {
        return Err(invalid("sxy", "the matrix must be positive semidefinite"));
    }
    let h = sxx * T::HALF - syy * T::HALF;
    let var_major = value(sxx * T::HALF + syy * T::HALF + h.hypot(sxy))?;
    let var_minor = if var_major > T::ZERO {
        ((sxx * syy - sxy * sxy) / var_major).max(T::ZERO)
    } else {
        T::ZERO
    };
    let angle = if sxy != T::ZERO {
        sxy.atan2(h) * T::HALF
    } else if sxx >= syy {
        T::ZERO
    } else {
        T::PI * T::HALF
    };
    Ok(Principal2 {
        var_major,
        var_minor: value(var_minor)?,
        angle,
    })
}

/// Tells you how far the miss point is from the centre, counted in units of the uncertainty
/// (standard deviations). Use it to judge if a miss is big or small, given how well the positions
/// are known.
///
/// The Mahalanobis distance `sqrt(m^T C^-1 m)` of the miss point `m = (xm, zm)` of an
/// encounter with covariance `C`: the distance in standard deviations.
///
/// # Usage
///
/// Use this for a dimensionless miss distance accounting for covariance; use
/// [`crate::closest_approach`] for geometric separation in length units.
/// `e.xm` and `e.zm` use one length unit `L`; covariance entries use `L^2`.
/// All fields must be finite, variances positive, and `sxx * szz - sxz^2 > 0`.
/// Zero miss is allowed and returns zero; a singular covariance is rejected.
/// Do not read the result as a distance in metres or as the squared Mahalanobis distance.
///
/// # Errors
///
/// Nonfinite `xm`, `zm` or `sxz`, or nonfinite/nonpositive `sxx` or `szz`,
/// give [`Error::InvalidInput`] named for that field; a determinant that is not
/// positive gives `"sxz"`. [`Error::NoValue`] means the computed distance is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::Encounter;
/// use ricemath_conjunction::mahalanobis_2d;
/// let e = Encounter { xm: 3.0_f64, zm: 4.0, sxx: 1.0, sxz: 0.0, szz: 1.0 };
/// assert_eq!(mahalanobis_2d(e).unwrap(), 5.0);
/// ```
///
/// # How it fits
///
/// Call it on the `Encounter` that [`crate::encounter_plane`] gives. It measures the miss in
/// sigmas; [`crate::closest_approach`] measures it in length units. [`crate::pc_chan`] and
/// [`crate::pc_small_radius`] use this distance inside. See [Mahalanobis
/// distance](https://en.wikipedia.org/wiki/Mahalanobis_distance).
///
/// # See also
///
/// - [`crate::principal_2d`]: covariance eigenvalues and orientation.
/// - [`crate::pc_small_radius`]: converts density at the miss point into a Pc approximation.
/// - [`crate::closest_approach`]: geometric miss distance from states.
pub fn mahalanobis_2d<T: Float>(e: Encounter<T>) -> Result<T, Error> {
    check_encounter(&e)?;
    value(mahalanobis(&e))
}

/// Gives a fast estimate of the chance of a hit when the hard body is small compared to the
/// uncertainty. Use it for a quick check of many conjunctions.
///
/// The probability of collision for a hard-body radius `r` that is small against the standard
/// deviations: `pi r^2` times the density of the miss Gaussian at the centre of the disk.
///
/// # Usage
///
/// Use this density-times-area approximation when `r` is small against the standard
/// deviations; use [`crate::pc_foster`] to integrate the disk for general radii.
/// `e.xm`, `e.zm` and `r` use one length unit `L`; covariance entries use `L^2`.
/// All fields must be finite, variances positive, `sxx * szz - sxz^2 > 0`, and `r > 0`.
/// Zero miss is allowed. Do not supply standard deviations as variances.
/// This approximation can exceed 1 when `r` is not small; it is not clamped.
///
/// # Errors
///
/// Nonfinite `xm`, `zm` or `sxz`, or nonfinite/nonpositive `sxx` or `szz`,
/// give [`Error::InvalidInput`] named for that field; a determinant that is not
/// positive gives `"sxz"`. A nonfinite or nonpositive radius gives `"r"`.
/// [`Error::NoValue`] means the computed probability is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::Encounter;
/// use ricemath_conjunction::pc_small_radius;
/// let e = Encounter { xm: 0.0_f64, zm: 0.0, sxx: 1.0, sxz: 0.0, szz: 1.0 };
/// assert_eq!(pc_small_radius(e, 0.1).unwrap(), 0.1 * 0.1 / 2.0);
/// ```
///
/// # How it fits
///
/// Call it on the `Encounter` of [`crate::encounter_plane`]. It is the cheap end of the probability
/// functions. Use [`crate::pc_foster`] when the radius is not small, and
/// [`crate::pc_max_small_radius`] to find the worst case over the size of the uncertainty. The
/// estimate is the area of the disk times the value of the [probability
/// density](https://en.wikipedia.org/wiki/Probability_density_function) at the centre of the disk.
///
/// # See also
///
/// - [`crate::pc_foster`]: disk integration for general radii.
/// - [`crate::pc_max_small_radius`]: maximum of this approximation over covariance scales.
/// - [`crate::pc_chan`]: converged equal-area isotropic series.
pub fn pc_small_radius<T: Float>(e: Encounter<T>, r: T) -> Result<T, Error> {
    check_encounter(&e)?;
    check_positive("r", r)?;
    let d = mahalanobis(&e);
    let det = e.sxx * e.szz - e.sxz * e.sxz;
    value(r * r / (T::TWO * det.sqrt()) * (-(d * d) * T::HALF).exp())
}

#[cfg(test)]
mod tests {
    use super::{mahalanobis_2d, pc_small_radius, principal_2d};
    use crate::error::Error;
    use crate::types::Encounter;

    #[test]
    fn principal_rules() {
        let p = principal_2d(1.0_f64, 0.0, 2.0).unwrap();
        assert_eq!(p.angle.to_bits(), core::f64::consts::FRAC_PI_2.to_bits());
        let p = principal_2d(0.0_f32, 0.0, 0.0).unwrap();
        assert_eq!(
            [p.var_major, p.var_minor, p.angle].map(f32::to_bits),
            [0; 3]
        );
        assert!(matches!(
            principal_2d(1.0_f64, 2.0, 1.0),
            Err(Error::InvalidInput { name: "sxy", .. })
        ));
        assert!(matches!(
            principal_2d(-1.0_f64, 0.0, 1.0),
            Err(Error::InvalidInput { name: "sxx", .. })
        ));
    }

    #[test]
    fn encounter_functions_check_their_inputs() {
        let e = Encounter {
            xm: 1.0_f64,
            zm: 0.0,
            sxx: 1.0,
            sxz: 1.0,
            szz: 1.0,
        };
        assert!(matches!(
            mahalanobis_2d(e),
            Err(Error::InvalidInput { name: "sxz", .. })
        ));
        let e = Encounter { sxz: 0.0, ..e };
        assert!(matches!(
            pc_small_radius(e, 0.0),
            Err(Error::InvalidInput { name: "r", .. })
        ));
    }
}
