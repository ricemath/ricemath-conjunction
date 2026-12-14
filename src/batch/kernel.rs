//! Scalar lane kernel, and the choice of the AVX2 kernel at run time.
use crate::{Error, Float};

pub(super) fn apply<A, T: Float>(
    mut inputs: impl Iterator<Item = A>,
    out: &mut [Result<T, Error>],
    lane: impl Fn(A) -> Result<T, Error>,
) {
    for chunk in out.chunks_mut(64) {
        for (slot, input) in chunk.iter_mut().zip(inputs.by_ref()) {
            *slot = lane(input);
        }
    }
}

#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
#[expect(
    unsafe_code,
    reason = "AVX2 intrinsics need unsafe; the module has SAFETY comments"
)]
#[path = "../simd/x86_64.rs"]
mod x86_64;

#[cfg(feature = "simd")]
static FORCE_SCALAR: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

#[cfg(feature = "simd")]
pub(super) fn force_scalar(force: bool) {
    FORCE_SCALAR.store(force, core::sync::atomic::Ordering::SeqCst);
}

#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
fn use_avx2() -> bool {
    !FORCE_SCALAR.load(core::sync::atomic::Ordering::SeqCst) && x86_64::available()
}

#[cfg(not(all(feature = "simd", feature = "std", target_arch = "x86_64")))]
const fn use_avx2() -> bool {
    false
}

pub(super) fn name() -> &'static str {
    if use_avx2() { "avx2" } else { "scalar" }
}

/// True when the AVX2 kernel filled `out`.
pub(super) fn simd_apsis<T: Float>(ins: [&[T]; 4], out: &mut [Result<T, Error>]) -> bool {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if use_avx2() {
        return x86_64::apsis(ins, out);
    }
    let _ = (ins, out);
    false
}

/// True when the AVX2 kernel filled `out`.
pub(super) fn simd_duration<T: Float>(ins: [&[T]; 3], out: &mut [Result<T, Error>]) -> bool {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if use_avx2() {
        return x86_64::duration(ins, out);
    }
    let _ = (ins, out);
    false
}
