//! Tests of the encounter plane (row ENCOUNTER-PLANE): the replay of every fixture row with the
//! routes O and X, and properties of `encounter_plane` (route P).

mod common;

use ricemath_conjunction::encounter::encounter_plane;
use ricemath_conjunction::{Cov3, Encounter, Error, Float, State};

/// `(rows, error rows)` of `encounter_plane`.
const COUNTS_F64: (usize, usize) = (136, 76);
const COUNTS_F32: (usize, usize) = (131, 76);

/// The two states and two covariances of the 24 arguments.
fn parts<T: Float>(a: &[T]) -> Result<(State<T>, State<T>, Cov3<T>, Cov3<T>), Error> {
    match a {
        &[
            r1x,
            r1y,
            r1z,
            v1x,
            v1y,
            v1z,
            r2x,
            r2y,
            r2z,
            v2x,
            v2y,
            v2z,
            axx,
            axy,
            axz,
            ayy,
            ayz,
            azz,
            bxx,
            bxy,
            bxz,
            byy,
            byz,
            bzz,
        ] => Ok((
            State {
                r: [r1x, r1y, r1z],
                v: [v1x, v1y, v1z],
            },
            State {
                r: [r2x, r2y, r2z],
                v: [v2x, v2y, v2z],
            },
            Cov3 {
                xx: axx,
                xy: axy,
                xz: axz,
                yy: ayy,
                yz: ayz,
                zz: azz,
            },
            Cov3 {
                xx: bxx,
                xy: bxy,
                xz: bxz,
                yy: byy,
                yz: byz,
                zz: bzz,
            },
        )),
        _ => Err(Error::NoValue {
            reason: "24 arguments",
        }),
    }
}

