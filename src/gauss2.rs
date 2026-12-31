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
use crate::uncertain::{
    self, Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, UncertainFloat,
};

/// Error in a rounded product, using a split that fits the bounded normalized inputs.
fn product_error<T: Float>(a: T, b: T, product: T) -> T {
    let mut splitter = T::ONE;
    for _ in 0..=(T::MANTISSA_DIGITS / 2) {
        splitter = splitter * T::TWO;
    }
    splitter = splitter + T::ONE;
    let split_a = splitter * a;
    let high_a = split_a - (split_a - a);
    let low_a = a - high_a;
    let split_b = splitter * b;
    let high_b = split_b - (split_b - b);
    let low_b = b - high_b;
    ((high_a * high_b - product) + high_a * low_b + low_a * high_b) + low_a * low_b
}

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
///
/// # References
///
/// Method: `docs/methods/gauss2.md#principal_2d`.
/// No outside source is named for this method.
pub fn principal_2d<T: Float>(sxx: T, sxy: T, syy: T) -> Result<Principal2<T>, Error> {
    check_non_negative("sxx", sxx)?;
    check_finite("sxy", sxy)?;
    check_non_negative("syy", syy)?;
    let scale = sxx.max(syy).max(sxy.abs());
    let (xx, xy, yy) = if scale > T::ZERO {
        (sxx / scale, sxy / scale, syy / scale)
    } else {
        (T::ZERO, T::ZERO, T::ZERO)
    };
    if scale > T::ZERO && xy * xy > xx * yy {
        return Err(invalid("sxy", "the matrix must be positive semidefinite"));
    }
    let h = sxx * T::HALF - syy * T::HALF;
    let var_major = if T::MANTISSA_DIGITS == 24 {
        let normalized_h = xx * T::HALF - yy * T::HALF;
        let normalized_major = xx * T::HALF + yy * T::HALF + normalized_h.hypot(xy);
        if normalized_major > T::MAX / scale {
            return Err(Error::NoValue {
                reason: "the result is not a finite value",
            });
        }
        value(normalized_major * scale)?
    } else {
        value(sxx * T::HALF + syy * T::HALF + h.hypot(sxy))?
    };
    let var_minor = if var_major == T::ZERO {
        T::ZERO
    } else if T::MANTISSA_DIGITS == 24 {
        let x_product_overflows = sxx > T::ZERO && syy > T::MAX / sxx;
        let cross_product_overflows = sxy.abs() > T::ZERO && sxy.abs() > T::MAX / sxy.abs();
        if !x_product_overflows && !cross_product_overflows {
            ((sxx * syy - sxy * sxy) / var_major).max(T::ZERO)
        } else {
            let x_variance = sxx.to_f64();
            let cross_covariance = sxy.to_f64();
            let y_variance = syy.to_f64();
            let half = 0.5_f64;
            let major64 = x_variance * half
                + y_variance * half
                + libm::hypot(x_variance * half - y_variance * half, cross_covariance);
            let minor64 = (x_variance * y_variance - cross_covariance * cross_covariance) / major64;
            crate::float::from_f64(minor64)
        }
    } else if (sxx - syy).abs() <= scale * T::EPSILON * T::from(4) {
        ((sxx * T::HALF - sxy.abs() * T::HALF) + (syy * T::HALF - sxy.abs() * T::HALF)).max(T::ZERO)
    } else {
        let root_max = T::MAX.sqrt();
        if sxx <= root_max && syy <= root_max && sxy.abs() <= root_max {
            let first_product = sxx * syy;
            let second_product = sxy * sxy;
            let determinant =
                first_product - second_product - product_error(sxx, syy, first_product)
                    + product_error(sxy, sxy, second_product);
            (determinant / var_major).max(T::ZERO)
        } else {
            let first_product = xx * yy;
            let second_product = xy * xy;
            let determinant = first_product - second_product - product_error(xx, yy, first_product)
                + product_error(xy, xy, second_product);
            ((determinant / (var_major / scale)) * scale).max(T::ZERO)
        }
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
///
/// # References
///
/// Method: `docs/methods/gauss2.md#mahalanobis_2d`.
/// No outside source is named for this method.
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
///
/// # References
///
/// Method: `docs/methods/gauss2.md#pc_small_radius`.
/// No outside source is named for this method.
pub fn pc_small_radius<T: Float>(e: Encounter<T>, r: T) -> Result<T, Error> {
    check_encounter(&e)?;
    check_positive("r", r)?;
    let d = mahalanobis(&e);
    let det = e.sxx * e.szz - e.sxz * e.sxz;
    value(r * r / (T::TWO * det.sqrt()) * (-(d * d) * T::HALF).exp())
}

/// First input whose nominal value minus two standard deviations reaches 0 (an input limit).
fn near_zero(
    values: [f64; 6],
    u: [f64; 6],
    names: [&'static str; 6],
    from: usize,
) -> Option<uncertain::Warning> {
    for i in from..6 {
        if let (Some(&v), Some(&s), Some(&n)) = (values.get(i), u.get(i), names.get(i)) {
            if s > 0.0 && v - 2.0 * s <= 0.0 {
                return Some(uncertain::warning(n));
            }
        }
    }
    None
}

fn small_radius_uncertain<T: UncertainFloat>(
    values: [T; 6],
    deviations: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let names = ["xm", "zm", "sxx", "sxz", "szz", "r"];
    let u = uncertain::inputs(deviations, names)?;
    let lower = uncertain::factor(correlation)?;
    let [xm, zm, sxx, sxz, szz, r] = values;
    let nominal = pc_small_radius(
        Encounter {
            xm,
            zm,
            sxx,
            sxz,
            szz,
        },
        r,
    )?;
    let [xm, zm, sxx, sxz, szz, r] = values.map(Float::to_f64);
    let det = sxx * szz - sxz * sxz;
    let q = xm * xm * szz - 2.0 * xm * zm * sxz + zm * zm * sxx;
    let x = 0.5 * q / det;
    let y = r * r / (2.0 * libm::sqrt(det));
    let det_slope = [0.0, 0.0, szz, -2.0 * sxz, sxx, 0.0];
    let dq = [
        2.0 * (xm * szz - zm * sxz),
        2.0 * (zm * sxx - xm * sxz),
        zm * zm,
        -2.0 * xm * zm,
        xm * xm,
        0.0,
    ];
    let weight = libm::exp(-x);
    let gradient: [f64; 6] = core::array::from_fn(|i| {
        let ds = det_slope.get(i).copied().unwrap_or(0.0);
        let gx = 0.5 * (dq.get(i).copied().unwrap_or(0.0) - q / det * ds) / det;
        let gy = if i == 5 {
            r / libm::sqrt(det)
        } else {
            -y * ds / (2.0 * det)
        };
        weight * (gy - y * gx)
    });
    let warning = near_zero(values.map(Float::to_f64), u, names, 5);
    uncertain::finish(nominal, gradient, u, &lower, warning)
}

/// Return the small-radius probability and its uncertainty, from measured inputs.
/// # Usage
/// Arguments are the encounter fields `xm zm sxx sxz szz` and the radius `r`, in the order of
/// the plain call [`pc_small_radius`] (the encounter fields come one by one). Derivatives are
/// exact. A warning means that `r` is within two standard deviations of 0.
/// # Errors
/// Returns the plain error, an invalid standard deviation, or unavailable.
/// # Examples
/// ```
/// use ricemath_conjunction::{gauss2::pc_small_radius_u, uncertain::Measured};
/// let m = |v: f64| Measured::exact(v);
/// let p = pc_small_radius_u(m(0.0), m(0.0), m(1.0), m(0.0), m(1.0), m(0.1)).unwrap();
/// assert_eq!(p.std_dev, 0.0);
/// ```
/// # See also
/// [`pc_small_radius`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `pc_small_radius`; see its entry.
pub fn pc_small_radius_u<T: UncertainFloat>(
    xm: Measured<T>,
    zm: Measured<T>,
    sxx: Measured<T>,
    sxz: Measured<T>,
    szz: Measured<T>,
    r: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [xm, zm, sxx, sxz, szz, r];
    small_radius_uncertain(all.map(|m| m.value()), all.map(|m| m.std_dev()), None).map(|p| p.output)
}

/// Return the full gradient and correlated uncertainty of [`pc_small_radius`].
/// # Usage
/// Input order is `xm zm sxx sxz szz r`. The gradient holds all six partial derivatives.
/// # Errors
/// As [`pc_small_radius_u`], and a correlation matrix that is not valid.
/// # Examples
/// ```
/// use ricemath_conjunction::gauss2::pc_small_radius_propagate;
/// let v = [0.0_f64, 0.0, 1.0, 0.0, 1.0, 0.1];
/// let p = pc_small_radius_propagate(v, [0.0; 6], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
/// # See also
/// [`pc_small_radius`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `pc_small_radius`; see its entry.
pub fn pc_small_radius_propagate<T: UncertainFloat>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    small_radius_uncertain(values, std_dev, correlation)
}

/// The three outputs of [`principal_2d_u`]; each is available or has a reason.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Principal2Uncertain<T> {
    /// The larger eigenvalue.
    pub var_major: Field<T>,
    /// The smaller eigenvalue.
    pub var_minor: Field<T>,
    /// The angle of the major axis.
    pub angle: Field<T>,
}

/// The three outputs of [`principal_2d_propagate`], each with its gradient over `sxx sxy syy`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Principal2Propagated<T> {
    /// The larger eigenvalue.
    pub var_major: Result<Propagated<T, 3>, Unavailable>,
    /// The smaller eigenvalue.
    pub var_minor: Result<Propagated<T, 3>, Unavailable>,
    /// The angle of the major axis.
    pub angle: Result<Propagated<T, 3>, Unavailable>,
}

