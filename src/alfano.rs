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
use crate::uncertain::{
    self, Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, UncertainFloat,
};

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
///
/// # References
///
/// Method: `docs/methods/alfano.md#pc_max_small_radius`.
/// Source alfano2005 (algorithm): Alfano, S.. (2005). A Numerical Implementation of Spherical Object Collision Probability. container The Journal of the Astronautical Sciences. volume 53. issue 1. pages 103-109. doi:10.1007/bf03546397. Locator: missing. Read: no text of this work was read.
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
///
/// # References
///
/// Method: `docs/methods/alfano.md#pc_orientation_bounds`.
/// Source alfano2005 (algorithm): Alfano, S.. (2005). A Numerical Implementation of Spherical Object Collision Probability. container The Journal of the Astronautical Sciences. volume 53. issue 1. pages 103-109. doi:10.1007/bf03546397. Locator: missing. Read: no text of this work was read.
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
///
/// # References
///
/// Method: `docs/methods/alfano.md#pc_max_major_axis`.
/// Source alfano2005 (algorithm): Alfano, S.. (2005). A Numerical Implementation of Spherical Object Collision Probability. container The Journal of the Astronautical Sciences. volume 53. issue 1. pages 103-109. doi:10.1007/bf03546397. Locator: missing. Read: no text of this work was read.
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
///
/// # References
///
/// Method: `docs/methods/alfano.md#pc_max_orientation_scale`.
/// Source alfano2005 (algorithm): Alfano, S.. (2005). A Numerical Implementation of Spherical Object Collision Probability. container The Journal of the Astronautical Sciences. volume 53. issue 1. pages 103-109. doi:10.1007/bf03546397. Locator: missing. Read: no text of this work was read.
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
///
/// # References
///
/// Method: `docs/methods/alfano.md#pc_small_radius_scaled`.
/// Source alfano2005 (algorithm): Alfano, S.. (2005). A Numerical Implementation of Spherical Object Collision Probability. container The Journal of the Astronautical Sciences. volume 53. issue 1. pages 103-109. doi:10.1007/bf03546397. Locator: missing. Read: no text of this work was read.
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
///
/// # References
///
/// Method: `docs/methods/alfano.md#pc_dilution_scales`.
/// Source alfano2005 (algorithm): Alfano, S.. (2005). A Numerical Implementation of Spherical Object Collision Probability. container The Journal of the Astronautical Sciences. volume 53. issue 1. pages 103-109. doi:10.1007/bf03546397. Locator: missing. Read: no text of this work was read.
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

// ---- uncertain forms ----------------------------------------------------------------------

const NAMES: [&str; 6] = ["xm", "zm", "sxx", "sxz", "szz", "r"];
const NO_SLOPE: Unavailable = Unavailable {
    reason: "an input has no finite derivative",
};

/// Which pole of the formula needs a `near_limit` warning.
#[derive(Clone, Copy, PartialEq)]
enum Pole {
    None,
    Rho,
    Q,
}

/// Values and derivatives of the pieces that the uncertain forms share (all in f64).
struct Ctx {
    u: [f64; 6],
    lower: [[f64; 6]; 6],
    any_u: bool,
    exact_ok: bool,
    blocked: bool,
    warning: Option<uncertain::Warning>,
    det: f64,
    q: f64,
    ds: [f64; 6],
    dq: [f64; 6],
    rho: f64,
    drho: [f64; 6],
    s1: f64,
    s2: f64,
    ds1: [f64; 6],
    ds2: [f64; 6],
}

/// Read an element, or 0 when the index is out of range (never the case for the fixed arrays).
fn at(a: &[f64], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(0.0)
}

