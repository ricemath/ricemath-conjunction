//! The probability of collision by the Chan series: the probability of the equal-area
//! isotropic model, a series of Poisson weights and regularized incomplete gamma functions.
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

use crate::error::{Error, check_encounter, check_positive, value};
use crate::float::Float;
use crate::gauss2::mahalanobis;
use crate::types::Encounter;
use crate::uncertain::{self, Measured, Propagated, Uncertain, UncertainError, UncertainFloat};

/// Gives the chance of a hit with a series, for a round uncertainty that has the same area as the
/// real one. Use it as a second answer to compare with [`crate::pc_foster`], or when the
/// uncertainty is nearly round.
///
/// The collision probability of the equal-area isotropic model, summed to convergence.
///
/// # Usage
///
/// Use this for the converged Chan equal-area isotropic model; use [`crate::pc_foster`]
/// for integration over the disk with the original anisotropic covariance.
/// `e.xm`, `e.zm` and the hard-body radius `r` use one length unit `L`; covariance uses `L^2`.
/// All fields must be finite, variances positive, `sxx * szz - sxz^2 > 0`, and `r > 0`.
/// The result is dimensionless. Zero miss is allowed; zero radius is rejected.
/// Do not pass standard deviations as variances or confuse this model with the exact disk integral.
///
/// # Errors
///
/// Nonfinite `xm`, `zm` or `sxz`, or nonfinite/nonpositive `sxx` or `szz`,
/// give [`Error::InvalidInput`] named for that field; a determinant that is not
/// positive gives `"sxz"`. A nonfinite or nonpositive radius gives `"r"`.
/// [`Error::NoValue`] means a nonfinite computed value. [`Error::NoConvergence`]
/// means the gamma series exceeded 100000 terms or the Poisson mixture exceeded
/// `2^20` terms without meeting its stop rule.
///
/// # Examples
///
/// At zero miss and unit covariance, the result is `1 - exp(-r^2 / 2)`.
///
/// ```
/// use ricemath_conjunction::{Encounter, pc_chan};
/// let e = Encounter { xm: 0.0_f64, zm: 0.0, sxx: 1.0, sxz: 0.0, szz: 1.0 };
/// let p = pc_chan(e, 1.0).unwrap();
/// assert!((p - (-libm::expm1(-0.5))).abs() <= 128.0 * f64::EPSILON * p);
/// ```
///
/// # How it fits
///
/// Call it on the `Encounter` of [`crate::encounter_plane`]. It replaces the real uncertainty by a
/// round one of equal area, so it is not the exact disk integral of [`crate::pc_foster`]. The
/// series has [Poisson](https://en.wikipedia.org/wiki/Poisson_distribution) weights and [incomplete
/// gamma functions](https://en.wikipedia.org/wiki/Incomplete_gamma_function).
///
/// # See also
///
/// - [`crate::pc_foster`]: disk integration retaining covariance anisotropy.
/// - [`crate::pc_small_radius`]: cheaper small-radius approximation.
/// - [`crate::pc_equal_area_square`]: product of normal masses over an equal-area square.
///
/// # References
///
/// Method: `docs/methods/chan.md#pc_chan`.
/// Source chan2008 (algorithm): Chan, F. K.. (2008). Spacecraft Collision Probability. Locator: missing. Read: no text of this work was read.
pub fn pc_chan<T: Float>(e: Encounter<T>, r: T) -> Result<T, Error> {
    check_encounter(&e)?;
    check_positive("r", r)?;
    let det = e.sxx * e.szz - e.sxz * e.sxz;
    let y = value(r * r / (T::TWO * det.sqrt()))?;
    let d = mahalanobis(&e);
    let x = value(d * d / T::TWO)?;
    if x == T::ZERO {
        return value(-(-y).exp_m1());
    }
    let log_x = x.ln();
    let log_y = y.ln();
    let mut sum = T::ZERO;
    let mut upper = T::ZERO;
    let mut m = T::ZERO;
    for _ in 0..1_048_576 {
        let shape = m + T::ONE;
        let gamma = if y < m + T::TWO {
            lower_gamma(shape, y, log_y)?
        } else {
            upper = upper + (-y + m * log_y - shape.ln_gamma()).exp();
            T::ONE - upper
        };
        let weight = (-x + m * log_x - shape.ln_gamma()).exp();
        let term = weight * gamma;
        sum = sum + term;
        if shape >= T::TWO * x && term <= T::EPSILON * sum / T::TWO {
            return Ok(value(sum)?.min(T::ONE));
        }
        m = shape;
    }
    Err(Error::NoConvergence {
        reason: "the Chan Poisson mixture",
    })
}

/// The lower gamma series for shape `m + 1`, used when `y < m + 2`.
fn lower_gamma<T: Float>(shape: T, y: T, log_y: T) -> Result<T, Error> {
    let mut term = T::ONE;
    let mut sum = T::ONE;
    let mut denominator = shape;
    for _ in 0..100_000 {
        denominator = denominator + T::ONE;
        term = term * y / denominator;
        sum = sum + term;
        if term <= T::EPSILON * sum {
            let factor = (-y + shape * log_y - (shape + T::ONE).ln_gamma()).exp();
            return value(factor * sum);
        }
    }
    Err(Error::NoConvergence {
        reason: "the Chan lower incomplete gamma series",
    })
}

