//! Normal-function uncertainty: exact values, implicit slopes, and linked inputs.
use ricemath_conjunction::{
    normal,
    uncertain::{Measured, UncertainError},
};

#[test]
fn nominal_bits_exact_inputs_and_full_gradient() {
    for (c, h) in [(0.0_f64, 0.0), (0.6, 0.125), (8.0, 0.125), (2.0, 0.5)] {
        let out = normal::normal_centred_u(Measured::exact(c), Measured::exact(h)).unwrap();
        assert_eq!(
            out.value.to_bits(),
            normal::normal_centred(c, h).unwrap().to_bits()
        );
        assert_eq!(out.std_dev.to_bits(), 0);
        let p = normal::normal_centred_propagate([c, h], [0.0, 0.0], None).unwrap();
        assert!(p.gradient[1] >= 0.0);
    }
}

#[test]
fn correlation_is_checked_and_used() {
    let independent = normal::normal_interval_propagate([-1.0_f64, 1.0], [0.1, 0.1], None).unwrap();
    let linked = normal::normal_interval_propagate(
        [-1.0_f64, 1.0],
        [0.1, 0.1],
        Some([[1.0, 1.0], [1.0, 1.0]]),
    )
    .unwrap();
    assert!(independent.output.std_dev > 0.0);
    assert_eq!(linked.output.std_dev.to_bits(), 0);
    for matrix in [
        [[1.0, 0.1], [0.2, 1.0]],
        [[0.5, 0.0], [0.0, 1.0]],
        [[1.0, 1.1], [1.1, 1.0]],
        [[1.0, f64::NAN], [f64::NAN, 1.0]],
    ] {
        assert!(matches!(
            normal::normal_interval_propagate([-1.0_f64, 1.0], [0.1, 0.1], Some(matrix)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
}

#[test]
fn limits_seams_and_plain_errors() {
    let out =
        normal::normal_centred_u(Measured::exact(0.0_f64), Measured::new(0.01, 0.02).unwrap())
            .unwrap();
    assert_eq!(out.warning.unwrap().input, "half");
    for h in [0.124_f64, 0.126] {
        assert!(
            normal::normal_centred_u(Measured::exact(0.6), Measured::new(h, 0.01).unwrap())
                .unwrap()
                .warning
                .is_some()
        );
    }
    for p in [0.001_f64, 0.999] {
        let out = normal::normal_quantile_u(Measured::new(p, 0.01).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "p");
    }
    assert!(matches!(
        normal::normal_quantile_u(Measured::exact(0.0_f64)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        normal::normal_interval_propagate([0.0_f64, 1.0], [-1.0, 0.0], None),
        Err(UncertainError::BadStdDev { input: "lo" })
    ));
}