fn ctx<T: UncertainFloat>(
    values: [T; 6],
    deviations: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
    exact_ok: bool,
    eigen: bool,
    pole: Pole,
) -> Result<Ctx, UncertainError> {
    let u = uncertain::inputs(deviations, NAMES)?;
    let lower = uncertain::factor(correlation)?;
    let [xm, zm, sxx, sxz, szz, r] = values.map(Float::to_f64);
    let det = sxx * szz - sxz * sxz;
    let q = xm * xm * szz - 2.0 * xm * zm * sxz + zm * zm * sxx;
    let ds = [0.0, 0.0, szz, -2.0 * sxz, sxx, 0.0];
    let dq = [
        2.0 * (xm * szz - zm * sxz),
        2.0 * (zm * sxx - xm * sxz),
        zm * zm,
        -2.0 * xm * zm,
        xm * xm,
        0.0,
    ];
    let any_u = u.iter().any(|&x| x > 0.0);
    let rho = libm::hypot(xm, zm);
    let drho = if rho > 0.0 {
        [xm / rho, zm / rho, 0.0, 0.0, 0.0, 0.0]
    } else {
        [0.0; 6]
    };
    let h = 0.5 * (sxx - szz);
    let s = libm::hypot(h, sxz);
    let m = f64::midpoint(sxx, szz);
    let (l1, l2) = (m + s, m - s);
    let (gh, gz) = if s > 0.0 {
        (h / s, sxz / s)
    } else {
        (0.0, 0.0)
    };
    let dl1 = [0.0, 0.0, 0.5 + 0.5 * gh, gz, 0.5 - 0.5 * gh, 0.0];
    let dl2 = [0.0, 0.0, 0.5 - 0.5 * gh, -gz, 0.5 + 0.5 * gh, 0.0];
    let (s1, s2) = (libm::sqrt(l1), libm::sqrt(l2));
    let ds1 = dl1.map(|x| x / (2.0 * s1));
    let ds2 = dl2.map(|x| x / (2.0 * s2));
    let blocked = eigen && s == 0.0 && (any_u || !exact_ok);
    let mut warning = None;
    if u[5] > 0.0 && r - 2.0 * u[5] <= 0.0 {
        warning = Some(uncertain::warning("r"));
    }
    let near_iso = s > 0.0 && s <= 2.0 * libm::hypot(f64::midpoint(u[2], u[4]), u[3]);
    if warning.is_none() && eigen && any_u && near_iso {
        warning = Some(uncertain::warning("sxz"));
    }
    if warning.is_none() && any_u {
        let (at, sd) = match pole {
            Pole::None => (0.0, 1.0),
            Pole::Rho => (rho, libm::hypot(u[0], u[1])),
            Pole::Q => (q, uncertain::deviation(dq, u, &lower).unwrap_or(0.0)),
        };
        if pole != Pole::None && at <= 2.0 * sd {
            warning = Some(uncertain::warning("xm"));
        }
    }
    Ok(Ctx {
        u,
        lower,
        any_u,
        exact_ok,
        blocked,
        warning,
        det,
        q,
        ds,
        dq,
        rho,
        drho,
        s1,
        s2,
        ds1,
        ds2,
    })
}

fn field<T: UncertainFloat, const N: usize>(
    c: &Ctx,
    value: T,
    g: [f64; N],
    u: [f64; N],
    lower: &[[f64; N]; N],
) -> Result<Propagated<T, N>, Unavailable> {
    if c.blocked {
        return Err(Unavailable {
            reason: "no single slope where sxx = szz and sxz = 0",
        });
    }
    if c.exact_ok && !c.any_u {
        return Ok(exact_result(value));
    }
    uncertain::finish(value, g, u, lower, c.warning).map_err(|_| NO_SLOPE)
}

fn exact_result<T: UncertainFloat, const N: usize>(value: T) -> Propagated<T, N> {
    Propagated {
        output: Uncertain {
            value,
            std_dev: T::ZERO,
            warning: None,
        },
        gradient: [T::ZERO; N],
    }
}

/// The two outputs of the `pc_max_*_u` forms; each is available or has a reason.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct PcMaxUncertain<T> {
    /// The largest probability.
    pub pc: Field<T>,
    /// The scale factor where it occurs.
    pub k: Field<T>,
}

/// The two outputs of the `pc_max_*_propagate` forms, each with its gradient over `xm zm sxx sxz szz r`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct PcMaxPropagated<T> {
    /// The largest probability.
    pub pc: Result<Propagated<T, 6>, Unavailable>,
    /// The scale factor where it occurs.
    pub k: Result<Propagated<T, 6>, Unavailable>,
}

/// The two ends of [`pc_orientation_bounds_u`] or of [`pc_dilution_scales_u`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct PairUncertain<T> {
    /// The lower end.
    pub lo: Field<T>,
    /// The upper end.
    pub hi: Field<T>,
}

