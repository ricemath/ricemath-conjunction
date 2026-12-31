//! The probability that a standard normal variable is in an interval: `Phi(hi) - Phi(lo)`,
//! with no cancellation in the tails or for a short interval. Two forms: by the bounds
//! ([`normal_interval`]) and by the centre and the half width ([`normal_centred`]).
//!
//! Row: seed. Spec: `spec/normal.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `normal_interval` and `normal_centred`. The row modules of the
//! probability of collision (`foster`, `square`) call [`normal_centred`] for the normal mass of
//! a chord or a side: a caller that has the centre and the half width gives them directly, so
//! the width is not lost by the subtraction of two near bounds.
//!
//! ```text
//! normal_interval: c = lo/2 + hi/2,  h = hi/2 - lo/2    (both bounds finite)
//! normal_centred:  lo = c - h,  hi = c + h
//! h <= 1/8 and |c| h <= 1:  2 h phi(c) sum_{n even} He_n(c) h^n / (n + 1)!
//!                           (He_0 = 1, He_1 = c, He_{n+1} = c He_n - n He_{n-1};
//!                            2 h phi(c) = h (1/sqrt 2) (2/sqrt pi) exp(-c^2 / 2);
//!                            stop after the first even term at most EPSILON times the sum,
//!                            at most n = 60)
//! else lo >= 0:             (erfc(lo / sqrt 2) - erfc(hi / sqrt 2)) / 2
//! else hi <= 0:             (erfc(-hi / sqrt 2) - erfc(-lo / sqrt 2)) / 2
//! else:                     (erf(hi / sqrt 2) - erf(lo / sqrt 2)) / 2
//! ```
//!
//! The series is the Taylor series of the integral of the density about the midpoint (the
//! derivatives of the density are `He_n(c) phi(c)`). The textbook form `(erf(hi / sqrt 2) -
//! erf(lo / sqrt 2)) / 2` cancels in the tails and for a short interval (design point C8 of
//! `PLAN.md`). `lo` may be `-inf` and `hi` may be `+inf`.

use crate::error::{Error, check_finite, check_non_negative, invalid, no_value, value};
use crate::float::Float;

/// `2 h phi(c) sum_{n even} He_n(c) h^n / (n + 1)!` (the short-interval series).
fn series<T: Float>(c: T, h: T) -> T {
    let (mut he_prev, mut he) = (T::ONE, c);
    let mut f = h * T::HALF;
    let mut sum = T::ONE;
    for n in 1_u16..60 {
        let next = c * he - T::from(n) * he_prev;
        (he_prev, he) = (he, next);
        f = f * h / T::from(n + 2);
        if n % 2 == 1 {
            let term = he * f;
            sum = sum + term;
            if term.abs() <= T::EPSILON * sum.abs() {
                break;
            }
        }
    }
    h * T::FRAC_1_SQRT_2 * T::FRAC_2_SQRT_PI * (-(c * c) * T::HALF).exp() * sum
}

/// The mass of `[lo, hi]` with its centre `c` and half width `h` (no input check).
fn mass<T: Float>(lo: T, hi: T, c: T, h: T) -> Result<T, Error> {
    if c.is_finite() && h.is_finite() && h * T::from(8) <= T::ONE && c.abs() * h <= T::ONE {
        return value(series(c, h));
    }
    let s = T::FRAC_1_SQRT_2;
    let p = if lo >= T::ZERO {
        (lo * s).erfc() - (hi * s).erfc()
    } else if hi <= T::ZERO {
        (-(hi * s)).erfc() - (-(lo * s)).erfc()
    } else {
        (hi * s).erf() - (lo * s).erf()
    };
    value(p * T::HALF)
}

