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

/// Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-
/// body disk. Use it when you need a cheap answer with a simple form.
///
/// The probability that the miss point lies in the square of side `r sqrt(pi)` (the area of the
/// disk of radius `r`) centred on the origin and aligned with the principal axes.
///
/// # Usage
///
/// Use this as a cheap equal-area square estimate of disk Pc; use [`crate::pc_foster`]
/// for integration over the disk itself.
/// `e.xm`, `e.zm` and the disk radius `r` use one length unit `L`; covariance uses `L^2`.
/// All fields must be finite, variances positive, `sxx * szz - sxz^2 > 0`, and `r > 0`.
/// The square has side `r * sqrt(pi)` and follows the covariance principal axes.
/// Do not pass the square side as `r` or interpret the estimate as an exact disk probability.
///
/// # Errors
///
/// Nonfinite `xm`, `zm` or `sxz`, or nonfinite/nonpositive `sxx` or `szz`,
/// give [`Error::InvalidInput`] named for that field; a determinant that is not
/// positive gives `"sxz"`. A nonfinite or nonpositive radius gives `"r"`.
/// Nonfinite standardized centres or half widths give `"centre"` or `"half"`
/// via [`crate::normal_centred`]. [`Error::NoValue`] means a zero minor standard
/// deviation or a nonfinite intermediate or result.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::Encounter;
/// use ricemath_conjunction::pc_equal_area_square;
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
///
/// # How it fits
///
/// Call it on the `Encounter` of [`crate::encounter_plane`]. It is cheaper than
/// [`crate::pc_foster`] and not exact for the disk. Each side of the square uses
/// [`crate::normal_centred`]. The square follows the axes from [`crate::principal_2d`].
///
/// # See also
///
/// - [`crate::pc_foster`]: numerical integration over the disk.
/// - [`crate::pc_chan`]: equal-area isotropic model instead of a square.
/// - [`crate::normal_centred`]: normal mass used for each square side.
///
/// # References
///
/// Method: `docs/methods/square.md#pc_equal_area_square`.
/// No outside source is named for this method.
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

use crate::uncertain::{self, Measured, Propagated, Uncertain, UncertainError, UncertainFloat};

/// Names of the six inputs of [`pc_equal_area_square`], in the order of the plain call.
const SQUARE_INPUTS: [&str; 6] = ["xm", "zm", "sxx", "sxz", "szz", "r"];

/// Standard normal density.
fn normal_density(x: f64) -> f64 {
    libm::exp(-0.5 * x * x) / libm::sqrt(2.0 * core::f64::consts::PI)
}

/// Standard normal distribution function.
fn normal_cdf(x: f64) -> f64 {
    libm::erfc(-x / libm::sqrt(2.0)) / 2.0
}

/// Change of the mass of one side of the square, for a change `dp` of its centre, `dlambda` of
/// its variance and `da` of its half side. `p`, `s` and `a` are the centre, standard deviation
/// and half side at the nominal point.
fn side_slope(p: f64, s: f64, a: f64, dp: f64, dlambda: f64, da: f64) -> f64 {
    let ds = dlambda / (2.0 * s);
    let upper = (a - p) / s;
    let lower = (-a - p) / s;
    let d_upper = (da - dp) / s - (a - p) * ds / (s * s);
    let d_lower = (-da - dp) / s - (-a - p) * ds / (s * s);
    normal_density(upper) * d_upper - normal_density(lower) * d_lower
}

/// Exact partial derivatives of the square probability, in the order `xm zm sxx sxz szz r`.
///
/// The principal axes are the eigenvectors `v1 = (c, s)` (larger variance) and `v2 = (-s, c)`
/// of the covariance. With `q = v2' dS v1` and the gap `delta`, `dv1 = q/delta v2` and
/// `dv2 = -q/delta v1`. Entries are non-finite where `delta` is zero. The probability is
/// symmetric in its two axes, so the labelling of the axes does not change it.
fn square_slopes(v: [f64; 6]) -> [f64; 6] {
    let [xm, zm, sxx, sxz, szz, r] = v;
    let delta = libm::hypot(sxx - szz, 2.0 * sxz);
    let theta = 0.5 * libm::atan2(2.0 * sxz, sxx - szz);
    let (c, s) = (libm::cos(theta), libm::sin(theta));
    let mean = sxx.midpoint(szz);
    let lambda = [mean + delta / 2.0, mean - delta / 2.0];
    let [p1, p2] = [c * xm + s * zm, -s * xm + c * zm];
    let a = r * libm::sqrt(core::f64::consts::PI) / 2.0;
    let [sd1, sd2] = lambda.map(|l| libm::sqrt(l.max(0.0)));
    let mass = |p: f64, sd: f64| -> f64 {
        let upper = (a - p) / sd;
        let lower = (-a - p) / sd;
        normal_cdf(upper) - normal_cdf(lower)
    };
    let (m1, m2) = (mass(p1, sd1), mass(p2, sd2));
    // Per input: (dp1, dp2, dlambda1, dlambda2, da). Covariance entries: q = v2' dS v1.
    let cov = |q: f64, dl1: f64, dl2: f64| -> (f64, f64, f64, f64) {
        (q / delta * p2, -q / delta * p1, dl1, dl2)
    };
    let ext = |t: (f64, f64, f64, f64)| (t.0, t.1, t.2, t.3, 0.0);
    let da_r = libm::sqrt(core::f64::consts::PI) / 2.0;
    let inputs = [
        (c, -s, 0.0, 0.0, 0.0),
        (s, c, 0.0, 0.0, 0.0),
        ext(cov(-c * s, c * c, s * s)),
        ext(cov(c * c - s * s, 2.0 * c * s, -2.0 * c * s)),
        ext(cov(c * s, s * s, c * c)),
        (0.0, 0.0, 0.0, 0.0, da_r),
    ];
    let mut out = [0.0; 6];
    for (slot, (dp1, dp2, dl1, dl2, da)) in out.iter_mut().zip(inputs) {
        let d1 = side_slope(p1, sd1, a, dp1, dl1, da);
        let d2 = side_slope(p2, sd2, a, dp2, dl2, da);
        *slot = m2 * d1 + m1 * d2;
    }
    out
}