/// The two ends of the `_propagate` forms of a pair, with a gradient of `N` inputs each.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct PairPropagated<T, const N: usize> {
    /// The lower end.
    pub lo: Result<Propagated<T, N>, Unavailable>,
    /// The upper end.
    pub hi: Result<Propagated<T, N>, Unavailable>,
}

fn pair_u<T, const N: usize>(p: PairPropagated<T, N>) -> PairUncertain<T> {
    PairUncertain {
        lo: p.lo.map(|x| x.output),
        hi: p.hi.map(|x| x.output),
    }
}

fn max_u<T>(p: PcMaxPropagated<T>) -> PcMaxUncertain<T> {
    PcMaxUncertain {
        pc: p.pc.map(|x| x.output),
        k: p.k.map(|x| x.output),
    }
}

fn encounter<T: Float>(v: [T; 6]) -> Encounter<T> {
    Encounter {
        xm: v[0],
        zm: v[1],
        sxx: v[2],
        sxz: v[3],
        szz: v[4],
    }
}

fn max_small_radius_uncertain<T: UncertainFloat>(
    values: [T; 6],
    dev: [T; 6],
    corr: Option<[[T; 6]; 6]>,
    exact_ok: bool,
) -> Result<PcMaxPropagated<T>, UncertainError> {
    let m = pc_max_small_radius(encounter(values), values[5])?;
    let c = ctx(values, dev, corr, exact_ok, false, Pole::Q)?;
    let (r, pc, k) = (values[5].to_f64(), m.pc.to_f64(), m.k.to_f64());
    let gp: [f64; 6] = core::array::from_fn(|i| {
        pc * (if i == 5 { 2.0 / r } else { 0.0 } + at(&c.ds, i) / (2.0 * c.det)
            - at(&c.dq, i) / c.q)
    });
    let gk: [f64; 6] =
        core::array::from_fn(|i| 0.5 * k * (at(&c.dq, i) / c.q - at(&c.ds, i) / c.det));
    Ok(PcMaxPropagated {
        pc: field(&c, m.pc, gp, c.u, &c.lower),
        k: field(&c, m.k, gk, c.u, &c.lower),
    })
}

fn major_uncertain<T: UncertainFloat>(
    values: [T; 6],
    dev: [T; 6],
    corr: Option<[[T; 6]; 6]>,
    exact_ok: bool,
    scale: bool,
) -> Result<PcMaxPropagated<T>, UncertainError> {
    let e = encounter(values);
    let m = if scale {
        pc_max_orientation_scale(e, values[5])?
    } else {
        pc_max_major_axis(e, values[5])?
    };
    let c = ctx(values, dev, corr, exact_ok, true, Pole::Rho)?;
    let (r, pc, k) = (values[5].to_f64(), m.pc.to_f64(), m.k.to_f64());
    let gp: [f64; 6] = core::array::from_fn(|i| {
        let dr = if i == 5 { 2.0 / r } else { 0.0 };
        if scale {
            pc * (dr - 2.0 * at(&c.drho, i) / c.rho + at(&c.ds1, i) / c.s1 - at(&c.ds2, i) / c.s2)
        } else {
            pc * (dr - at(&c.drho, i) / c.rho - at(&c.ds2, i) / c.s2)
        }
    });
    let gk: [f64; 6] =
        core::array::from_fn(|i| k * (at(&c.drho, i) / c.rho - at(&c.ds1, i) / c.s1));
    Ok(PcMaxPropagated {
        pc: field(&c, m.pc, gp, c.u, &c.lower),
        k: field(&c, m.k, gk, c.u, &c.lower),
    })
}

