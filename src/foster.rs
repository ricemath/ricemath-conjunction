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
use crate::uncertain::{self, Measured, Propagated, Uncertain, UncertainError, UncertainFloat};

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

/// Centre-dependent factors of the short-interval normal-mass series.
/// A disk has one chord centre but many widths. Keep the recurrence and
/// exponential outside the quadrature loop, preserving the normal series'
/// multiplication, division, summation and stopping order at each width.
/// Cache the two divisors with each coefficient so each chord avoids integer
/// conversion and a stepped iterator in the quadrature's inner loop.
struct ChordSeries<T> {
    even: [(T, T, T); 30],
    exponential: T,
}

impl<T: Float> ChordSeries<T> {
    fn new(centre: T) -> Self {
        let mut even = [(T::ZERO, T::ZERO, T::ZERO); 30];
        let mut slots = even.iter_mut();
        let (mut previous, mut current) = (T::ONE, centre);
        for n in 1_u16..60 {
            let next = centre * current - T::from(n) * previous;
            (previous, current) = (current, next);
            if n % 2 == 1 {
                if let Some(slot) = slots.next() {
                    *slot = (current, T::from(n + 2), T::from(n + 3));
                }
            }
        }
        Self {
            even,
            exponential: (-(centre * centre) * T::HALF).exp(),
        }
    }

    fn mass(&self, half: T) -> T {
        if half == T::ZERO {
            return T::ZERO;
        }
        let mut factor = half * T::HALF;
        let mut sum = T::ONE;
        for &(coefficient, odd_divisor, even_divisor) in &self.even {
            factor = factor * half / odd_divisor;
            let term = coefficient * factor;
            sum = sum + term;
            if term.abs() <= T::EPSILON * sum.abs() {
                break;
            }
            factor = factor * half / even_divisor;
        }
        half * T::FRAC_1_SQRT_2 * T::FRAC_2_SQRT_PI * self.exponential * sum
    }
}

/// The integrand on the principal axes; `centre` is the standardized chord centre.
struct Disk<T> {
    radius: T,
    xp: T,
    zp: T,
    s1: T,
    s2: T,
    centre: T,
    chord_series: Option<ChordSeries<T>>,
}

