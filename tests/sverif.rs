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
    let encounter = ricemath_conjunction::Encounter {
        xm: 4.0_f64,
        zm: 0.0,
        sxx: 1.0,
        sxz: 0.0,
        szz: 1.0,
    };
    let both = ricemath_conjunction::alfano::pc_max_orientation_scale(encounter, 0.1).unwrap();
    let major = ricemath_conjunction::alfano::pc_max_major_axis(encounter, 0.1).unwrap();
    assert!(both.pc >= major.pc, "both={both:?}, major={major:?}");
}

/// Given nine Pc APIs, when fresh typed O/S/X rows replay, then each result field meets its bound.
#[test]
fn d2_pc_fresh_points_both_types() {
    let text = std::fs::read_to_string(FRESH).unwrap();
    let count = text.lines().filter(|line| line.contains("\tpc_")).count();
    assert!(
        count >= 100,
        "fresh Pc oracle rows must be generated: {count}"
    );
    pc_replay::<f64>(&text, "f64", f64::EPSILON);
    pc_replay::<f32>(&text, "f32", f64::from(f32::EPSILON));
    for tag in ["f64", "f32"] {
        let names: std::collections::BTreeSet<_> = text
            .lines()
            .map(|line| line.split('\t').collect::<Vec<_>>())
            .filter(|c| c[0] == tag && c[1].starts_with("pc_"))
            .map(|c| c[1])
            .collect();
        assert_eq!(names.len(), 9, "{tag}: {names:?}");
    }
}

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

fn pc_encounter<T: Float>(a: &[T]) -> ricemath_conjunction::Encounter<T> {
    ricemath_conjunction::Encounter {
        xm: a[0],
        zm: a[1],
        sxx: a[2],
        sxz: a[3],
        szz: a[4],
    }
}

fn pc_fields<T: Float>(name: &str, a: &[T]) -> Result<Vec<(&'static str, T)>, Error> {
    use ricemath_conjunction::alfano::{
        pc_dilution_scales, pc_max_major_axis, pc_max_orientation_scale, pc_max_small_radius,
        pc_orientation_bounds, pc_small_radius_scaled,
    };
    let e = pc_encounter(a);
    let r = a[5];
    let maximum = match name {
        "pc_foster" => return Ok(vec![("-", ricemath_conjunction::pc_foster(e, r)?)]),
        "pc_chan" => return Ok(vec![("-", ricemath_conjunction::pc_chan(e, r)?)]),
        "pc_equal_area_square" => {
            return Ok(vec![(
                "-",
                ricemath_conjunction::pc_equal_area_square(e, r)?,
            )]);
        }
        "pc_small_radius_scaled" => return Ok(vec![("-", pc_small_radius_scaled(e, r, a[6])?)]),
        "pc_dilution_scales" => {
            let [lo, hi] = pc_dilution_scales(e, r, a[6])?;
            return Ok(vec![("low", lo), ("high", hi)]);
        }
        "pc_orientation_bounds" => {
            let [lo, hi] = pc_orientation_bounds(e, r)?;
            return Ok(vec![("min", lo), ("max", hi)]);
        }
        "pc_max_small_radius" => pc_max_small_radius(e, r)?,
        "pc_max_major_axis" => pc_max_major_axis(e, r)?,
        "pc_max_orientation_scale" => pc_max_orientation_scale(e, r)?,
        _ => panic!("unknown Pc function {name}"),
    };
    Ok(vec![("pc", maximum.pc), ("k", maximum.k)])
}

