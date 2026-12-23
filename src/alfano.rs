//! Small-radius collision probability over covariance scales and orientations, after Alfano.
//!
//! Specs: `spec/alfano.yaml`, `spec/pc_shape.yaml`, `spec/pc_dilution.yaml`.
//! With covariance `k^2 C`, `P(k) = r^2 exp(-d^2/(2k^2))/(2k^2 sqrt(det))`.
//! Its maximum is at `k = d/sqrt(2)`, with `P = r^2/(E d^2 sqrt(det))`.
//! Dilution endpoints invert `u exp(-u)` using both real Lambert W branches.
//!
//! ```
//! use ricemath_conjunction::{Encounter, alfano as a};
//! let e = Encounter { xm: 1.0_f64, zm: 0.0, sxx: 4.0, sxz: 0.0, szz: 1.0 };
//! let [lo, hi] = a::pc_orientation_bounds(e, 0.1).unwrap();
//! assert!(lo < hi);
//! assert!(a::pc_max_small_radius(e, 0.1).unwrap().pc >= lo);
//! assert!((a::pc_max_major_axis(e, 0.1).unwrap().k - 0.5).abs() < 1e-15);
//! assert!(a::pc_max_orientation_scale(e, 0.1).unwrap().pc >= hi);
//! ```

use crate::error::{Error, check_encounter, check_positive, no_value, value};
use crate::float::Float;
use crate::gauss2::{mahalanobis, principal_2d};
use crate::types::{Encounter, PcMax};

/// Gives the worst chance of a hit that you can get when you do not trust the size of the
/// uncertainty. Use it to see if a conjunction is safe for every plausible size of the uncertainty.
///
/// The maximum small-radius collision probability over covariance scales `k^2 C`.
/// # Usage
/// `k` scales standard deviations. Miss and radius use length units, covariance squared length. Pc may exceed one.
/// # Errors
/// Checks finite fields, positive variances/determinant, then positive finite `r`.
/// [`Error::InvalidInput`] names the first invalid field (`sxz` for determinant).
/// Zero miss or a nonfinite result gives [`Error::NoValue`].
/// # Examples
/// See the shared example in [`crate::alfano`].
///
/// # How it fits
///
/// It is the maximum of [`crate::pc_small_radius`] over a scale factor `k` of the standard
/// deviations. Use [`crate::pc_foster`] for the chance with the stated uncertainty.
/// [`pc_max_major_axis`] and [`pc_max_orientation_scale`] vary other parts of the uncertainty. The
/// idea is the one of Alfano's maximum probability; see [collision
/// avoidance](https://en.wikipedia.org/wiki/Collision_avoidance_%28spacecraft%29).
///
/// # See also
/// [`crate::pc_small_radius`], [`crate::pc_foster`], [`crate::mahalanobis_2d`].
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

/// Small-radius Pc at distance `t`, with principal standard deviations `s1`, `s2`.
fn pc_at<T: Float>(r: T, s1: T, s2: T, t: T) -> Result<T, Error> {
    value((r / s1) * (r / s2) * T::HALF * (-(t * t) * T::HALF).exp())
}

/// Principal deviations and miss `[s1, s2, rho]` of a checked encounter; zero eigenvalue gives `NoValue`.
fn shape_axes<T: Float>(e: &Encounter<T>) -> Result<[T; 3], Error> {
    let p = principal_2d(e.sxx, e.sxz, e.szz)?;
    let (s1, s2) = (p.var_major.sqrt(), p.var_minor.sqrt());
    if s2 == T::ZERO {
        return Err(no_value("a covariance eigenvalue is zero"));
    }
    Ok([s1, s2, e.xm.hypot(e.zm)])
}

