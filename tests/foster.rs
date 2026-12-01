//! Fixture replay and independent properties of the Foster disk probability.
mod common;

use ricemath_conjunction::foster::pc_foster;
use ricemath_conjunction::gauss2::pc_small_radius;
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

#[test]
fn replay_f64_and_probability_bounds() {
    let r = common::replay::<f64, _>("pc_foster", |_, _, a| {
        let p = pc_foster(enc(a)?, last(a)?)?;
        assert!((0.0..=1.0).contains(&p));
        Ok(p)
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (41, 23));
}

#[test]
fn replay_f32_and_agreement_with_f64() {
    let r = common::replay::<f32, _>("pc_foster", |_, _, a| {
        let e = enc(a)?;
        let radius = last(a)?;
        let p = pc_foster(e, radius)?;
        let wide = Encounter {
            xm: f64::from(e.xm),
            zm: f64::from(e.zm),
            sxx: f64::from(e.sxx),
            sxz: f64::from(e.sxz),
            szz: f64::from(e.szz),
        };
        let reference = pc_foster(wide, f64::from(radius)).unwrap();
        if reference > 1e-20 {
            assert!((f64::from(p) - reference).abs() <= 1e-3 * reference);
        }
        Ok(p)
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (39, 23));
}

fn isotropic(s: f64, miss: f64) -> Encounter<f64> {
    Encounter {
        xm: miss,
        zm: 0.0,
        sxx: s * s,
        sxz: 0.0,
        szz: s * s,
    }
}

#[test]
fn zero_miss_isotropic_closed_form() {
    for s in [0.25, 1.0, 4.0] {
        for ratio in [0.1_f64, 1.0, 3.0] {
            let p = pc_foster(isotropic(s, 0.0), s * ratio).unwrap();
            let expected = -libm::expm1(-ratio * ratio / 2.0);
            assert!((p - expected).abs() <= 1e-13 * expected);
        }
    }
}

#[test]
fn small_disk_matches_density_limit() {
    for (xm, zm) in [(0.0, 0.0), (1.0, -2.0), (3.0, 0.0)] {
        let e = Encounter {
            xm,
            zm,
            sxx: 2.0_f64,
            sxz: 0.4,
            szz: 1.5,
        };
        let p = pc_foster(e, 1e-3).unwrap();
        let small = pc_small_radius(e, 1e-3).unwrap();
        assert!((p - small).abs() <= 1e-5 * small);
    }
}

#[test]
fn probability_decreases_with_miss_and_increases_with_radius() {
    let mut previous = pc_foster(isotropic(1.0, 0.0), 0.5).unwrap();
    for miss in [0.5, 1.0, 2.0] {
        let next = pc_foster(isotropic(1.0, miss), 0.5).unwrap();
        assert!(next < previous);
        previous = next;
    }
    previous = pc_foster(isotropic(1.0, 1.0), 0.1).unwrap();
    for radius in [0.5, 1.0, 2.0] {
        let next = pc_foster(isotropic(1.0, 1.0), radius).unwrap();
        assert!(next > previous);
        previous = next;
    }
}

#[test]
fn zero_radius_and_input_check_order() {
    let e = isotropic(1.0, 0.0);
    assert!(matches!(
        pc_foster(e, 0.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    let bad = Encounter { xm: f64::NAN, ..e };
    assert!(matches!(
        pc_foster(bad, 0.0),
        Err(Error::InvalidInput { name: "xm", .. })
    ));
}
