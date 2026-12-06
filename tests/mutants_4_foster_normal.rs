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

#[test]
fn audit_reference_bits() {
    use ricemath_conjunction::{Encounter, pc_foster};
    for n in 1_u16..=128 {
        let r = f64::from(n) / 32.0;
        let got = pc_foster(Encounter { xm: 0.0_f64, zm: 0.0, sxx: 1.0, sxz: 0.0, szz: 1.0 }, r).unwrap();
        let want = -libm::expm1(-r * r / 2.0);
        println!("CASE c{} {} {}", n, got.to_bits(), want.to_bits());
    }
    for (i,line) in include_str!("fixtures/values.tsv").lines().enumerate() {
        let columns: Vec<_> = line.split('\t').collect();
        if let &["pc_foster", "-", args, "-", oracle, ..] = columns.as_slice() {
            let args: Vec<f64> = args.split_whitespace().map(|s| s.parse().unwrap()).collect();
            let &[xm,zm,sxx,sxz,szz,r] = args.as_slice() else { panic!("args"); };
            let got = pc_foster(Encounter {xm,zm,sxx,sxz,szz},r).unwrap();
            let want: f64 = oracle.parse().unwrap();
            println!("CASE f{} {} {}",i,got.to_bits(),want.to_bits());
        }
    }
}