/// Tells you how much of a bell curve lies between two values. Use it when you need the chance that
/// a standard normal random value falls in a range.
///
/// The probability `Phi(hi) - Phi(lo)` that a standard normal variable is between `lo` and
/// `hi`.
///
/// # Usage
///
/// Use this for standard normal mass given lower and upper bounds; use
/// [`crate::normal_centred`] when the centre and half width are already known.
/// Bounds are dimensionless standard-normal coordinates, not physical lengths.
/// Require `hi >= lo` and neither bound NaN; infinite bounds are allowed.
/// Equal bounds return zero. Standardize physical bounds by their mean and deviation first.
/// For a very short interval, avoid forming two nearly equal bounds from a centre and width.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"lo"` or `"hi"` when it is `NaN`, `"hi"` when `hi < lo`;
/// [`Error::NoValue`] when the result is not finite (it does not occur for valid inputs).
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::normal_interval;
/// assert_eq!(normal_interval(f64::NEG_INFINITY, f64::INFINITY).unwrap(), 1.0);
/// assert_eq!(normal_interval(0.0_f64, f64::INFINITY).unwrap(), 0.5);
/// let p = normal_interval(-1.0_f64, 1.0).unwrap();
/// assert!((p - 0.682_689_492_137_085_9).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use [`crate::normal_centred`] when you know the centre and the half width of the range.
/// [`normal_upper_tail`], [`normal_quantile`] and [`normal_upper_quantile`] cover single bounds and
/// the inverse question. [`crate::pc_equal_area_square`] and [`crate::pc_foster`] use the centred
/// form. The curve is the [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution);
/// the method uses the [error function](https://en.wikipedia.org/wiki/Error_function).
///
/// # See also
///
/// - [`crate::normal_centred`]: accepts centre and half width without subtracting near bounds.
/// - [`crate::pc_equal_area_square`]: multiplies two standardized normal masses.
///
/// # References
///
/// Method: `docs/methods/normal.md#normal_interval`.
/// No outside source is named for this method.
pub fn normal_interval<T: Float>(lo: T, hi: T) -> Result<T, Error> {
    if lo.is_nan() {
        return Err(invalid("lo", "must not be NaN"));
    }
    if hi.is_nan() {
        return Err(invalid("hi", "must not be NaN"));
    }
    if hi < lo {
        return Err(invalid("hi", "must be at least lo"));
    }
    if hi == lo {
        return Ok(T::ZERO);
    }
    mass(
        lo,
        hi,
        lo * T::HALF + hi * T::HALF,
        hi * T::HALF - lo * T::HALF,
    )
}

/// Tells you how much of a bell curve lies within a given distance of a centre. Use it when you
/// know the middle and the half width of the range.
///
/// The probability `Phi(centre + half) - Phi(centre - half)` that a standard normal variable is
/// within `half` of `centre`.
///
/// # Usage
///
/// Use this when a standard normal interval is specified by its centre and half width;
/// use [`crate::normal_interval`] for existing bounds or infinite endpoints.
/// `centre` must be finite; `half` must be finite and nonnegative. Both are dimensionless
/// standard-normal coordinates. Zero half width returns zero.
/// Pass half the full interval width, not the full width; standardize physical inputs first.
/// Giving the half width directly preserves short intervals that near-equal bounds would lose.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"centre"` when it is not finite, `"half"` when it is not finite or
/// less than 0; [`Error::NoValue`] when the result is not finite (it does not occur for valid
/// inputs).
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::{normal_centred, normal_interval};
/// assert_eq!(normal_centred(0.0_f64, 0.0).unwrap(), 0.0);
/// let a = normal_centred(0.5_f64, 0.25).unwrap();
/// let b = normal_interval(0.25_f64, 0.75).unwrap();
/// assert!((a - b).abs() <= 4.0 * f64::EPSILON * b);
/// ```
///
/// # How it fits
///
/// It gives the same answer as [`crate::normal_interval`] with bounds `centre - half` and `centre +
/// half`, but it keeps short intervals exact. [`crate::pc_foster`] and
/// [`crate::pc_equal_area_square`] call it for each chord or side. See [normal
/// distribution](https://en.wikipedia.org/wiki/Normal_distribution).
///
/// # See also
///
/// - [`crate::normal_interval`]: interval mass from lower and upper bounds, including infinity.
/// - [`crate::pc_foster`]: uses centred normal masses for disk chords.
/// - [`crate::pc_equal_area_square`]: uses centred normal masses for square sides.
///
/// # References
///
/// Method: `docs/methods/normal.md#normal_centred`.
/// No outside source is named for this method.
pub fn normal_centred<T: Float>(centre: T, half: T) -> Result<T, Error> {
    check_finite("centre", centre)?;
    check_non_negative("half", half)?;
    if half == T::ZERO {
        return Ok(T::ZERO);
    }
    mass(centre - half, centre + half, centre, half)
}