fn pc_replay<T: Float + core::str::FromStr>(text: &str, tag: &str, eps: f64) {
    let mut coverage = std::collections::BTreeMap::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        if c[0] != tag || !c[1].starts_with("pc_") {
            continue;
        }
        assert_eq!(c.len(), 10, "Pc row schema: {line}");
        let a: Vec<T> = c[2].split(' ').map(|s| s.parse().ok().unwrap()).collect();
        let o: f64 = c[3].parse().unwrap();
        let field = c[5];
        let scale: f64 = c[6].parse().unwrap();
        let k: f64 = c[7].parse().unwrap();
        let independent: f64 = c[8].parse().unwrap();
        let x: f64 = c[9].parse().unwrap();
        let fields = pc_fields(c[1], &a).unwrap_or_else(|e| panic!("{line}: {e:?}"));
        let y = fields
            .iter()
            .find(|(name, _)| *name == field)
            .unwrap()
            .1
            .to_f64();
        if c[1] == "pc_max_orientation_scale" && field == "pc" {
            let e = pc_encounter(&a);
            let major = ricemath_conjunction::alfano::pc_max_major_axis(e, a[5]).unwrap();
            let axes = ricemath_conjunction::principal_2d(e.sxx, e.sxz, e.szz).unwrap();
            let ratio = T::TWO * axes.var_major.sqrt() / (e.xm.hypot(e.zm) * T::E.sqrt());
            let observed = y / major.pc.to_f64();
            assert!(
                (observed - ratio.to_f64()).abs() <= 64.0 * eps * ratio.to_f64(),
                "fresh shape ratio: {line}"
            );
        }
        let bound = k * eps * scale;
        assert!(
            y.is_finite() && scale.is_finite() && k >= 16.0 && scale > 0.0,
            "{line}"
        );
        assert!(
            (y - o).abs() <= bound,
            "{line}: got {y:e}, error/bound={}",
            (y - o).abs() / bound
        );
        assert!((y - independent).abs() <= bound, "S: {line}: {y:e}");
        assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}: {y:e}");
        assert!((x - o).abs() <= 1e-6 * scale, "coarse X: {line}");
        if ["pc_foster", "pc_chan", "pc_equal_area_square"].contains(&c[1]) {
            assert!((0.0..=1.0).contains(&y));
        }
        *coverage.entry((c[1], field)).or_insert(0_usize) += 1;
    }
    assert_eq!(
        coverage.len(),
        14,
        "all nine APIs and every result field: {coverage:?}"
    );
    assert!(coverage.values().all(|&n| n >= 6));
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
        // Given malformed arguments, when each API runs, then it names the first invalid field.
        for (i, field) in [
            (0, "xm"),
            (1, "zm"),
            (2, "sxx"),
            (3, "sxz"),
            (4, "szz"),
            (5, "r"),
        ] {
            for bad in [T::NAN, (T::MAX * T::TWO), -(T::MAX * T::TWO)] {
                let mut a = base;
                a[i] = bad;
                assert!(
                    matches!(pc_fields(name, &a), Err(Error::InvalidInput { name: n, .. }) if n == field),
                    "{name}: {field}"
                );
            }
        }
        for bad in [T::ZERO, -T::ZERO, -T::ONE] {
            let mut a = base;
            a[5] = bad;
            assert!(matches!(
                pc_fields(name, &a),
                Err(Error::InvalidInput { name: "r", .. })
            ));
        }
        let mut a = base;
        a[0] = T::NAN;
        a[5] = T::ZERO;
        assert!(matches!(
            pc_fields(name, &a),
            Err(Error::InvalidInput { name: "xm", .. })
        ));
        a = base;
        a[3] = T::from(3);
        assert!(matches!(
            pc_fields(name, &a),
            Err(Error::InvalidInput { name: "sxz", .. })
        ));
    }
    pc_peak_edges::<T>(&base);
}

fn pc_peak_edges<T: Float>(base: &[T]) {
    use ricemath_conjunction::alfano::{
        pc_dilution_scales, pc_max_small_radius, pc_small_radius_scaled,
    };
    let e = pc_encounter(base);
    for bad in [T::ZERO, -T::ONE, T::NAN, (T::MAX * T::TWO)] {
        assert!(matches!(
            pc_small_radius_scaled(e, T::ONE, bad),
            Err(Error::InvalidInput { name: "k", .. })
        ));
        assert!(matches!(
            pc_dilution_scales(e, T::ONE, bad),
            Err(Error::InvalidInput {
                name: "threshold",
                ..
            })
        ));
    }
    let centre = ricemath_conjunction::Encounter {
        xm: T::ZERO,
        zm: -T::ZERO,
        ..e
    };
    for name in [
        "pc_max_small_radius",
        "pc_max_major_axis",
        "pc_max_orientation_scale",
        "pc_dilution_scales",
    ] {
        let a = [T::ZERO, -T::ZERO, e.sxx, e.sxz, e.szz, T::ONE, T::ONE];
        assert!(matches!(pc_fields(name, &a), Err(Error::NoValue { .. })));
    }
    let [lo, hi] = ricemath_conjunction::alfano::pc_orientation_bounds(centre, T::ONE).unwrap();
    assert_eq!(lo.to_f64().to_bits(), hi.to_f64().to_bits());
    // Given the computed peak, then equality gives exactly coincident endpoints.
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
        let p = pc_small_radius_scaled(e, T::HALF, k).unwrap();
        assert!((p - threshold).abs() <= T::from(64) * T::EPSILON * threshold);
    }
    for k in [max.k / T::TWO, max.k, max.k * T::TWO] {
        assert!(
            pc_small_radius_scaled(e, T::HALF, k).unwrap()
                <= max.pc * (T::ONE + T::from(64) * T::EPSILON)
        );
    }
}

