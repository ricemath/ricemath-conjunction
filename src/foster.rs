//! The two-dimensional probability of collision by Foster's numerical integration: the
//! probability that the Gaussian miss point falls in the disk of the hard-body radius.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `pc_foster`
//! (variant `-`; arguments `xm zm sxx sxz szz r`).
//!
//! Inputs, checked first in this order: `crate::error::check_encounter(&e)`, then
//! `crate::error::check_positive("r", r)`.
//!
//! Method (design point C10 of `PLAN.md`):
//!
//! 1. Principal axes: `p = crate::gauss2::principal_2d(e.sxx, e.sxz, e.szz)?`,
//!    `s1 = sqrt(p.var_major)`, `s2 = sqrt(p.var_minor)` (`s2 == 0` gives `Error::NoValue`),
//!    `(c, s) = (cos p.angle, sin p.angle)`, `xp = e.xm c + e.zm s`, `zp = -e.xm s + e.zm c`.
//! 2. With `p = r sin t` and the half chord `h = r cos t`, the probability is
//!    `P = integral over t in [-pi/2, pi/2] of g(t)`, where
//!    `g(t) = h exp(-((p - xp) / s1)^2 / 2) / (s1 sqrt(2 pi)) * N(t)` and
//!    `N(t) = crate::normal::normal_centred(-zp / s2, h / s2)?` (the normal mass of the chord,
//!    by its centre and half width: no erf cancellation and no loss of a short width). `1 / sqrt(2
//!    pi) = FRAC_1_SQRT_2 FRAC_2_SQRT_PI / 2`.
//! 3. Break points of `[-pi/2, pi/2]`: for `j` in `[-8, -4, -2, -1, 0, 1, 2, 4, 8]`, the value
//!    `asin((xp + j s1) / r)` when the argument is in `(-1, 1)`, and `acos((|zp| + j s2) / r)`
//!    and its negative when that argument is in `(0, 1)`. Sort them with `-pi/2` and `pi/2` in a
//!    fixed array `[T; 40]`, and drop equal neighbours. No allocation.
//! 4. On each piece `[a, b]`: a composite 20-point Gauss-Legendre rule on `2^j` equal panels,
//!    `j = 0, 1, 2, ...`; stop when `|S_j - S_(j-1)| <= sqrt(EPSILON) S_j` (the error of `S_j`
//!    is then far smaller: one halving of the panels divides the error of the 20-point rule by
//!    about `2^40` on a smooth piece); at most `j = 10`, then `Error::NoConvergence`. `P` is
//!    the sum of the pieces in the order of `t`.
//! 5. The 10 positive nodes `x_i` and weights `w_i` of the 20-point rule are computed in the
//!    function (no table): Newton steps on `P_20(x)` (three-term recurrence
//!    `(n + 1) P_(n+1) = (2n + 1) x P_n - n P_(n-1)`) from `cos(pi (i - 1/4) / (20 + 1/2))`,
//!    `i = 1..10`, until the step is at most `2 EPSILON` (at most 100 steps);
//!    `w_i = 2 / ((1 - x_i^2) P_20'(x_i)^2)`, `P_20' = 20 (x P_20 - P_19) / (x^2 - 1)`.
//! 6. The result is `min(P, 1)` through `crate::error::value`.
//!
//! The break points put the peak of the density and the steep edge of the chord mass on piece
//! ends, so the rule converges also when `s1` or `s2` is much smaller than `r`. The tolerance
//! of the rows is `k = 256` times `eps` times the condition scale of the row.

use core::cmp::Ordering;

use crate::error::{Error, check_encounter, check_positive, no_value, value};
use crate::float::Float;
use crate::gauss2::principal_2d;
use crate::normal::normal_centred;
use crate::types::Encounter;

/// The polynomial `P_20` and its derivative, by the three-term recurrence.
fn legendre<T: Float>(x: T) -> (T, T) {
    let (mut previous, mut current) = (T::ONE, x);
    for n in 1_u16..20 {
        let next = (T::from(2 * n + 1) * x * current - T::from(n) * previous) / T::from(n + 1);
        (previous, current) = (current, next);
    }
    let derivative = T::from(20) * (x * current - previous) / (x * x - T::ONE);
    (current, derivative)
}

/// Compute the ten positive nodes and their weights without a stored table.
fn quadrature<T: Float>() -> Result<[(T, T); 10], Error> {
    let mut rule = [(T::ZERO, T::ZERO); 10];
    for (slot, i) in rule.iter_mut().zip(1_u16..=10) {
        let mut x = (T::PI * (T::from(i) - T::HALF * T::HALF) / (T::from(20) + T::HALF)).cos();
        let mut converged = false;
        for _ in 0..100 {
            let (polynomial, derivative) = legendre(x);
            let step = polynomial / derivative;
            x = x - step;
            if step.abs() <= T::TWO * T::EPSILON {
                converged = true;
                break;
            }
        }
        if !converged {
            return Err(Error::NoConvergence {
                reason: "Legendre node iteration",
            });
        }
        let (_, derivative) = legendre(x);
        *slot = (x, T::TWO / ((T::ONE - x * x) * derivative * derivative));
    }
    Ok(rule)
}

/// The integrand on the principal axes; `centre` is the standardized chord centre.
struct Disk<T> {
    radius: T,
    xp: T,
    zp: T,
    s1: T,
    s2: T,
    centre: T,
}