fn bounds_uncertain<T: UncertainFloat>(
    values: [T; 6],
    dev: [T; 6],
    corr: Option<[[T; 6]; 6]>,
    exact_ok: bool,
) -> Result<PairPropagated<T, 6>, UncertainError> {
    let [lo, hi] = pc_orientation_bounds(encounter(values), values[5])?;
    let c = ctx(values, dev, corr, exact_ok, true, Pole::None)?;
    let r = values[5].to_f64();
    // value = r^2 exp(-rho^2 / (2 s^2)) / (2 s s_other)
    let side = |value: T, s: f64, other: f64, ds_side: &[f64; 6], ds_other: &[f64; 6]| {
        let g: [f64; 6] = core::array::from_fn(|i| {
            let dr = if i == 5 { 2.0 / r } else { 0.0 };
            let l = dr - at(ds_side, i) / s - at(ds_other, i) / other
                + (c.rho * c.rho / (s * s)) * (at(ds_side, i) / s)
                - c.rho * at(&c.drho, i) / (s * s);
            value.to_f64() * l
        });
        field(&c, value, g, c.u, &c.lower)
    };
    // lo uses the minor deviation in the exponent, hi the major one.
    Ok(PairPropagated {
        lo: side(lo, c.s2, c.s1, &c.ds2, &c.ds1),
        hi: side(hi, c.s1, c.s2, &c.ds1, &c.ds2),
    })
}

/// Return the largest small-radius probability and its scale, from measured inputs.
/// # Usage
/// Arguments are `xm zm sxx sxz szz r`, in the order of [`pc_max_small_radius`] (the encounter
/// fields one by one). A warning means the miss distance is within two standard deviations of 0
/// (a pole) or `r` is within two standard deviations of 0.
/// # Errors
/// The plain error, an invalid standard deviation, or unavailable.
/// # Examples
/// ```
/// use ricemath_conjunction::{alfano::pc_max_small_radius_u, uncertain::Measured};
/// let m = |v: f64| Measured::exact(v);
/// let p = pc_max_small_radius_u(m(1.0), m(0.0), m(1.0), m(0.0), m(1.0), m(0.1)).unwrap();
/// assert_eq!(p.pc.unwrap().std_dev, 0.0);
/// ```
/// # See also
/// [`pc_max_small_radius`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `pc_max_small_radius`; see its entry.
pub fn pc_max_small_radius_u<T: UncertainFloat>(
    xm: Measured<T>,
    zm: Measured<T>,
    sxx: Measured<T>,
    sxz: Measured<T>,
    szz: Measured<T>,
    r: Measured<T>,
) -> Result<PcMaxUncertain<T>, UncertainError> {
    let a = [xm, zm, sxx, sxz, szz, r];
    max_small_radius_uncertain(a.map(Measured::value), a.map(Measured::std_dev), None, true)
        .map(max_u)
}

/// Return the gradients and correlated uncertainty of [`pc_max_small_radius`].
/// # Usage
/// Input order is `xm zm sxx sxz szz r`; the gradient holds all six partial derivatives.
/// # Errors
/// As [`pc_max_small_radius_u`], and a correlation matrix that is not valid.
/// # Examples
/// ```
/// use ricemath_conjunction::alfano::pc_max_small_radius_propagate;
/// let v = [1.0_f64, 0.0, 1.0, 0.0, 1.0, 0.1];
/// let p = pc_max_small_radius_propagate(v, [0.0; 6], None).unwrap();
/// assert_eq!(p.pc.unwrap().output.std_dev, 0.0);
/// ```
/// # See also
/// [`pc_max_small_radius`].
///
/// # References
///
/// Same method as `pc_max_small_radius`; see its entry.
pub fn pc_max_small_radius_propagate<T: UncertainFloat>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<PcMaxPropagated<T>, UncertainError> {
    max_small_radius_uncertain(values, std_dev, correlation, false)
}

/// Return the bounds over orientations with their uncertainties, from measured inputs.
/// # Usage
/// Arguments as [`pc_max_small_radius_u`]. Both ends are unavailable where `sxx = szz` and
/// `sxz = 0` (no single slope); a warning means `sxx szz sxz` are within two standard deviations
/// of that point, or `r` of 0.
/// # Errors
/// The plain error, an invalid standard deviation, or unavailable.
/// # Examples
/// ```
/// use ricemath_conjunction::{alfano::pc_orientation_bounds_u, uncertain::Measured};
/// let m = |v: f64| Measured::exact(v);
/// let p = pc_orientation_bounds_u(m(1.0), m(0.0), m(4.0), m(0.0), m(1.0), m(0.1)).unwrap();
/// assert_eq!(p.lo.unwrap().std_dev, 0.0);
/// ```
/// # See also
/// [`pc_orientation_bounds`].
///
/// # References
///
/// Same method as `pc_orientation_bounds`; see its entry.
pub fn pc_orientation_bounds_u<T: UncertainFloat>(
    xm: Measured<T>,
    zm: Measured<T>,
    sxx: Measured<T>,
    sxz: Measured<T>,
    szz: Measured<T>,
    r: Measured<T>,
) -> Result<PairUncertain<T>, UncertainError> {
    let a = [xm, zm, sxx, sxz, szz, r];
    bounds_uncertain(a.map(Measured::value), a.map(Measured::std_dev), None, true).map(pair_u)
}

