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

#[test]
fn f32_values_keep_plain_bits_and_derivatives_use_f64() {
    use ricemath_conjunction::uncertain::UncertainFloat;
    let p = normal::normal_centred_propagate([0.6_f32, 0.1], [0.002, 0.001], None).unwrap();
    let q = normal::normal_centred_propagate(
        [f64::from(0.6_f32), f64::from(0.1_f32)],
        [f64::from(0.002_f32), f64::from(0.001_f32)],
        None,
    )
    .unwrap();
    assert_eq!(
        p.output.value.to_bits(),
        normal::normal_centred(0.6_f32, 0.1).unwrap().to_bits()
    );
    let rounded = |x: f64| x.to_string().parse::<f32>().unwrap();
    assert_eq!(
        p.output.std_dev.to_bits(),
        rounded(q.output.std_dev).to_bits()
    );
    assert_eq!(
        p.gradient.map(f32::to_bits),
        q.gradient.map(|g| rounded(g).to_bits())
    );
    let mut seed = 0xfedc_8123_7192_0001_u64;
    for _ in 0..10_000 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let x = f64::from_bits(seed);
        if x.is_finite() {
            assert_eq!(f32::round_uncertain(x).to_bits(), rounded(x).to_bits());
        }
    }
    for bits in [
        1_u32,
        0x007f_ffff,
        0x0080_0000,
        0x3f80_0000,
        0x3f80_0001,
        0x7f7f_fffe,
    ] {
        let a = f64::from(f32::from_bits(bits));
        let b = f64::from(f32::from_bits(bits + 1));
        let tie = a.midpoint(b);
        let expected = if bits & 1 == 0 { bits } else { bits + 1 };
        assert_eq!(f32::round_uncertain(tie).to_bits(), expected);
    }
}

#[test]
fn exact_inverse_skips_unrepresentable_slope_but_propagate_requires_it() {
    let exact = normal::normal_quantile_u(Measured::exact(f32::from_bits(1))).unwrap();
    assert_eq!(exact.std_dev.to_bits(), 0);
    assert!(matches!(
        normal::normal_quantile_propagate([f32::from_bits(1)], [0.0], None),
        Err(UncertainError::Unavailable(_))
    ));
}
