//! Measured inputs and first-order uncertainty propagation, without allocation.
use crate::{Error, Float};
use core::fmt;

/// A nominal value and a nonnegative standard deviation in the same units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Check a standard deviation; the receiving function checks the nominal value.
    /// # Usage
    /// Supply a value and its standard deviation in the same unit.
    /// # Errors
    /// Returns [`UncertainError::BadStdDev`] for a negative or nonfinite deviation.
    /// # Examples
    /// ```
    /// use ricemath_conjunction::uncertain::Measured;
    /// assert!(Measured::new(1.0_f64, -0.1).is_err());
    /// ```
    /// # See also
    /// [`Self::exact`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measurednew`.
    /// No outside source is named for this method.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }
    /// Construct an exact input.
    /// # Usage
    /// Use when the input has no uncertainty.
    /// # Examples
    /// ```
    /// use ricemath_conjunction::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).std_dev().to_bits(), 0);
    /// ```
    /// # See also
    /// [`Self::new`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredexact`.
    /// No outside source is named for this method.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
    /// Read the nominal value.
    /// # Usage
    /// Pass the returned value to a plain function.
    /// # Examples
    /// ```
    /// use ricemath_conjunction::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value().to_bits(), 2.0_f64.to_bits());
    /// ```
    /// # See also
    /// [`Self::std_dev`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredvalue`.
    /// No outside source is named for this method.
    #[must_use]
    pub fn value(self) -> T {
        self.value
    }
    /// Read the standard deviation.
    /// # Usage
    /// The result has the unit of the nominal input.
    /// # Examples
    /// ```
    /// use ricemath_conjunction::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev().to_bits(), 0);
    /// ```
    /// # See also
    /// [`Self::value`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredstd_dev`.
    /// No outside source is named for this method.
    #[must_use]
    pub fn std_dev(self) -> T {
        self.std_dev
    }
}

/// The reason a usable result needs attention.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The uncertainty reaches a domain boundary or a continuous formula seam.
    NearLimit,
}
/// A warning that identifies the affected input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// Warning category.
    pub kind: WarningKind,
    /// Name of the input or branch quantity.
    pub input: &'static str,
}
impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}
/// A nominal result and its propagated standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The bit-identical result of the corresponding plain call.
    pub value: T,
    /// Standard deviation in the output unit.
    pub std_dev: T,
    /// Domain or seam warning, if any.
    pub warning: Option<Warning>,
}
impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(warning) = self.warning {
            write!(f, " (warning: {warning})")?;
        }
        Ok(())
    }
}
/// An output for which no finite, single linear uncertainty exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why this output is unavailable, including the affected input.
    pub reason: &'static str,
}
impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}
/// One independently available field of a multiple-output result.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;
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
