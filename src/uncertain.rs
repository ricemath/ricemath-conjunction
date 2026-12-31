//! Measured inputs and first-order uncertainty propagation, without allocation.
//!
//! `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are the shared types
//! of `ricemath-core`, used by all the ricemath libraries: a value made for one library goes into a
//! `_u` function of another with no conversion. `Measured::new` gives the shared error, which
//! converts into [`UncertainError`] with `?`.
use crate::{Error, Float};
use core::fmt;

pub use num_core::Fraction;
/// The shared measured-value types of the ricemath libraries (`ricemath-core`).
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// Errors specific to uncertain calls; plain errors keep their original text.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// Invalid standard deviation.
    BadStdDev {
        /// Input name, empty for a measured constructor.
        input: &'static str,
    },
    /// Invalid correlation matrix.
    BadCorrelation {
        /// Matrix requirement that was violated.
        reason: &'static str,
    },
    /// No linear uncertainty can be reported.
    Unavailable(Unavailable),
    /// The corresponding plain call failed.
    Plain(Error),
}
impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(error: num_core::measured::UncertainError) -> Self {
        match error {
            num_core::measured::UncertainError::BadStdDev { input } => Self::BadStdDev { input },
            num_core::measured::UncertainError::BadCorrelation { reason } => {
                Self::BadCorrelation { reason }
            }
            num_core::measured::UncertainError::Unavailable(u) => Self::Unavailable(u),
            _ => Self::Unavailable(Unavailable {
                reason: "unknown shared error",
            }),
        }
    }
}
impl From<Error> for UncertainError {
    fn from(error: Error) -> Self {
        Self::Plain(error)
    }
}
impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(error) => error.fmt(f),
            Self::Plain(error) => error.fmt(f),
        }
    }
}
impl core::error::Error for UncertainError {}
/// An uncertain output and its full gradient, including derivatives of exact inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// Nominal output, deviation, and warning.
    pub output: Uncertain<T>,
    /// Partial derivatives in argument order.
    pub gradient: [T; N],
}

/// Floating-point conversion used only by uncertainty calculations.
/// Sealed by [`Float`]; implemented for `f32` and `f64`.
pub trait UncertainFloat: Float {
    /// Round a double-precision uncertainty calculation to the result type.
    /// # Usage
    /// Uncertain calls calculate derivatives in f64 before this conversion.
    /// # Examples
    /// ```
    /// use ricemath_conjunction::uncertain::UncertainFloat;
    /// assert_eq!(f32::round_uncertain(1.0).to_bits(), 1.0_f32.to_bits());
    /// ```
    /// # See also
    /// [`Uncertain`].
    #[must_use]
    fn round_uncertain(value: f64) -> Self;
}
impl UncertainFloat for f64 {
    fn round_uncertain(value: f64) -> Self {
        value
    }
}
impl UncertainFloat for f32 {
    fn round_uncertain(value: f64) -> Self {
        // Round the IEEE significand to nearest, ties to even, including subnormals.
        let bits = value.to_bits();
        let sign = u32::try_from(bits >> 63).unwrap_or(0) << 31;
        let exponent = i32::try_from((bits >> 52) & 2047).unwrap_or(0) - 1023;
        let fraction = bits & ((1_u64 << 52) - 1);
        if exponent == 1024 {
            return Self::from_bits(sign | 0x7f80_0000 | u32::from(fraction != 0));
        }
        if exponent > 127 {
            return Self::from_bits(sign | 0x7f80_0000);
        }
        if exponent < -150 {
            return Self::from_bits(sign);
        }
        let shift = u32::try_from(29 + (-126 - exponent).max(0)).unwrap_or(29);
        let mantissa = fraction | (1_u64 << 52);
        let truncated = mantissa >> shift;
        let remainder = mantissa & ((1_u64 << shift) - 1);
        let halfway = 1_u64 << (shift - 1);
        let rounded = truncated
            + u64::from(remainder > halfway || (remainder == halfway && truncated & 1 != 0));
        let encoded = if exponent < -126 {
            rounded
        } else {
            (u64::try_from(exponent + 126).unwrap_or(0) << 23) + rounded
        };
        Self::from_bits(sign | u32::try_from(encoded).unwrap_or(0x7f80_0000))
    }
}

