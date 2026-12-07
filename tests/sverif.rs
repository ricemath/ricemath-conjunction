//! SVERIF-2 checks: fresh oracle points, signatures, error variants and properties.
use ricemath_conjunction::normal::{
    normal_centred, normal_interval, normal_quantile, normal_upper_quantile, normal_upper_tail,
};
use ricemath_conjunction::{Error, Float};

const FRESH: &str = "tests/sverif/generated/fresh_points.tsv";

fn eval<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "normal_upper_tail" => normal_upper_tail(a[0]),
        "normal_upper_quantile" => normal_upper_quantile(a[0]),
        "normal_quantile" => normal_quantile(a[0]),
        "normal_interval" => normal_interval(a[0], a[1]),
        "normal_centred" => normal_centred(a[0], a[1]),
        _ => panic!("unknown function {name}"),
    }
}

/// Rows that miss the route tolerance. Each has an ignored test below and a line in the report.
const KNOWN: [(&str, &str, &str); 6] = [
    ("f64", "normal_upper_quantile", "0.4999999"),
    ("f64", "normal_upper_quantile", "0.5000001"),
    ("f64", "normal_upper_quantile", "0.999999997"),
    ("f64", "normal_quantile", "0.4999999"),
    ("f64", "normal_quantile", "0.5000001"),
    ("f64", "normal_quantile", "0.999999997"),
];

fn replay<T: Float + core::str::FromStr>(tag: &str, eps: f64, known: bool) -> (usize, Vec<String>) {
    let Ok(text) = std::fs::read_to_string(FRESH) else {
        panic!("{FRESH} is absent: run tools/sverif/fresh_points.py");
    };
    let (mut n, mut bad) = (0, Vec::new());
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("type"))
    {
        let c: Vec<_> = line.split('\t').collect();
        if c[0] != tag || c[1].starts_with("pc_") {
            continue;
        }
        let is_known = KNOWN.contains(&(c[0], c[1], c[2]));
        if is_known != known {
            continue;
        }
        let args: Vec<T> = c[2].split(' ').map(|s| s.parse().ok().unwrap()).collect();
        let o: f64 = c[3].parse().unwrap();
        let y = eval(c[1], &args).unwrap().to_f64();
        if (y - o).abs() > 256.0 * eps * o.abs() {
            bad.push(format!("{line}: got {y:e}"));
        }
        n += 1;
    }
    (n, bad)
}

#[test]
fn d2_fresh_points_f64() {
    let (n, bad) = replay::<f64>("f64", f64::EPSILON, false);
    assert!(n > 0 && bad.is_empty(), "{n} rows, failures: {bad:?}");
}

#[test]
fn d2_fresh_points_f32() {
    let (n, bad) = replay::<f32>("f32", f64::from(f32::EPSILON), false);
    assert!(n > 0 && bad.is_empty(), "{n} rows, failures: {bad:?}");
}

/// F3: six stored decimal-input references fail this replay's relative bound.
/// Exact binary-input oracle checks do not reproduce a library accuracy defect.
#[test]
#[ignore = "F3 open: decimal-input references and non-spec bound; see docs/sverif/report.md"]
fn d2_known_upper_quantile_near_half_f64() {
    let (n, bad) = replay::<f64>("f64", f64::EPSILON, true);
    assert!(n == KNOWN.len() && bad.is_empty(), "{bad:?}");
}

#[test]
fn d1_normal_signatures_both_types() {
    normal_signatures::<f32>();
    normal_signatures::<f64>();
}

fn normal_signatures<T: Float>() {
    let _: Result<T, Error> = normal_interval(T::ZERO, T::ONE);
    let _: Result<T, Error> = normal_centred(T::ZERO, T::ONE);
    let _: Result<T, Error> = normal_upper_tail(T::ZERO);
    let _: Result<T, Error> = normal_upper_quantile(T::HALF);
    let _: Result<T, Error> = normal_quantile(T::HALF);
}