/// Return the gradients and correlated uncertainty of [`pc_orientation_bounds`].
/// # Usage
/// Input order is `xm zm sxx sxz szz r`.
/// # Errors
/// As [`pc_orientation_bounds_u`], and a correlation matrix that is not valid.
/// # Examples
/// ```
/// use ricemath_conjunction::alfano::pc_orientation_bounds_propagate;
/// let v = [1.0_f64, 0.0, 4.0, 0.0, 1.0, 0.1];
/// assert!(pc_orientation_bounds_propagate(v, [0.0; 6], None).unwrap().hi.is_ok());
/// ```
/// # See also
/// [`pc_orientation_bounds`].
///
/// # References
///
/// Same method as `pc_orientation_bounds`; see its entry.
pub fn pc_orientation_bounds_propagate<T: UncertainFloat>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<PairPropagated<T, 6>, UncertainError> {
    bounds_uncertain(values, std_dev, correlation, false)
}

/// Return the major-axis maximum and its scale with their uncertainties, from measured inputs.
/// # Usage
/// Arguments as [`pc_max_small_radius_u`]. Outputs are unavailable where `sxx = szz` and
/// `sxz = 0`; a warning means the miss distance, `r` or that point is within two standard
/// deviations.
/// # Errors
/// The plain error, an invalid standard deviation, or unavailable.
/// # Examples
/// ```
/// use ricemath_conjunction::{alfano::pc_max_major_axis_u, uncertain::Measured};
/// let m = |v: f64| Measured::exact(v);
/// let p = pc_max_major_axis_u(m(1.0), m(0.0), m(4.0), m(0.0), m(1.0), m(0.1)).unwrap();
/// assert_eq!(p.k.unwrap().std_dev, 0.0);
/// ```
/// # See also
/// [`pc_max_major_axis`].
///
/// # References
///
/// Same method as `pc_max_major_axis`; see its entry.
pub fn pc_max_major_axis_u<T: UncertainFloat>(
    xm: Measured<T>,
    zm: Measured<T>,
    sxx: Measured<T>,
    sxz: Measured<T>,
    szz: Measured<T>,
    r: Measured<T>,
) -> Result<PcMaxUncertain<T>, UncertainError> {
    let a = [xm, zm, sxx, sxz, szz, r];
    major_uncertain(
        a.map(Measured::value),
        a.map(Measured::std_dev),
        None,
        true,
        false,
    )
    .map(max_u)
}

/// Return the gradients and correlated uncertainty of [`pc_max_major_axis`].
/// # Usage
/// Input order is `xm zm sxx sxz szz r`.
/// # Errors
/// As [`pc_max_major_axis_u`], and a correlation matrix that is not valid.
/// # Examples
/// ```
/// use ricemath_conjunction::alfano::pc_max_major_axis_propagate;
/// let v = [1.0_f64, 0.0, 4.0, 0.0, 1.0, 0.1];
/// assert!(pc_max_major_axis_propagate(v, [0.0; 6], None).unwrap().pc.is_ok());
/// ```
/// # See also
/// [`pc_max_major_axis`].
///
/// # References
///
/// Same method as `pc_max_major_axis`; see its entry.
pub fn pc_max_major_axis_propagate<T: UncertainFloat>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<PcMaxPropagated<T>, UncertainError> {
    major_uncertain(values, std_dev, correlation, false, false)
}

