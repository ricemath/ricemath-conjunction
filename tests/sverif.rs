//! SVERIF-2 checks: fresh oracle points, signatures, error variants and properties.
use ricemath_conjunction::normal::{
    normal_centred, normal_interval, normal_quantile, normal_upper_quantile, normal_upper_tail,
};
use ricemath_conjunction::{
    Encounter, Error, Float, State, apsis_gap, closest_approach, encounter_duration,
    encounter_frame, mahalanobis_2d, principal_2d,
};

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

/// The six former F3 rows are assertions, never exclusions.
const F3_ARGS: [&str; 3] = ["0.4999999", "0.5000001", "0.999999997"];

fn fixture_tuples(tag: &str) -> std::collections::HashSet<(String, Vec<u64>)> {
    let mut tuples = std::collections::HashSet::new();
    for folder in ["tests/fixtures", "tests/data"] {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "tsv")
                || path.file_stem().unwrap().to_str().unwrap().contains("_f32") != (tag == "f32")
            {
                continue;
            }
            for line in std::fs::read_to_string(path).unwrap().lines() {
                if line.starts_with('#') || line.starts_with("function") {
                    continue;
                }
                let c: Vec<_> = line.split('\t').collect();
                if !c[0].starts_with("normal_") {
                    continue;
                }
                let bits = c[2]
                    .split_whitespace()
                    .map(|v| {
                        if tag == "f32" {
                            u64::from(v.parse::<f32>().unwrap().to_bits())
                        } else {
                            v.parse::<f64>().unwrap().to_bits()
                        }
                    })
                    .collect();
                tuples.insert((c[0].to_owned(), bits));
            }
        }
    }
    tuples
}

fn check_row<T: Float + core::str::FromStr>(c: &[&str], eps: f64) -> (f64, f64) {
    let line = c.join("\t");
    let args: Vec<T> = c[2]
        .split_whitespace()
        .map(|s| s.parse().ok().unwrap())
        .collect();
    let number = |i: usize| c[i].parse::<f64>().unwrap();
    let (o, residual, scale, k, secondary, x) = (
        number(3),
        number(4),
        number(5),
        number(6),
        number(7),
        number(8),
    );
    let expected_k = if c[1].contains("quantile") {
        64.0
    } else {
        32.0
    };
    assert_eq!(k, expected_k);
    assert!(scale.is_finite() && scale >= o.abs());
    let bound = k * eps * scale;
    let y = eval(c[1], &args).unwrap().to_f64();
    let error = ((y - o) - residual).abs();
    assert!(
        y.is_finite() && error <= bound,
        "{line}: y={y:e}, error={error:e}, bound={bound:e}"
    );
    assert!(number(9) <= 1e-50 * scale, "S disagrees: {line}");
    assert!((secondary - o).abs() <= f64::EPSILON * scale);
    assert!(number(10) <= 1e-6 * scale, "X disagrees: {line}");
    assert!((y - x).abs() <= bound + number(10));
    (error, bound)
}