/// Gives the chance that a standard normal random value is above a limit `x`. Use it for one-sided
/// tests and for very small tail chances.
///
/// The standard normal upper tail `Q(x) = erfc(x / sqrt(2)) / 2`.
/// Infinite arguments give the exact limiting probabilities.
///
/// # Usage
/// Pass a standard normal threshold `x` to obtain the probability above it.
/// Use this tail form to avoid subtracting a probability close to one.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"x"` for NaN.
///
/// # Examples
/// ```
/// use ricemath_conjunction::normal::normal_upper_tail;
/// assert_eq!(normal_upper_tail(0.0_f64).unwrap(), 0.5);
/// ```
///
/// # How it fits
///
/// It is the one-sided form of [`normal_interval`]. [`normal_upper_quantile`] is its inverse. See
/// [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution).
///
/// # See also
/// - [`normal_upper_quantile`]: invert the upper-tail probability.
/// - [`normal_interval`]: probability between two bounds.
///
/// # References
///
/// Method: `docs/methods/normal.md#normal_upper_tail`.
/// No outside source is named for this method.
pub fn normal_upper_tail<T: Float>(x: T) -> Result<T, Error> {
    if x.is_nan() {
        return Err(invalid("x", "must not be NaN"));
    }
    Ok((x * T::FRAC_1_SQRT_2).erfc() * T::HALF)
}

/// Gives the limit `x` above which a standard normal random value falls with chance `q`. Use it to
/// find a threshold for a given upper-tail chance.
///
/// The inverse standard normal upper tail: `Q(x) = q`.
/// Reflects to the smaller tail and starts at `sqrt(-2 ln(q))`, or zero near
/// one half. At most eight Halley steps solve the erfc equation. The stop rule
/// is `|step| <= 2 EPSILON max(|x|, 1)`.
///
/// # Usage
/// Pass an upper-tail probability strictly between zero and one to obtain
/// its standard normal threshold. Use [`normal_quantile`] for a lower tail.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"q"` unless `0 < q < 1`, and
/// [`Error::NoValue`] if the iteration does not converge.
///
/// # Examples
/// ```
/// use ricemath_conjunction::normal::normal_upper_quantile;
/// assert_eq!(normal_upper_quantile(0.5_f64).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// It is the inverse of [`normal_upper_tail`]. [`normal_quantile`] does the same for a chance below
/// the limit. The method uses [Halley's method](https://en.wikipedia.org/wiki/Halley%27s_method).
///
/// # See also
/// - [`normal_upper_tail`]: evaluate the upper-tail probability.
/// - [`normal_quantile`]: invert the lower-tail probability.
///
/// # References
///
/// Method: `docs/methods/normal.md#normal_upper_quantile`.
/// No outside source is named for this method.
pub fn normal_upper_quantile<T: Float>(q: T) -> Result<T, Error> {
    if !(q > T::ZERO && q < T::ONE) {
        return Err(invalid("q", "must be strictly between 0 and 1"));
    }
    if q == T::HALF {
        return Ok(T::ZERO);
    }
    let tail = q.min(T::ONE - q);
    let mut x = if tail > T::ONE / T::from(4) {
        T::ZERO
    } else {
        (-T::TWO * tail.ln()).sqrt()
    };
    for _ in 0..8 {
        let z = x * T::FRAC_1_SQRT_2;
        // Near the midpoint use erf to retain the small residual. Else use
        // erfc directly, without subtracting a tail from one.
        let residual = if tail > T::ONE / T::from(4) {
            (T::HALF - tail) * T::TWO - z.erf()
        } else {
            z.erfc() - T::TWO * tail
        };
        let derivative = T::FRAC_1_SQRT_2 * T::FRAC_2_SQRT_PI * (-(x * x) * T::HALF).exp();
        let ratio = residual / derivative;
        let step = ratio / (T::ONE - x * ratio * T::HALF);
        x = x + step;
        if step.abs() <= T::TWO * T::EPSILON * x.abs().max(T::ONE) {
            return value(if q > T::HALF { -x } else { x });
        }
    }
    Err(no_value(
        "normal upper quantile did not converge in eight steps",
    ))
}

