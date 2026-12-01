//! Tests of the closest approach and the encounter frame (seed): the replay of every fixture row
//! with the routes O and X, and properties of the functions (route P).

mod common;

use ricemath_conjunction::approach::{closest_approach, encounter_frame};
use ricemath_conjunction::{Approach, Error, Float, Frame, State};

/// `(rows, error rows)` of `closest_approach` and `encounter_frame`.
const COUNTS_F64: [(usize, usize); 2] = [(74, 38), (146, 38)];
const COUNTS_F32: [(usize, usize); 2] = [(74, 38), (146, 38)];

/// The two states of the 12 arguments `r1 v1 r2 v2`.
fn states<T: Float>(a: &[T]) -> Result<(State<T>, State<T>), Error> {
    let &[a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11] = a else {
        return Err(Error::NoValue {
            reason: "12 arguments",
        });
    };
    Ok((
        State {
            r: [a0, a1, a2],
            v: [a3, a4, a5],
        },
        State {
            r: [a6, a7, a8],
            v: [a9, a10, a11],
        },
    ))
}

fn pick_approach<T: Float>(s: &Approach<T>, field: &str) -> Result<T, Error> {
    match field {
        "t" => Ok(s.t),
        "miss" => Ok(s.miss),
        "speed" => Ok(s.speed),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn pick_frame<T: Float>(f: &Frame<T>, field: &str) -> Result<T, Error> {
    let (v, part) = match field.split_once('_') {
        Some(("x", p)) => (f.x, p),
        Some(("y", p)) => (f.y, p),
        Some(("z", p)) => (f.z, p),
        _ => return Err(Error::NoValue { reason: "field" }),
    };
    let [vx, vy, vz] = v;
    match part {
        "x" => Ok(vx),
        "y" => Ok(vy),
        "z" => Ok(vz),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn replay_both<T: Float + core::str::FromStr>() -> [(usize, usize); 2] {
    let a = common::replay::<T, _>("closest_approach", |_, f, a| {
        let (s1, s2) = states(a)?;
        closest_approach(s1, s2).and_then(|s| pick_approach(&s, f))
    })
    .unwrap();
    let b = common::replay::<T, _>("encounter_frame", |_, f, a| {
        let (s1, s2) = states(a)?;
        encounter_frame(s1, s2).and_then(|s| pick_frame(&s, f))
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

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    ax * bx + ay * by + az * bz
}

/// `|a - b|` of each part is 0.
fn same(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 0.0)
}

/// `r1 v1 r2 v2` of a test case.
type Case = ([f64; 3], [f64; 3], [f64; 3], [f64; 3]);

const CASES: [Case; 4] = [
    (
        [7000.0, 0.0, 0.0],
        [0.0, 7.5, 0.0],
        [7000.1, 0.5, -0.2],
        [0.0, -7.4, 0.3],
    ),
    (
        [1.0, 2.0, 3.0],
        [1.0, 0.0, 0.0],
        [4.0, -2.0, 3.5],
        [0.0, 1.0, 1.0],
    ),
    ([0.0; 3], [0.0; 3], [2.0, 1.0, -1.0], [3.0, 0.5, 0.25]),
    (
        [-50.0, 20.0, 5.0],
        [0.25, -0.5, 1.0],
        [-49.0, 21.0, 5.5],
        [-0.75, 0.5, -1.0],
    ),
];

/// Route P: the frame is orthonormal and right-handed, `y` is along the relative velocity, and
/// the miss vector `dr + t dv` is `miss x`.
#[test]
fn frame_is_orthonormal_and_holds_the_miss_vector() {
    for (r1, v1, r2, v2) in CASES {
        let (s1, s2) = (State { r: r1, v: v1 }, State { r: r2, v: v2 });
        let f = encounter_frame(s1, s2).unwrap();
        let a = closest_approach(s1, s2).unwrap();
        let tol = 16.0 * f64::EPSILON;
        for (u, w, want) in [
            (f.x, f.x, 1.0),
            (f.y, f.y, 1.0),
            (f.z, f.z, 1.0),
            (f.x, f.y, 0.0),
            (f.x, f.z, 0.0),
            (f.y, f.z, 0.0),
        ] {
            assert!((dot(u, w) - want).abs() <= tol, "{f:?}");
        }
        let z = [
            f.x[1] * f.y[2] - f.x[2] * f.y[1],
            f.x[2] * f.y[0] - f.x[0] * f.y[2],
            f.x[0] * f.y[1] - f.x[1] * f.y[0],
        ];
        assert!((dot(z, f.z) - 1.0).abs() <= tol);
        let dv = [v2[0] - v1[0], v2[1] - v1[1], v2[2] - v1[2]];
        assert!((dot(dv, f.y) - a.speed).abs() <= tol * a.speed);
        for i in 0..3 {
            let m = r2[i] - r1[i] + a.t * dv[i];
            let scale = (r2[i] - r1[i]).abs() + (a.t * dv[i]).abs();
            assert!((m - a.miss * f.x[i]).abs() <= 64.0 * f64::EPSILON * scale.max(a.miss));
        }
    }
}

/// Route P: the result does not change when both objects move by the same position and
/// velocity (exact here: small binary fractions), and swapping the objects keeps `t`, `miss`
/// and `speed`.
#[test]
fn shift_and_swap_keep_the_approach() {
    for (r1, v1, r2, v2) in CASES {
        let (s1, s2) = (State { r: r1, v: v1 }, State { r: r2, v: v2 });
        let a = closest_approach(s1, s2).unwrap();
        let b = closest_approach(s2, s1).unwrap();
        assert_eq!(a.t.to_bits(), b.t.to_bits());
        assert_eq!(a.speed.to_bits(), b.speed.to_bits());
        assert!((a.miss - b.miss).abs() <= 4.0 * f64::EPSILON * a.miss);
    }
    let s1 = State {
        r: [1.0, 2.0, 3.0],
        v: [1.0, 0.0, 0.0],
    };
    let s2 = State {
        r: [4.0, -2.0, 3.5],
        v: [0.0, 1.0, 1.0],
    };
    let shift = |s: State<f64>| State {
        r: [s.r[0] + 16.0, s.r[1] - 8.0, s.r[2] + 0.5],
        v: [s.v[0] + 2.0, s.v[1] + 0.25, s.v[2] - 4.0],
    };
    assert_eq!(
        closest_approach(s1, s2).unwrap(),
        closest_approach(shift(s1), shift(s2)).unwrap()
    );
}

/// Route P: the separation at `t` is the smallest; the f32 functions agree with f64; the zero
/// miss vector follows the frame rule.
#[test]
fn minimum_f32_and_frame_rule() {
    for (r1, v1, r2, v2) in CASES {
        let a = closest_approach(State { r: r1, v: v1 }, State { r: r2, v: v2 }).unwrap();
        let sep = |t: f64| {
            let d: Vec<f64> = (0..3)
                .map(|i| r2[i] - r1[i] + t * (v2[i] - v1[i]))
                .collect();
            dot([d[0], d[1], d[2]], [d[0], d[1], d[2]]).sqrt()
        };
        let dt = 1e-3 * (1.0 + a.t.abs());
        assert!(sep(a.t - dt) > a.miss && sep(a.t + dt) > a.miss);
    }
    let a = closest_approach(
        State {
            r: [1.0_f64, 2.0, 3.0],
            v: [1.0, 0.0, 0.0],
        },
        State {
            r: [4.0, -2.0, 3.5],
            v: [0.0, 1.0, 1.0],
        },
    )
    .unwrap();
    let b = closest_approach(
        State {
            r: [1.0_f32, 2.0, 3.0],
            v: [1.0, 0.0, 0.0],
        },
        State {
            r: [4.0, -2.0, 3.5],
            v: [0.0, 1.0, 1.0],
        },
    )
    .unwrap();
    for (x, y) in [(b.t, a.t), (b.miss, a.miss), (b.speed, a.speed)] {
        assert!((f64::from(x) - y).abs() <= 8.0 * f64::from(f32::EPSILON) * y.abs());
    }
    let f = encounter_frame(
        State {
            r: [0.0_f64; 3],
            v: [0.0; 3],
        },
        State {
            r: [0.0, 0.0, 5.0],
            v: [0.0, 0.0, -2.0],
        },
    )
    .unwrap();
    assert!(same(f.x, [1.0, 0.0, 0.0]) && same(f.y, [0.0, 0.0, -1.0]));
    assert!(same(f.z, [0.0, 1.0, 0.0]));
}
