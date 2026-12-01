//! Ellipsoid oracle replay and geometric properties (routes O, X, and P).

use ricemath_conjunction::screen::{ellipsoid_duration, ellipsoid_entry_exit, encounter_duration};
use ricemath_conjunction::{Error, Float};

fn replay<T: Float + core::str::FromStr>(data: &str) {
    let mut counts = [0; 3];
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("args"))
    {
        let mut columns = line.split('\t');
        let args: Vec<T> = columns
            .next()
            .unwrap()
            .split_whitespace()
            .map(|s| s.parse().ok().unwrap())
            .collect();
        let [x, y, z, vx, vy, vz, a, b, c]: [T; 9] = args.try_into().unwrap();
        let roots = ellipsoid_entry_exit([x, y, z], [vx, vy, vz], [a, b, c]);
        let results = [
            roots.map(|r| r[0]),
            roots.map(|r| r[1]),
            ellipsoid_duration([x, y, z], [vx, vy, vz], [a, b, c]),
        ];
        for (index, (result, expected)) in results.into_iter().zip(columns).enumerate() {
            counts[index] += 1;
            let fields: Vec<_> = expected.split_whitespace().collect();
            let [error, oracle, scale, cross]: [&str; 4] = fields.try_into().unwrap();
            if error != "-" {
                match result {
                    Err(Error::InvalidInput { name, .. }) => {
                        assert_eq!(error, format!("InvalidInput:{name}"));
                    }
                    Err(Error::NoValue { .. }) => assert_eq!(error, "NoValue"),
                    _ => assert_eq!(format!("unexpected result {result:?}: {line}"), error),
                }
                continue;
            }
            let y = result.unwrap().to_f64();
            let o: f64 = oracle.parse().unwrap();
            let bound = 32.0 * T::EPSILON.to_f64() * scale.parse::<f64>().unwrap();
            assert!(
                (y - o).abs() <= bound,
                "O: {y} vs {o}, bound {bound}: {line}"
            );
            if cross != "-" {
                let x: f64 = cross.parse().unwrap();
                assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}");
            }
        }
    }
    assert!(counts.iter().all(|n| *n >= 34));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/ellipsoid.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/ellipsoid_f32.tsv"));
}

#[test]
fn equal_axes_and_float_agreement() {
    for radius in [1_u16, 4, 10000] {
        for fraction in [0.0_f32, 0.25, 0.75, 1.0, 1.5] {
            let d = f32::from(radius);
            let dr = [0.0, d * fraction, 0.0];
            let dv = [2.0, 0.0, 0.0];
            let duration = ellipsoid_duration(dr, dv, [d; 3]).unwrap();
            let sphere = encounter_duration(d * fraction, 2.0, d).unwrap();
            let wide = ellipsoid_duration(dr.map(f64::from), dv.map(f64::from), [f64::from(d); 3])
                .unwrap();
            let bound = 32.0 * f64::from(f32::EPSILON) * f64::from(d);
            assert!((f64::from(duration) - wide).abs() <= bound);
            assert!((f64::from(duration) - f64::from(sphere)).abs() <= bound);
            if fraction <= 1.0 {
                let [entry, exit] = ellipsoid_entry_exit(dr, dv, [d; 3]).unwrap();
                assert!((f64::from(exit - entry) - f64::from(duration)).abs() <= bound);
            }
        }
    }
}

#[test]
fn sphere_and_root_difference() {
    let dr = [-3.0_f64, 0.5, 0.0];
    let dv = [2.0, 0.0, 0.0];
    let axes = [1.0; 3];
    let [entry, exit] = ellipsoid_entry_exit(dr, dv, axes).unwrap();
    let duration = ellipsoid_duration(dr, dv, axes).unwrap();
    let sphere = encounter_duration(0.5, 2.0, 1.0).unwrap();
    assert!((duration - sphere).abs() <= 32.0 * f64::EPSILON * sphere);
    assert!((duration - (exit - entry)).abs() <= 32.0 * f64::EPSILON * exit.abs());
}