impl<T: Float> Disk<T> {
    fn integrand(&self, t: T) -> Result<T, Error> {
        let h = self.radius * t.cos();
        let d = (self.radius * t.sin() - self.xp) / self.s1;
        let chord = normal_centred(self.centre, h / self.s2)?;
        let density = (-(d * d) * T::HALF).exp() * T::FRAC_1_SQRT_2 * T::FRAC_2_SQRT_PI * T::HALF;
        value((h / self.s1) * density * chord)
    }

    fn break_points(&self) -> [T; 40] {
        let half_pi = T::PI * T::HALF;
        let mut points = [half_pi; 40];
        let mut slots = points.iter_mut();
        if let Some(first) = slots.next() {
            *first = -half_pi;
        }
        for j in [-8_i16, -4, -2, -1, 0, 1, 2, 4, 8] {
            let magnitude = T::from(j.unsigned_abs());
            let offset = if j < 0 { -magnitude } else { magnitude };
            let x = (self.xp + offset * self.s1) / self.radius;
            if x > -T::ONE && x < T::ONE {
                if let Some(slot) = slots.next() {
                    *slot = x.asin();
                }
            }
            let z = (self.zp.abs() + offset * self.s2) / self.radius;
            if z > T::ZERO && z < T::ONE {
                let angle = z.acos();
                for t in [-angle, angle] {
                    if let Some(slot) = slots.next() {
                        *slot = t;
                    }
                }
            }
        }
        points.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        points
    }

    fn composite(&self, a: T, b: T, panels: u16, rule: &[(T, T); 10]) -> Result<T, Error> {
        let width = (b - a) / T::from(panels);
        let half = width * T::HALF;
        let mut sum = T::ZERO;
        for panel in 0..panels {
            let midpoint = a + (T::from(panel) + T::HALF) * width;
            for &(node, weight) in rule {
                let offset = half * node;
                sum = sum
                    + weight
                        * (self.integrand(midpoint - offset)?
                            + self.integrand(midpoint + offset)?);
            }
        }
        value(half * sum)
    }

    fn piece(&self, a: T, b: T, rule: &[(T, T); 10]) -> Result<T, Error> {
        let mut previous = self.composite(a, b, 1, rule)?;
        for level in 1..=10 {
            let next = self.composite(a, b, 1_u16 << level, rule)?;
            if (next - previous).abs() <= T::EPSILON.sqrt() * next {
                return Ok(next);
            }
            previous = next;
        }
        Err(Error::NoConvergence {
            reason: "Foster composite quadrature",
        })
    }
}

/// The probability that the encounter Gaussian falls within a disk of radius `r`.
///
/// # Usage
///
/// Use this to integrate the encounter Gaussian over the hard-body disk; use
/// [`crate::pc_chan`] for the equal-area isotropic model or [`crate::pc_small_radius`]
/// for a small-radius approximation.
/// `e.xm`, `e.zm` and `r` use one length unit `L`; covariance entries use `L^2`.
/// All fields must be finite, variances positive, `sxx * szz - sxz^2 > 0`, and `r > 0`.
/// The result is dimensionless. Zero miss is allowed; zero radius is rejected.
/// Do not pass standard deviations as variances or mix radius and covariance length units.
///
/// # Errors
///
/// Nonfinite `xm`, `zm` or `sxz`, or nonfinite/nonpositive `sxx` or `szz`,
/// give [`Error::InvalidInput`] named for that field; a determinant that is not
/// positive gives `"sxz"`. A nonfinite or nonpositive radius gives `"r"`.
/// An invalid standardized chord half width gives `"half"` via [`crate::normal_centred`].
/// [`Error::NoValue`] means a zero minor deviation or a nonfinite intermediate or result.
/// [`Error::NoConvergence`] means the Legendre node iteration did not converge within
/// 100 steps or a quadrature piece did not converge through `2^10` panels.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::{Encounter, pc_foster};
/// let e = Encounter { xm: 0.0_f64, zm: 0.0, sxx: 1.0, sxz: 0.0, szz: 1.0 };
/// let probability = pc_foster(e, 1.0).unwrap();
/// let expected = -libm::expm1(-0.5);
/// assert!((probability - expected).abs() <= 256.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - [`crate::pc_chan`]: series for the equal-area isotropic model.
/// - [`crate::pc_small_radius`]: density-times-area approximation for small radii.
/// - [`crate::pc_equal_area_square`]: cheaper equal-area square estimate.
pub fn pc_foster<T: Float>(e: Encounter<T>, r: T) -> Result<T, Error> {
    check_encounter(&e)?;
    check_positive("r", r)?;
    let p = principal_2d(e.sxx, e.sxz, e.szz)?;
    let (s1, s2) = (p.var_major.sqrt(), p.var_minor.sqrt());
    if s2 == T::ZERO {
        return Err(no_value("the minor standard deviation is zero"));
    }
    let (c, s) = (p.angle.cos(), p.angle.sin());
    let xp = value(e.xm * c + e.zm * s)?;
    let zp = value(-e.xm * s + e.zm * c)?;
    let disk = Disk {
        radius: r,
        xp,
        zp,
        s1,
        s2,
        centre: value(-zp / s2)?,
    };
    let rule = quadrature()?;
    let points = disk.break_points();
    let mut probability = T::ZERO;
    for pair in points.windows(2) {
        if let &[a, b] = pair {
            if a < b {
                probability = probability + disk.piece(a, b, &rule)?;
            }
        }
    }
    value(probability.min(T::ONE))
}
