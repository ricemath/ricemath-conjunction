//! NEON lane kernels of the batch functions (2 lanes of `f64`, 4 of `f32`). Each lane does the
//! operations of the scalar code in the same order: separate multiply and add, no fused
//! multiply-add, no reordered sum. A lane with an invalid input or a non-finite result is left
//! to the scalar function, so values and errors have the same bits.
use crate::{Error, Float};
use core::arch::aarch64::{
    float32x4_t, float64x2_t, uint32x4_t, uint64x2_t, vabsq_f32, vabsq_f64, vaddq_f32, vaddq_f64,
    vandq_u32, vandq_u64, vbslq_f32, vbslq_f64, vcgeq_f32, vcgeq_f64, vcgtq_f32, vcgtq_f64,
    vcleq_f32, vcleq_f64, vcltq_f32, vcltq_f64, vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64,
    vgetq_lane_u32, vgetq_lane_u64, vld1q_f32, vld1q_f64, vmaxq_f32, vmaxq_f64, vminq_f32,
    vminq_f64, vmulq_f32, vmulq_f64, vnegq_f32, vnegq_f64, vsqrtq_f32, vsqrtq_f64, vst1q_f32,
    vst1q_f64, vsubq_f32, vsubq_f64,
};

/// NEON is part of every ARM64 processor, so no run-time check is needed.
pub(crate) const fn available() -> bool {
    true
}

/// Copy a value between two types of the same size (`f32` or `f64` lanes and `T`).
fn same_bits<A: Copy, B: Copy>(a: &A) -> B {
    debug_assert_eq!(size_of::<A>(), size_of::<B>());
    // SAFETY: the callers pass `f32` or `f64` data and `T: Float`, which is sealed to those two
    // types. `A` and `B` then are the same type, so the read is aligned, in bounds and valid.
    unsafe { core::ptr::read(core::ptr::from_ref(a).cast::<B>()) }
}

/// Bit `j` of the result is set when lane `j` of the 64-bit mask is set.
#[target_feature(enable = "neon")]
fn bits64(m: uint64x2_t) -> u32 {
    u32::from(vgetq_lane_u64::<0>(m) != 0) | (u32::from(vgetq_lane_u64::<1>(m) != 0) << 1)
}

/// Bit `j` of the result is set when lane `j` of the 32-bit mask is set.
#[target_feature(enable = "neon")]
fn bits32(m: uint32x4_t) -> u32 {
    u32::from(vgetq_lane_u32::<0>(m) != 0)
        | (u32::from(vgetq_lane_u32::<1>(m) != 0) << 1)
        | (u32::from(vgetq_lane_u32::<2>(m) != 0) << 2)
        | (u32::from(vgetq_lane_u32::<3>(m) != 0) << 3)
}

macro_rules! kernels {
    ($m:ident, $t:ty, $v:ty, $u:ty, $w:expr, $ld:ident, $st:ident, $dup:ident, $add:ident,
     $sub:ident, $mul:ident, $div:ident, $sqrt:ident, $max:ident, $min:ident, $ge:ident,
     $gt:ident, $le:ident, $lt:ident, $and:ident, $abs:ident, $neg:ident, $bsl:ident,
     $bits:ident) => {
        mod $m {
            use super::*;

            #[target_feature(enable = "neon")]
            fn load(a: &[$t; $w]) -> $v {
                // SAFETY: `a` holds exactly one full vector; the load is unaligned.
                unsafe { $ld(a.as_ptr()) }
            }
            #[target_feature(enable = "neon")]
            fn finish(r: $v, valid: $u) -> ([$t; $w], u32) {
                let fin = $lt($abs(r), $dup(<$t>::INFINITY));
                let mut out = [0.0; $w];
                // SAFETY: `out` holds exactly one full vector; the store is unaligned.
                unsafe { $st(out.as_mut_ptr(), r) };
                (out, $bits($and(valid, fin)))
            }
            /// Lanes that are finite and greater than 0.
            #[target_feature(enable = "neon")]
            fn positive(x: $v) -> $u {
                $and($gt(x, $dup(0.0)), $lt(x, $dup(<$t>::INFINITY)))
            }

            #[target_feature(enable = "neon")]
            pub(super) fn apsis(i: [[$t; $w]; 4]) -> ([$t; $w], u32) {
                let [a1, e1, a2, e2] = i.map(|x| load(&x));
                let (zero, one, two) = ($dup(0.0), $dup(1.0), $dup(2.0));
                let ecc = |e: $v| $and($ge(e, zero), $lt(e, one));
                let valid = $and($and(positive(a1), ecc(e1)), $and(positive(a2), ecc(e2)));
                let (q1, q2) = ($mul(a1, $sub(one, e1)), $mul(a2, $sub(one, e2)));
                let (p1, p2) = ($mul(a1, $add(one, e1)), $mul(a2, $add(one, e2)));
                let inner1 = $and($ge(q1, q2), $le(p1, p2));
                let inner2 = $and($ge(q2, q1), $le(p2, p1));
                let g1 = $mul($neg($mul(a1, e1)), two);
                let g2 = $mul($neg($mul(a2, e2)), two);
                let g3 = $sub($max(q1, q2), $min(p1, p2));
                finish($bsl(inner1, g1, $bsl(inner2, g2, g3)), valid)
            }

            #[target_feature(enable = "neon")]
            pub(super) fn duration(i: [[$t; $w]; 3]) -> ([$t; $w], u32) {
                let [miss, speed, d] = i.map(|x| load(&x));
                let zero = $dup(0.0);
                let miss_ok = $and($ge(miss, zero), $lt(miss, $dup(<$t>::INFINITY)));
                let valid = $and(miss_ok, $and(positive(speed), positive(d)));
                let root = $sqrt($mul($sub(d, miss), $add(d, miss)));
                let r = $div($mul($dup(2.0), root), speed);
                finish($bsl($ge(miss, d), zero, r), valid)
            }
        }
    };
}