/// Given Pc domain boundaries, when both precisions run, then errors and peak thresholds are observed.
#[test]
fn d3_pc_errors_thresholds_both_types() {
    use ricemath_conjunction::alfano::{pc_dilution_scales, pc_max_small_radius};
    pc_edges::<f32>();
    pc_edges::<f64>();
    let e = pc_encounter(&[1.37_f64, -0.43, 3.7, 0.23, 1.9]);
    let max = pc_max_small_radius(e, 0.17).unwrap();
    let below = f64::from_bits(max.pc.to_bits() - 1);
    let above = f64::from_bits(max.pc.to_bits() + 1);
    let [lo, hi] = pc_dilution_scales(e, 0.17, below).unwrap();
    assert!(lo <= max.k && max.k <= hi && lo < hi);
    assert!(matches!(
        pc_dilution_scales(e, 0.17, above),
        Err(Error::NoValue { .. })
    ));
    let e32 = pc_encounter(&[1.37_f32, -0.43, 3.7, 0.23, 1.9]);
    let max32 = pc_max_small_radius(e32, 0.17).unwrap();
    let [lo, hi] = pc_dilution_scales(e32, 0.17, f32::from_bits(max32.pc.to_bits() - 1)).unwrap();
    assert!(lo < max32.k && max32.k < hi);
    assert!(matches!(
        pc_dilution_scales(e32, 0.17, f32::from_bits(max32.pc.to_bits() + 1)),
        Err(Error::NoValue { .. })
    ));
}

/// Given fresh shape cases and F4, when both precisions run, then the ratio follows the formulas.
#[test]
fn d4_orientation_scale_major_axis_ratio() {
    shape_properties::<f32>();
    shape_properties::<f64>();
}

fn shape_properties<T: Float>() {
    use ricemath_conjunction::alfano::{
        pc_max_major_axis, pc_max_orientation_scale, pc_orientation_bounds, pc_small_radius_scaled,
    };
    for rho in [T::HALF, T::TWO, T::from(4), T::from(7)] {
        for major_var in [T::ONE, T::from(4), T::from(9)] {
            let e = ricemath_conjunction::Encounter {
                xm: rho,
                zm: T::ZERO,
                sxx: major_var,
                sxz: T::ZERO,
                szz: T::ONE,
            };
            let both = pc_max_orientation_scale(e, T::HALF).unwrap();
            let major = pc_max_major_axis(e, T::HALF).unwrap();
            let ratio = T::TWO * major_var.sqrt() / (rho * T::E.sqrt());
            let observed = both.pc / major.pc;
            assert!((observed - ratio).abs() <= T::from(64) * T::EPSILON * ratio);
            // Each maximum is attained in its own covariance family.
            let aligned = ricemath_conjunction::Encounter {
                sxx: rho * rho,
                ..e
            };
            let p = ricemath_conjunction::pc_small_radius(aligned, T::HALF).unwrap();
            assert!((p - major.pc).abs() <= T::from(64) * T::EPSILON * major.pc);
            let p = pc_small_radius_scaled(e, T::HALF, both.k).unwrap();
            assert!((p - both.pc).abs() <= T::from(64) * T::EPSILON * both.pc);
            let [lo, hi] = pc_orientation_bounds(e, T::HALF).unwrap();
            let p = ricemath_conjunction::pc_small_radius(e, T::HALF).unwrap();
            assert!(lo <= p * (T::ONE + T::from(64) * T::EPSILON));
            assert!(p <= hi * (T::ONE + T::from(64) * T::EPSILON));
        }
    }
    // Large radius demonstrates that density-times-area and its maxima are deliberately unclipped.
    let a = [
        T::ONE,
        T::ZERO,
        T::ONE,
        T::ZERO,
        T::ONE,
        T::from(10),
        T::ONE,
    ];
    assert!(ricemath_conjunction::pc_small_radius(pc_encounter(&a), a[5]).unwrap() > T::ONE);
    for name in [
        "pc_max_small_radius",
        "pc_small_radius_scaled",
        "pc_orientation_bounds",
        "pc_max_major_axis",
        "pc_max_orientation_scale",
    ] {
        assert!(pc_fields(name, &a).unwrap()[0].1 > T::ONE, "{name}");
    }
}

/// Given a bounded public Chan case, when its Poisson limit is reached, then `NoConvergence` is returned.
#[test]
fn d3_pc_chan_public_convergence_limit() {
    for result in [
        ricemath_conjunction::pc_chan(pc_encounter(&[1500.0_f64, 0.0, 1.0, 0.0, 1.0]), 0.1),
        ricemath_conjunction::pc_chan(pc_encounter(&[1500.0_f32, 0.0, 1.0, 0.0, 1.0]), 0.1)
            .map(f64::from),
    ] {
        assert!(
            matches!(
                result,
                Err(Error::NoConvergence {
                    reason: "the Chan Poisson mixture"
                })
            ),
            "{result:?}"
        );
    }
}

/// Given equal determinant and Mahalanobis distance, then Chan agrees in its isotropic model.
#[test]
fn d4_pc_chan_model_and_maximum_invariants() {
    pc_model_properties::<f32>();
    pc_model_properties::<f64>();
}

