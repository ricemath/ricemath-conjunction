//! Tests of the screening filters: the replay of every fixture row with the routes O and X,
//! and properties of the functions (route P).

mod common;

use ricemath_conjunction::screen::{apsis_gap, encounter_duration};
use ricemath_conjunction::{Error, Float};

/// `(rows, error rows)` of `apsis_gap` and `encounter_duration`.
const COUNTS_F64: [(usize, usize); 2] = [(24, 16), (20, 11)];
const COUNTS_F32: [(usize, usize); 2] = [(24, 17), (20, 11)];

fn replay_both<T: Float + core::str::FromStr>() -> [(usize, usize); 2] {
    let gap = common::replay::<T, _>("apsis_gap", |_, _, a| match a {
        &[a1, e1, a2, e2, ..] => apsis_gap(a1, e1, a2, e2),
        _ => Err(Error::NoValue {
            reason: "4 arguments",
        }),
    })
    .unwrap();
    let duration = common::replay::<T, _>("encounter_duration", |_, _, a| match a {
        &[miss, speed, d, ..] => encounter_duration(miss, speed, d),
        _ => Err(Error::NoValue {
            reason: "3 arguments",
        }),
    })
    .unwrap();
    [
        (gap.rows, gap.error_rows),
        (duration.rows, duration.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_both::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_both::<f32>(), COUNTS_F32);
}

/// Route P: `apsis_gap` is symmetric in the two orbits (the same bits) for four pairs, and
/// the shells of `a = 1, e = 0.1` and `a = 1.2, e = 0.3` cross by `0.2`.
#[test]
fn apsis_gap_symmetry_and_crossing() {
    for (a1, e1, a2, e2) in [
        (1.0_f64, 0.0, 2.0, 0.0),
        (1.5, 0.25, 3.0, 0.5),
        (7.0, 0.125, 6.5, 0.0),
        (2.0, 0.5, 2.0, 0.5),
    ] {
        assert_eq!(
            apsis_gap(a1, e1, a2, e2).unwrap().to_bits(),
            apsis_gap(a2, e2, a1, e1).unwrap().to_bits()
        );
    }
    let gap = apsis_gap(1.0_f64, 0.1, 1.2, 0.3).unwrap();
    assert!((gap - (-0.2)).abs() <= 1e-15);
}

/// Route P: the duration is 0 on the sphere and outside it, falls as the miss rises (three
/// steps), and doubling the speed halves it (the same bits).
#[test]
fn encounter_duration_limits_and_scaling() {
    assert_eq!(
        encounter_duration(1.0_f64, 1.0, 1.0).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        encounter_duration(2.0_f64, 3.0, 1.0).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    let slow = encounter_duration(0.0_f64, 2.0, 4.0).unwrap();
    let fast = encounter_duration(0.0_f64, 4.0, 4.0).unwrap();
    assert_eq!(fast.to_bits(), (slow / 2.0).to_bits());
    let d0 = encounter_duration(0.0_f64, 1.0, 2.0).unwrap();
    let d1 = encounter_duration(0.5_f64, 1.0, 2.0).unwrap();
    let d2 = encounter_duration(1.5_f64, 1.0, 2.0).unwrap();
    assert!(d0 > d1 && d1 > d2);
}

/// Route P: an eccentricity of 1 and a speed of 0 are rejected by name.
#[test]
fn invalid_eccentricity_and_speed() {
    assert!(matches!(
        apsis_gap(1.0_f64, 1.0, 2.0, 0.0),
        Err(Error::InvalidInput { name: "e1", .. })
    ));
    assert!(matches!(
        encounter_duration(0.0_f64, 0.0, 1.0),
        Err(Error::InvalidInput { name: "speed", .. })
    ));
}

// The central chord has length 2*d, so equal radius/speed gives exactly two
// even when squaring the radius would overflow or underflow.
#[test]
fn duration_representable_extreme_scales() {
    fn check<T: Float>() {
        for d in [T::MIN_POSITIVE, T::MIN_POSITIVE * T::EPSILON, T::MAX] {
            let result = encounter_duration(T::ZERO, d, d);
            assert!(result.is_ok(), "d={d}: {result:?}");
            assert_eq!(
                result.unwrap().to_f64().to_bits(),
                T::TWO.to_f64().to_bits()
            );
        }
        assert!(matches!(
            encounter_duration(T::ZERO, T::MIN_POSITIVE, T::MAX),
            Err(Error::NoValue { .. })
        ));
    }
    check::<f32>();
    check::<f64>();
}