/// Gives the smallest and the largest small-radius chance of a hit when the uncertainty ellipse
/// turns around but keeps its shape. Use it to see how much the direction of the uncertainty
/// matters.
///
/// Smallest and largest small-radius Pc over covariance rotations, eigenvalues kept.
/// # Usage
/// Returns `[min, max]` for miss along the minor or major axis. Units/inputs: [`pc_max_small_radius`].
/// # Errors
/// Checks as in [`pc_max_small_radius`]; zero eigenvalue or nonfinite bound gives [`Error::NoValue`].
/// # Examples
/// See the shared example in [`crate::alfano`].
///
/// # How it fits
///
/// It uses the same small-radius estimate as [`crate::pc_small_radius`]. Compare the pair with
/// [`pc_max_major_axis`] and [`pc_max_orientation_scale`].
///
/// # See also
/// [`crate::pc_small_radius`], [`pc_max_major_axis`].
pub fn pc_orientation_bounds<T: Float>(e: Encounter<T>, r: T) -> Result<[T; 2], Error> {
    check_encounter(&e)?;
    check_positive("r", r)?;
    let [s1, s2, rho] = shape_axes(&e)?;
    Ok([pc_at(r, s1, s2, rho / s2)?, pc_at(r, s1, s2, rho / s1)?])
}

/// Gives the largest small-radius chance of a hit when you scale only the long axis of the
/// uncertainty and keep the short axis. Use it when the short axis is well known and the long axis
/// is not.
///
/// Maximum small-radius Pc over the major standard deviation, minor variance kept.
/// # Usage
/// Major axis along miss; `k` scales its standard deviation. Units/inputs: [`pc_max_small_radius`].
/// # Errors
/// Inputs: [`pc_max_small_radius`]; zero miss/eigenvalue or nonfinite result: [`Error::NoValue`].
/// # Examples
/// See the shared example in [`crate::alfano`].
///
/// # How it fits
///
/// It is one of three maxima: see also [`pc_max_small_radius`] (scale both axes) and
/// [`pc_max_orientation_scale`] (turn and scale). [`pc_orientation_bounds`] gives the bounds for a
/// turn without a scale.
///
/// # See also
/// [`pc_orientation_bounds`], [`pc_max_orientation_scale`].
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

/// Gives the largest small-radius chance of a hit when you may turn and scale the uncertainty. Use
/// it for the most careful safety check of this group.
///
/// Maximum small-radius Pc over covariance orientation and scale together.
/// # Usage
/// Units/inputs: [`pc_max_small_radius`]. Result is at least that maximum and [`pc_max_major_axis`].
/// # Errors
/// Inputs: [`pc_max_small_radius`]; zero miss/eigenvalue or nonfinite result: [`Error::NoValue`].
/// # Examples
/// See the shared example in [`crate::alfano`].
///
/// # How it fits
///
/// Its result is at least as large as [`pc_max_small_radius`] and [`pc_max_major_axis`].
/// [`pc_orientation_bounds`] gives the bounds for a turn only.
///
/// # See also
/// [`pc_max_small_radius`], [`pc_max_major_axis`].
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

/// Gives the small-radius chance of a hit when the uncertainty is the stated one times `k` squared.
/// Use it to see how the chance changes when you grow or shrink the uncertainty.
///
/// Small-radius collision probability at covariance `k^2 C`.
/// # Usage
/// `k` scales standard deviations; units follow [`pc_max_small_radius`]. Pc can exceed one.
/// # Errors
/// Checks the encounter, then positive finite `r` and `k`, in order.
/// [`Error::InvalidInput`] names the first invalid input; nonfinite Pc gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_conjunction::{Encounter, alfano::pc_small_radius_scaled};
/// let e = Encounter { xm: 1.0_f64, zm: 0.0, sxx: 1.0, sxz: 0.0, szz: 1.0 };
/// assert!(pc_small_radius_scaled(e, 0.1, 2.0).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// It is [`crate::pc_small_radius`] with a scale factor `k`. [`pc_max_small_radius`] finds the `k`
/// with the largest chance; [`pc_dilution_scales`] finds the two `k` where the chance equals a
/// threshold.
///
/// # See also
/// [`pc_dilution_scales`], [`crate::pc_small_radius`].
pub fn pc_small_radius_scaled<T: Float>(e: Encounter<T>, r: T, k: T) -> Result<T, Error> {
    check_encounter(&e)?;
    check_positive("r", r)?;
    check_positive("k", k)?;
    let d = mahalanobis(&e) / k;
    let q = r / k;
    let det = e.sxx * e.szz - e.sxz * e.sxz;
    value(q * q / (T::TWO * det.sqrt()) * (-(d * d) * T::HALF).exp())
}

