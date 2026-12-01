//! Tests of the equal-area square probability of collision: the replay of every fixture row
//! with the routes O and X, and properties of the function (route P).

mod common;

use ricemath_conjunction::normal::normal_centred;
use ricemath_conjunction::square::pc_equal_area_square;
use ricemath_conjunction::{Encounter, Error, Float};

/// `(rows, error rows)` of `pc_equal_area_square`.
const COUNTS_F64: (usize, usize) = (41, 23);
/// `(rows, error rows)` of `pc_equal_area_square` in `f32`.
const COUNTS_F32: (usize, usize) = (39, 23);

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

/// `(rows, error rows)` from replaying `pc_equal_area_square`.
fn replay_one<T: Float + core::str::FromStr>() -> (usize, usize) {
    let r = common::replay::<T, _>("pc_equal_area_square", |_, _, a| {
        pc_equal_area_square(enc(a)?, last(a)?)
    })
    .unwrap();
    (r.rows, r.error_rows)
}

#[test]
fn replay_f64() {
    assert_eq!(replay_one::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_one::<f32>(), COUNTS_F32);
}

/// Route P: every `f64` fixture value lies in `[0, 1]`.
#[test]
fn probability_is_in_unit_interval() {
    let report = common::replay::<f64, _>("pc_equal_area_square", |_, _, a| {
        let y = pc_equal_area_square(enc(a)?, last(a)?);
        if let Ok(p) = y {
            assert!((0.0..=1.0).contains(&p), "{a:?} {p}");
        }
        y
    })
    .unwrap();
    assert_eq!((report.rows, report.error_rows), COUNTS_F64);
}

/// Route P: a diagonal covariance with `sxx > szz` is the product of two `normal_centred` masses.
#[test]
fn diagonal_is_the_product_of_two_masses() {
    for (xm, zm, sxx, szz, r) in [
        (0.4_f64, -0.7, 2.0, 0.5, 0.3),
        (0.0, 1.2, 4.0, 0.25, 0.1),
        (-1.5, 0.2, 9.0, 1.0, 1.0),
    ] {
        let e = Encounter {
            xm,
            zm,
            sxx,
            sxz: 0.0,
            szz,
        };
        let got = pc_equal_area_square(e, r).unwrap();
        let s1 = sxx.sqrt();
        let s2 = szz.sqrt();
        let half_side = r * core::f64::consts::PI.sqrt() * 0.5;
        let want = normal_centred(-xm / s1, half_side / s1).unwrap()
            * normal_centred(-zm / s2, half_side / s2).unwrap();
        assert!(
            (got - want).abs() <= 1e-14 * want.abs(),
            "{xm} {zm} {sxx} {szz} {r}: {got} {want}"
        );
    }
}

/// The encounter after a quarter turn: `(xm, zm) -> (-zm, xm)`, variances swapped, `sxz` negated.
fn quarter_turn(e: Encounter<f64>) -> Encounter<f64> {
    Encounter {
        xm: -e.zm,
        zm: e.xm,
        sxx: e.szz,
        sxz: -e.sxz,
        szz: e.sxx,
    }
}

/// Route P: a 90-degree turn of the miss point and the covariance keeps the probability.
#[test]
fn quarter_turn_keeps_the_probability() {
    let cases = [
        Encounter {
            xm: 1.0,
            zm: -2.0,
            sxx: 4.0,
            sxz: -1.5,
            szz: 2.0,
        },
        Encounter {
            xm: 0.3,
            zm: 0.8,
            sxx: 2.0,
            sxz: 0.0,
            szz: 0.4,
        },
    ];
    for e in cases {
        let turned = quarter_turn(e);
        for r in [0.15_f64, 0.7] {
            let p = pc_equal_area_square(e, r).unwrap();
            let q = pc_equal_area_square(turned, r).unwrap();
            assert!((p - q).abs() <= 1e-13 * p.abs(), "{e:?} {r} {p} {q}");
        }
    }
}

/// Route P: the probability rises with the hard-body radius, over three steps.
#[test]
fn probability_rises_with_radius() {
    let e = Encounter {
        xm: 0.5,
        zm: -0.25,
        sxx: 1.0,
        sxz: 0.2,
        szz: 0.8,
    };
    let mut previous = 0.0_f64;
    for r in [0.05, 0.25, 1.0] {
        let p = pc_equal_area_square(e, r).unwrap();
        assert!(p > previous, "{previous} {p} at {r}");
        previous = p;
    }
}

/// Route P: a non-finite radius is `InvalidInput` named `"r"`.
#[test]
fn nan_radius_is_invalid_input() {
    let e = Encounter {
        xm: 0.0,
        zm: 0.0,
        sxx: 1.0,
        sxz: 0.0,
        szz: 1.0,
    };
    assert!(matches!(
        pc_equal_area_square(e, f64::NAN),
        Err(Error::InvalidInput { name: "r", .. })
    ));
}

/// `f32` against `f64` for one encounter. The relative bound applies when the `f64` value is
/// above `1e-20`.
fn f32_agrees(e64: Encounter<f64>, r64: f64, e32: Encounter<f32>, r32: f32) {
    let p64 = pc_equal_area_square(e64, r64).unwrap();
    let p32 = pc_equal_area_square(e32, r32).unwrap();
    if p64 > 1e-20 {
        assert!((f64::from(p32) - p64).abs() <= 1e-3 * p64, "{p64} vs {p32}");
    }
}

/// The same decimal inputs as an `f64` encounter and an `f32` encounter.
macro_rules! both_widths {
    ($xm:literal, $zm:literal, $sxx:literal, $sxz:literal, $szz:literal, $r:literal) => {
        f32_agrees(
            Encounter {
                xm: $xm,
                zm: $zm,
                sxx: $sxx,
                sxz: $sxz,
                szz: $szz,
            },
            $r,
            Encounter {
                xm: $xm,
                zm: $zm,
                sxx: $sxx,
                sxz: $sxz,
                szz: $szz,
            },
            $r,
        );
    };
}

/// Route P: `f32` agrees with `f64` within `1e-3` relative above `1e-20`.
#[test]
fn f32_agrees_with_f64() {
    both_widths!(0.3, -0.4, 0.09, -0.05, 0.16, 0.6);
    both_widths!(0.0, 0.0, 1.0, 0.0, 1.0, 1.0);
    both_widths!(0.5, -0.2, 4.0, 0.0, 1.0, 0.4);
    both_widths!(1.0, -2.0, 4.0, -1.5, 2.0, 0.5);
    both_widths!(0.0, 0.0, 1.0e-4, 0.0, 1.0e-4, 1.0);
    both_widths!(8.0, 0.0, 1.0, 0.0, 1.0, 0.5);
    // Far below `1e-20` in `f64` (about `1e-200`): the relative bound does not apply.
    both_widths!(30.0, 0.0, 1.0, 0.0, 1.0, 0.01);
}