pub(crate) fn warning(input: &'static str) -> Warning {
    Warning {
        kind: WarningKind::NearLimit,
        input,
    }
}
pub(crate) fn unavailable(reason: &'static str) -> UncertainError {
    UncertainError::Unavailable(Unavailable { reason })
}
pub(crate) fn inputs<T: Float, const N: usize>(
    deviations: [T; N],
    names: [&'static str; N],
) -> Result<[f64; N], UncertainError> {
    for (u, name) in deviations.into_iter().zip(names) {
        if !u.is_finite() || u < T::ZERO {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    Ok(deviations.map(Float::to_f64))
}

fn entry<const N: usize>(matrix: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    matrix
        .get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(0.0)
}

pub(crate) fn factor<T: Float, const N: usize>(
    correlation: Option<[[T; N]; N]>,
) -> Result<[[f64; N]; N], UncertainError> {
    let mut lower = [[0.0; N]; N];
    let Some(matrix) = correlation else {
        for (i, row) in lower.iter_mut().enumerate() {
            if let Some(diagonal) = row.get_mut(i) {
                *diagonal = 1.0;
            }
        }
        return Ok(lower);
    };
    let matrix = matrix.map(|row| row.map(Float::to_f64));
    for (i, row) in matrix.iter().enumerate() {
        for (j, &x) in row.iter().enumerate() {
            if !x.is_finite() || x.abs() > 1.0 || (x - entry(&matrix, j, i)).abs() > 0.0 {
                return Err(UncertainError::BadCorrelation {
                    reason: "must be finite and symmetric with entries in [-1, 1]",
                });
            }
            if i == j && (x - 1.0).abs() > 0.0 {
                return Err(UncertainError::BadCorrelation {
                    reason: "must have diagonal 1",
                });
            }
        }
    }
    for i in 0..N {
        for j in 0..=i {
            let mut residual = entry(&matrix, i, j);
            for k in 0..j {
                residual -= entry(&lower, i, k) * entry(&lower, j, k);
            }
            let pivot = entry(&lower, j, j);
            let x = if i == j {
                if residual < -32.0 * f64::EPSILON {
                    return Err(UncertainError::BadCorrelation {
                        reason: "must be positive semidefinite",
                    });
                }
                libm::sqrt(residual.max(0.0))
            } else if pivot > 0.0 {
                residual / pivot
            } else {
                if residual.abs() > 32.0 * f64::EPSILON {
                    return Err(UncertainError::BadCorrelation {
                        reason: "must be positive semidefinite",
                    });
                }
                0.0
            };
            if let Some(cell) = lower.get_mut(i).and_then(|row| row.get_mut(j)) {
                *cell = x;
            }
        }
    }
    Ok(lower)
}

pub(crate) fn deviation<const N: usize>(
    gradient: [f64; N],
    u: [f64; N],
    lower: &[[f64; N]; N],
) -> Result<f64, UncertainError> {
    let mut result = 0.0;
    for j in 0..N {
        let mut component = 0.0;
        for (i, (&g, &sigma)) in gradient.iter().zip(&u).enumerate() {
            if sigma > 0.0 {
                component += (g * sigma) * entry(lower, i, j);
            }
        }
        result = libm::hypot(result, component);
    }
    if !result.is_finite() {
        return Err(unavailable("propagated std_dev is not finite"));
    }
    Ok(result)
}
pub(crate) fn finish<T: UncertainFloat, const N: usize>(
    value: T,
    gradient: [f64; N],
    u: [f64; N],
    lower: &[[f64; N]; N],
    warning: Option<Warning>,
) -> Result<Propagated<T, N>, UncertainError> {
    if gradient.iter().any(|g| !g.is_finite()) {
        return Err(unavailable("an input has no finite derivative"));
    }
    let std_dev = T::round_uncertain(deviation(gradient, u, lower)?);
    let gradient = gradient.map(T::round_uncertain);
    if !std_dev.is_finite() || gradient.iter().any(|g| !g.is_finite()) {
        return Err(unavailable("std_dev or gradient exceeds the output type"));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev,
            warning,
        },
        gradient,
    })
}

/// Return the three-dimensional normal tail and its first-order standard deviation.
///
/// # Usage
/// Pass a measured, nonnegative Mahalanobis distance. The analytic derivative is
/// `-sqrt(2/pi) d^2 exp(-d^2/2)`. The nominal value keeps the bits of the plain call.
/// A warning means that two standard deviations extend below zero. At zero the
/// first-order deviation is zero; it does not describe higher-order variation.
///
/// # Errors
/// Returns the plain input error, an invalid standard deviation, or an unavailable
/// result if the propagated deviation cannot be represented.
///
/// # Examples
/// ```
/// use ricemath_conjunction::{distance3::mahalanobis_3d_tail_u, uncertain::Measured};
/// let tail = mahalanobis_3d_tail_u(Measured::new(2.0_f64, 0.01).unwrap()).unwrap();
/// assert!(tail.std_dev > 0.0);
/// assert!(tail.warning.is_none());
/// ```
///
/// # See also
/// [`crate::distance3::mahalanobis_3d_tail`], [`Measured`].
///
/// # References
///
/// Method: `docs/methods/distance3.md#mahalanobis_3d_tail_u`.
/// No outside source is named for this method.
pub fn mahalanobis_3d_tail_u<T: UncertainFloat>(
    d: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let [sigma] = inputs([d.std_dev()], ["d"])?;
    let value = crate::distance3::mahalanobis_3d_tail(d.value())?;
    let x = d.value().to_f64();
    // Split the exponential so a large finite x cannot overflow the derivative's square.
    let scaled = x * libm::exp((-0.25 * x) * x);
    let derivative = -libm::sqrt(2.0 / core::f64::consts::PI) * scaled * scaled;
    let warning = if sigma > 0.0 && x < 2.0 * sigma {
        Some(warning("d"))
    } else {
        None
    };
    finish(value, [derivative], [sigma], &[[1.0]], warning).map(|p| p.output)
}