fn pick<T: Float>(e: &Encounter<T>, field: &str) -> Result<T, Error> {
    match field {
        "xm" => Ok(e.xm),
        "zm" => Ok(e.zm),
        "sxx" => Ok(e.sxx),
        "sxz" => Ok(e.sxz),
        "szz" => Ok(e.szz),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn replay_one<T: Float + core::str::FromStr>() -> (usize, usize) {
    let r = common::replay::<T, _>("encounter_plane", |_, f, a| {
        let (s1, s2, c1, c2) = parts(a)?;
        encounter_plane(s1, s2, c1, c2).and_then(|e| pick(&e, f))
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

fn n<T: Float>(k: u16) -> T {
    T::from(k)
}

fn neg<T: Float>(k: u16) -> T {
    T::ZERO - T::from(k)
}

fn q<T: Float>(num: u16, den: u16) -> T {
    T::from(num) / T::from(den)
}

fn neg_q<T: Float>(num: u16, den: u16) -> T {
    T::ZERO - q(num, den)
}

fn st<T: Float>(rx: T, ry: T, rz: T, vx: T, vy: T, vz: T) -> State<T> {
    State {
        r: [rx, ry, rz],
        v: [vx, vy, vz],
    }
}

fn cv<T: Float>(xx: T, xy: T, xz: T, yy: T, yz: T, zz: T) -> Cov3<T> {
    Cov3 {
        xx,
        xy,
        xz,
        yy,
        yz,
        zz,
    }
}

/// One encounter: two states and two full position covariances (every entry set).
#[derive(Clone, Copy)]
struct Scene<T> {
    s1: State<T>,
    s2: State<T>,
    c1: Cov3<T>,
    c2: Cov3<T>,
}

fn scenes<T: Float>() -> [Scene<T>; 4] {
    [
        Scene {
            s1: st(n(0), n(0), n(0), n(0), n(0), n(0)),
            s2: st(n(10), n(3), n(0), neg(2), n(0), n(0)),
            c1: cv(n(4), neg(1), q(1, 2), n(2), q(1, 2), n(1)),
            c2: cv(n(2), q(1, 2), neg_q(1, 4), n(2), q(1, 2), n(2)),
        },
        Scene {
            s1: st(n(1), n(2), n(3), n(1), n(0), n(0)),
            s2: st(n(4), neg(2), n(4), n(0), n(1), n(1)),
            c1: cv(n(3), q(1, 2), neg_q(1, 4), n(2), q(1, 4), n(2)),
            c2: cv(n(1), neg_q(1, 4), q(1, 2), n(2), neg_q(1, 4), n(1)),
        },
        Scene {
            s1: st(n(0), n(0), n(0), n(0), n(0), n(0)),
            s2: st(n(2), n(1), n(1), n(1), q(1, 2), q(1, 4)),
            c1: cv(n(2), q(1, 4), q(1, 2), n(3), neg_q(1, 2), n(2)),
            c2: cv(n(4), neg_q(1, 2), q(1, 4), n(1), q(1, 4), n(2)),
        },
        Scene {
            s1: st(neg(4), n(2), n(1), q(1, 2), neg_q(1, 2), n(1)),
            s2: st(neg(3), n(3), n(2), neg(1), q(1, 2), neg(1)),
            c1: cv(n(5), n(1), neg(1), n(4), q(1, 2), n(3)),
            c2: cv(n(2), neg_q(1, 2), n(1), n(3), neg_q(1, 2), n(4)),
        },
    ]
}

fn plane<T: Float>(s: &Scene<T>) -> Encounter<T> {
    encounter_plane(s.s1, s.s2, s.c1, s.c2).unwrap()
}

/// `|got - want| <= rel * max(|got|, |want|)` (both zero passes).
fn near(got: f64, want: f64, rel: f64) -> bool {
    let scale = got.abs().max(want.abs());
    (got - want).abs() <= rel * scale
}

/// Route P: the combined 2 x 2 covariance is positive semidefinite for four full encounters.
#[test]
fn combined_plane_is_positive_semidefinite() {
    for s in scenes::<f64>() {
        let e = plane(&s);
        assert!(e.sxx >= 0.0 && e.szz >= 0.0);
        assert!(e.sxx * e.szz - e.sxz * e.sxz >= 0.0);
    }
}

fn eye<T: Float>(v: T) -> Cov3<T> {
    cv(v, T::ZERO, T::ZERO, v, T::ZERO, v)
}

/// Route P: `c1 = c2 = s^2 I` gives `sxx = szz = 2 s^2` and a near-zero `sxz`.
#[test]
fn isotropic_sum_is_twice_the_scalar() {
    let s = 2.0_f64;
    let s2 = s * s;
    let want = 2.0 * s2;
    for scene in scenes::<f64>() {
        let e = encounter_plane(scene.s1, scene.s2, eye(s2), eye(s2)).unwrap();
        assert!(near(e.sxx, want, 1e-14), "{}", e.sxx);
        assert!(near(e.szz, want, 1e-14), "{}", e.szz);
        assert!(e.sxz.abs() <= 1e-14 * s2, "{}", e.sxz);
    }
}

/// Route P: swapping the two covariances does not change a bit.
#[test]
fn swap_of_covariances_keeps_the_bits() {
    for s in scenes::<f64>() {
        let a = plane(&s);
        let b = encounter_plane(s.s1, s.s2, s.c2, s.c1).unwrap();
        assert_eq!(a.xm.to_bits(), b.xm.to_bits());
        assert_eq!(a.zm.to_bits(), b.zm.to_bits());
        assert_eq!(a.sxx.to_bits(), b.sxx.to_bits());
        assert_eq!(a.sxz.to_bits(), b.sxz.to_bits());
        assert_eq!(a.szz.to_bits(), b.szz.to_bits());
    }
}

fn rot_z(v: [f64; 3], c: f64, s: f64) -> [f64; 3] {
    let [x, y, z] = v;
    [c * x - s * y, s * x + c * y, z]
}

fn rot_state(st0: State<f64>, c: f64, s: f64) -> State<f64> {
    State {
        r: rot_z(st0.r, c, s),
        v: rot_z(st0.v, c, s),
    }
}

/// `R C R^T` for the rotation about `z` by the angle with cosine `c` and sine `s`.
fn rot_cov(c0: Cov3<f64>, c: f64, s: f64) -> Cov3<f64> {
    let Cov3 {
        xx,
        xy,
        xz,
        yy,
        yz,
        zz,
    } = c0;
    let (cc, ss, cs) = (c * c, s * s, c * s);
    Cov3 {
        xx: cc * xx - 2.0 * cs * xy + ss * yy,
        xy: cs * (xx - yy) + (cc - ss) * xy,
        xz: c * xz - s * yz,
        yy: ss * xx + 2.0 * cs * xy + cc * yy,
        yz: s * xz + c * yz,
        zz,
    }
}

/// Route P: a rotation of both states and both covariances about `z` by 30 degrees keeps the
/// encounter-plane values.
#[test]
fn rotation_about_z_keeps_the_plane() {
    let (c, s) = (
        core::f64::consts::FRAC_PI_6.cos(),
        core::f64::consts::FRAC_PI_6.sin(),
    );
    for scene in scenes::<f64>() {
        let a = plane(&scene);
        let b = encounter_plane(
            rot_state(scene.s1, c, s),
            rot_state(scene.s2, c, s),
            rot_cov(scene.c1, c, s),
            rot_cov(scene.c2, c, s),
        )
        .unwrap();
        assert!(near(b.xm, a.xm, 1e-12), "{} {}", a.xm, b.xm);
        assert!(near(b.sxx, a.sxx, 1e-12), "{} {}", a.sxx, b.sxx);
        assert!(near(b.sxz, a.sxz, 1e-12), "{} {}", a.sxz, b.sxz);
        assert!(near(b.szz, a.szz, 1e-12), "{} {}", a.szz, b.szz);
    }
}

/// Route P: a negative variance is `InvalidInput` named `c1`; a zero relative velocity has no
/// value.
#[test]
fn bad_covariance_and_zero_velocity() {
    let s = scenes::<f64>()[0];
    let mut bad = s.c1;
    bad.xx = -1.0;
    assert!(matches!(
        encounter_plane(s.s1, s.s2, bad, s.c2),
        Err(Error::InvalidInput { name: "c1", .. })
    ));
    let same = st(n(1), n(2), n(3), n(0), n(0), n(0));
    assert!(matches!(
        encounter_plane(same, same, s.c1, s.c2),
        Err(Error::NoValue { .. })
    ));
}

/// Route P: `f32` agrees with `f64` on the four encounters of the semidefinite check.
#[test]
fn f32_agrees_with_f64() {
    for (a, b) in scenes::<f64>().into_iter().zip(scenes::<f32>()) {
        let e = plane(&a);
        let f = plane(&b);
        for (got, want) in [
            (f64::from(f.xm), e.xm),
            (f64::from(f.zm), e.zm),
            (f64::from(f.sxx), e.sxx),
            (f64::from(f.sxz), e.sxz),
            (f64::from(f.szz), e.szz),
        ] {
            assert!(near(got, want, 1e-4), "{got} {want}");
        }
    }
}