/// Shared body of the uncertain forms. `full` asks for the whole gradient (`_propagate`).
fn square_uncertain<T: UncertainFloat>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
    full: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let u = uncertain::inputs(std_dev, SQUARE_INPUTS)?;
    let lower = uncertain::factor(correlation)?;
    let nominal = pc_equal_area_square(
        Encounter {
            xm: values[0],
            zm: values[1],
            sxx: values[2],
            sxz: values[3],
            szz: values[4],
        },
        values[5],
    )?;
    let v = values.map(Float::to_f64);
    let [_, _, v_sxx, v_cross, v_szz, v_r] = v;
    let [_, _, sd_sxx, sd_cross, sd_szz, sd_r] = u;
    let cov_sd = sd_sxx + sd_szz + 2.0 * sd_cross;
    let delta = libm::hypot(v_sxx - v_szz, 2.0 * v_cross);
    if (full || cov_sd > 0.0) && delta <= 2.0 * cov_sd {
        return Err(uncertain::unavailable(
            "the principal axes are equal within 2 standard deviations, so the slope depends on the direction",
        ));
    }
    let mut gradient = square_slopes(v);
    if !full {
        for (g, sigma) in gradient.iter_mut().zip(u) {
            if sigma <= 0.0 {
                *g = 0.0;
            }
        }
    }
    let warning = [
        (sd_r, v_r, "r"),
        (sd_sxx, v_sxx, "sxx"),
        (sd_szz, v_szz, "szz"),
    ]
    .into_iter()
    .find(|&(sd, val, _)| sd > 0.0 && val - 2.0 * sd <= 0.0)
    .map(|(_, _, name)| uncertain::warning(name));
    uncertain::finish(nominal, gradient, u, &lower, warning)
}

/// Return the nominal equal-area square probability and its uncertainty.
///
/// # Usage
///
/// Arguments are the encounter fields `xm zm sxx sxz szz` and the radius `r`, each as a
/// [`Measured`], in the order of the plain call. The value has the bits of
/// [`pc_equal_area_square`]. Derivatives are exact, not finite differences.
///
/// A warning `near_limit` names `r`, `sxx` or `szz` when two standard deviations reach its
/// limit. The result is unavailable when the principal axes are equal within two standard
/// deviations of the nominal point (sxx = szz and sxz = 0), because the slope then depends on
/// the direction.
///
/// # Errors
///
/// The plain errors, a negative, infinite or NaN standard deviation, and unavailable as above.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::uncertain::Measured;
/// use ricemath_conjunction::square::pc_equal_area_square_u;
/// let m = Measured::exact;
/// let result = pc_equal_area_square_u(m(0.0_f64), m(0.0), m(1.0e-4), m(0.0), m(2.0e-4), m(0.01))
///     .unwrap();
/// assert_eq!(result.std_dev, 0.0);
/// ```
///
/// # See also
///
/// [`pc_equal_area_square`], [`pc_equal_area_square_propagate`], [`Measured`].
///
/// # References
///
/// Same method as `pc_equal_area_square`; see its entry.
pub fn pc_equal_area_square_u<T: UncertainFloat>(
    xm: Measured<T>,
    zm: Measured<T>,
    sxx: Measured<T>,
    sxz: Measured<T>,
    szz: Measured<T>,
    r: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [xm, zm, sxx, sxz, szz, r];
    square_uncertain(
        all.map(|m| m.value()),
        all.map(|m| m.std_dev()),
        None,
        false,
    )
    .map(|p| p.output)
}

/// Return the full gradient and correlated uncertainty of [`pc_equal_area_square`].
///
/// # Usage
///
/// Input order is `xm zm sxx sxz szz r`. The gradient holds all six partial derivatives,
/// also those of exact inputs. The correlation matrix is optional and must be symmetric,
/// have diagonal 1 and be positive semidefinite.
///
/// # Errors
///
/// As [`pc_equal_area_square_u`], and a correlation matrix that is not valid.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::square::pc_equal_area_square_propagate;
/// let v = [0.0_f64, 0.0, 1.0e-4, 0.0, 2.0e-4, 0.01];
/// let result = pc_equal_area_square_propagate(v, [0.0; 6], None).unwrap();
/// assert_eq!(result.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// [`pc_equal_area_square_u`], [`crate::uncertain::Propagated`].
///
/// # References
///
/// Same method as `pc_equal_area_square`; see its entry.
pub fn pc_equal_area_square_propagate<T: UncertainFloat>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    square_uncertain(values, std_dev, correlation, true)
}

#[rustfmt::skip]
#[path = "generated/square.rs"]
mod forms;
pub use forms::*;
