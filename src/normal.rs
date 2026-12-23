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
pub fn normal_quantile<T: Float>(p: T) -> Result<T, Error> {
    if !(p > T::ZERO && p < T::ONE) {
        return Err(invalid("p", "must be strictly between 0 and 1"));
    }
    if p == T::HALF {
        return Ok(T::ZERO);
    }
    normal_upper_quantile(p).map(|x| -x)
}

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
