//! RTN encounter reference replay (O and X), errors and properties (P).
use ricemath_conjunction::approach::{
    closest_approach, cov_rtn_to_inertial, encounter_plane_rtn, miss_vector_rtn, relative_state_rtn,
};
use ricemath_conjunction::{Cov3, Error, Float, State, encounter_plane};

fn properties<T: Float>() {
    let s1 = State {
        r: [T::from(7000), T::from(12), T::from(3)],
        v: [T::ONE, T::from(7), T::ONE],
    };
    let c = Cov3 {
        xx: T::from(4),
        xy: T::HALF,
        xz: T::ZERO,
        yy: T::TWO,
        yz: T::HALF,
        zz: T::ONE,
    };
    for i in 1..=40_u16 {
        let s2 = State {
            r: [T::from(7001), T::from(i), T::from(5)],
            v: [-T::ONE, T::from(6), T::HALF],
        };
        let actual = encounter_plane_rtn(s1, s2, c, c).unwrap();
        let expected = encounter_plane(
            s1,
            s2,
            cov_rtn_to_inertial(s1, c).unwrap(),
            cov_rtn_to_inertial(s2, c).unwrap(),
        )
        .unwrap();
        for (a, b) in [actual.xm, actual.zm, actual.sxx, actual.sxz, actual.szz]
            .into_iter()
            .zip([
                expected.xm,
                expected.zm,
                expected.sxx,
                expected.sxz,
                expected.szz,
            ])
        {
            assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        }
        let m = miss_vector_rtn(s1, s2).unwrap();
        let length = m
            .into_iter()
            .map(|v| v.to_f64().powi(2))
            .sum::<f64>()
            .sqrt();
        let miss = closest_approach(s1, s2).unwrap().miss.to_f64();
        assert!((length - miss).abs() <= 64.0 * T::EPSILON.to_f64() * (1.0 + miss));
    }
    let zero = relative_state_rtn(s1, s1).unwrap();
    for v in zero.r.into_iter().chain(zero.v) {
        assert!(v.abs() <= T::ZERO);
    }
}

#[test]
fn properties_f64() {
    properties::<f64>();
}
#[test]
fn properties_f32() {
    properties::<f32>();
}

fn state<T: Copy>(a: &[T]) -> State<T> {
    let [rx, ry, rz, vx, vy, vz] = a.try_into().unwrap();
    State {
        r: [rx, ry, rz],
        v: [vx, vy, vz],
    }
}
fn covariance<T: Copy>(a: &[T]) -> Cov3<T> {
    let [xx, xy, xz, yy, yz, zz] = a.try_into().unwrap();
    Cov3 {
        xx,
        xy,
        xz,
        yy,
        yz,
        zz,
    }
}
fn evaluate<T: Float>(name: &str, field: &str, a: &[T]) -> Result<T, Error> {
    let (first, rest) = a.split_at(6);
    let (second, tail) = rest.split_at(6);
    let (s1, s2) = (state(first), state(second));
    let (names, values) = match name {
        "encounter_plane_rtn" => {
            let (c1, c2) = tail.split_at(6);
            let e = encounter_plane_rtn(s1, s2, covariance(c1), covariance(c2))?;
            ("xm zm sxx sxz szz", vec![e.xm, e.zm, e.sxx, e.sxz, e.szz])
        }
        "relative_state_rtn" => {
            let s = relative_state_rtn(s1, s2)?;
            ("r_x r_y r_z v_x v_y v_z", [s.r, s.v].concat())
        }
        "miss_vector_rtn" => ("x y z", miss_vector_rtn(s1, s2)?.to_vec()),
        _ => panic!("unknown function: {name}"),
    };
    let i = names.split_whitespace().position(|n| n == field).unwrap();
    Ok(*values.get(i).unwrap())
}
fn numbers<T: core::str::FromStr>(text: &str) -> Vec<T> {
    text.split_whitespace()
        .map(|s| s.parse().ok().unwrap())
        .collect()
}
fn replay<T: Float + core::str::FromStr>(data: &str) {
    let mut successes = [0_u16; 3];
    let mut errors = 0;
    let mut x_checks = 0;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let cols: Vec<_> = line.split('\t').collect();
        let &[name, field, args, error, o, scale, k, x] = cols.as_slice() else {
            panic!("bad row: {line}");
        };
        let result = evaluate(name, field, &numbers::<T>(args));
        if error == "-" {
            let y = result.unwrap().to_f64();
            let o: f64 = o.parse().unwrap();
            let scale: f64 = scale.parse().unwrap();
            let k: f64 = k.parse().unwrap();
            assert!(k >= 16.0 && k.log2().fract().abs() <= f64::EPSILON);
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!((y - o).abs() <= bound, "{line}: y={y}, bound={bound}");
            if x != "-" {
                let x: f64 = x.parse().unwrap();
                assert!((y - x).abs() <= bound + (x - o).abs(), "{line}: X y={y}");
                x_checks += 1;
            }
            match name {
                "encounter_plane_rtn" => successes[0] += 1,
                "relative_state_rtn" => successes[1] += 1,
                "miss_vector_rtn" => successes[2] += 1,
                _ => panic!("unknown function: {name}"),
            }
        } else {
            errors += 1;
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(error, format!("InvalidInput:{name}"));
                }
                Err(Error::NoValue { .. }) => assert_eq!(error, "NoValue"),
                other => panic!("{line}: {other:?}"),
            }
        }
    }
    assert!(successes.into_iter().all(|n| n >= 100));
    assert!(errors >= 60 && x_checks >= 400);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/encounter_rtn.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/encounter_rtn_f32.tsv"));
}

