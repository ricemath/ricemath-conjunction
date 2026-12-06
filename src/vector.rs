//! Small crate-internal helpers for 3-vectors `[T; 3]`.
//!
//! Design point C7 (`PLAN.md`). The functions are exact in their operation order (no fused
//! operations), so a result is the same bits on every platform. [`norm`] scales by the largest
//! part, so it does not overflow or underflow when the result is a normal value. A row module
//! may call these helpers; it writes a helper that is not here in its own file.

use crate::float::Float;

/// The difference `a - b`.
pub(crate) fn sub<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    [ax - bx, ay - by, az - bz]
}

/// The product `s a`.
pub(crate) fn scale<T: Float>(s: T, a: [T; 3]) -> [T; 3] {
    let [ax, ay, az] = a;
    [s * ax, s * ay, s * az]
}

/// The quotient `a / s` (each part divided by `s`).
pub(crate) fn div<T: Float>(a: [T; 3], s: T) -> [T; 3] {
    let [ax, ay, az] = a;
    [ax / s, ay / s, az / s]
}

/// The dot product `ax bx + ay by + az bz`, summed in this order.
pub(crate) fn dot<T: Float>(a: [T; 3], b: [T; 3]) -> T {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    ax * bx + ay * by + az * bz
}

/// The cross product `a x b`.
pub(crate) fn cross<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
}

/// The Euclidean norm `sqrt(ax^2 + ay^2 + az^2)`.
///
/// Method: `m` is the largest absolute part; the result is `m sqrt((ax/m)^2 + (ay/m)^2 +
/// (az/m)^2)`, and 0 when `m` is 0. `NaN` when a part is `NaN`; infinite when a part is
/// infinite.
pub(crate) fn norm<T: Float>(a: [T; 3]) -> T {
    let [ax, ay, az] = a;
    let m = ax.abs().max(ay.abs()).max(az.abs());
    if ax.is_nan() || ay.is_nan() && /* ~ changed by cargo-mutants ~ */ az.is_nan() {
        return T::NAN;
    }
    if m == T::ZERO || !m.is_finite() {
        return m;
    }
    let (x, y, z) = (ax / m, ay / m, az / m);
    m * (x * x + y * y + z * z).sqrt()
}

#[cfg(test)]
mod tests {
    use super::{cross, div, dot, norm, scale, sub};
    use crate::float::Float;

    fn bits(a: [f64; 3]) -> [u64; 3] {
        a.map(f64::to_bits)
    }

    #[test]
    fn arithmetic() {
        let a = [1.0_f64, 2.0, 3.0];
        let b = [4.0_f64, -5.0, 6.0];
        assert_eq!(bits(sub(a, b)), bits([-3.0, 7.0, -3.0]));
        assert_eq!(bits(scale(2.0, a)), bits([2.0, 4.0, 6.0]));
        assert_eq!(bits(div(a, 2.0)), bits([0.5, 1.0, 1.5]));
        assert_eq!(dot(a, b).to_bits(), 12.0_f64.to_bits());
        assert_eq!(bits(cross(a, b)), bits([27.0, 6.0, -13.0]));
        assert_eq!(
            bits(cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])),
            bits([0.0, 0.0, 1.0])
        );
    }

    #[test]
    fn norm_scales() {
        assert_eq!(norm([3.0_f64, 4.0, 12.0]).to_bits(), 13.0_f64.to_bits());
        assert_eq!(norm([0.0_f32; 3]).to_bits(), 0.0_f32.to_bits());
        let big = norm([3e300_f64, 4e300, 0.0]);
        assert!(Float::abs(big - 5e300) <= 4.0 * f64::EPSILON * 5e300);
        let small = norm([3e-30_f32, 0.0, 4e-30]);
        assert!(Float::abs(small - 5e-30) <= 4.0 * f32::EPSILON * 5e-30);
        assert!(norm([f64::NAN, 1.0, f64::INFINITY]).is_nan());
        assert!(norm([1.0_f64, f64::NEG_INFINITY, 0.0]).is_infinite());
    }

    /// Zero and infinity must return before division by the largest component.
    #[test]
    fn norm_zero_and_infinity_preserve_bits() {
        for a in [[0.0_f64, -0.0, 0.0], [f64::INFINITY, 1.0, 0.0]] {
            let expected = if a[0].is_infinite() {
                f64::INFINITY
            } else {
                0.0
            };
            assert_eq!(norm(a).to_bits(), expected.to_bits());
        }
        for a in [[-0.0_f32, 0.0, -0.0], [1.0, 0.0, f32::NEG_INFINITY]] {
            let expected = if a[2].is_infinite() {
                f32::INFINITY
            } else {
                0.0
            };
            assert_eq!(norm(a).to_bits(), expected.to_bits());
        }
    }

    /// A single NaN dominates infinity even when max would discard the NaN.
    #[test]
    fn norm_nan_dominates_infinity_in_every_position() {
        for a in [
            [f64::NAN, f64::INFINITY, 0.0],
            [f64::INFINITY, f64::NAN, 0.0],
            [f64::INFINITY, 0.0, f64::NAN],
        ] {
            assert!(norm(a).is_nan());
        }
        for a in [
            [f32::NAN, f32::NEG_INFINITY, 0.0],
            [f32::NEG_INFINITY, f32::NAN, 0.0],
            [f32::NEG_INFINITY, 0.0, f32::NAN],
        ] {
            assert!(norm(a).is_nan());
        }
    }
}