/// Return `u = -W(-ratio / E)` on either real branch.
/// Revert `u exp(-u)` near `u = 1`; Halley uses a log residual on W_-1 to avoid underflow.
fn lambert_u<T: Float>(ratio: T, log_ratio: T, lower: bool) -> Result<T, Error> {
    let delta = T::ONE - ratio;
    let b = ratio / T::E;
    let mut u = if delta < T::HALF {
        let p = (T::TWO * delta).sqrt();
        let p = if lower { p } else { -p };
        T::ONE + p + p * p / T::from(3) + T::from(11) * p * p * p / T::from(72)
    } else if lower {
        let l = T::ONE - log_ratio;
        l + l.ln()
    } else {
        b
    };
    for _ in 0..32 {
        let (f, first, second) = if u < T::HALF {
            let ex = (-u).exp();
            (u * ex - b, (T::ONE - u) * ex, (u - T::TWO) * ex)
        } else {
            let v = u - T::ONE;
            (v - v.ln_1p() + log_ratio, v / u, T::ONE / (u * u))
        };
        let step = f / (first - T::HALF * f * second / first);
        let next = u - step;
        if step.abs() <= T::from(4) * T::EPSILON * u {
            return value(next);
        }
        u = next;
    }
    Err(Error::NoConvergence {
        reason: "Lambert W iteration did not converge",
    })
}

/// Gives the two scale factors `k` at which the small-radius chance of a hit equals a threshold.
/// Between them the chance is at least the threshold. Use it to see how far the uncertainty may
/// change before the pass is safe or unsafe.
///
/// Ordered scales `[k_low, k_high]` where small-radius Pc equals `threshold`.
/// # Usage
/// Pc is at least `threshold` throughout the interval; endpoints coincide at the maximum.
/// Units: [`pc_max_small_radius`]. Threshold may exceed one.
/// # Errors
/// Checks encounter, then positive finite `r` and `threshold`, in order.
/// [`Error::InvalidInput`] names the first invalid input. Zero miss, threshold above maximum,
/// or nonfinite result gives [`Error::NoValue`]; failed refinement gives [`Error::NoConvergence`].
/// # Examples
/// ```
/// use ricemath_conjunction::{Encounter, alfano::pc_dilution_scales};
/// let e = Encounter { xm: 1.0_f64, zm: 0.0, sxx: 1.0, sxz: 0.0, szz: 1.0 };
/// let [lo, hi] = pc_dilution_scales(e, 0.1, 0.001).unwrap();
/// assert!(lo < hi);
/// ```
///
/// # How it fits
///
/// Compare its two results with the position of the maximum from [`pc_max_small_radius`]. It uses
/// [`pc_small_radius_scaled`] for the chance at each scale. The method inverts a function with the
/// [Lambert W function](https://en.wikipedia.org/wiki/Lambert_W_function).
///
/// # See also
/// [`pc_small_radius_scaled`], [`pc_max_small_radius`].
pub fn pc_dilution_scales<T: Float>(e: Encounter<T>, r: T, threshold: T) -> Result<[T; 2], Error> {
    check_encounter(&e)?;
    check_positive("r", r)?;
    check_positive("threshold", threshold)?;
    let maximum = pc_max_small_radius(e, r)?;
    if threshold > maximum.pc {
        return Err(no_value("threshold exceeds maximum probability"));
    }
    if threshold == maximum.pc {
        return Ok([maximum.k, maximum.k]);
    }
    let ratio = threshold / maximum.pc;
    let log_ratio = if ratio > T::ZERO {
        ratio.ln()
    } else {
        threshold.ln() - maximum.pc.ln()
    };
    let lo = maximum.k / lambert_u(ratio, log_ratio, true)?.sqrt();
    // W0(-b) = -b + O(b^2). The logarithmic limit preserves finite scales
    // even when threshold / maximum or b itself underflows.
    let hi = if ratio < T::EPSILON {
        (maximum.k.ln() + (T::ONE - log_ratio) * T::HALF).exp()
    } else {
        maximum.k / lambert_u(ratio, log_ratio, false)?.sqrt()
    };
    Ok([value(lo)?, value(hi)?])
}

