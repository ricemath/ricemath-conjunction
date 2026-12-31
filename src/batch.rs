//! Slice APIs with scalar lane results. All lengths are checked before any write.

mod kernel;

use crate::{Error, Float};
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

/// Tells you which code path the batch functions use: `scalar`, `avx2` or `neon`. Use it to log
/// what a run used.
///
/// The active batch kernel: `"scalar"`, or `"avx2"` with the feature `simd`, `std` and AVX2, or `"neon"` with `simd` on ARM64.
/// # Usage
///
/// Call this to see which kernel the batch functions use.
///
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_conjunction::batch_kernel()));
/// ```
///
/// # How it fits
///
/// It names the kernel of [`crate::apsis_gap_batch`] and [`crate::encounter_duration_batch`]. The
/// kernels use [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) instructions
/// on the CPU when the feature `simd` is on.
///
/// # See also
///
/// - [`crate::apsis_gap_batch`]: a batch function that uses this kernel.
///
/// # References
///
/// Method: `docs/methods/batch.md#batch_kernel`.
/// No outside source is named for this method.
#[must_use]
pub fn batch_kernel() -> &'static str {
    kernel::name()
}

/// Forces the batch functions to use the plain scalar code. Use it in a test that compares the
/// scalar code with the SIMD code.
///
/// Force the scalar kernel (`true`) or allow the run-time choice (`false`). For tests.
/// # Usage
///
/// Call this in a test to compare the scalar kernel with the SIMD kernel.
///
/// # Examples
/// ```
/// ricemath_conjunction::batch::batch_force_scalar(true);
/// assert_eq!(ricemath_conjunction::batch_kernel(), "scalar");
/// ricemath_conjunction::batch::batch_force_scalar(false);
/// ```
///
/// # How it fits
///
/// After `batch_force_scalar(true)`, [`batch_kernel`] returns `scalar`. Call it with `false` to
/// allow the run-time choice again.
///
/// # See also
///
/// - [`batch_kernel`]: the active kernel.
///
/// # References
///
/// Method: `docs/methods/batch.md#batch_force_scalar`.
/// No outside source is named for this method.
#[cfg(feature = "simd")]
pub fn batch_force_scalar(force: bool) {
    kernel::force_scalar(force);
}

/// Computes the height gap of many orbit pairs in one call. Use it when you screen a large
/// catalogue.
///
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
/// # How it fits
///
/// Each result is the one of [`crate::apsis_gap`] for the same lane. Use
/// [`crate::encounter_duration_batch`] for the next filter. [`batch_kernel`] says which code path
/// ran.
///
/// # See also
///
/// - [`crate::apsis_gap`]: the scalar function.
///
/// # References
///
/// Same method as `apsis_gap`; see its entry.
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
    if kernel::simd_apsis([a1, e1, a2, e2], out) {
        return Ok(());
    }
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

/// Computes the time inside a screening sphere for many passes in one call. Use it when you screen
/// a large catalogue.
///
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
/// # How it fits
///
/// Each result is the one of [`crate::encounter_duration`] for the same lane. Use
/// [`crate::apsis_gap_batch`] for the orbit filter. [`batch_kernel`] says which code path ran.
///
/// # See also
///
/// - [`crate::encounter_duration`]: the scalar function.
///
/// # References
///
/// Same method as `encounter_duration`; see its entry.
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
    if kernel::simd_duration([miss, speed, d], out) {
        return Ok(());
    }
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

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
