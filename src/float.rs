//! The float trait of the crate: the operations that the conjunction relations need, for `f32`
//! and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so a
//! function gives the same bits on every platform. Small integer constants come from
//! `From<u16>` (exact in both types), for example `T::from(120)`.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    pub trait FromF64 {
        fn from_f64(value: f64) -> Self;
    }
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    num_core::measured::MeasuredFloat
    + Copy
    + Debug
    + Display
    + PartialOrd
    + From<u16>
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + private::FromF64
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi.
    const PI: Self;
    /// The full turn 2 pi.
    const TAU: Self;
    /// Euler's number e = exp(1).
    const E: Self;
    /// `1 / sqrt(2)`.
    const FRAC_1_SQRT_2: Self;
    /// `2 / sqrt(pi)`.
    const FRAC_2_SQRT_PI: Self;
    /// A quiet `NaN`.
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value (libm).
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is `NaN`).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is `NaN`).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// `self` with the sign of `sign` (libm).
    #[must_use]
    fn copysign(self, sign: Self) -> Self;
    /// The nearest integer value, halfway cases away from 0 (libm).
    #[must_use]
    fn round(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The cube root (libm).
    #[must_use]
    fn cbrt(self) -> Self;
    /// `sqrt(self^2 + other^2)` without overflow or underflow of the squares (libm).
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The tangent (libm).
    #[must_use]
    fn tan(self) -> Self;
    /// The arc sine (libm).
    #[must_use]
    fn asin(self) -> Self;
    /// The arc cosine (libm).
    #[must_use]
    fn acos(self) -> Self;
    /// The arc tangent (libm).
    #[must_use]
    fn atan(self) -> Self;
    /// The arc tangent of `self / other` in the quadrant of the point `(other, self)` (libm).
    #[must_use]
    fn atan2(self, other: Self) -> Self;
    /// The hyperbolic sine (libm).
    #[must_use]
    fn sinh(self) -> Self;
    /// The hyperbolic cosine (libm).
    #[must_use]
    fn cosh(self) -> Self;
    /// The hyperbolic tangent (libm).
    #[must_use]
    fn tanh(self) -> Self;
    /// The inverse hyperbolic sine (libm).
    #[must_use]
    fn asinh(self) -> Self;
    /// The inverse hyperbolic tangent (libm).
    #[must_use]
    fn atanh(self) -> Self;
    /// The error function `erf` (libm).
    #[must_use]
    fn erf(self) -> Self;
    /// The complementary error function `erfc = 1 - erf`, exact also where `erf` is near 1
    /// (libm).
    #[must_use]
    fn erfc(self) -> Self;
    /// The natural logarithm of the absolute value of the gamma function (libm).
    #[must_use]
    fn ln_gamma(self) -> Self;
    /// True for `NaN`.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor `NaN`.
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ident, $to64:expr, $abs:path, $copysign:path, $round:path, $sqrt:path, $cbrt:path,
     $hypot:path, $exp:path, $expm1:path, $ln:path, $ln1p:path, $sin:path, $cos:path,
     $tan:path, $asin:path, $acos:path, $atan:path, $atan2:path, $sinh:path, $cosh:path,
     $tanh:path, $asinh:path, $atanh:path, $erf:path, $erfc:path, $lgamma:path) => {
        impl private::FromF64 for $t {
            fn from_f64(value: f64) -> Self {
                <$t as num_core::Scalar>::from_f64(value)
            }
        }
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = core::$t::consts::PI;
            const TAU: Self = core::$t::consts::TAU;
            const E: Self = core::$t::consts::E;
            const FRAC_1_SQRT_2: Self = core::$t::consts::FRAC_1_SQRT_2;
            const FRAC_2_SQRT_PI: Self = core::$t::consts::FRAC_2_SQRT_PI;
            const NAN: Self = $t::NAN;
            const EPSILON: Self = $t::EPSILON;
            const MAX: Self = $t::MAX;
            const MIN_POSITIVE: Self = $t::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = $t::MANTISSA_DIGITS;

            #[inline]
            fn to_f64(self) -> f64 {
                $to64(self)
            }
            #[inline]
            fn abs(self) -> Self {
                $abs(self)
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn copysign(self, sign: Self) -> Self {
                $copysign(self, sign)
            }
            #[inline]
            fn round(self) -> Self {
                $round(self)
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn cbrt(self) -> Self {
                $cbrt(self)
            }
            #[inline]
            fn hypot(self, other: Self) -> Self {
                $hypot(self, other)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn tan(self) -> Self {
                $tan(self)
            }
            #[inline]
            fn asin(self) -> Self {
                $asin(self)
            }
            #[inline]
            fn acos(self) -> Self {
                $acos(self)
            }
            #[inline]
            fn atan(self) -> Self {
                $atan(self)
            }
            #[inline]
            fn atan2(self, other: Self) -> Self {
                $atan2(self, other)
            }
            #[inline]
            fn sinh(self) -> Self {
                $sinh(self)
            }
            #[inline]
            fn cosh(self) -> Self {
                $cosh(self)
            }
            #[inline]
            fn tanh(self) -> Self {
                $tanh(self)
            }
            #[inline]
            fn asinh(self) -> Self {
                $asinh(self)
            }
            #[inline]
            fn atanh(self) -> Self {
                $atanh(self)
            }
            #[inline]
            fn erf(self) -> Self {
                $erf(self)
            }
            #[inline]
            fn erfc(self) -> Self {
                $erfc(self)
            }
            #[inline]
            fn ln_gamma(self) -> Self {
                $lgamma(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                $t::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                $t::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    f64::from,
    libm::fabsf,
    libm::copysignf,
    libm::roundf,
    libm::sqrtf,
    libm::cbrtf,
    libm::hypotf,
    libm::expf,
    libm::expm1f,
    libm::logf,
    libm::log1pf,
    libm::sinf,
    libm::cosf,
    libm::tanf,
    libm::asinf,
    libm::acosf,
    libm::atanf,
    libm::atan2f,
    libm::sinhf,
    libm::coshf,
    libm::tanhf,
    libm::asinhf,
    libm::atanhf,
    libm::erff,
    libm::erfcf,
    libm::lgammaf
);
impl_float!(
    f64,
    core::convert::identity,
    libm::fabs,
    libm::copysign,
    libm::round,
    libm::sqrt,
    libm::cbrt,
    libm::hypot,
    libm::exp,
    libm::expm1,
    libm::log,
    libm::log1p,
    libm::sin,
    libm::cos,
    libm::tan,
    libm::asin,
    libm::acos,
    libm::atan,
    libm::atan2,
    libm::sinh,
    libm::cosh,
    libm::tanh,
    libm::asinh,
    libm::atanh,
    libm::erf,
    libm::erfc,
    libm::lgamma
);

/// Convert an `f64` intermediate into one of the sealed float types.
pub(crate) fn from_f64<T: Float>(value: f64) -> T {
    private::FromF64::from_f64(value)
}

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(9.0_f32), 3.0));
        assert!(same(Float::cbrt(27.0_f64), 3.0));
        assert!(same(Float::hypot(3.0_f32, 4.0), 5.0));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::exp_m1(0.0_f64), 0.0));
        assert!(same(Float::ln_1p(0.0_f64), 0.0));
        assert!(same(Float::sin(0.0_f64), 0.0));
        assert!(same(Float::cos(0.0_f32), 1.0));
        assert!(same(Float::tan(0.0_f64), 0.0));
    }

    #[test]
    fn inverse_and_hyperbolic_functions_use_libm() {
        assert!(same(Float::asin(1.0_f64), core::f64::consts::FRAC_PI_2));
        assert!(same(Float::acos(1.0_f32), 0.0));
        assert!(same(Float::atan(0.0_f64), 0.0));
        assert!(same(
            Float::atan2(1.0_f64, 0.0),
            core::f64::consts::FRAC_PI_2
        ));
        assert!(same(Float::sinh(0.0_f32), 0.0));
        assert!(same(Float::cosh(0.0_f64), 1.0));
        assert!(same(Float::tanh(0.0_f64), 0.0));
        assert!(same(Float::asinh(0.0_f32), 0.0));
        assert!(same(Float::atanh(0.0_f64), 0.0));
        assert!(same(Float::abs(-2.5_f32), 2.5));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert!(same(Float::copysign(2.0_f64, -1.0), -2.0));
        assert!(same(Float::round(2.5_f64), 3.0));
        assert!(same(Float::round(-0.4_f32), -0.0));
        assert!(same(Float::erf(0.0_f64), 0.0));
        assert!(same(Float::erfc(0.0_f32), 1.0));
        assert!(same(Float::ln_gamma(1.0_f64), 0.0));
        assert!(
            Float::abs(Float::ln_gamma(3.0_f32) - core::f32::consts::LN_2) <= 4.0 * f32::EPSILON
        );
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as From<u16>>::from(120), 120.0));
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(<f64 as Float>::TAU, 2.0 * <f64 as Float>::PI));
        assert!(same(<f64 as Float>::E, core::f64::consts::E));
        assert!(same(
            <f32 as Float>::FRAC_1_SQRT_2,
            core::f32::consts::FRAC_1_SQRT_2
        ));
        assert!(same(
            <f64 as Float>::FRAC_2_SQRT_PI,
            core::f64::consts::FRAC_2_SQRT_PI
        ));
        assert!(same(<f32 as Float>::MAX, f32::MAX));
        assert!(same(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE));
        assert!(same(<f64 as Float>::EPSILON, f64::EPSILON));
        assert!(same(<f32 as Float>::ZERO + <f32 as Float>::ONE, 1.0));
        assert!(same(Float::min(1.0_f64, 2.0), 1.0));
        assert!(same(Float::max(1.0_f32, 2.0), 2.0));
    }
}
