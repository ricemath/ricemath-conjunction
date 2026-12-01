//! Ellipsoid oracle replay and geometric properties (routes O, X, and P).

use ricemath_conjunction::screen::{ellipsoid_duration, ellipsoid_entry_exit, encounter_duration};
use ricemath_conjunction::{Error, Float};

fn replay<T: Float + core::str::FromStr>(data: &str) {
    let mut counts = [0; 2];
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        let mut cells = line.split('\t');
        let duration = cells.next().unwrap() == "ellipsoid_duration";
        for cell in cells {
            counts[usize::from(duration)] += 1;
            let mut columns = cell.split('|');
            let input = columns.next().unwrap();
            let args: Vec<T> = input
                .split_whitespace()
                .map(|s| s.parse().ok().unwrap())
                .collect();
            let [x, y, z, vx, vy, vz, a, b, c]: [T; 9] = args.try_into().unwrap();
            let results = if duration {
                vec![ellipsoid_duration([x, y, z], [vx, vy, vz], [a, b, c])]
            } else {
                ellipsoid_entry_exit([x, y, z], [vx, vy, vz], [a, b, c])
                    .map_or_else(|e| vec![Err(e); 2], |r| r.map(Ok).to_vec())
            };
            assert_eq!(results.len(), columns.clone().count());
            for (result, expected) in results.into_iter().zip(columns) {
                let fields: Vec<_> = expected.split_whitespace().collect();
                let [error, oracle, scale, cross]: [&str; 4] = fields.try_into().unwrap();
                if error != "-" {
                    let actual = match result.unwrap_err() {
                        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                        other => {
                            assert!(matches!(other, Error::NoValue { .. }));
                            "NoValue".into()
                        }
                    };
                    assert_eq!(error, actual, "{line}");
                    continue;
                }
                let y = result.unwrap().to_f64();
                let o: f64 = oracle.parse().unwrap();
                let bound = 32.0 * T::EPSILON.to_f64() * scale.parse::<f64>().unwrap();
                assert!((y - o).abs() <= bound, "O: {cell}");
                if cross != "-" {
                    let x: f64 = cross.parse().unwrap();
                    assert!((y - x).abs() <= bound + (x - o).abs(), "X: {cell}");
                }
            }
        }
    }
    assert!(counts.iter().all(|n| *n >= 58));
}

#[test]
fn replay_oracles() {
    replay::<f64>(include_str!("data/ellipsoid.tsv"));
    replay::<f32>(include_str!("data/ellipsoid_f32.tsv"));
}

#[test]
fn equal_axes_and_float_agreement() {
    for radius in [1_u16, 4, 10000] {
        for fraction in [0.0_f32, 0.25, 0.75, 1.0, 1.5] {
            let d = f32::from(radius);
            let dr = [-3.0 * d, d * fraction, 0.0];
            let dv = [2.0, 0.0, 0.0];
            let duration = ellipsoid_duration(dr, dv, [d; 3]).unwrap();
            let sphere = encounter_duration(d * fraction, 2.0, d).unwrap();
            let wide = ellipsoid_duration(dr.map(f64::from), dv.map(f64::from), [f64::from(d); 3])
                .unwrap();
            let bound = 32.0 * f64::from(f32::EPSILON) * f64::from(d);
            let sphere64 = encounter_duration(f64::from(d * fraction), 2.0, f64::from(d)).unwrap();
            assert!((wide - sphere64).abs() <= 32.0 * f64::EPSILON * f64::from(d));
            assert!((f64::from(duration) - wide).abs() <= bound);
            assert!((f64::from(duration) - f64::from(sphere)).abs() <= bound);
            if fraction <= 1.0 {
                let [lo, hi] =
                    ellipsoid_entry_exit(dr.map(f64::from), dv.map(f64::from), [f64::from(d); 3])
                        .unwrap();
                assert!((hi - lo - wide).abs() <= 256.0 * f64::EPSILON * f64::from(d));
                let [entry, exit] = ellipsoid_entry_exit(dr, dv, [d; 3]).unwrap();
                assert!((f64::from(exit - entry) - f64::from(duration)).abs() <= bound);
            }
        }
    }
}