fn principal_uncertain<T: UncertainFloat>(
    values: [T; 3],
    deviations: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
    exact_ok: bool,
) -> Result<Principal2Propagated<T>, UncertainError> {
    let u = uncertain::inputs(deviations, ["sxx", "sxy", "syy"])?;
    let lower = uncertain::factor(correlation)?;
    let p = principal_2d(values[0], values[1], values[2])?;
    let [sxx, sxy, syy] = values.map(Float::to_f64);
    let h = 0.5 * sxx - 0.5 * syy;
    let s = libm::hypot(h, sxy);
    let uncertain_input = u.iter().any(|&x| x > 0.0);
    let u_h = f64::midpoint(u[0], u[2]);
    let near = uncertain_input && s <= 2.0 * libm::hypot(u_h, u[1]);
    let unavailable = |reason: &'static str| Err(Unavailable { reason });
    let warning = [("sxx", sxx), ("syy", syy)]
        .iter()
        .zip([u[0], u[2]])
        .find(|((_, v), sd)| *sd > 0.0 && *v - 2.0 * *sd <= 0.0)
        .map(|((n, _), _)| uncertain::warning(n))
        .or_else(|| {
            if near {
                Some(uncertain::warning("sxy"))
            } else {
                None
            }
        });
    let slope_missing = s == 0.0 && (uncertain_input || !exact_ok);
    let run = |value: T, g: [f64; 3], w: Option<uncertain::Warning>| {
        uncertain::finish(value, g, u, &lower, w)
            .or_else(|_| unavailable("an input has no finite derivative"))
    };
    if slope_missing {
        let reason = "no single slope where sxx = syy and sxy = 0";
        return Ok(Principal2Propagated {
            var_major: unavailable(reason),
            var_minor: unavailable(reason),
            angle: unavailable(reason),
        });
    }
    let (ghh, gsy) = if s > 0.0 {
        (h / s, sxy / s)
    } else {
        (0.0, 0.0)
    };
    let major = [0.5 + 0.5 * ghh, gsy, 0.5 - 0.5 * ghh];
    let minor = [0.5 - 0.5 * ghh, -gsy, 0.5 + 0.5 * ghh];
    let angle = if s > 0.0 {
        let s2 = s * s;
        [-0.25 * sxy / s2, 0.5 * h / s2, 0.25 * sxy / s2]
    } else {
        [0.0; 3]
    };
    Ok(Principal2Propagated {
        var_major: run(p.var_major, major, warning),
        var_minor: run(p.var_minor, minor, warning),
        angle: if near && uncertain_input {
            unavailable("the angle jumps where sxx = syy and sxy = 0")
        } else {
            run(p.angle, angle, warning)
        },
    })
}

