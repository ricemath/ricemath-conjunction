//! Normal tail and inverse reference replay (O/X), input errors, and round trips (P).
use ricemath_conjunction::normal::{
    normal_interval, normal_quantile, normal_upper_quantile, normal_upper_tail,
};
use ricemath_conjunction::{Error, Float};

fn evaluate<T: Float>(name: &str, a: T) -> Result<T, Error> {
    match name {
        "normal_upper_tail" => normal_upper_tail(a),
        "normal_upper_quantile" => normal_upper_quantile(a),
        "normal_quantile" => normal_quantile(a),
        _ => panic!("unknown function {name}"),
    }
}

fn replay<T: Float + core::str::FromStr>(data: &str) {
    let mut counts = [0; 3];
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let cols: Vec<_> = line.split('\t').collect();
        let &[name, variant, arg, error, o, scale, k, x] = cols.as_slice() else {
            panic!("invalid row {line}");
        };
        assert_eq!(variant, "-");
        let a: T = arg.parse().ok().unwrap();
        let result = evaluate(name, a);
        if error != "-" {
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(error, format!("InvalidInput:{name}"));
                }
                other => panic!("{line}: {other:?}"),
            }
            continue;
        }
        let index = match name {
            "normal_upper_tail" => 0,
            "normal_upper_quantile" => 1,
            _ => 2,
        };
        *counts.get_mut(index).unwrap() += 1;
        let y = result.unwrap().to_f64();
        let o: f64 = o.parse().unwrap();
        let scale: f64 = scale.parse().unwrap();
        let bound = k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale;
        assert!((y - o).abs() <= bound, "{line}: y={y}, bound={bound}");
        let near = evaluate(name, arg.parse::<f64>().unwrap()).unwrap();
        let rounding = T::MIN_POSITIVE.to_f64() * T::EPSILON.to_f64() * 0.5;
        assert!(
            (y - near).abs() <= bound + rounding + 64.0 * f64::EPSILON * scale,
            "{line}: f64={near}"
        );
        if x != "-" {
            let x: f64 = x.parse().unwrap();
            assert!((y - x).abs() <= bound + (x - o).abs(), "{line}: route X");
        }
    }
    assert!(counts.into_iter().all(|n| n >= 25));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/quantile.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/quantile_f32.tsv"));
}

#[test]
fn inverse_properties() {
    assert_eq!(normal_quantile(0.5_f64).unwrap().to_bits(), 0);
    assert_eq!(normal_quantile(0.5_f32).unwrap().to_bits(), 0);
    for p in [
        1e-300,
        1e-100,
        1e-38,
        1e-16,
        0.01,
        0.25,
        0.5,
        0.75,
        0.99,
        1.0 - 1e-16,
    ] {
        let x = normal_quantile(p).unwrap();
        let y = normal_interval(f64::NEG_INFINITY, x).unwrap();
        let density = libm::exp(-x * x / 2.0) / libm::sqrt(2.0 * core::f64::consts::PI);
        let bound = 64.0 * f64::EPSILON * (p + x.abs() * density);
        assert!((y - p).abs() <= bound, "p={p}, y={y}");
        let x = normal_upper_quantile(p).unwrap();
        assert!((normal_upper_tail(x).unwrap() - p).abs() <= bound);
    }
    for q in [1e-38_f32, 1e-20, 0.01, 0.25, 0.5, 0.75, 1.0 - f32::EPSILON] {
        let x = normal_upper_quantile(q).unwrap();
        let density = libm::expf(-x * x / 2.0) / libm::sqrtf(2.0 * core::f32::consts::PI);
        let bound = 64.0 * f32::EPSILON * (q + x.abs() * density);
        assert!((normal_upper_tail(x).unwrap() - q).abs() <= bound);
        let z = normal_quantile(q).unwrap();
        assert!((normal_interval(f32::NEG_INFINITY, z).unwrap() - q).abs() <= bound);
    }
}
