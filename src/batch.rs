//! Slice APIs with scalar lane results. All lengths are checked before any write.
//! Each lane calls the scalar function. Operation order and errors are unchanged.
//! Scalar definitions: `spec/screen.yaml` and `spec/gauss2.yaml`.
//! Tests: `tests/batch.rs` replays their O and X fixtures and checks bit equality (P).
//! Inputs and outputs are processed in chunks of at most 64 lanes, without allocation.

mod kernel;

use crate::{Encounter, Error, Float};
use core::fmt;

/// A slice length differs from the first input length. No output was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchError {
    /// The first mismatched argument, in signature order.
    pub argument: &'static str,
    /// The length of the first input slice.
    pub expected: usize,
    /// The length of the mismatched slice.
    pub actual: usize,
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} length: expected {}, got {}",
            self.argument, self.expected, self.actual
        )
    }
}
impl core::error::Error for BatchError {}

fn lengths(expected: usize, arguments: &[(&'static str, usize)]) -> Result<(), BatchError> {
    for &(argument, actual) in arguments {
        if actual != expected {
            return Err(BatchError {
                argument,
                expected,
                actual,
            });
        }
    }
    Ok(())
}

/// The active batch kernel: `"scalar"`.
/// # Usage
///
/// Call this to see which kernel the batch functions use.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_conjunction::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// - [`crate::apsis_gap_batch`]: a batch function that uses this kernel.
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// Apply [`crate::apsis_gap`] to corresponding lanes. Units and domains are unchanged.
/// # Usage
///
/// Use this for many apsis pairs at once. Each lane has the bits of the scalar function.
///
/// # Errors
/// Returns [`BatchError`] for the first length mismatch, before writing any output.
/// # Examples
/// ```
/// use ricemath_conjunction::apsis_gap_batch;
/// let mut out = [Ok(0.0_f64)];
/// apsis_gap_batch(&[1.0], &[0.0], &[4.0], &[0.0], &mut out).unwrap();
/// assert_eq!(out, [Ok(3.0)]);
/// ```
///
/// # See also
///
/// - [`crate::apsis_gap`]: the scalar function.
pub fn apsis_gap_batch<T: Float>(
    a1: &[T],
    e1: &[T],
    a2: &[T],
    e2: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    lengths(
        a1.len(),
        &[
            ("e1", e1.len()),
            ("a2", a2.len()),
            ("e2", e2.len()),
            ("out", out.len()),
        ],
    )?;
    kernel::apply(
        a1.iter()
            .zip(e1)
            .zip(a2)
            .zip(e2)
            .map(|(((&a, &b), &c), &d)| (a, b, c, d)),
        out,
        |(a, b, c, d)| crate::apsis_gap(a, b, c, d),
    );
    Ok(())
}

/// Apply [`crate::encounter_duration`] to corresponding lanes. Units and domains are unchanged.
/// # Usage
///
/// Use this for many encounters at once. Each lane has the bits of the scalar function.
///
/// # Errors
/// Returns [`BatchError`] for the first length mismatch, before writing any output.
/// # Examples
/// ```
/// use ricemath_conjunction::encounter_duration_batch;
/// let mut out = [Ok(0.0_f32)];
/// encounter_duration_batch(&[0.0], &[1.0], &[1.0], &mut out).unwrap();
/// assert_eq!(out, [Ok(2.0)]);
/// ```
///
/// # See also
///
/// - [`crate::encounter_duration`]: the scalar function.
pub fn encounter_duration_batch<T: Float>(
    miss: &[T],
    speed: &[T],
    d: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    lengths(
        miss.len(),
        &[("speed", speed.len()), ("d", d.len()), ("out", out.len())],
    )?;
    kernel::apply(
        miss.iter()
            .zip(speed)
            .zip(d)
            .map(|((&a, &b), &c)| (a, b, c)),
        out,
        |(a, b, c)| crate::encounter_duration(a, b, c),
    );
    Ok(())
}

/// Apply [`crate::mahalanobis_2d`] to encounters. Units and domains are unchanged.
/// # Usage
///
/// Use this for many encounters at once. Each lane has the bits of the scalar function.
///
/// # Errors
/// Returns [`BatchError`] if `out.len() != e.len()`, before writing any output.
/// # Examples
/// ```
/// use ricemath_conjunction::{Encounter, mahalanobis_2d_batch};
/// let e = Encounter { xm: 3.0_f64, zm: 4.0, sxx: 1.0, sxz: 0.0, szz: 1.0 };
/// let mut out = [Ok(0.0)];
/// mahalanobis_2d_batch(&[e], &mut out).unwrap();
/// assert_eq!(out, [Ok(5.0)]);
/// ```
///
/// # See also
///
/// - [`crate::mahalanobis_2d`]: the scalar function.
pub fn mahalanobis_2d_batch<T: Float>(
    e: &[Encounter<T>],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    lengths(e.len(), &[("out", out.len())])?;
    kernel::apply(e.iter().copied(), out, crate::mahalanobis_2d);
    Ok(())
}