kernels!(
    f64x2,
    f64,
    float64x2_t,
    uint64x2_t,
    2,
    vld1q_f64,
    vst1q_f64,
    vdupq_n_f64,
    vaddq_f64,
    vsubq_f64,
    vmulq_f64,
    vdivq_f64,
    vsqrtq_f64,
    vmaxq_f64,
    vminq_f64,
    vcgeq_f64,
    vcgtq_f64,
    vcleq_f64,
    vcltq_f64,
    vandq_u64,
    vabsq_f64,
    vnegq_f64,
    vbslq_f64,
    bits64
);
kernels!(
    f32x4,
    f32,
    float32x4_t,
    uint32x4_t,
    4,
    vld1q_f32,
    vst1q_f32,
    vdupq_n_f32,
    vaddq_f32,
    vsubq_f32,
    vmulq_f32,
    vdivq_f32,
    vsqrtq_f32,
    vmaxq_f32,
    vminq_f32,
    vcgeq_f32,
    vcgtq_f32,
    vcleq_f32,
    vcltq_f32,
    vandq_u32,
    vabsq_f32,
    vnegq_f32,
    vbslq_f32,
    bits32
);

// The wrappers below turn the NEON kernels into plain function pointers.
fn apsis_f64(i: [[f64; 2]; 4]) -> ([f64; 2], u32) {
    // SAFETY: NEON is part of every ARM64 processor.
    unsafe { f64x2::apsis(i) }
}
fn apsis_f32(i: [[f32; 4]; 4]) -> ([f32; 4], u32) {
    // SAFETY: NEON is part of every ARM64 processor.
    unsafe { f32x4::apsis(i) }
}
fn duration_f64(i: [[f64; 2]; 3]) -> ([f64; 2], u32) {
    // SAFETY: NEON is part of every ARM64 processor.
    unsafe { f64x2::duration(i) }
}
fn duration_f32(i: [[f32; 4]; 3]) -> ([f32; 4], u32) {
    // SAFETY: NEON is part of every ARM64 processor.
    unsafe { f32x4::duration(i) }
}

/// A vector kernel: lanes in, lanes out and a bit mask of the lanes it computed.
type Vector<U, const W: usize, const K: usize> = fn([[U; W]; K]) -> ([U; W], u32);

/// Run `vec` on full blocks of `W` lanes; the rest, and each lane `vec` rejects, use `scalar`.
fn drive<T: Float, U: Copy, const W: usize, const K: usize>(
    ins: [&[T]; K],
    out: &mut [Result<T, Error>],
    vec: Vector<U, W, K>,
    scalar: fn([T; K]) -> Result<T, Error>,
) {
    let mut start = 0;
    while start < out.len() {
        let end = (start + W).min(out.len());
        let Some(slots) = out.get_mut(start..end) else {
            return;
        };
        let lanes = ins.map(|s| s.get(start..end).unwrap_or(&[]));
        let (mut result, mut valid) = ([T::ZERO; W], 0_u32);
        if end - start == W {
            let mut block = [[T::ZERO; W]; K];
            for (b, l) in block.iter_mut().zip(lanes) {
                *b = <[T; W]>::try_from(l).unwrap_or(*b);
            }
            let (r, m) = vec(block.map(|b| same_bits(&b)));
            result = r.map(|x| same_bits(&x));
            valid = m;
        }
        for (j, (slot, r)) in slots.iter_mut().zip(result).enumerate() {
            *slot = if valid & (1 << j) == 0 {
                scalar(lanes.map(|l| l.get(j).copied().unwrap_or(T::NAN)))
            } else {
                Ok(r)
            };
        }
        start = end;
    }
}

/// Fill `out` with `apsis_gap` lanes; false when the NEON kernel does not apply.
pub(crate) fn apsis<T: Float>(ins: [&[T]; 4], out: &mut [Result<T, Error>]) -> bool {
    let scalar = |[a, b, c, d]: [T; 4]| crate::apsis_gap(a, b, c, d);
    match size_of::<T>() {
        8 => drive::<T, f64, 2, 4>(ins, out, apsis_f64, scalar),
        4 => drive::<T, f32, 4, 4>(ins, out, apsis_f32, scalar),
        _ => return false,
    }
    true
}

/// Fill `out` with `encounter_duration` lanes; false when the NEON kernel does not apply.
pub(crate) fn duration<T: Float>(ins: [&[T]; 3], out: &mut [Result<T, Error>]) -> bool {
    let scalar = |[a, b, c]: [T; 3]| crate::encounter_duration(a, b, c);
    match size_of::<T>() {
        8 => drive::<T, f64, 2, 3>(ins, out, duration_f64, scalar),
        4 => drive::<T, f32, 4, 3>(ins, out, duration_f32, scalar),
        _ => return false,
    }
    true
}
