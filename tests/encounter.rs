//! Tests of the encounter plane (row ENCOUNTER-PLANE): the replay of every fixture row with the
//! routes O and X, and properties of `encounter_plane` (route P).

mod common;

use ricemath_conjunction::encounter::encounter_plane;
use ricemath_conjunction::{Cov3, Encounter, Error, Float, State};

/// `(rows, error rows)` of `encounter_plane`.
const COUNTS_F64: (usize, usize) = (136, 76);
const COUNTS_F32: (usize, usize) = (131, 76);

fn state<T: Float>(rx: T, ry: T, rz: T, vx: T, vy: T, vz: T) -> State<T> {
    State {
        r: [rx, ry, rz],
        v: [vx, vy, vz],
    }
}

fn cov<T: Float>(xx: T, xy: T, xz: T, yy: T, yz: T, zz: T) -> Cov3<T> {
    Cov3 {
        xx,
        xy,
        xz,
        yy,
        yz,
        zz,
    }
}

/// The two states and two covariances of the 24 arguments.
fn parts<T: Float>(a: &[T]) -> Result<Scene<T>, Error> {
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
        ] => Ok(Scene {
            s1: state(r1x, r1y, r1z, v1x, v1y, v1z),
            s2: state(r2x, r2y, r2z, v2x, v2y, v2z),
            c1: cov(axx, axy, axz, ayy, ayz, azz),
            c2: cov(bxx, bxy, bxz, byy, byz, bzz),
        }),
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
        let s = parts(a)?;
        encounter_plane(s.s1, s.s2, s.c1, s.c2).and_then(|e| pick(&e, f))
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

/// One route-P sample is `k / 4`, exact in `f32` and `f64`.
fn q<T: Float>(k: i8) -> T {
    let v = T::from(u16::from(k.unsigned_abs())) / T::from(4);
    if k < 0 { T::ZERO - v } else { v }
}

/// One encounter: two states and two full position covariances.
#[derive(Clone, Copy)]
struct Scene<T> {
    s1: State<T>,
    s2: State<T>,
    c1: Cov3<T>,
    c2: Cov3<T>,
}

fn scene<T: Float>(row: [i8; 24]) -> Scene<T> {
    let [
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
    ] = row;
    Scene {
        s1: state(q(r1x), q(r1y), q(r1z), q(v1x), q(v1y), q(v1z)),
        s2: state(q(r2x), q(r2y), q(r2z), q(v2x), q(v2y), q(v2z)),
        c1: cov(q(axx), q(axy), q(axz), q(ayy), q(ayz), q(azz)),
        c2: cov(q(bxx), q(bxy), q(bxz), q(byy), q(byz), q(bzz)),
    }
}

fn scenes<T: Float>() -> [Scene<T>; 4] {
    [
        [
            0, 0, 0, 0, 0, 0, 40, 12, 0, -8, 0, 0, 16, -4, 2, 8, 2, 4, 8, 2, -1, 8, 2, 8,
        ],
        [
            4, 8, 12, 4, 0, 0, 16, -8, 16, 0, 4, 4, 12, 2, -1, 8, 1, 8, 4, -1, 2, 8, -1, 4,
        ],
        [
            0, 0, 0, 0, 0, 0, 8, 4, 4, 4, 2, 1, 8, 1, 2, 12, -2, 8, 16, -2, 1, 4, 1, 8,
        ],
        [
            -16, 8, 4, 2, -2, 4, -12, 12, 8, -4, 2, -4, 20, 4, -4, 16, 2, 12, 8, -2, 4, 12, -2, 16,
        ],
    ]
    .map(scene)
}

fn plane<T: Float>(s: &Scene<T>) -> Encounter<T> {
    encounter_plane(s.s1, s.s2, s.c1, s.c2).unwrap()
}

/// `|got - want| <= rel * max(|got|, |want|)` (both zero passes).
fn near(got: f64, want: f64, rel: f64) -> bool {
    let scale = got.abs().max(want.abs());
    (got - want).abs() <= rel * scale
}

fn eye<T: Float>(v: T) -> Cov3<T> {
    cov(v, T::ZERO, T::ZERO, v, T::ZERO, v)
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

/// Route P: `c1 = c2 = s^2 I` gives `sxx = szz = 2 s^2` and a near-zero `sxz`.
#[test]
fn isotropic_sum_is_twice_the_scalar() {
    let s2 = 4.0_f64;
    for scene in scenes::<f64>() {
        let e = encounter_plane(scene.s1, scene.s2, eye(s2), eye(s2)).unwrap();
        assert!(near(e.sxx, 2.0 * s2, 1e-14), "{}", e.sxx);
        assert!(near(e.szz, 2.0 * s2, 1e-14), "{}", e.szz);
        assert!(e.sxz.abs() <= 1e-14 * s2, "{}", e.sxz);
    }
}

/// Route P: swapping the two covariances does not change a bit.
#[test]
fn swap_of_covariances_keeps_the_bits() {
    for s in scenes::<f64>() {
        let (a, b) = (plane(&s), encounter_plane(s.s1, s.s2, s.c2, s.c1).unwrap());
        assert_eq!(
            (
                a.xm.to_bits(),
                a.zm.to_bits(),
                a.sxx.to_bits(),
                a.sxz.to_bits(),
                a.szz.to_bits()
            ),
            (
                b.xm.to_bits(),
                b.zm.to_bits(),
                b.sxx.to_bits(),
                b.sxz.to_bits(),
                b.szz.to_bits()
            )
        );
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
fn rot_cov(m: Cov3<f64>, c: f64, s: f64) -> Cov3<f64> {
    let Cov3 {
        xx,
        xy,
        xz,
        yy,
        yz,
        zz,
    } = m;
    let (cc, ss, cs) = (c * c, s * s, c * s);
    cov(
        cc * xx - 2.0 * cs * xy + ss * yy,
        cs * (xx - yy) + (cc - ss) * xy,
        c * xz - s * yz,
        ss * xx + 2.0 * cs * xy + cc * yy,
        s * xz + c * yz,
        zz,
    )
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
        assert!(
            near(b.xm, a.xm, 1e-12) && near(b.sxx, a.sxx, 1e-12),
            "{} {}",
            a.xm,
            b.xm
        );
        assert!(
            near(b.sxz, a.sxz, 1e-12) && near(b.szz, a.szz, 1e-12),
            "{} {}",
            a.sxz,
            b.szz
        );
    }
}

/// Route P: a negative variance is `InvalidInput` named `c1`; a zero relative velocity has no value.
#[test]
fn bad_covariance_and_zero_velocity() {
    let s = scenes::<f64>()[0];
    let bad = Cov3 { xx: -1.0, ..s.c1 };
    assert!(matches!(
        encounter_plane(s.s1, s.s2, bad, s.c2),
        Err(Error::InvalidInput { name: "c1", .. })
    ));
    let same = state(1.0, 2.0, 3.0, 0.0, 0.0, 0.0);
    assert!(matches!(
        encounter_plane(same, same, s.c1, s.c2),
        Err(Error::NoValue { .. })
    ));
}

/// Route P: `f32` agrees with `f64` on the four encounters of the semidefinite check.
#[test]
fn f32_agrees_with_f64() {
    for (a, b) in scenes::<f64>().into_iter().zip(scenes::<f32>()) {
        let (e, f) = (plane(&a), plane(&b));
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
