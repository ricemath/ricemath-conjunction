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