/// Return the eigenvalues and angle of [`principal_2d`] with their uncertainties.
/// # Usage
/// Arguments are `sxx sxy syy`. The angle is unavailable within two standard deviations of the
/// point `sxx = syy`, `sxy = 0`, where it jumps; all outputs are unavailable at that point.
/// A warning means an input is within two standard deviations of its limit or of that point.
/// # Errors
/// Returns the plain error or an invalid standard deviation.
/// # Examples
/// ```
/// use ricemath_conjunction::{gauss2::principal_2d_u, uncertain::Measured};
/// let m = |v: f64| Measured::exact(v);
/// let p = principal_2d_u(m(2.0), m(0.0), m(1.0)).unwrap();
/// assert_eq!(p.var_major.unwrap().std_dev, 0.0);
/// ```
/// # See also
/// [`principal_2d`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `principal_2d`; see its entry.
pub fn principal_2d_u<T: UncertainFloat>(
    sxx: Measured<T>,
    sxy: Measured<T>,
    syy: Measured<T>,
) -> Result<Principal2Uncertain<T>, UncertainError> {
    let all = [sxx, sxy, syy];
    let r = principal_uncertain(all.map(|m| m.value()), all.map(|m| m.std_dev()), None, true)?;
    let f = |x: Result<Propagated<T, 3>, Unavailable>| x.map(|p| p.output);
    Ok(Principal2Uncertain {
        var_major: f(r.var_major),
        var_minor: f(r.var_minor),
        angle: f(r.angle),
    })
}

