//! Dilution-region reference replay and scale identities.
use ricemath_conjunction::alfano::{pc_dilution_scales, pc_small_radius_scaled};
use ricemath_conjunction::{Encounter, Error, Float, pc_max_small_radius, pc_small_radius};

fn sample<T: Float>() -> Encounter<T> {
    Encounter {
        xm: T::TWO,
        zm: T::ONE,
        sxx: T::from(4),
        sxz: T::HALF,
        szz: T::TWO,
    }
}

fn properties<T: Float>() {
    let e = sample::<T>();
    let r = T::ONE / T::from(10);
    let m = pc_max_small_radius(e, r).unwrap();
    let baseline = pc_small_radius(e, r).unwrap();
    let scaled = pc_small_radius_scaled(e, r, T::ONE).unwrap();
    assert!((scaled - baseline).abs() <= T::from(64) * T::EPSILON * baseline);
    let mut previous: Option<[T; 2]> = None;
    for divisor in [2, 10, 100, 1000] {
        let threshold = m.pc / T::from(divisor);
        let [lo, hi] = pc_dilution_scales(e, r, threshold).unwrap();
        assert!(lo < m.k && m.k < hi);
        for k in [lo, hi] {
            let p = pc_small_radius_scaled(e, r, k).unwrap();
            assert!(
                (p - threshold).abs() <= T::from(64) * T::EPSILON * threshold,
                "k={k}, p={p}, threshold={threshold}"
            );
        }
        if let Some([old_lo, old_hi]) = previous {
            assert!(lo < old_lo && hi > old_hi);
        }
        previous = Some([lo, hi]);
    }
    let [lo, hi] = pc_dilution_scales(e, r, m.pc).unwrap();
    assert_eq!(lo.to_f64().to_bits(), m.k.to_f64().to_bits());
    assert_eq!(hi.to_f64().to_bits(), m.k.to_f64().to_bits());
}

#[test]
fn scale_properties_f64() {
    properties::<f64>();
}
#[test]
fn scale_properties_f32() {
    properties::<f32>();
}

fn evaluate<T: Float>(name: &str, variant: &str, a: &[T]) -> Result<T, Error> {
    let [xm, zm, sxx, sxz, szz, r, t] = a.try_into().unwrap();
    let e = Encounter {
        xm,
        zm,
        sxx,
        sxz,
        szz,
    };
    if name == "pc_small_radius_scaled" {
        pc_small_radius_scaled(e, r, t)
    } else {
        let [lo, hi] = pc_dilution_scales(e, r, t)?;
        let maximum = pc_max_small_radius(e, r)?;
        assert!(lo < maximum.k && maximum.k < hi);
        for k in [lo, hi] {
            let p = pc_small_radius_scaled(e, r, k)?;
            assert!(
                (p - t).abs() <= T::from(64) * T::EPSILON * t,
                "k={k}, p={p}, threshold={t}"
            );
        }
        Ok(if variant == "low" { lo } else { hi })
    }
}
fn numbers<T: core::str::FromStr>(text: &str) -> Vec<T> {
    text.split_whitespace()
        .map(|s| s.parse().ok().unwrap())
        .collect()
}

fn replay<T: Float + core::str::FromStr>(data: &str) {
    let mut checked = 0;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let cols: Vec<_> = line.split('\t').collect();
        let &[name, variant, args, error, o, scale, k, x] = cols.as_slice() else {
            panic!("8 columns expected: {line}");
        };
        let result = evaluate(name, variant, &numbers::<T>(args));
        checked += 1;
        if error == "-" {
            let y = result.unwrap().to_f64();
            let o: f64 = o.parse().unwrap();
            let scale: f64 = scale.parse().unwrap();
            let bound = k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale;
            assert!((y - o).abs() <= bound, "{line}: y={y}, bound={bound}");
            if x != "-" {
                let x: f64 = x.parse().unwrap();
                assert!(
                    (y - x).abs() <= bound + (x - o).abs(),
                    "{line}: route X y={y}"
                );
            }
        } else {
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(error, format!("InvalidInput:{name}"), "{line}");
                }
                Err(Error::NoValue { .. }) => assert_eq!(error, "NoValue", "{line}"),
                other => panic!("{line}: {other:?}"),
            }
        }
    }
    assert_eq!(checked, 56);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/pc_dilution.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/pc_dilution_f32.tsv"));
}