fn replay<T: Float + core::str::FromStr>(tag: &str, eps: f64, f3_only: bool) -> usize {
    let text = std::fs::read_to_string(FRESH).unwrap();
    let fixtures = fixture_tuples(tag);
    let mut emitted = std::collections::HashSet::new();
    let mut summary = std::collections::BTreeMap::<String, (usize, f64, f64)>::new();
    let mut n = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("type"))
    {
        let c: Vec<_> = line.split('\t').collect();
        if c[0] != tag || !c[1].starts_with("normal_") {
            continue;
        }
        assert_eq!(c.len(), 14);
        if f3_only && !(c[1].contains("quantile") && F3_ARGS.contains(&c[2])) {
            continue;
        }
        let bits: Vec<u64> = c[2]
            .split_whitespace()
            .map(|v| {
                if tag == "f32" {
                    u64::from(v.parse::<f32>().unwrap().to_bits())
                } else {
                    v.parse::<f64>().unwrap().to_bits()
                }
            })
            .collect();
        let key = (c[1].to_owned(), bits);
        assert!(!fixtures.contains(&key), "fixture tuple reused: {line}");
        assert!(emitted.insert(key), "duplicate tuple: {line}");
        assert_eq!(c[11], "true");
        let encoded = c[2]
            .split_whitespace()
            .map(|v| {
                if tag == "f32" {
                    format!("{:08x}", v.parse::<f32>().unwrap().to_bits())
                } else {
                    format!("{:016x}", v.parse::<f64>().unwrap().to_bits())
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(c[12], encoded);
        let (error, bound) = check_row::<T>(&c, eps);
        let item = summary.entry(c[1].to_owned()).or_default();
        item.0 += 1;
        item.1 = item.1.max(error);
        item.2 = item.2.max(error / bound);
        n += 1;
    }
    for (name, (count, error, ratio)) in &summary {
        println!(
            "{tag} {name}: rows={count}, max_actual_error={error:e}, max_error/bound={ratio:e}"
        );
    }
    if !f3_only {
        assert_eq!(summary.len(), 5);
    }
    n
}

#[test]
fn d2_fresh_points_f64() {
    assert!(replay::<f64>("f64", f64::EPSILON, false) >= 36);
}

#[test]
fn d2_fresh_points_f32() {
    assert!(replay::<f32>("f32", f64::from(f32::EPSILON), false) >= 34);
}

/// F3: exact binary references and unchanged spec bounds disprove the former accuracy diagnosis.
#[test]
fn d2_known_upper_quantile_near_half_f64() {
    assert_eq!(replay::<f64>("f64", f64::EPSILON, true), 6);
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
        // Both APIs' 32 eps condition bounds; phi <= 1/2 bounds derivative terms.
        let scale = a.max(b) + c.abs() + h;
        assert!(
            (a - b).abs() <= 64.0 * f64::EPSILON * scale,
            "{c} {h} {a:e} {b:e}"
        );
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
    let both = ricemath_conjunction::alfano::pc_max_orientation_scale(encounter, 0.1).unwrap();
    let major = ricemath_conjunction::alfano::pc_max_major_axis(encounter, 0.1).unwrap();
    assert!(both.pc >= major.pc, "both={both:?}, major={major:?}");
}

// ---- Geometry and screening (approach, gauss2, encounter, screen) ----

fn st<T: Float>(a: &[T]) -> State<T> {
    State {
        r: [a[0], a[1], a[2]],
        v: [a[3], a[4], a[5]],
    }
}

/// The result fields of one geometry function, in the order of the oracle row.
fn geo_eval<T: Float>(name: &str, a: &[T]) -> Result<Vec<f64>, Error> {
    Ok(match name {
        "closest_approach" => {
            let r = closest_approach(st(&a[..6]), st(&a[6..]))?;
            vec![r.t.to_f64(), r.miss.to_f64(), r.speed.to_f64()]
        }
        "encounter_frame" => {
            let f = encounter_frame(st(&a[..6]), st(&a[6..]))?;
            [f.x, f.y, f.z]
                .iter()
                .flatten()
                .map(|v| v.to_f64())
                .collect()
        }
        "principal_2d" => {
            let p = principal_2d(a[0], a[1], a[2])?;
            vec![p.var_major.to_f64(), p.var_minor.to_f64(), p.angle.to_f64()]
        }
        "mahalanobis_2d" => {
            let e = Encounter {
                xm: a[0],
                zm: a[1],
                sxx: a[2],
                sxz: a[3],
                szz: a[4],
            };
            vec![mahalanobis_2d(e)?.to_f64()]
        }
        "apsis_gap" => vec![apsis_gap(a[0], a[1], a[2], a[3])?.to_f64()],
        "encounter_duration" => vec![encounter_duration(a[0], a[1], a[2])?.to_f64()],
        _ => panic!("unknown function {name}"),
    })
}

fn geo_replay<T: Float + core::str::FromStr>(tag: &str, eps: f64) -> (usize, Vec<String>) {
    let text = std::fs::read_to_string(FRESH).unwrap();
    let (mut n, mut bad) = (0, Vec::new());
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("type"))
    {
        let c: Vec<_> = line.split('\t').collect();
        if c[0] != tag || c[1].starts_with("normal_") {
            continue;
        }
        let args: Vec<T> = c[2].split(' ').map(|s| s.parse().ok().unwrap()).collect();
        let o: Vec<f64> = c[3].split(' ').map(|s| s.parse().unwrap()).collect();
        let y = geo_eval(c[1], &args).unwrap();
        assert_eq!(y.len(), o.len(), "{line}");
        for (g, w) in y.iter().zip(&o) {
            if (g - w).abs() > 256.0 * eps * w.abs().max(1.0) {
                bad.push(format!("{line}: got {g:e}"));
            }
        }
        n += 1;
    }
    (n, bad)
}

#[test]
#[ignore = "open: rows need tools/sverif/fresh_points.py run with mpmath (absent on this box)"]
fn d2_geometry_fresh_points_f64() {
    let (n, bad) = geo_replay::<f64>("f64", f64::EPSILON);
    assert!(n > 0 && bad.is_empty(), "{n} rows, failures: {bad:?}");
}

#[test]
#[ignore = "open: rows need tools/sverif/fresh_points.py run with mpmath (absent on this box)"]
fn d2_geometry_fresh_points_f32() {
    let (n, bad) = geo_replay::<f32>("f32", f64::from(f32::EPSILON));
    assert!(n > 0 && bad.is_empty(), "{n} rows, failures: {bad:?}");
}

fn geo_edges<T: Float>() {
    let (z, one) = (T::ZERO, T::ONE);
    let s0 = State {
        r: [z, z, z],
        v: [z, z, z],
    };
    let s1 = State {
        r: [T::TWO, one, z],
        v: [z, z, z],
    };
    assert!(matches!(
        closest_approach(s0, s1),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        encounter_frame(s0, s1),
        Err(Error::NoValue { .. })
    ));
    let bad = State {
        r: [T::NAN, z, z],
        v: [z, z, z],
    };
    assert!(matches!(
        closest_approach(bad, bad),
        Err(Error::InvalidInput { name: "s1", .. })
    ));
    assert!(matches!(
        closest_approach(s0, bad),
        Err(Error::InvalidInput { name: "s2", .. })
    ));
    let mv = State {
        r: [T::TWO, z, z],
        v: [-one, z, z],
    };
    let a = closest_approach(s0, mv).unwrap();
    assert_eq!(
        (a.t.to_f64(), a.miss.to_f64(), a.speed.to_f64()),
        (2.0, 0.0, 1.0)
    );
    let f = encounter_frame(s0, mv).unwrap();
    for u in [f.x, f.y, f.z] {
        let n: f64 = u.iter().map(|c| c.to_f64() * c.to_f64()).sum();
        assert!((n - 1.0).abs() < 8.0 * T::EPSILON.to_f64());
    }
    cov_edges::<T>();
}

fn cov_edges<T: Float>() {
    let (z, one) = (T::ZERO, T::ONE);
    assert!(principal_2d(one, one, one).is_ok());
    assert!(matches!(
        principal_2d(one, T::TWO, one),
        Err(Error::InvalidInput { name: "sxy", .. })
    ));
    assert!(matches!(
        principal_2d(-one, z, one),
        Err(Error::InvalidInput { name: "sxx", .. })
    ));
    assert!(matches!(
        principal_2d(one, z, -one),
        Err(Error::InvalidInput { name: "syy", .. })
    ));
    let p = principal_2d(z, z, z).unwrap();
    assert_eq!(
        (p.var_major.to_f64(), p.var_minor.to_f64(), p.angle.to_f64()),
        (0.0, 0.0, 0.0)
    );
    let sing = Encounter {
        xm: one,
        zm: one,
        sxx: one,
        sxz: one,
        szz: one,
    };
    assert!(matches!(
        mahalanobis_2d(sing),
        Err(Error::InvalidInput { name: "sxz", .. })
    ));
    let zero_miss = Encounter {
        xm: z,
        zm: z,
        sxx: one,
        sxz: z,
        szz: one,
    };
    assert_eq!(mahalanobis_2d(zero_miss).unwrap().to_f64(), 0.0);
    let nan = Encounter {
        xm: T::NAN,
        ..zero_miss
    };
    assert!(matches!(
        mahalanobis_2d(nan),
        Err(Error::InvalidInput { name: "xm", .. })
    ));
    screen_edges::<T>();
}

fn screen_edges<T: Float>() {
    let (z, one) = (T::ZERO, T::ONE);
    assert_eq!(encounter_duration(one, one, one).unwrap().to_f64(), 0.0);
    assert_eq!(encounter_duration(T::TWO, one, one).unwrap().to_f64(), 0.0);
    assert_eq!(encounter_duration(z, one, one).unwrap().to_f64(), 2.0);
    assert!(matches!(
        encounter_duration(-one, one, one),
        Err(Error::InvalidInput { name: "miss", .. })
    ));
    assert!(matches!(
        encounter_duration(z, z, one),
        Err(Error::InvalidInput { name: "speed", .. })
    ));
    assert!(matches!(
        encounter_duration(z, one, z),
        Err(E
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 3742 bytes)

fn parse<T: core::str::FromStr>(s: &str) -> T {
    s.parse().ok().unwrap()
}

fn named_error<T: Float>(value: Result<T, Error>, expected: &str) {
    match value {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, expected),
        other => panic!("expected InvalidInput {expected}, got {other:?}"),
    }
}

fn invalid_inputs<T: Float + core::str::FromStr>() {
    let inf = parse::<T>("inf");
    let neg_inf = -inf;
    let neg_zero = -T::ZERO;
    for bad in [
        T::NAN,
        neg_inf,
        inf,
        -T::ONE,
        neg_zero,
        T::ZERO,
        T::ONE,
        T::TWO,
    ] {
        named_error(normal_upper_quantile(bad), "q");
        named_error(normal_quantile(bad), "p");
    }
    named_error(normal_upper_tail(T::NAN), "x");
    for c in [T::NAN, inf, neg_inf] {
        named_error(normal_centred(c, -T::ONE), "centre");
    }
    for h in [T::NAN, inf, neg_inf, -T::ONE] {
        named_error(normal_centred(T::ZERO, h), "half");
    }
}

/// Given all ordered/unordered endpoints, check errors before limits, in argument order.
fn endpoints<T: Float + core::str::FromStr>() {
    let inf = parse::<T>("inf");
    let neg_inf = -inf;
    let neg_zero = -T::ZERO;
    let endpoints = [
        neg_inf,
        -T::MAX,
        -T::ONE,
        neg_zero,
        T::ZERO,
        T::MIN_POSITIVE * T::EPSILON,
        T::MIN_POSITIVE,
        T::ONE,
        T::MAX,
        inf,
        T::NAN,
    ];
    let mut previous_tail = 1.0;
    for lo in endpoints {
        if !lo.is_nan() {
            let tail = normal_upper_tail(lo).unwrap().to_f64();
            assert!(tail <= previous_tail);
            previous_tail = tail;
        }
        for hi in endpoints {
            let result = normal_interval(lo, hi);
            if lo.is_nan() {
                named_error(result, "lo");
            } else if hi.is_nan() || hi < lo {
                named_error(result, "hi");
            } else {
                let y = result.unwrap().to_f64();
                assert!((0.0..=1.0).contains(&y));
                if lo.to_f64().to_bits() == hi.to_f64().to_bits()
                    || (lo.abs() <= T::ZERO && hi.abs() <= T::ZERO)
                {
                    assert_eq!(y.to_bits(), 0);
                }
                if lo < -T::ONE
                    && hi > T::ONE
                    && (!lo.is_finite() || lo <= -T::MAX)
                    && (!hi.is_finite() || hi >= T::MAX)
                {
                    assert_eq!(y.to_bits(), 1.0_f64.to_bits());
                }
            }
        }
    }
    invalid_inputs::<T>();
    for z in [neg_zero, T::ZERO] {
        assert_eq!(
            normal_upper_tail(z).unwrap().to_f64().to_bits(),
            0.5_f64.to_bits()
        );
        assert_eq!(normal_centred(T::MAX, z).unwrap().to_f64().to_bits(), 0);
    }
    assert_eq!(normal_upper_tail(inf).unwrap().to_f64().to_bits(), 0);
    assert_eq!(
        normal_
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 3037 bytes)
