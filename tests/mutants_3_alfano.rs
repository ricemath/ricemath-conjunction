//! Regression tests for dilution inversion at floating-point boundaries.
use ricemath_conjunction::alfano::{pc_dilution_scales, pc_small_radius_scaled};
use ricemath_conjunction::{Encounter, Float, pc_max_small_radius};

fn encounter<T: Float>() -> Encounter<T> {
    Encounter {
        xm: T::ONE,
        zm: T::ZERO,
        sxx: T::ONE,
        sxz: T::ZERO,
        szz: T::ONE,
    }
}

/// Given an underflowed ratio, when inverted, then both finite endpoints meet the threshold.
#[test]
fn underflowed_ratio_preserves_finite_endpoints() {
    let e = encounter::<f64>();
    let r = 1e150;
    let threshold = 1e-100;
    let maximum = pc_max_small_radius(e, r).unwrap();
    assert_eq!((threshold / maximum.pc).to_bits(), 0.0_f64.to_bits());
    let [lo, hi] = pc_dilution_scales(e, r, threshold).unwrap();
    assert!(lo > 0.0 && lo < maximum.k && maximum.k < hi && hi.is_finite());
    for k in [lo, hi] {
        // Evaluate the defining normal density in log space: its exponential
        // underflows at the low endpoint even though the full probability is finite.
        let log_pc = 2.0 * (r / k).ln() - core::f64::consts::LN_2 - 0.5 / (k * k);
        assert!(
            (log_pc - threshold.ln()).abs() <= 4096.0 * f64::EPSILON,
            "k={k}, log_pc={log_pc}"
        );
    }
}

fn epsilon_threshold<T: Float>() {
    let e = encounter::<T>();
    let maximum = pc_max_small_radius(e, T::ONE).unwrap();
    let threshold = maximum.pc * T::EPSILON;
    assert_eq!(
        (threshold / maximum.pc).to_f64().to_bits(),
        T::EPSILON.to_f64().to_bits()
    );
    let [lo, hi] = pc_dilution_scales(e, T::ONE, threshold).unwrap();
    assert!(lo < maximum.k && maximum.k < hi);
    // At ratio epsilon the high endpoint's exponent changes this limit by
    // less than one epsilon; the log-limit path can lose several extra ulps.
    let limit = (T::HALF / threshold).sqrt();
    assert!((hi / limit - T::ONE).abs() <= T::EPSILON);
    for k in [lo, hi] {
        let actual = pc_small_radius_scaled(e, T::ONE, k).unwrap();
        assert!((actual / threshold - T::ONE).abs() <= T::from(64) * T::EPSILON);
    }
}

/// Given ratio exactly epsilon, when inverted, then the endpoints reproduce the threshold.
#[test]
fn epsilon_ratio_boundary() {
    epsilon_threshold::<f64>();
    epsilon_threshold::<f32>();
}

fn separated_branches<T: Float>() {
    let e = encounter::<T>();
    let maximum = pc_max_small_radius(e, T::ONE).unwrap();
    let threshold = maximum.pc * (T::ONE - T::EPSILON);
    let delta = T::ONE - threshold / maximum.pc;
    let separation = (T::TWO * delta).sqrt();
    let [lo, hi] = pc_dilution_scales(e, T::ONE, threshold).unwrap();
    // Reversion at the double root gives u = 1 +/- sqrt(2 delta) + O(delta).
    // The next coefficient is 2/3, so 2 delta plus roundoff encloses both roots.
    for (k, sign) in [(lo, T::ONE), (hi, -T::ONE)] {
        let q = maximum.k / k;
        let u = q * q;
        let expected = T::ONE + sign * separation;
        assert!((u - expected).abs() <= T::TWO * delta + T::from(8) * T::EPSILON);
    }
}

/// Given a threshold just below the maximum, when inverted, then both branches stay separated.
#[test]
fn near_maximum_preserves_branch_separation() {
    separated_branches::<f64>();
    separated_branches::<f32>();
}

// Reuse the existing API regressions so one integration binary covers Alfano mutations.
#[path = "pc_dilution.rs"]
mod dilution_regressions;
#[path = "alfano.rs"]
mod maximum_regressions;
#[path = "pc_shape.rs"]
mod shape_regressions;
