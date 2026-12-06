//! Boundary properties for the Foster, normal and covariance mutation audit.
use ricemath_conjunction::normal::{normal_upper_quantile, normal_upper_tail};
use ricemath_conjunction::principal_2d;

/// Given a quarter tail or an adjacent float, inversion preserves tail symmetry.
#[test]
fn quarter_tail_boundary_and_reflection() {
    for q in [
        f64::from_bits(0.25_f64.to_bits() - 1),
        0.25,
        f64::from_bits(0.25_f64.to_bits() + 1),
    ] {
        let x = normal_upper_quantile(q).unwrap();
        assert!((normal_upper_tail(x).unwrap() - q).abs() <= f64::EPSILON);
        let reflected = normal_upper_quantile(1.0 - q).unwrap();
        assert!((x + reflected).abs() <= 2.0 * f64::EPSILON);
    }
    for q in [
        f32::from_bits(0.25_f32.to_bits() - 1),
        0.25,
        f32::from_bits(0.25_f32.to_bits() + 1),
    ] {
        let x = normal_upper_quantile(q).unwrap();
        assert!((normal_upper_tail(x).unwrap() - q).abs() <= f32::EPSILON);
    }
}

/// A zero positive-semidefinite covariance has two zero eigenvalues and angle zero.
#[test]
fn zero_covariance_has_exact_zero_axes() {
    let axes = principal_2d(0.0_f64, 0.0, 0.0).unwrap();
    assert_eq!(axes.var_major.to_bits(), 0.0_f64.to_bits());
    assert_eq!(axes.var_minor.to_bits(), 0.0_f64.to_bits());
    assert_eq!(axes.angle.to_bits(), 0.0_f64.to_bits());
    let axes = principal_2d(0.0_f32, 0.0, 0.0).unwrap();
    assert_eq!(axes.var_major.to_bits(), 0.0_f32.to_bits());
    assert_eq!(axes.var_minor.to_bits(), 0.0_f32.to_bits());
    assert_eq!(axes.angle.to_bits(), 0.0_f32.to_bits());
}

/// A centred isotropic Gaussian has radial mass `1 - exp(-r²/2)`.
#[test]
fn isotropic_disk_matches_closed_form_within_two_ulps() {
    use ricemath_conjunction::{Encounter, pc_foster};

    let e = Encounter {
        xm: 0.0_f64,
        zm: 0.0,
        sxx: 1.0,
        sxz: 0.0,
        szz: 1.0,
    };
    for r in [17.0 / 8.0, 11.0 / 4.0] {
        let expected = -libm::expm1(-r * r / 2.0);
        let actual = pc_foster(e, r).unwrap();
        assert!(actual.to_bits().abs_diff(expected.to_bits()) <= 2, "r={r}");
    }
}