/// Gives the limit `x` below which a standard normal random value falls with chance `p`. Use it to
/// find a threshold for a given cumulative chance.
///
/// The standard normal quantile `Phi(x) = p`, by upper-tail symmetry.
///
/// # Usage
/// Pass a cumulative probability strictly between zero and one to obtain
/// its standard normal threshold. The probability is measured below the threshold.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"p"` unless `0 < p < 1`, and
/// [`Error::NoValue`] if the upper-tail iteration does not converge.
///
/// # Examples
/// ```
/// use ricemath_conjunction::normal::normal_quantile;
/// assert_eq!(normal_quantile(0.5_f64).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// It reflects the problem to the upper tail and calls [`normal_upper_quantile`].
/// [`normal_upper_tail`] and [`normal_interval`] go the other way, from a limit to a chance. See
/// [quantile function](https://en.wikipedia.org/wiki/Quantile_function).
///
/// # See also
/// - [`normal_upper_quantile`]: invert a probability above the threshold.
/// - [`normal_interval`]: probability between two thresholds.
///
/// # References
///
/// Method: `docs/methods/normal.md#normal_quantile`.
/// No outside source is named for this method.
pub fn normal_quantile<T: Float>(p: T) -> Result<T, Error> {
    if !(p > T::ZERO && p < T::ONE) {
        return Err(invalid("p", "must be strictly between 0 and 1"));
    }
    if p == T::HALF {
        return Ok(T::ZERO);
    }
    normal_upper_quantile(p).map(|x| -x)
}

use crate::uncertain::{self, Measured, Propagated, Uncertain, UncertainError, UncertainFloat};

fn density(x: f64) -> f64 {
    libm::exp(-0.5 * x * x) / libm::sqrt(2.0 * core::f64::consts::PI)
}

fn normal_pair<T: UncertainFloat>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    centred: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [a, b] = values;
    let names = if centred {
        ["centre", "half"]
    } else {
        ["lo", "hi"]
    };
    let u = uncertain::inputs(deviations, names)?;
    let lower = uncertain::factor(correlation)?;
    let nominal = if centred {
        normal_centred(a, b)?
    } else {
        normal_interval(a, b)?
    };
    let [a, b] = values.map(Float::to_f64);
    let (c, h, lo, hi) = if centred {
        (a, b, a - b, a + b)
    } else {
        (a * 0.5 + b * 0.5, b * 0.5 - a * 0.5, a, b)
    };
    let (gc, gh) = if centred {
        let gc = if c >= 0.0 {
            density(lo) * libm::expm1(-2.0 * c * h)
        } else {
            -density(hi) * libm::expm1(2.0 * c * h)
        };
        (gc, density(lo) + density(hi))
    } else {
        (0.0, 0.0)
    };
    let mut gradient = if centred {
        [gc, gh]
    } else {
        [-density(lo), density(hi)]
    };
    let (cg, hg) = if centred {
        ([1.0, 0.0], [0.0, 1.0])
    } else {
        ([0.5, 0.5], [-0.5, 0.5])
    };
    let uh = uncertain::deviation(hg, u, &lower)?;
    let mut warning = if uh > 0.0 && h < 2.0 * uh {
        Some(uncertain::warning(names[1]))
    } else {
        None
    };
    // The series and erfc branches represent one smooth function. Evaluate their
    // numerical step at each nearby boundary, retaining the complete analytic gradient.
    let mut step = 0.0_f64;
    if c.is_finite() && h.is_finite() {
        let product_gradient = core::array::from_fn(|i| {
            cg.get(i).copied().unwrap_or(0.0) * h + hg.get(i).copied().unwrap_or(0.0) * c
        });
        let product_u = uncertain::deviation(product_gradient, u, &lower)?;
        let near_width = uh > 0.0 && (h - 0.125).abs() <= 2.0 * uh;
        let near_product = product_u > 0.0 && (c.abs() * h - 1.0).abs() <= 2.0 * product_u;
        if near_width || near_product {
            warning = Some(uncertain::warning(names[1]));
            let seam_h = if near_width { 0.125 } else { 1.0 / c.abs() };
            let s = core::f64::consts::FRAC_1_SQRT_2;
            let l = (c - seam_h) * s;
            let r = (c + seam_h) * s;
            let direct = if l >= 0.0 {
                (libm::erfc(l) - libm::erfc(r)) * 0.5
            } else if r <= 0.0 {
                (libm::erfc(-r) - libm::erfc(-l)) * 0.5
            } else {
                (libm::erf(r) - libm::erf(l)) * 0.5
            };
            step = (series(c, seam_h) - direct).abs();
        }
    }
    if step > 0.0 {
        let sigma = uncertain::deviation(gradient, u, &lower)?;
        if step > 0.01 * sigma {
            return Err(uncertain::unavailable(
                "normal interval numerical seam at half",
            ));
        }
        gradient = gradient.map(|g| g * (1.0 + step / sigma));
    }
    uncertain::finish(nominal, gradient, u, &lower, warning)
}

