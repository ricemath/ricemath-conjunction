//! Small-radius Pc shape bounds and maxima: reference replay (O and X), errors, properties (P).
use ricemath_conjunction::alfano::{
    pc_max_major_axis, pc_max_orientation_scale, pc_orientation_bounds,
};
use ricemath_conjunction::{Encounter, Error, Float, pc_max_small_radius, pc_small_radius};

fn encounter<T: Float>(a: &[T]) -> (Encounter<T>, T) {
    let [xm, zm, sxx, sxz, szz, r] = a.try_into().unwrap();
    (
        Encounter {
            xm,
            zm,
            sxx,
            sxz,
            szz,
        },
        r,
    )
}

fn evaluate<T: Float>(name: &str, variant: &str, a: &[T]) -> Result<T, Error> {
    let (e, r) = encounter(a);
    Ok(match (name, variant) {
        ("pc_orientation_bounds", "min") => pc_orientation_bounds(e, r)?[0],
        ("pc_orientation_bounds", _) => pc_orientation_bounds(e, r)?[1],
        ("pc_max_major_axis", "pc") => pc_max_major_axis(e, r)?.pc,
        ("pc_max_major_axis", _) => pc_max_major_axis(e, r)?.k,
        ("pc_max_orientation_scale", "pc") => pc_max_orientation_scale(e, r)?.pc,
        _ => pc_max_orientation_scale(e, r)?.k,
    })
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
            if line.starts_with("pc_orientation_bounds\tmax\t0.400000005") {
                let p = ricemath_conjunction::gauss2::principal_2d(
                    T::from(1), T::from(1), T::from(1),
                );
                println!("debug trigger: {p:?}");
            }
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
    assert!(checked >= 250);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/pc_shape.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/pc_shape_f32.tsv"));
}

fn sample() -> Vec<([f64; 5], f64)> {
    let mut out = Vec::new();
    for (l1, l2) in [(4.0, 1.0), (100.0, 1.0), (1.0, 1.0), (9.0, 8.0)] {
        for (c, s) in [(1.0, 0.0), (0.6, 0.8), (0.0, 1.0)] {
            for r in [1e-3, 0.1] {
                let (sxx, sxz, szz) = (
                    l1 * c * c + l2 * s * s,
                    (l1 - l2) * c * s,
                    l1 * s * s + l2 * c * c,
                );
                out.push(([0.7, -1.3, sxx, sxz, szz], r));
            }
        }
    }
    out
}

#[test]
fn bounds_enclose_the_pc_and_maxima_order() {
    for (a, r) in sample() {
        let e = Encounter {
            xm: a[0],
            zm: a[1],
            sxx: a[2],
            sxz: a[3],
            szz: a[4],
        };
        let [lo, hi] = pc_orientation_bounds(e, r).unwrap();
        let pc = pc_small_radius(e, r).unwrap();
        let slack = 1e-12 * hi;
        assert!(
            lo <= pc + slack && pc <= hi + slack,
            "{a:?}: {lo} {pc} {hi}"
        );
        let scale = pc_max_small_radius(e, r).unwrap();
        let major = pc_max_major_axis(e, r).unwrap();
        let both = pc_max_orientation_scale(e, r).unwrap();
        assert!(both.pc >= scale.pc * (1.0 - 1e-12));
        // The two maxima are not nested: both / major = 2 s1 / (rho sqrt(E)), so the
        // orientation-and-scale maximum is the larger one only while rho <= 2 s1 / sqrt(E).
        let s1 = ricemath_conjunction::principal_2d(e.sxx, e.sxz, e.szz)
            .unwrap()
            .var_major
            .sqrt();
        let rho = e.xm.hypot(e.zm);
        let ratio = 2.0 * s1 / (rho * core::f64::consts::E.sqrt());
        assert!((both.pc / major.pc - ratio).abs() <= 1e-12 * ratio);
        if ratio >= 1.0 {
            assert!(both.pc >= major.pc * (1.0 - 1e-12));
        }
    }
}

#[test]
fn isotropic_covariance_has_equal_bounds() {
    let e = Encounter {
        xm: 1.0,
        zm: 2.0,
        sxx: 3.0,
        sxz: 0.0,
        szz: 3.0,
    };
    let [lo, hi] = pc_orientation_bounds(e, 0.1).unwrap();
    assert!((lo - hi).abs() <= 1e-15 * hi);
}

#[test]
fn zero_miss_has_equal_bounds_and_no_maximum() {
    let e = Encounter {
        xm: 0.0,
        zm: 0.0,
        sxx: 4.0,
        sxz: 1.0,
        szz: 2.0,
    };
    let [lo, hi] = pc_orientation_bounds(e, 0.1).unwrap();
    assert!((lo - hi).abs() <= 1e-15 * hi);
    assert!(matches!(
        pc_max_major_axis(e, 0.1),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        pc_max_orientation_scale(e, 0.1),
        Err(Error::NoValue { .. })
    ));
}
