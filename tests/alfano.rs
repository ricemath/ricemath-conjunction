//! Alfano maximum: fixture replays (routes O and X) and scaling properties (route P).

mod common;

use ricemath_conjunction::alfano::pc_max_small_radius;
use ricemath_conjunction::gauss2::pc_small_radius;
use ricemath_conjunction::{Encounter, Error, Float, PcMax};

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

fn pick<T: Float>(p: &PcMax<T>, field: &str) -> Result<T, Error> {
    match field {
        "pc" => Ok(p.pc),
        "k" => Ok(p.k),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn replay_all<T: Float + core::str::FromStr>() {
    let report = common::replay::<T, _>("pc_max_small_radius", |_, field, args| {
        pc_max_small_radius(enc(args)?, last(args)?).and_then(|p| pick(&p, field))
    })
    .unwrap();
    assert_eq!((report.rows, report.error_rows), (57, 25));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn encounters<T: Float>() -> [Encounter<T>; 5] {
    [
        [T::from(3), T::from(4), T::ONE, T::ZERO, T::ONE],
        [T::TWO, T::ONE, T::from(4), T::ONE, T::TWO],
        [T::ONE, -T::TWO, T::ONE, -T::HALF, T::TWO],
        [T::ONE, T::ONE, T::from(100), T::ZERO, T::from(25)],
        [T::from(10), T::ONE, T::ONE, T::HALF, T::from(4)],
    ]
    .map(|[xm, zm, sxx, sxz, szz]| Encounter {
        xm,
        zm,
        sxx,
        sxz,
        szz,
    })
}

fn scaled<T: Float>(e: Encounter<T>, s: T) -> Encounter<T> {
    let square = s * s;
    Encounter {
        sxx: square * e.sxx,
        sxz: square * e.sxz,
        szz: square * e.szz,
        ..e
    }
}

/// Given five encounters, the maximum bounds the probability at the original covariance
/// and at half and twice the maximizing scale, for both float types.
fn maximum_bounds_samples<T: Float>() {
    let r = T::ONE / T::from(100);
    for e in encounters::<T>() {
        let maximum = pc_max_small_radius(e, r).unwrap();
        for s in [T::ONE, maximum.k * T::HALF, maximum.k * T::TWO] {
            let sample = pc_small_radius(scaled(e, s), r).unwrap();
            assert!(maximum.pc >= sample, "{maximum:?}, sample {sample}");
        }
    }
}

#[test]
fn maximum_bounds_f64() {
    maximum_bounds_samples::<f64>();
}

#[test]
fn maximum_bounds_f32() {
    maximum_bounds_samples::<f32>();
}

/// Given a doubled radius, pc quadruples and k stays unchanged, bit for bit.
#[test]
fn doubled_radius() {
    for e in encounters::<f64>() {
        let p = pc_max_small_radius(e, 0.01).unwrap();
        let doubled = pc_max_small_radius(e, 0.02).unwrap();
        assert_eq!(doubled.pc.to_bits(), (4.0 * p.pc).to_bits());
        assert_eq!(doubled.k.to_bits(), p.k.to_bits());
    }
    for e in encounters::<f32>() {
        let p = pc_max_small_radius(e, 0.01).unwrap();
        let doubled = pc_max_small_radius(e, 0.02).unwrap();
        assert_eq!(doubled.pc.to_bits(), (4.0 * p.pc).to_bits());
        assert_eq!(doubled.k.to_bits(), p.k.to_bits());
    }
}

/// Given covariance scaled by s^2, k divides by s and the maximum stays unchanged.
#[test]
fn covariance_scaling() {
    for e in encounters::<f64>() {
        let p = pc_max_small_radius(e, 0.01).unwrap();
        for s in [0.25, 1.5, 3.0, 10.0] {
            let q = pc_max_small_radius(scaled(e, s), 0.01).unwrap();
            assert!((q.k - p.k / s).abs() <= 1e-14 * (p.k / s));
            assert!((q.pc - p.pc).abs() <= 1e-14 * p.pc);
        }
    }
}

/// Given zero miss and valid inputs, no finite maximizing scale exists.
#[test]
fn zero_miss_has_no_value() {
    for e in encounters::<f64>() {
        let centre = Encounter {
            xm: 0.0,
            zm: 0.0,
            ..e
        };
        assert!(matches!(
            pc_max_small_radius(centre, 0.01),
            Err(Error::NoValue { .. })
        ));
    }
}

/// Given the same encounters in f32 and f64, both result fields agree within 1e-4 relative.
#[test]
fn float_types_agree() {
    for (single, double) in encounters::<f32>().into_iter().zip(encounters::<f64>()) {
        let p = pc_max_small_radius(single, 0.01).unwrap();
        let q = pc_max_small_radius(double, 0.01).unwrap();
        assert!((f64::from(p.pc) - q.pc).abs() <= 1e-4 * q.pc);
        assert!((f64::from(p.k) - q.k).abs() <= 1e-4 * q.k);
    }
}