#[test]
fn d3_normal_error_variants() {
    for q in [0.0_f64, 1.0, -0.5, 2.0, f64::NAN] {
        assert!(matches!(
            normal_upper_quantile(q),
            Err(Error::InvalidInput { name: "q", .. })
        ));
        assert!(matches!(
            normal_quantile(q),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    assert!(matches!(
        normal_upper_tail(f64::NAN),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        normal_interval(1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "hi", .. })
    ));
    assert!(matches!(
        normal_interval(f64::NAN, 0.0_f64),
        Err(Error::InvalidInput { name: "lo", .. })
    ));
    assert!(matches!(
        normal_centred(0.0_f64, -1.0),
        Err(Error::InvalidInput { name: "half", .. })
    ));
    assert!(matches!(
        normal_centred(f64::INFINITY, 1.0_f64),
        Err(Error::InvalidInput { name: "centre", .. })
    ));
}

#[test]
fn d3_normal_special_values() {
    assert_eq!(normal_upper_tail(0.0_f64).unwrap(), 0.5);
    assert_eq!(normal_upper_quantile(0.5_f64).unwrap(), 0.0);
    assert_eq!(normal_quantile(0.5_f64).unwrap(), 0.0);
    assert_eq!(normal_upper_tail(f64::INFINITY).unwrap(), 0.0);
    assert_eq!(normal_upper_tail(f64::NEG_INFINITY).unwrap(), 1.0);
    assert_eq!(normal_interval(1.5_f64, 1.5).unwrap(), 0.0);
}

#[test]
fn d4_normal_properties() {
    for q in [1e-12_f64, 0.01, 0.2, 0.4, 0.6, 0.9, 0.999] {
        let x = normal_upper_quantile(q).unwrap();
        assert_eq!(x, -normal_quantile(q).unwrap());
        assert!((normal_upper_tail(x).unwrap() - q).abs() <= 64.0 * f64::EPSILON * q);
    }
    for (c, h) in [(0.3_f64, 0.7), (-1.0, 2.5), (4.0, 0.01)] {
        let a = normal_centred(c, h).unwrap();
        let b = normal_interval(c - h, c + h).unwrap();
        assert!((a - b).abs() <= 1e-11 * a.max(b), "{c} {h} {a:e} {b:e}");
        assert!((0.0..=1.0).contains(&a));
    }
}

/// D4.16 asserts a universal ordering that the two distinct maxima do not satisfy.
#[test]
#[ignore = "F4 open: D4.16 assumes nested shape maxima; see docs/sverif/report.md"]
fn d4_orientation_scale_bounds_major_axis() {
    let encounter = Encounter {
        xm: 4.0_f64,
        zm: 0.0,
        sxx: 1.0,
        sxz: 0.0,
        szz: 1.0,
    };
    let both = pc_max_orientation_scale(encounter, 0.1).unwrap();
    let major = pc_max_major_axis(encounter, 0.1).unwrap();
    assert!(both.pc >= major.pc, "both={both:?}, major={major:?}");
}

use ricemath_conjunction::alfano::{
    pc_dilution_scales, pc_max_major_axis, pc_max_orientation_scale, pc_orientation_bounds,
    pc_small_radius_scaled,
};
use ricemath_conjunction::{
    Encounter, pc_chan, pc_equal_area_square, pc_foster, pc_max_small_radius, pc_small_radius,
    principal_2d,
};

const PC_NAMES: [&str; 9] = [
    "pc_foster",
    "pc_chan",
    "pc_equal_area_square",
    "pc_max_small_radius",
    "pc_small_radius_scaled",
    "pc_dilution_scales",
    "pc_orientation_bounds",
    "pc_max_major_axis",
    "pc_max_orientation_scale",
];

fn pc_encounter<T: Float>(a: &[T]) -> Encounter<T> {
    Encounter {
        xm: a[0],
        zm: a[1],
        sxx: a[2],
        sxz: a[3],
        szz: a[4],
    }
}

fn pc_fields<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    let e = pc_encounter(a);
    let r = a[5];
    let maximum = match name {
        "pc_foster" => return Ok(vec![pc_foster(e, r)?]),
        "pc_chan" => return Ok(vec![pc_chan(e, r)?]),
        "pc_equal_area_square" => return Ok(vec![pc_equal_area_square(e, r)?]),
        "pc_small_radius_scaled" => return Ok(vec![pc_small_radius_scaled(e, r, a[6])?]),
        "pc_dilution_scales" => return Ok(pc_dilution_scales(e, r, a[6])?.to_vec()),
        "pc_orientation_bounds" => return Ok(pc_orientation_bounds(e, r)?.to_vec()),
        "pc_max_small_radius" => pc_max_small_radius(e, r)?,
        "pc_max_major_axis" => pc_max_major_axis(e, r)?,
        "pc_max_orientation_scale" => pc_max_orientation_scale(e, r)?,
        _ => panic!("unknown Pc function {name}"),
    };
    Ok(vec![maximum.pc, maximum.k])
}

fn close<T: Float>(a: T, b: T, units: u16) {
    assert!(
        (a - b).abs() <= T::from(units) * T::EPSILON * b.abs(),
        "{a:?} != {b:?}"
    );
}

/// Given nine Pc APIs, when fresh typed O/S/X rows replay, then every field meets its spec bound.
#[test]
fn d2_pc_fresh_points_both_types() {
    pc_replay::<f64>("f64");
    pc_replay::<f32>("f32");
}

fn pc_replay<T: Float + core::str::FromStr>(tag: &str) {
    let text = std::fs::read_to_string(FRESH).unwrap();
    let mut coverage = std::collections::BTreeMap::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        if c[0] != tag || !c[1].starts_with("pc_") {
            continue;
        }
        assert_eq!(c.len(), 10, "{line}");
        let a: Vec<T> = c[2].split(' ').map(|s| s.parse().ok().unwrap()).collect();
        let values: Vec<f64> = [3, 6, 7, 8, 9].map(|i| c[i].parse().unwrap()).to_vec();
        let (o, scale, k, independent, x) = (values[0], values[1], values[2], values[3], values[4]);
        let field = usize::from(["k", "high", "max"].contains(&c[5]));
        let y = pc_fields(c[1], &a).unwrap()[field].to_f64();
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(y.is_finite() && scale.is_finite() && scale > 0.0 && k >= 16.0);
        assert!((y - o).abs() <= bound, "O: {line}: {y:e}");
        assert!((y - independent).abs() <= bound, "S: {line}: {y:e}");
        assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}: {y:e}");
        assert!((x - o).abs() <= 1e-6 * scale);
        if PC_NAMES[..3].contains(&c[1]) {
            assert!((0.0..=1.0).contains(&y));
        }
        *coverage.entry((c[1], c[5])).or_insert(0_usize) += 1;
    }
    assert_eq!(coverage.len(), 14, "all nine APIs and every field");
    assert!(coverage.values().all(|&n| n == 6));
}

