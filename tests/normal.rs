//! Tests of the normal mass of an interval (seed): the replay of every fixture row with the
//! routes O and X, and properties of the function (route P).

mod common;

use ricemath_conjunction::normal::{normal_centred, normal_interval};
use ricemath_conjunction::{Error, Float};

/// `(rows, error rows)` of `normal_interval` and `normal_centred`.
const COUNTS_F64: [(usize, usize); 2] = [(24, 4), (19, 6)];
const COUNTS_F32: [(usize, usize); 2] = [(23, 4), (19, 6)];

fn replay_both<T: Float + core::str::FromStr>() -> [(usize, usize); 2] {
    let a = common::replay::<T, _>("normal_interval", |_, _, a| match a {
        &[lo, hi] => normal_interval(lo, hi),
        _ => Err(Error::NoValue { reason: "2" }),
    })
    .unwrap();
    let b = common::replay::<T, _>("normal_centred", |_, _, a| match a {
        &[c, h] => normal_centred(c, h),
        _ => Err(Error::NoValue { reason: "2" }),
    })
    .unwrap();
    [(a.rows, a.error_rows), (b.rows, b.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_both::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_both::<f32>(), COUNTS_F32);
}

/// Route P: the centred form agrees with the bounds form where `c - h` and `c + h` are exact.
#[test]
fn centred_form_agrees() {
    for (c, h) in [
        (0.5_f64, 0.25),
        (-3.0, 0.125),
        (6.0, 0.5),
        (0.0, 4.0),
        (20.0, 1.0),
    ] {
        let (a, b) = (
            normal_centred(c, h).unwrap(),
            normal_interval(c - h, c + h).unwrap(),
        );
        assert!((a - b).abs() <= 4.0 * f64::EPSILON * b, "{c} {h}");
    }
}

/// Route P: the mass of `[-hi, -lo]` is the mass of `[lo, hi]` (bits), in every branch.
#[test]
fn mirror_symmetry() {
    for (lo, hi) in [
        (-1.0_f64, 1.0),
        (0.3, 0.4),
        (5.0, 6.0),
        (-0.2, 2.5),
        (10.0, 10.01),
        (0.5, f64::INFINITY),
    ] {
        assert_eq!(
            normal_interval(lo, hi).unwrap().to_bits(),
            normal_interval(-hi, -lo).unwrap().to_bits(),
            "{lo} {hi}"
        );
    }
}

/// Route P: the masses of adjacent intervals add up, and the two halves of the line give 1.
#[test]
fn masses_add_up() {
    for (a, b, c) in [
        (-1.0_f64, 0.1, 2.0),
        (0.3, 0.35, 0.4),
        (5.0, 5.5, 6.0),
        (-3.0, -2.95, 0.1),
    ] {
        let (x, y, z) = (
            normal_interval(a, b).unwrap(),
            normal_interval(b, c).unwrap(),
            normal_interval(a, c).unwrap(),
        );
        assert!((x + y - z).abs() <= 8.0 * f64::EPSILON * z, "{a} {b} {c}");
    }
    for x in [-2.0_f64, 0.0, 0.7, 3.0] {
        let s = normal_interval(f64::NEG_INFINITY, x).unwrap()
            + normal_interval(x, f64::INFINITY).unwrap();
        assert!((s - 1.0).abs() <= 4.0 * f64::EPSILON);
    }
}
