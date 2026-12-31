//! Exact scalar inputs preserve the plain results and remain available at the crate root.

use ricemath_conjunction::{
    Encounter, Error, apsis_gap_ratio, encounter_duration_ratio, normal_centred_ratio,
    normal_interval_ratio, pc_chan_ratio, pc_foster_ratio,
};

#[test]
fn root_forms_accept_signed_integer_widths_and_ratios() {
    let plain = ricemath_conjunction::normal_interval(-1.0_f64, 1.0).unwrap();
    for result in [
        normal_interval_ratio(-1_i32, 1_i32),
        normal_interval_ratio(-1_i64, 1_i64),
        normal_interval_ratio((-2_i64, 2_i64), (2_i64, 2_i64)),
    ] {
        assert_eq!(result.unwrap().to_bits(), plain.to_bits());
    }
    assert_eq!(
        apsis_gap_ratio(1_i32, 0_i64, 4_i64, 0_i32)
            .unwrap()
            .to_bits(),
        3.0_f64.to_bits()
    );
}

#[test]
fn ratio_forms_keep_domain_checks_and_exact_boundaries() {
    assert_eq!(
        normal_centred_ratio(0_i32, (0, 1)).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        encounter_duration_ratio(1_i64, 1_i32, (2, 2))
            .unwrap()
            .to_bits(),
        0.0_f64.to_bits()
    );
    for result in [
        normal_interval_ratio((1, 0), 1_i32),
        normal_interval_ratio(2_i32, 1_i64),
        normal_interval_ratio(0_i32, 9_007_199_254_740_993_i64),
    ] {
        assert!(matches!(result, Err(Error::InvalidInput { .. })));
    }
}

#[test]
fn encounter_ratio_forms_round_only_scalar_arguments() {
    let encounter = Encounter {
        xm: 1.0_f64,
        zm: 0.0,
        sxx: 4.0,
        sxz: 0.0,
        szz: 1.0,
    };
    assert_eq!(
        pc_chan_ratio(encounter, (1, 10)).unwrap().to_bits(),
        ricemath_conjunction::pc_chan(encounter, 0.1)
            .unwrap()
            .to_bits()
    );
    assert_eq!(
        pc_foster_ratio(encounter, (1, 10)).unwrap().to_bits(),
        ricemath_conjunction::pc_foster(encounter, 0.1)
            .unwrap()
            .to_bits()
    );
}