/// Given Pc boundaries, when both precisions run, then errors, thresholds and unclipped outputs are observed.
#[test]
fn d3_pc_errors_thresholds_both_types() {
    pc_edges::<f32>();
    pc_edges::<f64>();
}

fn pc_edges<T: Float>() {
    let base = [
        T::ONE,
        T::HALF,
        T::from(4),
        T::HALF,
        T::TWO,
        T::HALF,
        T::ONE,
    ];
    for name in PC_NAMES {
        for (i, field) in ["xm", "zm", "sxx", "sxz", "szz", "r"]
            .into_iter()
            .enumerate()
        {
            for bad in [T::NAN, T::MAX * T::TWO, -(T::MAX * T::TWO)] {
                let mut a = base;
                a[i] = bad;
                invalid(name, &a, field);
            }
        }
        for bad in [T::ZERO, -T::ZERO, -T::ONE] {
            let mut a = base;
            a[5] = bad;
            invalid(name, &a, "r");
        }
        let mut a = base;
        a[0] = T::NAN;
        a[5] = T::ZERO;
        invalid(name, &a, "xm");
        a = base;
        a[3] = T::from(3);
        invalid(name, &a, "sxz");
    }
    for (name, field) in [(PC_NAMES[4], "k"), (PC_NAMES[5], "threshold")] {
        for bad in [T::ZERO, -T::ONE, T::NAN, T::MAX * T::TWO] {
            let mut a = base;
            a[6] = bad;
            invalid(name, &a, field);
        }
    }
    for name in &PC_NAMES[3..] {
        let mut a = [T::ONE, T::ZERO, T::ONE, T::ZERO, T::ONE, T::MAX, T::ONE];
        assert!(
            matches!(pc_fields(name, &a), Err(Error::NoValue { .. })),
            "{name}"
        );
        if *name != PC_NAMES[5] {
            a[5] = T::from(10);
            assert!(pc_fields(name, &a).unwrap()[0] > T::ONE, "{name}");
        }
    }
    let mut a = base;
    a[0] = T::ZERO;
    a[1] = -T::ZERO;
    for name in [PC_NAMES[3], PC_NAMES[5], PC_NAMES[7], PC_NAMES[8]] {
        assert!(matches!(pc_fields(name, &a), Err(Error::NoValue { .. })));
    }
    let [lo, hi] = pc_orientation_bounds(pc_encounter(&a), T::ONE).unwrap();
    assert_eq!(lo.to_f64().to_bits(), hi.to_f64().to_bits());
    let e = pc_encounter(&base);
    let max = pc_max_small_radius(e, T::HALF).unwrap();
    let [lo, hi] = pc_dilution_scales(e, T::HALF, max.pc).unwrap();
    assert_eq!(lo.to_f64().to_bits(), max.k.to_f64().to_bits());
    assert_eq!(hi.to_f64().to_bits(), max.k.to_f64().to_bits());
    assert!(matches!(
        pc_dilution_scales(e, T::HALF, max.pc * T::TWO),
        Err(Error::NoValue { .. })
    ));
    let threshold = max.pc / T::from(4);
    let [lo, hi] = pc_dilution_scales(e, T::HALF, threshold).unwrap();
    assert!(lo < max.k && max.k < hi);
    for k in [lo, hi] {
        close(
            pc_small_radius_scaled(e, T::HALF, k).unwrap(),
            threshold,
            64,
        );
    }
}

