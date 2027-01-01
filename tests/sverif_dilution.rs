//! Exact adjacent-threshold checks for the public dilution contract (D3.13).
use ricemath_conjunction::alfano::{pc_dilution_scales, pc_small_radius_scaled};
use ricemath_conjunction::{Encounter, Error, Float, pc_max_small_radius};

fn replay<T: Float + core::str::FromStr>(tag: &str, bits: impl Fn(T) -> u64) {
    let text = std::fs::read_to_string("tests/sverif/generated/dilution_neighbors.tsv").unwrap();
    let mut count = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        if c[0] != tag {
            continue;
        }
        let a: Vec<T> = c[1]
            .split_whitespace()
            .map(|v| v.parse().ok().unwrap())
            .collect();
        let [xm, zm, sxx, sxz, szz, r, threshold] = *a.as_slice() else {
            panic!("seven inputs required: {line}");
        };
        let e = Encounter {
            xm,
            zm,
            sxx,
            sxz,
            szz,
        };
        let maximum = pc_max_small_radius(e, r).unwrap();
        let result = pc_dilution_scales(e, r, threshold);
        let expected_bits = match c[2] {
            "below" => bits(maximum.pc) - 1,
            "at" => bits(maximum.pc),
            "above" => bits(maximum.pc) + 1,
            _ => panic!("unknown relation: {line}"),
        };
        assert_eq!(
            bits(threshold),
            expected_bits,
            "exact IEEE neighbor: {line}"
        );
        match c[2] {
            "above" => assert_eq!(
                result,
                Err(Error::NoValue {
                    reason: "threshold exceeds maximum probability",
                })
            ),
            "at" => {
                let [lo, hi] = result.unwrap();
                assert_eq!(lo.to_f64().to_bits(), maximum.k.to_f64().to_bits());
                assert_eq!(hi.to_f64().to_bits(), maximum.k.to_f64().to_bits());
                assert_eq!(threshold.to_f64().to_bits(), maximum.pc.to_f64().to_bits());
            }
            "below" => {
                let [lo, hi] = result.unwrap();
                assert!(lo < maximum.k && maximum.k < hi, "{line}");
                for (k, (o, scale)) in [lo, hi].into_iter().zip([(c[3], c[5]), (c[4], c[6])]) {
                    let o = o.parse::<f64>().unwrap();
                    let scale = scale.parse::<f64>().unwrap();
                    assert!(
                        (k.to_f64() - o).abs() <= 64.0 * T::EPSILON.to_f64() * scale,
                        "{line}: {k}"
                    );
                    let p = pc_small_radius_scaled(e, r, k).unwrap();
                    assert!(
                        (p - threshold).abs() <= T::from(64) * T::EPSILON * threshold,
                        "{line}: residual {}",
                        p - threshold
                    );
                }
            }
            _ => panic!("unknown relation: {line}"),
        }
        count += 1;
    }
    assert_eq!(count, 9, "three geometries and three adjacent thresholds");
}

#[test]
fn adjacent_thresholds_f64() {
    replay::<f64>("f64", f64::to_bits);
}
#[test]
fn adjacent_thresholds_f32() {
    replay::<f32>("f32", |v| u64::from(v.to_bits()));
}