fn normal_single<T: UncertainFloat>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    mode: u16,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [x] = values;
    let name = match mode {
        0 => "x",
        1 => "q",
        _ => "p",
    };
    let [u] = uncertain::inputs(deviations, [name])?;
    let lower = uncertain::factor(correlation)?;
    let nominal = match mode {
        0 => normal_upper_tail(x)?,
        1 => normal_upper_quantile(x)?,
        _ => normal_quantile(x)?,
    };
    let x = x.to_f64();
    let derivative = if !full && u == 0.0 {
        0.0
    } else if mode == 0 {
        -density(x)
    } else {
        let quantile = normal_upper_quantile(x)?;
        let reciprocal = 1.0 / density(quantile);
        if mode == 1 { -reciprocal } else { reciprocal }
    };
    let warning = if mode != 0 && u > 0.0 && (x - 2.0 * u <= 0.0 || x + 2.0 * u >= 1.0) {
        Some(uncertain::warning(name))
    } else {
        None
    };
    uncertain::finish(nominal, [derivative], [u], &lower, warning)
}

/// Return the nominal result and independent input uncertainty of [`normal_interval`].
/// # Usage
/// Input order and units match the plain call. Propagation uses f64 analytic derivatives.
/// A warning means that two standard deviations reach an input limit or formula seam.
/// # Errors
/// Returns the plain error, an invalid standard deviation or correlation matrix, or an unavailable
/// result when a finite derivative or standard deviation cannot be represented.
/// # Examples
/// ```
/// use ricemath_conjunction::{normal::normal_interval_u, uncertain::Measured};
/// let result = normal_interval_u(Measured::exact(0.5_f64), Measured::exact(0.5_f64)).unwrap();
/// ```
/// # See also
/// [`normal_interval`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `normal_interval`; see its entry.
pub fn normal_interval_u<T: UncertainFloat>(
    lo: Measured<T>,
    hi: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    normal_pair(
        [lo.value(), hi.value()],
        [lo.std_dev(), hi.std_dev()],
        None,
        false,
    )
    .map(|p| p.output)
}

/// Return the full analytic gradient and correlated uncertainty of [`normal_interval`].
/// # Usage
/// Input order and units match the plain call. Propagation uses f64 analytic derivatives.
/// A warning means that two standard deviations reach an input limit or formula seam.
/// # Errors
/// Returns the plain error, an invalid standard deviation or correlation matrix, or an unavailable
/// result when a finite derivative or standard deviation cannot be represented.
/// # Examples
/// ```
/// use ricemath_conjunction::{normal::normal_interval_propagate, uncertain::Measured};
/// let result = normal_interval_propagate([0.5_f64, 0.5_f64], [0.0; 2], None).unwrap();
/// ```
/// # See also
/// [`normal_interval`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `normal_interval`; see its entry.
pub fn normal_interval_propagate<T: UncertainFloat>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    normal_pair(values, std_dev, correlation, false)
}

