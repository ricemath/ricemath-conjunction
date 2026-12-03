//! Regression tests for observable effects of the second conjunction mutation group.

use ricemath_conjunction::{
    Cov3, Encounter, Error, State, apsis_gap, encounter_plane, normal_centred, pc_chan, pc_foster,
};

/// Given isotropic covariance, when both disk methods run across the gamma switch,
/// then Chan agrees with independent disk quadrature, including at y = 2.
#[test]
fn chan_large_disks_agree_with_disk_quadrature() {
    let e = Encounter {
        xm: 1.0_f64,
        zm: 0.0,
        sxx: 1.0,
        sxz: 0.0,
        szz: 1.0,
    };
    for r in [
        2.0 - 4.0 * f64::EPSILON,
        2.0,
        2.0 + 4.0 * f64::EPSILON,
        3.0,
        4.0,
    ] {
        let chan = pc_chan(e, r).unwrap();
        let disk = pc_foster(e, r).unwrap();
        assert!(
            (chan - disk).abs() <= 64.0 * f64::EPSILON,
            "r={r}: {chan} {disk:?}"
        );
    }
}

/// Given a covariance with xz exactly on its principal-minor boundary, when it is
/// checked for either object, then it is accepted; a larger xz is rejected by name.
#[test]
fn encounter_xz_minor_boundary_is_checked_for_both_objects() {
    let s1 = State {
        r: [0.0_f64; 3],
        v: [0.0; 3],
    };
    let s2 = State {
        r: [0.0, 1.0, 0.0],
        v: [1.0, 0.0, 0.0],
    };
    let boundary = Cov3 {
        xx: 4.0,
        xy: 0.0,
        xz: 4.0,
        yy: 1.0,
        yz: 0.0,
        zz: 4.0,
    };
    let zero = Cov3 {
        xx: 0.0,
        xy: 0.0,
        xz: 0.0,
        yy: 0.0,
        yz: 0.0,
        zz: 0.0,
    };
    for (c1, c2) in [(boundary, zero), (zero, boundary)] {
        let plane = encounter_plane(s1, s2, c1, c2).unwrap();
        assert_eq!(plane.sxx.to_bits(), 1.0_f64.to_bits());
        assert_eq!(plane.szz.to_bits(), 4.0_f64.to_bits());
    }
    let invalid = Cov3 {
        xz: 5.0,
        ..boundary
    };
    for (c1, c2, name) in [(invalid, zero, "c1"), (zero, invalid, "c2")] {
        assert!(matches!(encounter_plane(s1, s2, c1, c2),
            Err(Error::InvalidInput { name: actual, .. }) if actual == name));
    }
}

/// Given a circular inner shell contained in an eccentric shell, when their gap
/// is computed in either order, then its width is exactly zero, including its sign.
#[test]
fn contained_circular_shell_has_negative_zero_gap() {
    for (a1, e1, a2, e2) in [(2.0_f64, 0.0, 2.0, 0.5), (2.0, 0.5, 2.0, 0.0)] {
        assert_eq!(
            apsis_gap(a1, e1, a2, e2).unwrap().to_bits(),
            (-0.0_f64).to_bits()
        );
    }
}

/// Given an almost central miss, when y is exactly 2, then rounding preserves
/// the central closed form and the mixture converges within its iteration cap.
#[test]
fn chan_gamma_switch_preserves_the_rounded_central_limit() {
    let e = Encounter {
        xm: 1.0_f64 / 1_073_741_824.0,
        zm: 0.0,
        sxx: 1.0,
        sxz: 0.0,
        szz: 1.0,
    };
    let expected = -libm::expm1(-2.0);
    assert_eq!(pc_chan(e, 2.0).unwrap().to_bits(), expected.to_bits());
}

/// Given a miss whose twice-Poisson-mean exceeds the iteration cap, when the
/// zero-probability tail is summed, then the documented convergence error remains visible.
#[test]
fn chan_iteration_cap_precedes_a_late_stop_boundary() {
    let e = Encounter {
        xm: 1100.0_f64,
        zm: 0.0,
        sxx: 1.0,
        sxz: 0.0,
        szz: 1.0,
    };
    assert!(matches!(
        pc_chan(e, 1.0),
        Err(Error::NoConvergence {
            reason: "the Chan Poisson mixture"
        })
    ));
}