fn invalid<T: Float>(name: &str, a: &[T], field: &str) {
    assert!(
        matches!(pc_fields(name,a),Err(Error::InvalidInput { name:n,.. }) if n == field),
        "{name}: {field}"
    );
}

/// Given fresh shape cases and F4, when both types run, then the ratio and attainment hold in each domain.
#[test]
fn d4_orientation_scale_major_axis_ratio() {
    pc_properties::<f32>("f32");
    pc_properties::<f64>("f64");
}

fn pc_properties<T: Float + core::str::FromStr>(tag: &str) {
    let text = std::fs::read_to_string(FRESH).unwrap();
    for line in text
        .lines()
        .filter(|l| l.starts_with(tag) && l.contains("\tpc_max_orientation_scale\t"))
    {
        let c: Vec<_> = line.split('\t').collect();
        if c[5] != "pc" {
            continue;
        }
        let a: Vec<T> = c[2].split(' ').map(|s| s.parse().ok().unwrap()).collect();
        let e = pc_encounter(&a);
        let axes = principal_2d(e.sxx, e.sxz, e.szz).unwrap();
        let rho = e.xm.hypot(e.zm);
        let both = pc_max_orientation_scale(e, a[5]).unwrap();
        let major = pc_max_major_axis(e, a[5]).unwrap();
        close(
            both.pc / major.pc,
            T::TWO * axes.var_major.sqrt() / (rho * T::E.sqrt()),
            64,
        );
        let aligned = Encounter {
            xm: rho,
            zm: T::ZERO,
            sxx: axes.var_major,
            sxz: T::ZERO,
            szz: axes.var_minor,
        };
        close(
            pc_small_radius(
                Encounter {
                    sxx: rho * rho,
                    ..aligned
                },
                a[5],
            )
            .unwrap(),
            major.pc,
            64,
        );
        close(
            pc_small_radius_scaled(aligned, a[5], both.k).unwrap(),
            both.pc,
            64,
        );
    }
    let a = pc_encounter(&[T::TWO, T::ZERO, T::from(4), T::ZERO, T::ONE]);
    let b = Encounter {
        xm: T::TWO.sqrt(),
        sxx: T::TWO,
        szz: T::TWO,
        ..a
    };
    close(
        pc_chan(a, T::HALF).unwrap(),
        pc_chan(b, T::HALF).unwrap(),
        128,
    );
    close(
        pc_chan(a, T::HALF).unwrap(),
        pc_foster(b, T::HALF).unwrap(),
        256,
    );
    let max = pc_max_small_radius(a, T::HALF).unwrap();
    close(max.pc * T::TWO, T::HALF * T::HALF / T::E, 64);
    for k in [max.k / T::TWO, max.k, max.k * T::TWO] {
        assert!(
            pc_small_radius_scaled(a, T::HALF, k).unwrap()
                <= max.pc * (T::ONE + T::from(64) * T::EPSILON)
        );
    }
}

/// Given a bounded public Chan case, when its Poisson limit is reached, then NoConvergence is observed.
#[test]
fn d3_pc_chan_public_convergence_limit() {
    for result in [
        pc_chan(pc_encounter(&[1500.0_f64, 0.0, 1.0, 0.0, 1.0]), 0.1),
        pc_chan(pc_encounter(&[1500.0_f32, 0.0, 1.0, 0.0, 1.0]), 0.1).map(f64::from),
    ] {
        assert!(matches!(
            result,
            Err(Error::NoConvergence {
                reason: "the Chan Poisson mixture"
            })
        ));
    }
}

/// Given a bounded Foster sweep, when extreme geometries run, then four public quadrature limits are observed.
#[test]
fn d3_pc_foster_bounded_convergence_search() {
    let mut limits = 0;
    for variance in [1e-12_f64, 1e-6, 1.0, 1e6] {
        for radius in [1e-4_f64, 1.0, 1e4] {
            match pc_foster(pc_encounter(&[0.37, -0.013, 1.0, 0.0, variance]), radius) {
                Ok(p) => assert!((0.0..=1.0).contains(&p)),
                Err(Error::NoConvergence {
                    reason: "Foster composite quadrature",
                }) => limits += 1,
                other => panic!("unexpected {other:?}"),
            }
        }
    }
    assert_eq!(limits, 4);
}