/// Return the full gradients and correlated uncertainty of [`principal_2d`].
/// # Usage
/// Input order is `sxx sxy syy`. Each gradient holds three partial derivatives. At the point
/// `sxx = syy`, `sxy = 0` all outputs are unavailable, also for exact inputs.
/// # Errors
/// As [`principal_2d_u`], and a correlation matrix that is not valid.
/// # Examples
/// ```
/// use ricemath_conjunction::gauss2::principal_2d_propagate;
/// let p = principal_2d_propagate([2.0_f64, 0.0, 1.0], [0.0; 3], None).unwrap();
/// assert_eq!(p.var_major.unwrap().output.std_dev, 0.0);
/// ```
/// # See also
/// [`principal_2d`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `principal_2d`; see its entry.
pub fn principal_2d_propagate<T: UncertainFloat>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Principal2Propagated<T>, UncertainError> {
    principal_uncertain(values, std_dev, correlation, false)
}

#[rustfmt::skip]
#[path = "generated/gauss2.rs"]
mod forms;
pub use forms::*;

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
    fn principal_covariance_validation_does_not_overflow_products() {
        let near_product_limit = principal_2d(1.8e19_f32, 1.8e19_f32, 1.8e19_f32).unwrap();
        assert!(near_product_limit.var_major.is_finite());
        let over_product_limit = principal_2d(2.0e19_f32, 2.0e19_f32, 2.0e19_f32).unwrap();
        assert!(over_product_limit.var_minor.is_finite());
        let over_limit = principal_2d(3.0e38_f32, 3.0e38_f32, 3.0e38_f32);
        assert!(matches!(over_limit, Err(Error::NoValue { .. })));
        let reported_limit = principal_2d(4.0e12_f32, 1.5e12_f32, 9.0e11_f32);
        assert!(matches!(reported_limit, Err(Error::NoValue { .. })));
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
