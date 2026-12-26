//! Shared uncertainty types and covariance validation.
use ricemath_conjunction::uncertain::{Measured, Uncertain, UncertainError, Warning, WarningKind};

#[test]
fn checked_measurement_and_display() {
    for deviation in [-1.0_f64, f64::INFINITY, f64::NAN] {
        let error = UncertainError::from(Measured::new(2.0, deviation).unwrap_err());
        assert!(matches!(error, UncertainError::BadStdDev { input: "" }));
    }
    let m = Measured::new(f64::NAN, 0.0).unwrap();
    assert!(m.value().is_nan());
    assert_eq!(m.std_dev().to_bits(), 0);
    let output = Uncertain {
        value: 2.0,
        std_dev: 0.1,
        warning: Some(Warning {
            kind: WarningKind::NearLimit,
            input: "half",
        }),
    };
    assert_eq!(output.to_string(), "2 +/- 0.1 (warning: near_limit: half)");
}