impl<T: Float> Disk<T> {
    fn integrand(&self, t: T) -> Result<T, Error> {
        let h = self.radius * t.cos();
        let d = (self.radius * t.sin() - self.xp) / self.s1;
        let half = h / self.s2;
        let chord = if let Some(series) = &self.chord_series {
            // Use the same branch conditions as normal_centred, including
            // boundary rounding and negative widths near a disk endpoint.
            if half >= T::ZERO && half * T::from(8) <= T::ONE && self.centre.abs() * half <= T::ONE
            {
                value(series.mass(half))?
            } else {
                normal_centred(self.centre, half)?
            }
        } else {
            normal_centred(self.centre, half)?
        };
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

/// Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use
/// it when you need the most exact answer for one conjunction.
///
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
/// # How it fits
///
/// Call it on the `Encounter` of [`crate::encounter_plane`]. Compare it with [`crate::pc_chan`] as
/// a second answer, or with the cheap [`crate::pc_small_radius`] and
/// [`crate::pc_equal_area_square`]. The method is [Gauss-Legendre
/// quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature), a kind of
/// [numerical integration](https://en.wikipedia.org/wiki/Numerical_integration). Each chord of the
/// disk uses [`crate::normal_centred`].
///
/// # See also
///
/// - [`crate::pc_chan`]: series for the equal-area isotropic model.
/// - [`crate::pc_small_radius`]: density-times-area approximation for small radii.
/// - [`crate::pc_equal_area_square`]: cheaper equal-area square estimate.
///
/// # References
///
/// Method: `docs/methods/foster.md#pc_foster`.
/// Source foster1992 (algorithm): Foster, J. L.. (1992). NASA report on numerical integration of two-dimensional collision probability. Locator: missing. Read: no text of this work was read.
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
    let centre = value(-zp / s2)?;
    let max_half = r / s2;
    let chord_series = if max_half * T::from(8) <= T::ONE && centre.abs() * max_half <= T::ONE {
        Some(ChordSeries::new(centre))
    } else {
        None
    };
    let disk = Disk {
        radius: r,
        xp,
        zp,
        s1,
        s2,
        centre,
        chord_series,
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

/// Boundary integrals of the encounter density on the circle of radius `r`, by the periodic
/// trapezoid rule (exponentially convergent), doubled until two rules agree.
/// Returns the derivatives of the probability for `xm zm sxx sxz szz r`.
fn foster_gradient(v: [f64; 6]) -> Option<[f64; 6]> {
    let [xm, zm, sxx, sxz, szz, r] = v;
    let det = sxx * szz - sxz * sxz;
    let half_trace = f64::midpoint(sxx, szz);
    let major = half_trace + libm::sqrt(half_trace * half_trace - det);
    let minor = det / major;
    let norm = 1.0 / (2.0 * core::f64::consts::PI * libm::sqrt(det));
    let rule = |n: u32| -> [f64; 6] {
        let mut sum = [0.0_f64; 6];
        for k in 0..n {
            let angle = 2.0 * core::f64::consts::PI * f64::from(k) / f64::from(n);
            let (c, s) = (libm::cos(angle), libm::sin(angle));
            let (dx, dz) = (r * c - xm, r * s - zm);
            let q = (dx * dx * szz - 2.0 * dx * dz * sxz + dz * dz * sxx) / det;
            let p = norm * libm::exp(-0.5 * q);
            let ax = (szz * dx - sxz * dz) / det;
            let az = (sxx * dz - sxz * dx) / det;
            let terms = [
                -p * c,
                -p * s,
                -0.5 * p * ax * c,
                -p * az * c,
                -0.5 * p * az * s,
                p,
            ];
            for (acc, t) in sum.iter_mut().zip(terms) {
                *acc += t;
            }
        }
        let h = 2.0 * core::f64::consts::PI / f64::from(n);
        // every boundary integral has the arc element r dtheta
        sum.map(|x| x * h * r)
    };
    let mut n = 64_u32;
    let wanted = 16.0 * r / libm::sqrt(minor);
    while f64::from(n) < wanted && n < (1 << 18) {
        n *= 2;
    }
    let mut previous = rule(n);
    while n < (1 << 21) {
        n *= 2;
        let current = rule(n);
        let scale = current.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        let diff = current
            .iter()
            .zip(previous)
            .fold(0.0_f64, |m, (a, b)| m.max((a - b).abs()));
        if diff <= 1e-13 * scale {
            let g = current;
            return g.iter().all(|x| x.is_finite()).then_some(g);
        }
        previous = current;
    }
    None
}

fn foster_uncertain<T: UncertainFloat>(
    values: [T; 6],
    deviations: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    let u = uncertain::inputs(deviations, ["xm", "zm", "sxx", "sxz", "szz", "r"])?;
    let lower = uncertain::factor(correlation)?;
    let [xm, zm, sxx, sxz, szz, r] = values;
    let nominal = pc_foster(
        Encounter {
            xm,
            zm,
            sxx,
            sxz,
            szz,
        },
        r,
    )?;
    let Some(gradient) = foster_gradient(values.map(Float::to_f64)) else {
        return Err(uncertain::unavailable(
            "the Foster boundary integral did not converge",
        ));
    };
    let warning = if u[5] > 0.0 && r.to_f64() <= 2.0 * u[5] {
        Some(uncertain::warning("r"))
    } else {
        None
    };
    uncertain::finish(nominal, gradient, u, &lower, warning)
}

/// Return the nominal Foster probability and the input uncertainty of [`pc_foster`].
/// # Usage
/// Arguments are the encounter fields `xm zm sxx sxz szz` and the radius `r`, in the order of
/// the plain call. Derivatives are exact boundary integrals of the density on the circle,
/// calculated in f64. A warning means that `r` is within two standard deviations of 0.
/// # Errors
/// Returns the plain error, an invalid standard deviation, or unavailable when the integral
/// does not converge.
/// # Examples
/// ```
/// use ricemath_conjunction::{foster::pc_foster_u, uncertain::Measured};
/// let m = |v: f64| Measured::exact(v);
/// let result = pc_foster_u(m(1.0), m(0.5), m(4.0), m(0.5), m(2.0), m(0.1)).unwrap();
/// assert_eq!(result.std_dev, 0.0);
/// ```
/// # See also
/// [`pc_foster`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `pc_foster`; see its entry.
pub fn pc_foster_u<T: UncertainFloat>(
    xm: Measured<T>,
    zm: Measured<T>,
    sxx: Measured<T>,
    sxz: Measured<T>,
    szz: Measured<T>,
    r: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let all = [xm, zm, sxx, sxz, szz, r];
    foster_uncertain(all.map(Measured::value), all.map(Measured::std_dev), None).map(|p| p.output)
}

/// Return the full gradient and correlated uncertainty of [`pc_foster`].
/// # Usage
/// Input order is `xm zm sxx sxz szz r`. The gradient holds all six partial derivatives.
/// # Errors
/// As [`pc_foster_u`], and a correlation matrix that is not valid.
/// # Examples
/// ```
/// use ricemath_conjunction::foster::pc_foster_propagate;
/// let v = [1.0_f64, 0.5, 4.0, 0.5, 2.0, 0.1];
/// let result = pc_foster_propagate(v, [0.0; 6], None).unwrap();
/// assert_eq!(result.output.std_dev, 0.0);
/// ```
/// # See also
/// [`pc_foster`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `pc_foster`; see its entry.
pub fn pc_foster_propagate<T: UncertainFloat>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    foster_uncertain(values, std_dev, correlation)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Given fixed chord centres, cached series preserve the normal mass bits
    /// for zero width, both precisions, tails and the short-series boundaries.
    #[test]
    fn cached_chord_series_preserves_normal_mass_bits() {
        fn check<T: Float>() {
            for centre in [
                T::ZERO,
                T::HALF,
                T::ONE - T::EPSILON,
                -T::ONE,
                T::ONE + T::EPSILON,
                T::ONE + T::HALF,
                T::TWO,
                T::from(8),
            ] {
                let series = ChordSeries::new(centre);
                for denominator in [8_u16, 16, 100, 1000, 10_000] {
                    let half = T::ONE / T::from(denominator);
                    let actual = series.mass(half).to_f64().to_bits();
                    let expected = normal_centred(centre, half).unwrap().to_f64().to_bits();
                    assert_eq!(actual, expected, "centre={centre}, half={half}");
                }
                assert_eq!(series.mass(T::ZERO).to_f64().to_bits(), 0);
            }
        }
        check::<f32>();
        check::<f64>();
        assert_eq!(ChordSeries::new(f64::MAX).mass(0.0).to_bits(), 0);
    }

    /// Given a dense grid of centres and half widths up to `1/8`, the cached series stops
    /// at the same term as the normal series, so the mass bits agree at every grid point.
    #[test]
    fn cached_chord_series_matches_normal_mass_on_a_dense_grid() {
        fn check<T: Float>() {
            for k in 0_u16..=192 {
                let centre = T::from(k) / T::from(96);
                let series = ChordSeries::new(centre);
                for m in 1_u16..=1024 {
                    let half = T::from(m) / T::from(8192);
                    let actual = series.mass(half).to_f64().to_bits();
                    let expected = normal_centred(centre, half).unwrap().to_f64().to_bits();
                    assert_eq!(actual, expected, "centre={centre}, half={half}");
                }
            }
        }
        check::<f32>();
        check::<f64>();
    }

    fn close(a: f64, b: f64, rel: f64) -> bool {
        libm::fabs(a - b) <= rel * libm::fabs(b)
    }

    fn disk(radius: f64, xp: f64, zp: f64, s1: f64, s2: f64) -> Disk<f64> {
        Disk {
            radius,
            xp,
            zp,
            s1,
            s2,
            centre: -zp / s2,
            chord_series: None,
        }
    }

    /// The sorted fixed array that `break_points` must give: `-pi/2`, the listed values, `pi/2` padding.
    fn expected(list: &[f64]) -> [f64; 40] {
        let half_pi = core::f64::consts::FRAC_PI_2;
        let mut out = [half_pi; 40];
        for (slot, v) in out.iter_mut().zip(core::iter::once(&-half_pi).chain(list)) {
            *slot = *v;
        }
        out.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        out
    }

    fn same_bits(a: &[f64; 40], b: &[f64; 40]) -> bool {
        a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
    }

    /// Exact moments: the ten positive nodes and weights integrate `x^(2k)` over `[0, 1]`.
    #[test]
    fn rule_integrates_even_powers_exactly() {
        let rule = quadrature::<f64>().unwrap();
        let mut last = 1.0_f64;
        for &(x, w) in &rule {
            assert!(x > 0.0 && x < last, "nodes decrease in (0, 1)");
            assert!(w > 0.0);
            last = x;
        }
        for k in 0..20_u16 {
            let mut sum = 0.0;
            for &(x, w) in &rule {
                sum += w * libm::pow(x, f64::from(2 * k));
            }
            let exact = 1.0 / f64::from(2 * k + 1);
            assert!(close(sum, exact, 1e-13), "moment {k}: {sum} vs {exact}");
        }
    }

    /// The density factor uses `r sin t - xp`: at `xp = r sin t` the exponent is zero.
    #[test]
    fn integrand_exponent_is_zero_at_the_peak() {
        let t = 0.5_f64;
        let d = disk(2.0, 2.0 * libm::sin(t), 0.0, 1.0, 1.0);
        let h = 2.0 * libm::cos(t);
        let chord = normal_centred(0.0_f64, h).unwrap();
        let want = h * (1.0 / libm::sqrt(2.0 * core::f64::consts::PI)) * chord;
        assert!(close(d.integrand(t).unwrap(), want, 1e-14));
    }

    /// Break points for a centred miss; the values `+-1` and `0` of the arguments are at the limits.
    #[test]
    fn break_points_centred_with_limit_arguments() {
        let d = disk(2.0, 0.0, 0.0, 1.0, 0.5);
        let want = expected(&[
            libm::asin(-0.5),
            0.0,
            libm::asin(0.5),
            -libm::acos(0.25),
            libm::acos(0.25),
            -libm::acos(0.5),
            libm::acos(0.5),
        ]);
        assert!(same_bits(&d.break_points(), &want));
    }

    /// Break points for an off-centre miss: every offset has an in-range point on one side.
    #[test]
    fn break_points_off_centre() {
        let d = disk(2.0, 0.5, -1.0, 0.5, 0.5);
        let want = expected(&[
            libm::asin(-0.75),
            libm::asin(-0.25),
            0.0,
            libm::asin(0.25),
            libm::asin(0.5),
            libm::asin(0.75),
            -libm::acos(0.25),
            libm::acos(0.25),
            -libm::acos(0.5),
            libm::acos(0.5),
            -libm::acos(0.75),
            libm::acos(0.75),
        ]);
        assert!(same_bits(&d.break_points(), &want));
    }

    /// The convergence test is relative to the new sum: the piece agrees with a fine rule.
    #[test]
    fn piece_matches_fine_composite_rule() {
        let rule = quadrature::<f64>().unwrap();
        let half_pi = core::f64::consts::FRAC_PI_2;
        for (xp, s) in [(0.0, 0.02), (1.04, 0.02), (1.0, 0.05), (0.3, 0.01)] {
            let d = disk(1.0, xp, 0.0, s, s);
            let fine = d.composite(-half_pi, half_pi, 1024, &rule).unwrap();
            let got = d.piece(-half_pi, half_pi, &rule).unwrap_or(f64::NAN);
            assert!(close(got, fine, 1e-12), "xp {xp} s {s}: {got} vs {fine}");
        }
    }

    /// A rotated covariance with both miss parts nonzero equals the same case in its own axes.
    #[test]
    fn rotated_frame_matches_principal_frame() {
        let q = core::f64::consts::FRAC_1_SQRT_2;
        let rotated = Encounter {
            xm: 1.0_f64,
            zm: 2.0,
            sxx: 1.0,
            sxz: 0.5,
            szz: 1.0,
        };
        let axes = Encounter {
            xm: 3.0 * q,
            zm: q,
            sxx: 1.5,
            sxz: 0.0,
            szz: 0.5,
        };
        let a = pc_foster(rotated, 1.5).unwrap();
        let b = pc_foster(axes, 1.5).unwrap();
        assert!(close(a, b, 1e-10), "{a} vs {b}");
    }

    /// A negative-zero miss and the zero offset sum to positive zero before asin.
    #[test]
    fn break_points_zero_offset_preserves_positive_zero() {
        let points = disk(2.0, -0.0, 0.0, 1.0, 0.5).break_points();
        assert!(points.iter().any(|x| x.to_bits() == 0.0_f64.to_bits()));
        assert!(points.iter().all(|x| x.to_bits() != (-0.0_f64).to_bits()));
    }

    /// The single-precision rule must also have distinct nodes and unit total weight.
    #[test]
    fn single_precision_rule_has_distinct_positive_nodes() {
        let rule = quadrature::<f32>().unwrap();
        let mut last = 1.0_f32;
        let mut sum = 0.0_f32;
        for (node, weight) in rule {
            assert!(node > 0.0 && node < last);
            assert!(weight > 0.0);
            last = node;
            sum += weight;
        }
        assert!(Float::abs(sum - 1.0) <= 8.0 * f32::EPSILON);
    }

    /// Only the -8 offset reaches the disk when the peak is eight deviations away.
    #[test]
    fn break_points_eighth_negative_offset_reaches_centre() {
        let points = disk(1.0, 8.0, 0.0, 1.0, 1.0).break_points();
        assert!(same_bits(&points, &expected(&[0.0])));
    }

    /// Near a root of `He_6` the third series term is about `EPSILON`, while the sum is below
    /// one and the fourth term is far larger. A stop limit that is not `EPSILON * sum` drops
    /// that term, so the mass bits differ from the normal series.
    #[test]
    fn cached_chord_series_stops_by_a_limit_relative_to_the_sum() {
        let (mut low, mut high) = (0.5_f64, 0.7_f64);
        let sign_at = |c: f64| ChordSeries::new(c).even.get(2).unwrap().0 > 0.0;
        let low_sign = sign_at(low);
        assert!(
            low_sign != sign_at(high),
            "He_6 changes sign in the bracket"
        );
        for _ in 0..60 {
            let middle = f64::midpoint(low, high);
            if sign_at(middle) == low_sign {
                low = middle;
            } else {
                high = middle;
            }
        }
        for k in -2000_i16..=2000 {
            let centre = low + f64::from(k) * 1e-11;
            let actual = ChordSeries::new(centre).mass(0.125).to_bits();
            let expected = normal_centred(centre, 0.125).unwrap().to_bits();
            assert_eq!(actual, expected, "centre={centre}");
        }
    }

    /// A subnormal major deviation on a large disk underflows the nine `asin` arguments to
    /// signed zeros. The negative offsets come first, so the points are also in IEEE total
    /// order: every `-0` before every `+0`.
    #[test]
    fn break_points_underflowed_offsets_keep_negative_zero_first() {
        let points = disk(1e10, 0.0, 0.0, f64::from_bits(1), 1e11).break_points();
        let negative = (-0.0_f64).to_bits();
        assert_eq!(points.iter().filter(|x| x.to_bits() == negative).count(), 4);
        assert_eq!(points.iter().filter(|x| x.to_bits() == 0).count(), 5);
        assert!(points.is_sorted_by(|a, b| a.total_cmp(b) != Ordering::Greater));
    }
}