/// Return the orientation-and-scale maximum and its scale with their uncertainties.
/// # Usage
/// Arguments and warnings as [`pc_max_major_axis_u`].
/// # Errors
/// The plain error, an invalid standard deviation, or unavailable.
/// # Examples
/// ```
/// use ricemath_conjunction::{alfano::pc_max_orientation_scale_u, uncertain::Measured};
/// let m = |v: f64| Measured::exact(v);
/// let p = pc_max_orientation_scale_u(m(1.0), m(0.0), m(4.0), m(0.0), m(1.0), m(0.1)).unwrap();
/// assert_eq!(p.pc.unwrap().std_dev, 0.0);
/// ```
/// # See also
/// [`pc_max_orientation_scale`].
///
/// # References
///
/// Same method as `pc_max_orientation_scale`; see its entry.
pub fn pc_max_orientation_scale_u<T: UncertainFloat>(
    xm: Measured<T>,
    zm: Measured<T>,
    sxx: Measured<T>,
    sxz: Measured<T>,
    szz: Measured<T>,
    r: Measured<T>,
) -> Result<PcMaxUncertain<T>, UncertainError> {
    let a = [xm, zm, sxx, sxz, szz, r];
    major_uncertain(
        a.map(Measured::value),
        a.map(Measured::std_dev),
        None,
        true,
        true,
    )
    .map(max_u)
}

/// Return the gradients and correlated uncertainty of [`pc_max_orientation_scale`].
/// # Usage
/// Input order is `xm zm sxx sxz szz r`.
/// # Errors
/// As [`pc_max_orientation_scale_u`], and a correlation matrix that is not valid.
/// # Examples
/// ```
/// use ricemath_conjunction::alfano::pc_max_orientation_scale_propagate;
/// let v = [1.0_f64, 0.0, 4.0, 0.0, 1.0, 0.1];
/// assert!(pc_max_orientation_scale_propagate(v, [0.0; 6], None).unwrap().k.is_ok());
/// ```
/// # See also
/// [`pc_max_orientation_scale`].
///
/// # References
///
/// Same method as `pc_max_orientation_scale`; see its entry.
pub fn pc_max_orientation_scale_propagate<T: UncertainFloat>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<PcMaxPropagated<T>, UncertainError> {
    major_uncertain(values, std_dev, correlation, false, true)
}