#[cfg(test)]
mod tests {
    use super::lambert_u;
    use crate::float::Float;

    fn inverse_roots<T: Float>() {
        // Each exact binary root defines a ratio through u exp(1-u), independently of Halley.
        for root in [
            T::ONE / T::from(4),
            T::HALF,
            T::from(3) / T::from(4),
            T::TWO,
            T::from(4),
            T::from(16),
        ] {
            let ratio = root * (T::ONE - root).exp();
            let actual = lambert_u(ratio, ratio.ln(), root > T::ONE).unwrap();
            assert!(
                (actual - root).abs() <= T::from(4) * T::EPSILON * root,
                "root={root}, actual={actual}"
            );
        }
    }

    /// Given binary rational roots, when inverted, then their rounded bits are preserved.
    #[test]
    fn binary_root_rounding() {
        // These roots are exact multiples of 2^-10, rather than reference decimals.
        for numerator in [38_u16, 71, 91, 111, 241, 242, 533, 570, 2745] {
            let root = f64::from(numerator) / 1024.0;
            let ratio = root * <f64 as Float>::exp(1.0 - root);
            let actual = lambert_u(ratio, <f64 as Float>::ln(ratio), root > 1.0).unwrap();
            assert_eq!(actual.to_bits(), root.to_bits(), "numerator={numerator}");
        }
    }

    /// Given ratio one half, when the starter changes branch, then an independent
    /// Lagrange inversion series preserves the W0 result bits.
    #[test]
    fn half_ratio_matches_inversion_series() {
        // u = sum n^(n-1) b^n / n!, where b = ratio / e.
        // Consecutive terms have ratio b (n/(n-1))^(n-2).
        let ratio = 0.5_f64;
        let b = ratio / <f64 as Float>::E;
        let mut term = b;
        let mut sum = term;
        for n in 2..100_u16 {
            let x = f64::from(n);
            term *= b * libm::pow(x / (x - 1.0), f64::from(n - 2));
            sum += term;
        }
        let actual = lambert_u(ratio, <f64 as Float>::ln(ratio), false).unwrap();
        assert_eq!(actual.to_bits(), sum.to_bits());
    }

    /// Given a half-root boundary, when choosing the residual, then f32 refinement
    /// agrees with an independent double-precision bisection of the log equation.
    #[test]
    fn half_root_residual_rounding() {
        let ratio = 0.5_f32 * <f32 as Float>::exp(0.5);
        let log_ratio = <f32 as Float>::ln(ratio);
        let actual = lambert_u(ratio, log_ratio, false).unwrap();
        let (mut lo, mut hi) = (0.25_f64, 0.75_f64);
        for _ in 0..60 {
            let mid = lo.midpoint(hi);
            if <f64 as Float>::ln(mid) + 1.0 - mid < f64::from(log_ratio) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let reference = lo.midpoint(hi);
        assert!(
            <f64 as Float>::abs(f64::from(actual) - reference)
                < <f64 as Float>::abs(0.5 - reference)
        );
    }

    /// Given exact binary roots on both branches, inversion recovers those roots.
    #[test]
    fn binary_roots() {
        inverse_roots::<f64>();
        inverse_roots::<f32>();
    }
}
