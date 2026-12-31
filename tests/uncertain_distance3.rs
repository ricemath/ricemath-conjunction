//! First-order uncertainty of the three-dimensional normal tail.
use ricemath_conjunction::distance3::{mahalanobis_3d_tail, mahalanobis_3d_tail_u};
use ricemath_conjunction::uncertain::{Measured, UncertainError, WarningKind};

#[test]
fn tail_uncertainty_matches_analytic_derivative_and_plain_bits() {
    // Given a measured distance, when its tail is propagated, then sigma is |Q'(d)| sigma_d.
    for d in [0.0_f64, 0.1, 1.0, 2.0, 5.0, 12.0, 30.0] {
        let sigma = 0.01;
        let result = mahalanobis_3d_tail_u(Measured::new(d, sigma).unwrap()).unwrap();
        let derivative = libm::sqrt(2.0 / core::f64::consts::PI) * d * d * libm::exp(-0.5 * d * d);
        let expected = derivative * sigma;
        assert!((result.std_dev - expected).abs() <= 1e-6 * expected);
        assert_eq!(
            result.value.to_bits(),
            mahalanobis_3d_tail(d).unwrap().to_bits()
        );
    }
}

#[test]
fn exact_and_extreme_distances_have_finite_uncertainty() {
    for d in [0.0_f64, 2.0, 40.0, 1e200, f64::MAX] {
        let result = mahalanobis_3d_tail_u(Measured::exact(d)).unwrap();
        assert_eq!(result.std_dev.to_bits(), 0.0_f64.to_bits());
        assert!(result.warning.is_none());
        assert_eq!(
            result.value.to_bits(),
            mahalanobis_3d_tail(d).unwrap().to_bits()
        );
        let measured = mahalanobis_3d_tail_u(Measured::new(d, 0.01).unwrap()).unwrap();
        assert!(measured.std_dev.is_finite());
    }
}

#[test]
fn single_precision_preserves_plain_bits_and_rounds_uncertainty() {
    let result = mahalanobis_3d_tail_u(Measured::new(2.0_f32, 0.01).unwrap()).unwrap();
    let expected =
        libm::sqrt(2.0 / core::f64::consts::PI) * 4.0 * libm::exp(-2.0) * f64::from(0.01_f32);
    assert!((f64::from(result.std_dev) - expected).abs() <= 1e-6 * expected);
    assert_eq!(
        result.value.to_bits(),
        mahalanobis_3d_tail(2.0_f32).unwrap().to_bits()
    );
}

#[test]
fn two_sigma_crossing_zero_warns_and_invalid_distances_keep_plain_errors() {
    let near = mahalanobis_3d_tail_u(Measured::new(0.1_f64, 0.1).unwrap()).unwrap();
    let warning = near.warning.unwrap();
    assert_eq!(warning.kind, WarningKind::NearLimit);
    assert_eq!(warning.input, "d");
    let safe = mahalanobis_3d_tail_u(Measured::new(0.2_f64, 0.1).unwrap()).unwrap();
    assert!(safe.warning.is_none());
    for d in [-1.0_f64, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        let error = mahalanobis_3d_tail_u(Measured::exact(d)).unwrap_err();
        assert_eq!(
            error,
            UncertainError::Plain(mahalanobis_3d_tail(d).unwrap_err())
        );
    }
}
