//! AVX2 lane kernels of the batch functions. Each lane does the operations of the scalar code in
//! the same order (no fused multiply-add, no reordered sum). A lane with an invalid input or a
//! non-finite result is left to the scalar function, so values and errors have the same bits.
use crate::{Error, Float};
use core::arch::x86_64::{
    __m256, __m256d, _CMP_GE_OQ, _CMP_GT_OQ, _CMP_LE_OQ, _CMP_LT_OQ, _mm256_add_pd, _mm256_add_ps,
    _mm256_and_pd, _mm256_and_ps, _mm256_andnot_pd, _mm256_andnot_ps, _mm256_blendv_pd,
    _mm256_blendv_ps, _mm256_cmp_pd, _mm256_cmp_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd,
    _mm256_loadu_ps, _mm256_max_pd, _mm256_max_ps, _mm256_min_pd, _mm256_min_ps,
    _mm256_movemask_pd, _mm256_movemask_ps, _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd,
    _mm256_set1_ps, _mm256_sqrt_pd, _mm256_sqrt_ps, _mm256_sub_pd, _mm256_sub_ps, _mm256_xor_pd,
    _mm256_xor_ps,
};

/// True when the processor has AVX2.
pub(crate) fn available() -> bool {
    is_x86_feature_detected!("avx2")
}

/// Copy a value between two types of the same size (`f32` or `f64` lanes and `T`).
fn same_bits<A: Copy, B: Copy>(a: &A) -> B {
    debug_assert_eq!(size_of::<A>(), size_of::<B>());
    // SAFETY: the callers pass `f32` or `f64` data and `T: Float`, which is sealed to those two
    // types. `A` and `B` then are the same type, so the read is aligned, in bounds and valid.
    unsafe { core::ptr::read(core::ptr::from_ref(a).cast::<B>()) }
}

macro_rules! kernels {
    ($m:ident, $t:ty, $v:ty, $w:expr, $ld:ident, $set1:ident, $add:ident, $sub:ident, $mul:ident,
     $div:ident, $sqrt:ident, $max:ident, $min:ident, $cmp:ident, $and:ident, $andnot:ident,
     $xor:ident, $blend:ident, $mm:ident) => {
        mod $m {
            use super::*;

            #[target_feature(enable = "avx2")]
            fn load(a: &[$t; $w]) -> $v {
                // SAFETY: `a` holds exactly one full vector; the load is unaligned.
                unsafe { $ld(a.as_ptr()) }
            }
            #[target_feature(enable = "avx2")]
            fn finish(r: $v, valid: $v) -> ([$t; $w], u32) {
                let inf = $set1(<$t>::INFINITY);
                let fin = $cmp::<_CMP_LT_OQ>($andnot($set1(-0.0), r), inf);
                (
                    same_bits(&r),
                    u32::try_from($mm($and(valid, fin))).unwrap_or(0),
                )
            }
            /// Lanes that are finite and greater than 0.
            #[target_feature(enable = "avx2")]
            fn positive(x: $v) -> $v {
                let inf = $set1(<$t>::INFINITY);
                $and(
                    $cmp::<_CMP_GT_OQ>(x, $set1(0.0)),
                    $cmp::<_CMP_LT_OQ>(x, inf),
                )
            }

            #[target_feature(enable = "avx2")]
            pub(super) fn apsis(i: [[$t; $w]; 4]) -> ([$t; $w], u32) {
                let [a1, e1, a2, e2] = i.map(|x| load(&x));
                let (zero, one, two) = ($set1(0.0), $set1(1.0), $set1(2.0));
                let ecc = |e: $v| $and($cmp::<_CMP_GE_OQ>(e, zero), $cmp::<_CMP_LT_OQ>(e, one));
                let valid = $and($and(positive(a1), ecc(e1)), $and(positive(a2), ecc(e2)));
                let (q1, q2) = ($mul(a1, $sub(one, e1)), $mul(a2, $sub(one, e2)));
                let (p1, p2) = ($mul(a1, $add(one, e1)), $mul(a2, $add(one, e2)));
                let inner1 = $and($cmp::<_CMP_GE_OQ>(q1, q2), $cmp::<_CMP_LE_OQ>(p1, p2));
                let inner2 = $and($cmp::<_CMP_GE_OQ>(q2, q1), $cmp::<_CMP_LE_OQ>(p2, p1));
                let sign = $set1(-0.0);
                let g1 = $mul($xor($mul(a1, e1), sign), two);
                let g2 = $mul($xor($mul(a2, e2), sign), two);
                let g3 = $sub($max(q1, q2), $min(p1, p2));
                finish($blend($blend(g3, g2, inner2), g1, inner1), valid)
            }

            #[target_feature(enable = "avx2")]
            pub(super) fn duration(i: [[$t; $w]; 3]) -> ([$t; $w], u32) {
                let [miss, speed, d] = i.map(|x| load(&x));
                let zero = $set1(0.0);
                let miss_ok = $and(
                    $cmp::<_CMP_GE_OQ>(miss, zero),
                    $cmp::<_CMP_LT_OQ>(miss, $set1(<$t>::INFINITY)),
                );
                let valid = $and(miss_ok, $and(positive(speed), positive(d)));
                let root = $sqrt($mul($sub(d, miss), $add(d, miss)));
                let r = $div($mul($set1(2.0), root), speed);
                finish($blend(r, zero, $cmp::<_CMP_GE_OQ>(miss, d)), valid)
            }
        }
    };
}

