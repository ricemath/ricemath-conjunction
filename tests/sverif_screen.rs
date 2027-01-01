//! Independent screen endpoint replay, including results excluded from seed fixtures.
use ricemath_conjunction::{Error, Float, apsis_gap, encounter_duration};

fn replay<T: Float + core::str::FromStr>(tag: &str) {
    let mut count = 0;
    for line in include_str!("sverif/generated/screen_points.tsv").split(['\n', '|']) {
        let c: Vec<_> = line.split('\t').collect();
        if c.first() != Some(&tag) {
            continue;
        }
        let a: Vec<T> = c[2]
            .split_whitespace()
            .map(|v| v.parse().ok().unwrap())
            .collect();
        let got = match *a.as_slice() {
            [a1, e1, a2, e2] => apsis_gap(a1, e1, a2, e2),
            [miss, speed, d] => encounter_duration(miss, speed, d),
            _ => panic!("wrong argument count: {line}"),
        };
        match c[3] {
            "-" => {
                let y = got.unwrap_or_else(|e| panic!("{line}: {e}"));
                let o = c[4].parse::<f64>().unwrap();
                let s = c[5].parse::<f64>().unwrap();
                assert_eq!(o.to_bits(), s.to_bits(), "independent routes: {line}");
                let scale = c[6].parse::<f64>().unwrap();
                let bound = 32.0 * T::EPSILON.to_f64() * scale;
                let subnormal = (T::MIN_POSITIVE * T::EPSILON).to_f64();
                if bound < subnormal / 2.0 || bound == 0.0 {
                    assert_eq!(y.to_f64().to_bits(), o.to_bits(), "{line}");
                } else {
                    assert!((y.to_f64() - o).abs() <= bound, "{line}: {y}");
                }
            }
            "NoValue" => assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}"),
            field => assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == field),
                "{line}: {got:?}"
            ),
        }
        count += 1;
    }
    assert_eq!(count, 108, "all screen arguments and branch neighbors");
}

#[test]
fn screen_endpoints_f64() {
    replay::<f64>("f64");
}
#[test]
fn screen_endpoints_f32() {
    replay::<f32>("f32");
}
