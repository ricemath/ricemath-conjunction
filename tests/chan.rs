//! Replay tests (routes O and X) and properties (route P) of the Chan series.

mod common;

use ricemath_conjunction::chan::pc_chan;
use ricemath_conjunction::{Encounter, Error, Float};

/// The encounter of the first five arguments `xm zm sxx sxz szz`.
fn enc<T: Float>(a: &[T]) -> Result<Encounter<T>, Error> {
    match a {
        &[xm, zm, sxx, sxz, szz, ..] => Ok(Encounter {
            xm,
            zm,
            sxx,
            sxz,
            szz,
        }),
        _ => Err(Error::NoValue {
            reason: "5 arguments",
        }),
    }
}

/// The last argument (the radius `r`).
fn last<T: Float>(a: &[T]) -> Result<T, Error> {
    a.last().copied().ok_or(Error::NoValue {
        reason: "an argument",
    })
}

fn replay_all<T: Float + core::str::FromStr>() -> (usize, usize) {
    let report = common::replay::<T, _>("pc_chan", |_, _, a| pc_chan(enc(a)?, last(a)?)).unwrap();
    (report.rows, report.error_rows)
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), (40, 23));
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), (38, 23));
}

/// Route P: every valid f64 fixture result is a probability.
#[test]
fn fixture_probabilities_in_range() {
    let report = common::replay::<f64, _>("pc_chan", |_, _, a| {
        let result = pc_chan(enc(a)?, last(a)?);
        if let Ok(p) = result {
            assert!((0.0..=1.0).contains(&p));
        }
        result
    })
    .unwrap();
    assert_eq!((report.rows, report.error_rows), (40, 23));
}

fn encounter<T: Float>() -> Encounter<T> {
    Encounter {
        xm: T::ONE,
        zm: -T::ONE,
        sxx: T::from(4),
        sxz: T::ONE,
        szz: T::TWO,
    }
}

/// Route P: the central distribution has the closed exponential form, including tiny radii.
#[test]
fn zero_miss_closed_form() {
    let e = Encounter {
        xm: 0.0_f64,
        zm: 0.0,
        ..encounter()
    };
    for r in [1e-8, 0.1, 1.0, 10.0] {
        let u = r * r / (e.sxx * e.szz - e.sxz * e.sxz).sqrt();
        let expected = -libm::expm1(-u / 2.0);
        let p = pc_chan(e, r).unwrap();
        assert!((p - expected).abs() <= 1e-14 * expected);
    }
}

/// Route P: rotating both the miss and covariance preserves det and the distance.
#[test]
fn rotation_invariance() {
    let e = encounter::<f64>();
    let angle = 40.0_f64.to_radians();
    let (s, c) = (libm::sin(angle), libm::cos(angle));
    let rotated = Encounter {
        xm: c * e.xm - s * e.zm,
        zm: s * e.xm + c * e.zm,
        sxx: c * c * e.sxx - 2.0 * s * c * e.sxz + s * s * e.szz,
        sxz: s * c * (e.sxx - e.szz) + (c * c - s * s) * e.sxz,
        szz: s * s * e.sxx + 2.0 * s * c * e.sxz + c * c * e.szz,
    };
    for r in [0.01, 0.5, 3.0] {
        let p = pc_chan(e, r).unwrap();
        assert!((pc_chan(rotated, r).unwrap() - p).abs() <= 1e-12 * p);
    }
}

/// Route P: three radius increments increase Pc and three miss increments decrease it.
#[test]
fn radius_and_miss_monotonicity() {
    let e = encounter::<f64>();
    let mut previous = pc_chan(e, 0.1).unwrap();
    for r in [0.2, 0.5, 1.0] {
        let p = pc_chan(e, r).unwrap();
        assert!(p > previous);
        previous = p;
    }
    previous = pc_chan(e, 0.5).unwrap();
    for scale in [2.0, 3.0, 4.0] {
        let p = pc_chan(
            Encounter {
                xm: scale * e.xm,
                zm: scale * e.zm,
                ..e
            },
            0.5,
        )
        .unwrap();
        assert!(p < previous);
        previous = p;
    }
}

/// Route P: encounter validation precedes radius validation.
#[test]
fn invalid_radius_and_input_order() {
    let e = encounter::<f64>();
    assert!(matches!(
        pc_chan(e, -1.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        pc_chan(Encounter { xm: f64::NAN, ..e }, -1.0),
        Err(Error::InvalidInput { name: "xm", .. })
    ));
}

/// Route P: f32 and f64 agree on the same rounded inputs above the stated threshold.
#[test]
fn f32_agrees_with_f64() {
    let report = common::replay::<f32, _>("pc_chan", |_, _, a| {
        let e = enc(a)?;
        let r = last(a)?;
        let result = pc_chan(e, r);
        if let Ok(p) = result {
            let e64 = Encounter {
                xm: f64::from(e.xm),
                zm: f64::from(e.zm),
                sxx: f64::from(e.sxx),
                sxz: f64::from(e.sxz),
                szz: f64::from(e.szz),
            };
            let p64 = pc_chan(e64, f64::from(r)).unwrap();
            if p64 > 1e-20 {
                assert!((f64::from(p) - p64).abs() <= 1e-3 * p64);
            }
        }
        result
    })
    .unwrap();
    assert_eq!((report.rows, report.error_rows), (38, 23));
}