fn errors<T: Float>() {
    let e = sample::<T>();
    let r = T::ONE / T::from(10);
    for bad in [T::ZERO, -T::ONE, T::NAN, T::MAX * T::TWO] {
        assert!(matches!(
            pc_small_radius_scaled(e, r, bad),
            Err(Error::InvalidInput { name: "k", .. })
        ));
        assert!(matches!(
            pc_dilution_scales(e, r, bad),
            Err(Error::InvalidInput {
                name: "threshold",
                ..
            })
        ));
        assert!(matches!(
            pc_dilution_scales(e, bad, bad),
            Err(Error::InvalidInput { name: "r", .. })
        ));
        assert!(matches!(
            pc_small_radius_scaled(e, bad, bad),
            Err(Error::InvalidInput { name: "r", .. })
        ));
    }
    let invalid = Encounter {
        xm: T::NAN,
        sxx: -T::ONE,
        ..e
    };
    assert!(matches!(
        pc_dilution_scales(invalid, T::ZERO, T::ZERO),
        Err(Error::InvalidInput { name: "xm", .. })
    ));
    assert!(matches!(
        pc_small_radius_scaled(invalid, T::ZERO, T::ZERO),
        Err(Error::InvalidInput { name: "xm", .. })
    ));
    let centre = Encounter {
        xm: T::ZERO,
        zm: T::ZERO,
        ..e
    };
    assert!(matches!(
        pc_dilution_scales(centre, r, r),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        pc_small_radius_scaled(e, T::MAX, T::MIN_POSITIVE),
        Err(Error::NoValue { .. })
    ));
    let max = pc_max_small_radius(e, r).unwrap();
    assert!(matches!(
        pc_dilution_scales(e, r, max.pc * T::TWO),
        Err(Error::NoValue { .. })
    ));
}

fn coalescing_branches<T: Float>() {
    let e = sample::<T>();
    let r = T::ONE / T::from(10);
    let max = pc_max_small_radius(e, r).unwrap();
    // One representable step below the maximum exercises the coalescing W branches.
    let threshold = max.pc * (T::ONE - T::EPSILON);
    let [lo, hi] = pc_dilution_scales(e, r, threshold).unwrap();
    assert!(lo <= max.k && hi >= max.k);
    for k in [lo, hi] {
        let p = pc_small_radius_scaled(e, r, k).unwrap();
        assert!((p - threshold).abs() <= T::from(64) * T::EPSILON * threshold);
    }
}

#[test]
fn edges_f64() {
    errors::<f64>();
    coalescing_branches::<f64>();
}
#[test]
fn edges_f32() {
    errors::<f32>();
    coalescing_branches::<f32>();
}

#[test]
fn tiny_thresholds() {
    let e = sample::<f64>();
    for threshold in [1e-12, 1e-100, 1e-280] {
        let [lo, hi] = pc_dilution_scales(e, 0.1, threshold).unwrap();
        for k in [lo, hi] {
            let p = pc_small_radius_scaled(e, 0.1, k).unwrap();
            assert!((p - threshold).abs() <= 2048.0 * f64::EPSILON * threshold);
        }
    }
    let e = sample::<f32>();
    for threshold in [1e-12, 1e-25] {
        let [lo, hi] = pc_dilution_scales(e, 0.1, threshold).unwrap();
        for k in [lo, hi] {
            let p = pc_small_radius_scaled(e, 0.1, k).unwrap();
            assert!((p - threshold).abs() <= 128.0 * f32::EPSILON * threshold);
        }
    }
}
