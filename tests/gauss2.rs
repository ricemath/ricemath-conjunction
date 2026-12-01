//! Tests of the two-dimensional Gaussian functions (seed): the replay of every fixture row with
//! the routes O and X, and properties of the functions (route P).

mod common;

use ricemath_conjunction::gauss2::{mahalanobis_2d, pc_small_radius, principal_2d};
use ricemath_conjunction::{Encounter, Error, Float, Principal2};

/// `(rows, error rows)` of `principal_2d`, `mahalanobis_2d` and `pc_small_radius`.
const COUNTS_F64: [(usize, usize); 3] = [(58, 10), (37, 19), (40, 23)];
const COUNTS_F32: [(usize, usize); 3] = [(58, 10), (37, 19), (38, 23)];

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

fn pick<T: Float>(p: &Principal2<T>, field: &str) -> Result<T, Error> {
    match field {
        "var_major" => Ok(p.var_major),
        "var_minor" => Ok(p.var_minor),
        "angle" => Ok(p.angle),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn replay_all<T: Float + core::str::FromStr>() -> [(usize, usize); 3] {
    let p = common::replay::<T, _>("principal_2d", |_, f, a| match a {
        &[sxx, sxy, syy] => principal_2d(sxx, sxy, syy).and_then(|p| pick(&p, f)),
        _ => Err(Error::NoValue { reason: "3" }),
    })
    .unwrap();
    let m = common::replay::<T, _>("mahalanobis_2d", |_, _, a| mahalanobis_2d(enc(a)?)).unwrap();
    let s = common::replay::<T, _>("pc_small_radius", |_, _, a| {
        pc_small_radius(enc(a)?, last(a)?)
    })
    .unwrap();
    [
        (p.rows, p.error_rows),
        (m.rows, m.error_rows),
        (s.rows, s.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS_F32);
}

/// Route P: the eigenvalues keep the trace and the determinant, and the rotation by the angle
/// makes the matrix diagonal.
#[test]
fn eigenvalues_and_rotation() {
    for (sxx, sxy, syy) in [
        (3.0_f64, 1.0, 2.0),
        (0.25, -0.009, 4e-4),
        (1.0, 0.5, 1.0),
        (2.0, -1.0, 0.75),
        (5.0, 1e-3, 5.0),
    ] {
        let p = principal_2d(sxx, sxy, syy).unwrap();
        let tol = 16.0 * f64::EPSILON * (sxx + syy);
        assert!((p.var_major + p.var_minor - (sxx + syy)).abs() <= tol);
        let det = sxx * syy - sxy * sxy;
        assert!((p.var_major * p.var_minor - det).abs() <= tol * (sxx + syy));
        let (c, s) = (p.angle.cos(), p.angle.sin());
        let off = (syy - sxx) * c * s + sxy * (c * c - s * s);
        assert!(off.abs() <= tol, "{off}");
        assert!(p.var_major >= p.var_minor && p.var_minor >= 0.0);
        assert!(p.angle > -core::f64::consts::FRAC_PI_2);
        assert!(p.angle <= core::f64::consts::FRAC_PI_2);
    }
}

/// Route P: scaling the covariance by `s^2` divides the distance by `s` and the small-radius
/// probability at the centre by `s^2`; doubling `r` gives four times the probability (bits).
#[test]
fn scaling_rules() {
    let e = Encounter {
        xm: 0.3_f64,
        zm: -0.4,
        sxx: 0.09,
        sxz: -0.05,
        szz: 0.16,
    };
    let scaled = Encounter {
        sxx: 4.0 * e.sxx,
        sxz: 4.0 * e.sxz,
        szz: 4.0 * e.szz,
        ..e
    };
    let (d, d2) = (mahalanobis_2d(e).unwrap(), mahalanobis_2d(scaled).unwrap());
    assert!((d - 2.0 * d2).abs() <= 8.0 * f64::EPSILON * d);
    let p = pc_small_radius(e, 0.01).unwrap();
    assert_eq!(
        (4.0 * p).to_bits(),
        pc_small_radius(e, 0.02).unwrap().to_bits()
    );
    let centre = Encounter {
        xm: 0.0,
        zm: 0.0,
        ..e
    };
    let (a, b) = (
        pc_small_radius(centre, 0.01).unwrap(),
        pc_small_radius(
            Encounter {
                xm: 0.0,
                zm: 0.0,
                ..scaled
            },
            0.01,
        )
        .unwrap(),
    );
    assert!((a - 4.0 * b).abs() <= 8.0 * f64::EPSILON * a);
}

/// Route P: the distance is symmetric in the sign of the miss point, and f32 agrees with f64.
#[test]
fn symmetry_and_f32() {
    let e = Encounter {
        xm: 1.0_f64,
        zm: -2.0,
        sxx: 4.0,
        sxz: -1.5,
        szz: 2.0,
    };
    let minus = Encounter {
        xm: -1.0,
        zm: 2.0,
        ..e
    };
    assert_eq!(
        mahalanobis_2d(e).unwrap().to_bits(),
        mahalanobis_2d(minus).unwrap().to_bits()
    );
    let e32 = Encounter {
        xm: 1.0_f32,
        zm: -2.0,
        sxx: 4.0,
        sxz: -1.5,
        szz: 2.0,
    };
    let (a, b) = (mahalanobis_2d(e).unwrap(), mahalanobis_2d(e32).unwrap());
    assert!((f64::from(b) - a).abs() <= 8.0 * f64::from(f32::EPSILON) * a);
}