/// Given the existing reference row with a large covariance, when Chan returns,
/// then its rounded probability agrees with the stored independent oracle.
#[test]
fn chan_small_probability_matches_rounded_fixture() {
    let row = include_str!("fixtures/values.tsv")
        .lines()
        .find(|line| line.starts_with("pc_chan\t-\t150.0 -20.0 "))
        .unwrap();
    let fields: Vec<_> = row.split(char::from(9)).collect();
    let args: Vec<f64> = fields[2]
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();
    let e = Encounter {
        xm: args[0],
        zm: args[1],
        sxx: args[2],
        sxz: args[3],
        szz: args[4],
    };
    let oracle: f64 = fields[4].parse().unwrap();
    assert_eq!(pc_chan(e, args[5]).unwrap().to_bits(), oracle.to_bits());
}

/// Given a disk more than ten deviations beyond the miss, when the mixture
/// converges, then the probability rounds to one rather than its predecessor.
#[test]
fn chan_saturated_disk_rounds_to_one() {
    let e = Encounter {
        xm: 5.21875_f64,
        zm: 0.0,
        sxx: 1.0,
        sxz: 0.0,
        szz: 1.0,
    };
    assert_eq!(pc_chan(e, 16.0).unwrap().to_bits(), 1.0_f64.to_bits());
}

/// Given a short interval near cancellation of a series coefficient, when its
/// mass is evaluated, then it agrees with the independent erf difference.
#[test]
fn normal_short_interval_does_not_stop_at_a_nearly_zero_coefficient() {
    let centre = 0.741_963_784_317_721_3_f64;
    let half = 0.125;
    let expected = (libm::erf((centre + half) * core::f64::consts::FRAC_1_SQRT_2)
        - libm::erf((centre - half) * core::f64::consts::FRAC_1_SQRT_2))
        * 0.5;
    let actual = normal_centred(centre, half).unwrap();
    assert!((actual - expected).abs() <= 16.0 * f64::EPSILON * expected);
}

/// Given exactly representable thresholds near zero, when their independent
/// erfc tails are inverted, then the returned thresholds retain their bits.
#[test]
fn upper_quantile_preserves_near_midpoint_thresholds() {
    for x in [17.0_f64 / 1024.0, 51.0 / 1024.0] {
        let q = libm::erfc(x * core::f64::consts::FRAC_1_SQRT_2) * 0.5;
        let actual = ricemath_conjunction::normal::normal_upper_quantile(q).unwrap();
        assert_eq!(actual.to_bits(), x.to_bits());
    }
}

/// Given quarter tails, when the f32 quantile is computed, then it rounds to
/// the root independently bracketed in f64 using the erfc definition.
#[test]
fn upper_quantile_quarter_tail_rounds_to_the_nearest_f32() {
    let (mut low, mut high) = (0.0_f64, 1.0_f64);
    for _ in 0..64 {
        let middle = f64::midpoint(low, high);
        if libm::erfc(middle * core::f64::consts::FRAC_1_SQRT_2) * 0.5 > 0.25 {
            low = middle;
        } else {
            high = middle;
        }
    }
    let expected: f32 = (f64::midpoint(low, high)).to_string().parse().unwrap();
    for (q, want) in [(0.25_f32, expected), (0.75, -expected)] {
        let actual = ricemath_conjunction::normal::normal_upper_quantile(q).unwrap();
        assert_eq!(actual.to_bits(), want.to_bits());
    }
}

/// Given an eccentric shell contained in another, when the order is swapped,
/// then the gap is the inner shell width negated, exactly five length units.
#[test]
fn contained_eccentric_shell_gap_is_its_negative_width() {
    for (e1, e2) in [(0.75_f64, 0.25), (0.25, 0.75)] {
        assert_eq!(
            apsis_gap(10.0, e1, 10.0, e2).unwrap().to_bits(),
            (-5.0_f64).to_bits()
        );
    }
}