/// Return the nominal result and independent input uncertainty of [`normal_centred`].
/// # Usage
/// Input order and units match the plain call. Propagation uses f64 analytic derivatives.
/// A warning means that two standard deviations reach an input limit or formula seam.
/// # Errors
/// Returns the plain error, an invalid standard deviation or correlation matrix, or an unavailable
/// result when a finite derivative or standard deviation cannot be represented.
/// # Examples
/// ```
/// use ricemath_conjunction::{normal::normal_centred_u, uncertain::Measured};
/// let result = normal_centred_u(Measured::exact(0.5_f64), Measured::exact(0.5_f64)).unwrap();
/// ```
/// # See also
/// [`normal_centred`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `normal_centred`; see its entry.
pub fn normal_centred_u<T: UncertainFloat>(
    centre: Measured<T>,
    half: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    normal_pair(
        [centre.value(), half.value()],
        [centre.std_dev(), half.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// Return the full analytic gradient and correlated uncertainty of [`normal_centred`].
/// # Usage
/// Input order and units match the plain call. Propagation uses f64 analytic derivatives.
/// A warning means that two standard deviations reach an input limit or formula seam.
/// # Errors
/// Returns the plain error, an invalid standard deviation or correlation matrix, or an unavailable
/// result when a finite derivative or standard deviation cannot be represented.
/// # Examples
/// ```
/// use ricemath_conjunction::{normal::normal_centred_propagate, uncertain::Measured};
/// let result = normal_centred_propagate([0.5_f64, 0.5_f64], [0.0; 2], None).unwrap();
/// ```
/// # See also
/// [`normal_centred`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `normal_centred`; see its entry.
pub fn normal_centred_propagate<T: UncertainFloat>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    normal_pair(values, std_dev, correlation, true)
}

/// Return the nominal result and independent input uncertainty of [`normal_upper_tail`].
/// # Usage
/// Input order and units match the plain call. Propagation uses f64 analytic derivatives.
/// A warning means that two standard deviations reach an input limit or formula seam.
/// # Errors
/// Returns the plain error, an invalid standard deviation or correlation matrix, or an unavailable
/// result when a finite derivative or standard deviation cannot be represented.
/// # Examples
/// ```
/// use ricemath_conjunction::{normal::normal_upper_tail_u, uncertain::Measured};
/// let result = normal_upper_tail_u(Measured::exact(0.5_f64)).unwrap();
/// ```
/// # See also
/// [`normal_upper_tail`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `normal_upper_tail`; see its entry.
pub fn normal_upper_tail_u<T: UncertainFloat>(
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    normal_single([x.value()], [x.std_dev()], None, 0, false).map(|p| p.output)
}

/// Return the full analytic gradient and correlated uncertainty of [`normal_upper_tail`].
/// # Usage
/// Input order and units match the plain call. Propagation uses f64 analytic derivatives.
/// A warning means that two standard deviations reach an input limit or formula seam.
/// # Errors
/// Returns the plain error, an invalid standard deviation or correlation matrix, or an unavailable
/// result when a finite derivative or standard deviation cannot be represented.
/// # Examples
/// ```
/// use ricemath_conjunction::{normal::normal_upper_tail_propagate, uncertain::Measured};
/// let result = normal_upper_tail_propagate([0.5_f64], [0.0; 1], None).unwrap();
/// ```
/// # See also
/// [`normal_upper_tail`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `normal_upper_tail`; see its entry.
pub fn normal_upper_tail_propagate<T: UncertainFloat>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    normal_single(values, std_dev, correlation, 0, true)
}

/// Return the nominal result and independent input uncertainty of [`normal_upper_quantile`].
/// # Usage
/// Input order and units match the plain call. Propagation uses f64 analytic derivatives.
/// A warning means that two standard deviations reach an input limit or formula seam.
/// # Errors
/// Returns the plain error, an invalid standard deviation or correlation matrix, or an unavailable
/// result when a finite derivative or standard deviation cannot be represented.
/// # Examples
/// ```
/// use ricemath_conjunction::{normal::normal_upper_quantile_u, uncertain::Measured};
/// let result = normal_upper_quantile_u(Measured::exact(0.5_f64)).unwrap();
/// ```
/// # See also
/// [`normal_upper_quantile`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `normal_upper_quantile`; see its entry.
pub fn normal_upper_quantile_u<T: UncertainFloat>(
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    normal_single([q.value()], [q.std_dev()], None, 1, false).map(|p| p.output)
}

/// Return the full analytic gradient and correlated uncertainty of [`normal_upper_quantile`].
/// # Usage
/// Input order and units match the plain call. Propagation uses f64 analytic derivatives.
/// A warning means that two standard deviations reach an input limit or formula seam.
/// # Errors
/// Returns the plain error, an invalid standard deviation or correlation matrix, or an unavailable
/// result when a finite derivative or standard deviation cannot be represented.
/// # Examples
/// ```
/// use ricemath_conjunction::{normal::normal_upper_quantile_propagate, uncertain::Measured};
/// let result = normal_upper_quantile_propagate([0.5_f64], [0.0; 1], None).unwrap();
/// ```
/// # See also
/// [`normal_upper_quantile`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `normal_upper_quantile`; see its entry.
pub fn normal_upper_quantile_propagate<T: UncertainFloat>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    normal_single(values, std_dev, correlation, 1, true)
}