kernels!(
    f64x4,
    f64,
    __m256d,
    4,
    _mm256_loadu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_sqrt_pd,
    _mm256_max_pd,
    _mm256_min_pd,
    _mm256_cmp_pd,
    _mm256_and_pd,
    _mm256_andnot_pd,
    _mm256_xor_pd,
    _mm256_blendv_pd,
    _mm256_movemask_pd
);
kernels!(
    f32x8,
    f32,
    __m256,
    8,
    _mm256_loadu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_sqrt_ps,
    _mm256_max_ps,
    _mm256_min_ps,
    _mm256_cmp_ps,
    _mm256_and_ps,
    _mm256_andnot_ps,
    _mm256_xor_ps,
    _mm256_blendv_ps,
    _mm256_movemask_ps
);

// The four wrappers below are called only after `available()` returned true.
fn apsis_f64(i: [[f64; 4]; 4]) -> ([f64; 4], u32) {
    // SAFETY: AVX2 was detected at run time before the kernel was chosen.
    unsafe { f64x4::apsis(i) }
}
fn apsis_f32(i: [[f32; 8]; 4]) -> ([f32; 8], u32) {
    // SAFETY: AVX2 was detected at run time before the kernel was chosen.
    unsafe { f32x8::apsis(i) }
}
fn duration_f64(i: [[f64; 4]; 3]) -> ([f64; 4], u32) {
    // SAFETY: AVX2 was detected at run time before the kernel was chosen.
    unsafe { f64x4::duration(i) }
}
fn duration_f32(i: [[f32; 8]; 3]) -> ([f32; 8], u32) {
    // SAFETY: AVX2 was detected at run time before the kernel was chosen.
    unsafe { f32x8::duration(i) }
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

/// Fill `out` with `apsis_gap` lanes; false when the AVX2 kernel does not apply.
pub(crate) fn apsis<T: Float>(ins: [&[T]; 4], out: &mut [Result<T, Error>]) -> bool {
    let scalar = |[a, b, c, d]: [T; 4]| crate::apsis_gap(a, b, c, d);
    match size_of::<T>() {
        8 if available() => drive::<T, f64, 4, 4>(ins, out, apsis_f64, scalar),
        4 if available() => drive::<T, f32, 8, 4>(ins, out, apsis_f32, scalar),
        _ => return false,
    }
    true
}

/// Fill `out` with `encounter_duration` lanes; false when the AVX2 kernel does not apply.
pub(crate) fn duration<T: Float>(ins: [&[T]; 3], out: &mut [Result<T, Error>]) -> bool {
    let scalar = |[a, b, c]: [T; 3]| crate::encounter_duration(a, b, c);
    match size_of::<T>() {
        8 if available() => {
            drive::<T, f64, 4, 3>(ins, out, duration_f64, scalar);
        }
        4 if available() => {
            drive::<T, f32, 8, 3>(ins, out, duration_f32, scalar);
        }
        _ => return false,
    }
    true
}
