//! Screening corners and absence of a finite tangent slope.
use ricemath_conjunction::{
    screen,
    uncertain::{Measured, UncertainError},
};

#[test]
fn duration_tangent_and_exact_inputs() {
    let exact = Measured::exact;
    let out = screen::encounter_duration_u(exact(1.0_f64), exact(2.0), exact(1.0)).unwrap();
    assert_eq!(out.value.to_bits(), 0);
    assert_eq!(out.std_dev.to_bits(), 0);
    assert!(matches!(
        screen::encounter_duration_propagate([1.0_f64, 2.0, 1.0], [0.0; 3], None),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(
        screen::encounter_duration_u(Measured::new(1.0_f64, 0.1).unwrap(), exact(2.0), exact(1.0))
            .is_err()
    );
    let out =
        screen::encounter_duration_u(exact(1.0_f64), Measured::new(2.0, 0.1).unwrap(), exact(1.0))
            .unwrap();
    assert_eq!(out.std_dev.to_bits(), 0);
    let inside = screen::encounter_duration_u(
        Measured::new(0.99_f64, 0.01).unwrap(),
        exact(2.0),
        exact(1.0),
    )
    .unwrap();
    assert!(inside.warning.is_some());
}

#[test]
fn apsis_corner_compares_whole_gradients() {
    for a2 in [0.999_f64, 1.001] {
        let p = screen::apsis_gap_propagate(
            [1.0_f64, 0.1, a2, 0.1],
            [0.01, 0.0, 0.01, 0.0],
            Some([
                [1.0, 0.0, 0.8, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.8, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ]),
        )
        .unwrap();
        assert_eq!(
            p.output.value.to_bits(),
            screen::apsis_gap(1.0, 0.1, a2, 0.1).unwrap().to_bits()
        );
        assert!(p.output.warning.is_some());
        let g = p.gradient;
        let sigma =
            ((g[0] * 0.01).powi(2) + (g[2] * 0.01).powi(2) + 1.6 * g[0] * g[2] * 0.0001).sqrt();
        assert!((p.output.std_dev - sigma).abs() < 1e-14);
    }
}