/// Return the nominal result and independent input uncertainty of [`normal_quantile`].
/// # Usage
/// Input order and units match the plain call. Propagation uses f64 analytic derivatives.
/// A warning means that two standard deviations reach an input limit or formula seam.
/// # Errors
/// Returns the plain error, an invalid standard deviation or correlation matrix, or an unavailable
/// result when a finite derivative or standard deviation cannot be represented.
/// # Examples
/// ```
/// use ricemath_conjunction::{normal::normal_quantile_u, uncertain::Measured};
/// let result = normal_quantile_u(Measured::exact(0.5_f64)).unwrap();
/// ```
/// # See also
/// [`normal_quantile`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `normal_quantile`; see its entry.
pub fn normal_quantile_u<T: UncertainFloat>(
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    normal_single([p.value()], [p.std_dev()], None, 2, false).map(|p| p.output)
}

/// Return the full analytic gradient and correlated uncertainty of [`normal_quantile`].
/// # Usage
/// Input order and units match the plain call. Propagation uses f64 analytic derivatives.
/// A warning means that two standard deviations reach an input limit or formula seam.
/// # Errors
/// Returns the plain error, an invalid standard deviation or correlation matrix, or an unavailable
/// result when a finite derivative or standard deviation cannot be represented.
/// # Examples
/// ```
/// use ricemath_conjunction::{normal::normal_quantile_propagate, uncertain::Measured};
/// let result = normal_quantile_propagate([0.5_f64], [0.0; 1], None).unwrap();
/// ```
/// # See also
/// [`normal_quantile`], [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `normal_quantile`; see its entry.
pub fn normal_quantile_propagate<T: UncertainFloat>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    normal_single(values, std_dev, correlation, 2, true)
}

#[rustfmt::skip]
#[path = "generated/normal.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{normal_centred, normal_interval, series};
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn series_and_erfc_forms_join() {
        // At h = 1/8 both forms hold; they agree to a few units of the rounding.
        let (lo, hi) = (0.5_f64, 0.75);
        let s = series(0.625_f64, 0.125);
        let e = (Float::erfc(lo * core::f64::consts::FRAC_1_SQRT_2)
            - Float::erfc(hi * core::f64::consts::FRAC_1_SQRT_2))
            * 0.5;
        assert!(Float::abs(s - e) <= 16.0 * f64::EPSILON * e);
    }

    #[test]
    fn input_rules() {
        assert!(matches!(
            normal_interval(1.0_f64, 0.0),
            Err(Error::InvalidInput { name: "hi", .. })
        ));
        assert!(matches!(
            normal_interval(f32::NAN, 0.0),
            Err(Error::InvalidInput { name: "lo", .. })
        ));
        assert_eq!(normal_interval(2.0_f32, 2.0).map(f32::to_bits), Ok(0));
        assert!(matches!(
            normal_centred(1.0_f64, -1.0),
            Err(Error::InvalidInput { name: "half", .. })
        ));
        assert!(matches!(
            normal_centred(f64::INFINITY, 1.0),
            Err(Error::InvalidInput { name: "centre", .. })
        ));
    }
}