fn pc_model_properties<T: Float>() {
    use ricemath_conjunction::{pc_chan, pc_foster, pc_max_small_radius, pc_small_radius};
    let a = ricemath_conjunction::Encounter {
        xm: T::TWO,
        zm: T::ZERO,
        sxx: T::from(4),
        sxz: T::ZERO,
        szz: T::ONE,
    };
    let b = ricemath_conjunction::Encounter {
        xm: T::TWO.sqrt(),
        zm: T::ZERO,
        sxx: T::TWO,
        sxz: T::ZERO,
        szz: T::TWO,
    };
    let r = T::HALF;
    let chan = pc_chan(a, r).unwrap();
    let other = pc_chan(b, r).unwrap();
    assert!((chan - other).abs() <= T::from(128) * T::EPSILON * chan);
    let isotropic_disk = pc_foster(b, r).unwrap();
    assert!((chan - isotropic_disk).abs() <= T::from(256) * T::EPSILON * chan);
    let mirror = ricemath_conjunction::Encounter {
        xm: -a.xm,
        zm: -a.zm,
        ..a
    };
    let small = pc_small_radius(a, r).unwrap();
    assert_eq!(
        small.to_f64().to_bits(),
        pc_small_radius(mirror, r).unwrap().to_f64().to_bits()
    );
    let maximum = pc_max_small_radius(a, r).unwrap();
    let distance_sq = T::ONE;
    let sqrt_det = T::TWO;
    let invariant = maximum.pc * sqrt_det * distance_sq;
    assert!((invariant - r * r / T::E).abs() <= T::from(64) * T::EPSILON * invariant);
    for scale in [T::HALF, T::TWO, T::from(4)] {
        let scaled = ricemath_conjunction::Encounter {
            sxx: a.sxx * scale * scale,
            szz: a.szz * scale * scale,
            ..a
        };
        let m = pc_max_small_radius(scaled, r).unwrap();
        assert!((m.pc - maximum.pc).abs() <= T::from(64) * T::EPSILON * maximum.pc);
        assert!((m.k * scale - maximum.k).abs() <= T::from(64) * T::EPSILON * maximum.k);
    }
    // A tiny disk approaches density times area; a large disk approaches probability one.
    let tiny_r = T::ONE / T::from(10000);
    let small = pc_small_radius(a, tiny_r).unwrap();
    let disk = pc_foster(a, tiny_r).unwrap();
    assert!((disk - small).abs() <= (tiny_r * tiny_r + T::from(256) * T::EPSILON) * small);
    for name in ["pc_foster", "pc_chan", "pc_equal_area_square"] {
        let c = [a.xm, a.zm, a.sxx, a.sxz, a.szz, T::from(100)];
        let p = pc_fields(name, &c).unwrap()[0].1;
        assert!((p - T::ONE).abs() <= T::from(256) * T::EPSILON, "{name}");
    }
}

/// Given a bounded extreme-geometry search, then Foster successes/errors are classified explicitly.
#[test]
fn d3_pc_foster_bounded_convergence_search() {
    let mut successes = 0;
    let mut limits = 0;
    for variance in [1e-12_f64, 1e-6, 1.0, 1e6] {
        for radius in [1e-4_f64, 1.0, 1e4] {
            let e = pc_encounter(&[0.37, -0.013, 1.0, 0.0, variance]);
            match ricemath_conjunction::pc_foster(e, radius) {
                Ok(p) => {
                    assert!((0.0..=1.0).contains(&p));
                    successes += 1;
                }
                Err(Error::NoConvergence { reason }) => {
                    println!("Foster limit: variance={variance:e} radius={radius:e} {reason}");
                    limits += 1;
                }
                Err(error) => panic!("unexpected {error:?}: {variance:e} {radius:e}"),
            }
        }
    }
    assert_eq!(successes + limits, 12);
    assert_eq!(limits, 4, "public Foster composite-quadrature witnesses");
    println!("bounded Foster search: {successes} successes, {limits} public limits");
}

/// Given finite inputs with overflowing outputs, then the small-radius APIs return `NoValue`.
#[test]
fn d3_pc_unrepresentable_outputs() {
    for name in [
        "pc_max_small_radius",
        "pc_small_radius_scaled",
        "pc_orientation_bounds",
        "pc_max_major_axis",
        "pc_max_orientation_scale",
    ] {
        let a = [1.0_f64, 0.0, 1.0, 0.0, 1.0, f64::MAX, 1.0];
        assert!(
            matches!(pc_fields(name, &a), Err(Error::NoValue { .. })),
            "{name}"
        );
        let a = [1.0_f32, 0.0, 1.0, 0.0, 1.0, f32::MAX, 1.0];
        assert!(
            matches!(pc_fields(name, &a), Err(Error::NoValue { .. })),
            "{name}"
        );
    }
}
