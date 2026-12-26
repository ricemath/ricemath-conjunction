//! The measured-value types are those of `ricemath-core`, shared by the ricemath libraries.
use num_core::measured::Measured;
use ricemath_conjunction::normal::normal_interval_u;
use ricemath_conjunction::uncertain::UncertainError;

#[test]
fn shared_measured_goes_into_a_u_function() {
    let a: Measured<f64> = Measured::new(0.5, 0.01).unwrap();
    let b: Measured<f64> = Measured::exact(0.5);
    let shared = normal_interval_u(a, b).unwrap();
    let local = normal_interval_u(
        ricemath_conjunction::uncertain::Measured::new(0.5_f64, 0.01).unwrap(),
        ricemath_conjunction::uncertain::Measured::exact(0.5_f64),
    )
    .unwrap();
    assert_eq!(shared.value.to_bits(), local.value.to_bits());
    assert_eq!(shared.std_dev.to_bits(), local.std_dev.to_bits());
}

#[test]
fn from_fraction_gives_an_exact_input() {
    let fraction = num_core::Fraction::new(1, 4).unwrap();
    let m = ricemath_conjunction::uncertain::Measured::<f64>::from_fraction(fraction).unwrap();
    assert_eq!(m.value().to_bits(), 0.25_f64.to_bits());
    assert_eq!(m.std_dev().to_bits(), 0);
}

#[test]
fn shared_error_converts_with_the_same_text() {
    let error = Measured::new(1.0_f64, -1.0).unwrap_err();
    let converted: UncertainError = error.into();
    assert_eq!(converted.to_string(), "std_dev is negative, infinite or NaN");
    assert!(matches!(converted, UncertainError::BadStdDev { input: "" }));
}