fn scaled_uncertain<T: UncertainFloat>(
    values: [T; 7],
    deviations: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<Propagated<T, 7>, UncertainError> {
    let names = ["xm", "zm", "sxx", "sxz", "szz", "r", "k"];
    let u = uncertain::inputs(deviations, names)?;
    let lower = uncertain::factor(correlation)?;
    let [xm, zm, sxx, sxz, szz, r, k] = values;
    let nominal = pc_small_radius_scaled(encounter([xm, zm, sxx, sxz, szz, r]), r, k)?;
    let [xm, zm, sxx, sxz, szz, r, k] = values.map(Float::to_f64);
    let det = sxx * szz - sxz * sxz;
    let q = xm * xm * szz - 2.0 * xm * zm * sxz + zm * zm * sxx;
    let ds = [0.0, 0.0, szz, -2.0 * sxz, sxx, 0.0, 0.0];
    let dq = [
        2.0 * (xm * szz - zm * sxz),
        2.0 * (zm * sxx - xm * sxz),
        zm * zm,
        -2.0 * xm * zm,
        xm * xm,
        0.0,
        0.0,
    ];
    let k2 = k * k;
    let x = 0.5 * q / (det * k2);
    let y = r * r / (2.0 * k2 * libm::sqrt(det));
    let w = libm::exp(-x);
    let gradient: [f64; 7] = core::array::from_fn(|i| match i {
        5 => w * y * 2.0 / r,
        6 => w * y * (-2.0 + 2.0 * x) / k,
        _ => {
            let gx = 0.5 * (at(&dq, i) - q / det * at(&ds, i)) / (det * k2);
            let gy = -y * at(&ds, i) / (2.0 * det);
            w * (gy - y * gx)
        }
    });
    let mut warning = None;
    for (i, name) in names.iter().enumerate().skip(5) {
        if warning.is_none()
            && at(&u, i) > 0.0
            && values.get(i).map_or(0.0, |v| v.to_f64()) - 2.0 * at(&u, i) <= 0.0
        {
            warning = Some(uncertain::warning(name));
        }
    }
    uncertain::finish(nominal, gradient, u, &lower, warning)
}

/// Return the scaled small-radius probability and its uncertainty, from measured inputs.
/// # Usage
/// Arguments are `xm zm sxx sxz szz r k`, in the order of [`pc_small_radius_scaled`] (the
/// encounter fields one by one). A warning means `r` or `k` is within two standard deviations of 0.
/// # Errors
/// The plain error, an invalid standard deviation, or unavailable.
/// # Examples
/// ```
/// use ricemath_conjunction::{alfano::pc_small_radius_scaled_u, uncertain::Measured};
/// let m = |v: f64| Measured::exact(v);
/// let p = pc_small_radius_scaled_u(m(1.0), m(0.0), m(1.0), m(0.0), m(1.0), m(0.1), m(2.0)).unwrap();
/// assert_eq!(p.std_dev, 0.0);
/// ```
/// # See also
/// [`pc_small_radius_scaled`].
///
/// # References
///
/// Same method as `pc_small_radius_scaled`; see its entry.
pub fn pc_small_radius_scaled_u<T: UncertainFloat>(
    xm: Measured<T>,
    zm: Measured<T>,
    sxx: Measured<T>,
    sxz: Measured<T>,
    szz: Measured<T>,
    r: Measured<T>,
    k: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let a = [xm, zm, sxx, sxz, szz, r, k];
    scaled_uncertain(a.map(Measured::value), a.map(Measured::std_dev), None).map(|p| p.output)
}

/// Return the full gradient and correlated uncertainty of [`pc_small_radius_scaled`].
/// # Usage
/// Input order is `xm zm sxx sxz szz r k`.
/// # Errors
/// As [`pc_small_radius_scaled_u`], and a correlation matrix that is not valid.
/// # Examples
/// ```
/// use ricemath_conjunction::alfano::pc_small_radius_scaled_propagate;
/// let v = [1.0_f64, 0.0, 1.0, 0.0, 1.0, 0.1, 2.0];
/// assert_eq!(pc_small_radius_scaled_propagate(v, [0.0; 7], None).unwrap().output.std_dev, 0.0);
/// ```
/// # See also
/// [`pc_small_radius_scaled`].
///
/// # References
///
/// Same method as `pc_small_radius_scaled`; see its entry.
pub fn pc_small_radius_scaled_propagate<T: UncertainFloat>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<Propagated<T, 7>, UncertainError> {
    scaled_uncertain(values, std_dev, correlation)
}

fn dilution_uncertain<T: UncertainFloat>(
    values: [T; 7],
    deviations: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
    exact_ok: bool,
) -> Result<PairPropagated<T, 7>, UncertainError> {
    let names = ["xm", "zm", "sxx", "sxz", "szz", "r", "threshold"];
    let [xm, zm, sxx, sxz, szz, r, th] = values;
    let enc = encounter([xm, zm, sxx, sxz, szz, r]);
    let [lo, hi] = pc_dilution_scales(enc, r, th)?;
    let u = uncertain::inputs(deviations, names)?;
    let lower = uncertain::factor(correlation)?;
    let m = pc_max_small_radius(enc, r)?;
    let any_u = u.iter().any(|&x| x > 0.0);
    let [xm, zm, sxx, sxz, szz, r, th] = values.map(Float::to_f64);
    let det = sxx * szz - sxz * sxz;
    let q = xm * xm * szz - 2.0 * xm * zm * sxz + zm * zm * sxx;
    let ds = [0.0, 0.0, szz, -2.0 * sxz, sxx, 0.0, 0.0];
    let dq = [
        2.0 * (xm * szz - zm * sxz),
        2.0 * (zm * sxx - xm * sxz),
        zm * zm,
        -2.0 * xm * zm,
        xm * xm,
        0.0,
        0.0,
    ];
    let b = 0.5 * q / det;
    // F = ln A - B / k^2 - 2 ln k - ln T = 0 with A = r^2 / (2 sqrt(det)); dk = -F_p / F_k.
    let grad = |kk: f64| -> [f64; 7] {
        let fk = 2.0 * b / (kk * kk * kk) - 2.0 / kk;
        core::array::from_fn(|i| {
            let mut fp = -at(&ds, i) / (2.0 * det)
                - 0.5 * (at(&dq, i) - q / det * at(&ds, i)) / (det * kk * kk);
            if i == 5 {
                fp += 2.0 / r;
            }
            if i == 6 {
                fp -= 1.0 / th;
            }
            -fp / fk
        })
    };
    // gradient of ln(pmax / T), for the warning near the maximum
    let gl: [f64; 7] = core::array::from_fn(|i| {
        (if i == 5 { 2.0 / r } else { 0.0 }) + at(&ds, i) / (2.0 * det)
            - at(&dq, i) / q
            - if i == 6 { 1.0 / th } else { 0.0 }
    });
    let mut warning = None;
    for i in [5, 6] {
        if warning.is_none()
            && at(&u, i) > 0.0
            && values.get(i).map_or(0.0, |v| v.to_f64()) - 2.0 * at(&u, i) <= 0.0
        {
            warning = Some(uncertain::warning(names.get(i).copied().unwrap_or("")));
        }
    }
    if any_u && warning.is_none() {
        let gap = libm::log(m.pc.to_f64() / th);
        if gap <= 2.0 * uncertain::deviation(gl, u, &lower).unwrap_or(0.0) {
            warning = Some(uncertain::warning("threshold"));
        }
    }
    let f = |value: T| {
        if exact_ok && !any_u {
            return Ok(exact_result(value));
        }
        let g = grad(value.to_f64());
        uncertain::finish(value, g, u, &lower, warning).map_err(|_| NO_SLOPE)
    };
    Ok(PairPropagated {
        lo: f(lo),
        hi: f(hi),
    })
}

/// Return the two dilution scales with their uncertainties, from measured inputs.
/// # Usage
/// Arguments are `xm zm sxx sxz szz r threshold`, in the order of [`pc_dilution_scales`] (the
/// encounter fields one by one). The derivative is implicit, from the equation that the scale
/// solves. At a threshold equal to the maximum both ends are unavailable (infinite slope); within
/// two standard deviations of it, or with `r` or `threshold` within two standard deviations of 0,
/// the result carries a warning.
/// # Errors
/// The plain error, an invalid standard deviation, or unavailable.
/// # Examples
/// ```
/// use ricemath_conjunction::{alfano::pc_dilution_scales_u, uncertain::Measured};
/// let m = |v: f64| Measured::exact(v);
/// let p = pc_dilution_scales_u(m(1.0), m(0.0), m(1.0), m(0.0), m(1.0), m(0.1), m(0.001)).unwrap();
/// assert_eq!(p.lo.unwrap().std_dev, 0.0);
/// ```
/// # See also
/// [`pc_dilution_scales`].
///
/// # References
///
/// Same method as `pc_dilution_scales`; see its entry.
pub fn pc_dilution_scales_u<T: UncertainFloat>(
    xm: Measured<T>,
    zm: Measured<T>,
    sxx: Measured<T>,
    sxz: Measured<T>,
    szz: Measured<T>,
    r: Measured<T>,
    threshold: Measured<T>,
) -> Result<PairUncertain<T>, UncertainError> {
    let a = [xm, zm, sxx, sxz, szz, r, threshold];
    dilution_uncertain(a.map(Measured::value), a.map(Measured::std_dev), None, true).map(pair_u)
}

/// Return the gradients and correlated uncertainty of [`pc_dilution_scales`].
/// # Usage
/// Input order is `xm zm sxx sxz szz r threshold`.
/// # Errors
/// As [`pc_dilution_scales_u`], and a correlation matrix that is not valid.
/// # Examples
/// ```
/// use ricemath_conjunction::alfano::pc_dilution_scales_propagate;
/// let v = [1.0_f64, 0.0, 1.0, 0.0, 1.0, 0.1, 0.001];
/// assert!(pc_dilution_scales_propagate(v, [0.0; 7], None).unwrap().hi.is_ok());
/// ```
/// # See also
/// [`pc_dilution_scales`].
///
/// # References
///
/// Same method as `pc_dilution_scales`; see its entry.
pub fn pc_dilution_scales_propagate<T: UncertainFloat>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<PairPropagated<T, 7>, UncertainError> {
    dilution_uncertain(values, std_dev, correlation, false)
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
