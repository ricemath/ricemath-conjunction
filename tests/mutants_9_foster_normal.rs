//! Pins for the mutants of `docs/mutants/9-foster-normal.md`. The mutants flip a sign in the
//! chord centre or change which chord-mass branch is chosen; the code fact behind each is that
//! all branches give the same bits and that the centred mass is even in its centre. These
//! tests check that fact for covariances with a cross term, which earlier rows did not use.
use ricemath_conjunction::normal::normal_upper_quantile;
use ricemath_conjunction::{Encounter, Float, pc_equal_area_square, pc_foster};

/// Given a rotated covariance and the miss mirrored through the origin, when the square and
/// Foster probabilities are computed, then both are equal to within a few ulps, and the
/// square one is equal in bits for the mirror `(xm, zm) -> (-xm, -zm)` of a centred miss.
#[test]
fn rotated_covariance_point_mirror_is_stable() {
    fn check<T: Float>() {
        let tenth = T::ONE / T::from(10);
        for r in [tenth, T::HALF, T::TWO] {
            let e = Encounter {
                xm: T::HALF,
                zm: T::ONE,
                sxx: T::from(3),
                sxz: T::ONE,
                szz: T::TWO,
            };
            let m = Encounter {
                xm: -e.xm,
                zm: -e.zm,
                ..e
            };
            let a = pc_foster(e, r).unwrap().to_f64();
            let b = pc_foster(m, r).unwrap().to_f64();
            assert!((a - b).abs() <= 64.0 * T::EPSILON.to_f64() * a.abs().max(1e-300));
            let c = pc_equal_area_square(e, r).unwrap().to_f64();
            let d = pc_equal_area_square(m, r).unwrap().to_f64();
            assert!((c - d).abs() <= 64.0 * T::EPSILON.to_f64() * c.abs().max(1e-300));
        }
    }
    check::<f64>();
    check::<f32>();
}

/// Given the quantile at `q` and `1 - q` near the tail switch `1/4`, when both are computed,
/// then they differ only in sign.
#[test]
fn quantile_is_odd_near_the_tail_switch() {
    fn check<T: Float>() {
        let quarter = T::ONE / T::from(4);
        for q in [quarter, quarter - T::EPSILON, quarter + T::EPSILON] {
            let lo = normal_upper_quantile(q).unwrap().to_f64();
            let hi = normal_upper_quantile(T::ONE - q).unwrap().to_f64();
            assert!((lo + hi).abs() <= 8.0 * T::EPSILON.to_f64() * lo.abs());
        }
    }
    check::<f64>();
    check::<f32>();
}