/// Sum of `exp(-x-y) * x^m y^(m+k) / (m! (m+k)!)` for `k` of 0 or 1, in f64.
fn bessel_weight(x: f64, y: f64, k: u32) -> Option<f64> {
    let lead = if k == 0 { 0.0 } else { libm::log(y) };
    if x == 0.0 {
        return Some(libm::exp(-y + lead));
    }
    let log_xy = libm::log(x * y);
    let mut log_term = -x - y + lead;
    let mut sum = 0.0_f64;
    let mut m = 0.0_f64;
    for _ in 0..1_048_576 {
        let term = libm::exp(log_term);
        sum += term;
        if m * m > x * y && term <= f64::EPSILON * sum * 0.25 {
            return Some(sum);
        }
        log_term += log_xy - libm::log(m + 1.0) - libm::log(m + 1.0 + f64::from(k));
        m += 1.0;
    }
    None
}

fn chan_uncertain<T: UncertainFloat>(
    values: [T; 6],
    deviations: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let u = uncertain::inputs(deviations, ["xm", "zm", "sxx", "sxz", "szz", "r"])?;
    let lower = uncertain::factor(correlation)?;
    let [xm, zm, sxx, sxz, szz, r] = values;
    let nominal = pc_chan(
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
    let gx: [f64; 6] = core::array::from_fn(|i| {
        0.5 * (dq.get(i).copied().unwrap_or(0.0)
            - q / det * det_slope.get(i).copied().unwrap_or(0.0))
            / det
    });
    let mut gy: [f64; 6] =
        core::array::from_fn(|i| -y * det_slope.get(i).copied().unwrap_or(0.0) / (2.0 * det));
    if let Some(last) = gy.get_mut(5) {
        *last = r / libm::sqrt(det);
    }
    let (Some(fy), Some(fx)) = (bessel_weight(x, y, 0), bessel_weight(x, y, 1)) else {
        return Err(uncertain::unavailable(
            "the Chan derivative series did not converge",
        ));
    };
    let gradient: [f64; 6] = core::array::from_fn(|i| {
        fy * gy.get(i).copied().unwrap_or(0.0) - fx * gx.get(i).copied().unwrap_or(0.0)
    });
    let miss_u = libm::hypot(u[0], u[1]);
    let warning = if miss_u > 0.0 && libm::hypot(xm, zm) <= 2.0 * miss_u {
        Some(uncertain::warning("xm"))
    } else {
        None
    };
    uncertain::finish(nominal, gradient, u, &lower, warning)
}

/// Return the nominal Chan probability and the input uncertainty of [`pc_chan`].
/// # Usage
/// Arguments are the encounter fields `xm zm sxx sxz szz` and the radius `r`, in the order of
/// the plain call. Derivatives are exact Poisson-gamma series sums, calculated in f64.
/// A warning means that the miss distance is within two standard deviations of 0.
/// # Errors
/// Returns the plain error, an invalid standard deviation, or unavailable when no finite
/// derivative exists.
/// # Examples
/// ```
/// use ricemath_conjunction::{chan::pc_chan_u, uncertain::Measured};
/// let m = |v: f64| Measured::exact(v);
/// let result = pc_chan_u(m(1.0), m(0.5), m(4.0), m(0.5), m(2.0), m(0.1)).unwrap();
/// assert_eq!(result.std_dev, 0.0);
/// ```
/// # See also
/// [`pc_chan`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `pc_chan`; see its entry.
pub fn pc_chan_u<T: UncertainFloat>(
    xm: Measured<T>,
    zm: Measured<T>,
    sxx: Measured<T>,
    sxz: Measured<T>,
    szz: Measured<T>,
    r: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [xm, zm, sxx, sxz, szz, r];
    chan_uncertain(all.map(Measured::value), all.map(Measured::std_dev), None).map(|p| p.output)
}

/// Return the full gradient and correlated uncertainty of [`pc_chan`].
/// # Usage
/// Input order is `xm zm sxx sxz szz r`. The gradient holds all six partial derivatives.
/// # Errors
/// As [`pc_chan_u`], and a correlation matrix that is not valid.
/// # Examples
/// ```
/// use ricemath_conjunction::chan::pc_chan_propagate;
/// let v = [1.0_f64, 0.5, 4.0, 0.5, 2.0, 0.1];
/// let result = pc_chan_propagate(v, [0.0; 6], None).unwrap();
/// assert_eq!(result.output.std_dev, 0.0);
/// ```
/// # See also
/// [`pc_chan`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `pc_chan`; see its entry.
pub fn pc_chan_propagate<T: UncertainFloat>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    chan_uncertain(values, std_dev, correlation)
}

#[cfg(test)]
mod tests {
    use super::lower_gamma;
    use crate::float::Float;

    /// Given adjacent integer gamma shapes, when their masses are compared,
    /// then the gamma recurrence adds exactly the independently formed Poisson mass.
    #[test]
    fn lower_gamma_integer_shape_recurrence() {
        let y = 63.9375_f64;
        // P(a, y) - P(a + 1, y) = Pr(Poisson(y) = a).
        // Form the Poisson mass by products, independently of the logarithmic gamma series.
        let mut poisson = Float::exp(-y);
        for k in 1..=132_u16 {
            poisson = poisson * y / f64::from(k);
        }
        let next = lower_gamma(133.0, y, Float::ln(y)).unwrap();
        let current = lower_gamma(132.0, y, Float::ln(y)).unwrap();
        assert_eq!(current.to_bits(), (next + poisson).to_bits());
    }
}