fn edge_cases<T: Float>() {
    let a = State {
        r: [T::from(7000), T::ZERO, T::ZERO],
        v: [T::ZERO, T::TWO, T::ZERO],
    };
    let b = State {
        r: [T::from(7001), T::TWO, T::ZERO],
        v: [T::ZERO, T::ONE, T::ZERO],
    };
    let c = Cov3 {
        xx: T::ONE,
        xy: T::ZERO,
        xz: T::ZERO,
        yy: T::ONE,
        yz: T::ZERO,
        zz: T::ONE,
    };
    let bad = State {
        r: [T::NAN, T::ZERO, T::ZERO],
        ..a
    };
    for (s1, s2, expected) in [(bad, bad, "s1"), (a, bad, "s2")] {
        for result in [
            relative_state_rtn(s1, s2).map(|_| ()),
            miss_vector_rtn(s1, s2).map(|_| ()),
            encounter_plane_rtn(s1, s2, c, c).map(|_| ()),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
        }
    }
    // A bad second state must precede the first state's undefined frame.
    let zero = State {
        r: [T::ZERO; 3],
        v: [T::ZERO; 3],
    };
    assert!(matches!(
        encounter_plane_rtn(zero, bad, c, c),
        Err(Error::InvalidInput { name: "s2", .. })
    ));
    let invalid = Cov3 {
        xy: T::from(10),
        ..c
    };
    for (c1, c2, expected) in [(invalid, c, "c1"), (c, invalid, "c2")] {
        assert!(matches!(encounter_plane_rtn(a, b, c1, c2),
            Err(Error::InvalidInput { name, .. }) if name == expected));
    }
    // Only object 1 defines axes for relative vectors; object 2 may have no RTN frame.
    assert!(relative_state_rtn(a, zero).is_ok());
    assert!(miss_vector_rtn(a, zero).is_ok());
    assert!(matches!(
        encounter_plane_rtn(a, zero, c, c),
        Err(Error::NoValue { .. })
    ));
    // Finite inputs whose difference overflows must not produce nonfinite outputs.
    let huge = State {
        r: [T::MAX, T::ZERO, T::ZERO],
        ..a
    };
    let opposite = State {
        r: [-T::MAX, T::ZERO, T::ZERO],
        ..b
    };
    assert!(matches!(
        relative_state_rtn(huge, opposite),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        miss_vector_rtn(huge, opposite),
        Err(Error::NoValue { .. })
    ));
}
#[test]
fn edge_cases_f64() {
    edge_cases::<f64>();
}
#[test]
fn edge_cases_f32() {
    edge_cases::<f32>();
}
