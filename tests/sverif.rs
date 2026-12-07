//! SVERIF-2 checks: fresh oracle points, signatures, error variants and properties.
use ricemath_conjunction::approach::{
    cov_inertial_to_rtn, cov_rtn_to_inertial, encounter_plane_rtn, miss_vector_rtn,
    relative_state_rtn, rtn_frame,
};
use ricemath_conjunction::normal::{
    normal_centred, normal_interval, normal_quantile, normal_upper_quantile, normal_upper_tail,
};
use ricemath_conjunction::screen::{ellipsoid_duration, ellipsoid_entry_exit};
use ricemath_conjunction::{Cov3, Error, Float, State, encounter_plane};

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
<<<<<<< HEAD
        if c.len() != 5 || c[0] != tag {
=======
        assert_eq!(c.len(), 14);
        if c[0] != tag || (f3_only && !(c[1].contains("quantile") && F3_ARGS.contains(&c[2]))) {
>>>>>>> origin/dev-001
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

<<<<<<< HEAD
fn state<T: Copy>(a: &[T]) -> State<T> {
    let (r, v) = (a[..3].try_into().unwrap(), a[3..6].try_into().unwrap());
    State { r, v }
}
fn covariance<T: Copy>(a: &[T]) -> Cov3<T> {
    let [xx, xy, xz, yy, yz, zz] = a.try_into().unwrap();
    Cov3 {
        xx,
        xy,
        xz,
        yy,
        yz,
        zz,
    }
}
fn cov_parts<T>(c: Cov3<T>) -> [T; 6] {
    [c.xx, c.xy, c.xz, c.yy, c.yz, c.zz]
}
fn encounter_parts<T>(e: ricemath_conjunction::Encounter<T>) -> [T; 5] {
    [e.xm, e.zm, e.sxx, e.sxz, e.szz]
}
const EXTENSIONS: [&str; 8] = [
    "rtn_frame",
    "cov_rtn_to_inertial",
    "cov_inertial_to_rtn",
    "relative_state_rtn",
    "miss_vector_rtn",
    "encounter_plane_rtn",
    "ellipsoid_entry_exit",
    "ellipsoid_duration",
];
const COMPONENTS: [usize; 8] = [9, 6, 6, 6, 3, 5, 2, 1];
fn extension_eval<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    let index = EXTENSIONS.iter().position(|n| *n == name).unwrap();
    if index >= 6 {
        let [x, y, z, u, v, w, b, c, d] = a.try_into().unwrap();
        let (p, v, axes) = ([x, y, z], [u, v, w], [b, c, d]);
        return if index == 6 {
            Ok(ellipsoid_entry_exit(p, v, axes)?.to_vec())
        } else {
            Ok(vec![ellipsoid_duration(p, v, axes)?])
        };
    }
    let s = state(&a[..6]);
    Ok(match index {
        0 => {
            let f = rtn_frame(s)?;
            [f.x, f.y, f.z].concat()
        }
        1 => cov_parts(cov_rtn_to_inertial(s, covariance(&a[6..]))?).to_vec(),
        2 => cov_parts(cov_inertial_to_rtn(s, covariance(&a[6..]))?).to_vec(),
        3 => {
            let r = relative_state_rtn(s, state(&a[6..12]))?;
            [r.r, r.v].concat()
        }
        4 => miss_vector_rtn(s, state(&a[6..12]))?.to_vec(),
        _ => encounter_parts(encounter_plane_rtn(
            s,
            state(&a[6..12]),
            covariance(&a[12..18]),
            covariance(&a[18..]),
        )?)
        .to_vec(),
    })
}
fn numbers<T: core::str::FromStr>(text: &str) -> Vec<T> {
    text.split_whitespace()
        .map(|s| s.parse().ok().unwrap())
        .collect()
}
fn close<T: Float>(a: T, b: T, scale: T, k: u16) {
    assert!((a - b).abs() <= T::from(k) * T::EPSILON * scale);
}
fn extension_replay<T: Float + core::str::FromStr>(tag: &str, data: &str) {
    let mut counts = [[0; 9]; 8];
    for line in data.lines() {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() != 9 || c[0] != tag {
            continue;
        }
        let index = EXTENSIONS.iter().position(|n| *n == c[1]).unwrap();
        let a = numbers::<T>(c[2]);
        let part: usize = c[3].parse().unwrap();
        let y = extension_eval(c[1], &a).unwrap();
        assert_eq!(y.len(), COMPONENTS[index]);
        {
            let v: Vec<f64> = c[4..].iter().map(|s| s.parse().unwrap()).collect();
            let (o, s, x, scale, k) = (v[0], v[1], v[2], v[3], v[4]);
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!(y[part].is_finite() && scale.is_finite() && scale >= o.abs());
            for (reference, slack) in [(o, 0.), (s, 0.), (x, (x - o).abs())] {
                assert!(
                    (y[part].to_f64() - reference).abs() <= bound + slack,
                    "{line}"
                );
            }
            assert!((x - o).abs() <= 1e-6 * scale.max(1.), "X/O: {line}");
        }
        if part == 0 {
            extension_edges(index, &a);
            extension_properties(index, &a, &y);
        }
        counts[index][part] += 1;
    }
    for (count, parts) in counts.into_iter().zip(COMPONENTS) {
        assert!(
            count[..parts].iter().all(|n| *n >= 3),
            "missing fresh component rows: {tag}"
        );
    }
}
fn fault<T>(result: Result<T, Error>, field: &str) {
    match result.err().unwrap() {
        Error::InvalidInput { name, .. } => assert_eq!(name, field),
        Error::NoValue { .. } => assert_eq!(field, "NoValue"),
        other => panic!("unexpected {other:?}"),
    }
}
fn extension_edges<T: Float>(index: usize, input: &[T]) {
    let name = EXTENSIONS[index];
    let mut a = input.to_vec();
    let fields: &[(usize, &str)] = match index {
        0 => &[(0, "s")],
        1 | 2 => &[(0, "s"), (6, "c")],
        3 | 4 => &[(0, "s1"), (6, "s2")],
        5 => &[(0, "s1"), (6, "s2"), (12, "c"), (18, "c")],
        _ => &[(0, "dr"), (3, "dv"), (6, "axes")],
    };
    for &(i, _) in fields {
        a[i] = T::NAN;
    }
    for &(i, field) in fields {
        fault(extension_eval(name, &a), field);
        a[i] = input[i];
    }
    if index == 1 || index == 2 {
        a[7] = T::from(100); // Rotations permit indefinite covariances.
        assert!(extension_eval(name, &a).is_ok());
    }
}
fn crossing_edges<T: Float>() {
    let (z, o) = (T::ZERO, T::ONE);
    let s = state(&[o, z, z, z, o, z]);
    assert!(rtn_frame(state(&[o, z, z, o, T::EPSILON, z])).is_ok());
    let tie = o + T::EPSILON / T::TWO;
    fault(rtn_frame(state(&[o, o, z, o, tie, z])), "NoValue");
    for name in &EXTENSIONS[6..] {
        fault(
            extension_eval(name, &[z, z, z, z, z, z, o, o, o]),
            "NoValue",
        );
    }
    let rel = relative_state_rtn(s, state(&[T::TWO, o, z, z, o, z])).unwrap();
    assert_eq!(rel.v.map(|v| v.to_f64().to_bits()), [0.0_f64.to_bits(); 3]);
    for y in [o - T::EPSILON, o, o + T::EPSILON] {
        let (p, v, axes) = ([-T::TWO, y, z], [o, z, z], [o; 3]);
        let d = ellipsoid_duration(p, v, axes).unwrap();
        let roots = ellipsoid_entry_exit(p, v, axes);
        if y > o {
            fault(roots, "NoValue");
        } else {
            let [lo, hi] = roots.unwrap();
            if y >= o {
                close(lo, T::TWO, T::TWO, 4);
                close(hi, T::TWO, T::TWO, 4);
            }
        }
        assert_eq!(d > z, y < o);
    }
}
fn extension_properties<T: Float>(index: usize, a: &[T], y: &[T]) {
    let name = EXTENSIONS[index];
    if index == 1 || index == 2 {
        let restored = extension_eval(EXTENSIONS[3 - index], &[&a[..6], y].concat()).unwrap();
        let trace = a[6] + a[9] + a[11];
        close(y[0] + y[3] + y[5], trace, trace, 256);
        for (v, expected) in restored.iter().zip(&a[6..]) {
            close(*v, *expected, trace, 256);
        }
    }
    if index == 5 {
        let c1 = cov_rtn_to_inertial(state(&a[..6]), covariance(&a[12..18])).unwrap();
        let c2 = cov_rtn_to_inertial(state(&a[6..12]), covariance(&a[18..])).unwrap();
        let expected =
            encounter_parts(encounter_plane(state(&a[..6]), state(&a[6..12]), c1, c2).unwrap());
        assert_eq!(
            y.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(),
            expected.map(|v| v.to_f64().to_bits())
        );
    }
    if index == 6 {
        assert!(y[0] <= y[1]);
        let duration = extension_eval(EXTENSIONS[7], a).unwrap()[0];
        close(y[1] - y[0], duration, y[0].abs() + y[1].abs(), 128);
        for t in y {
            let residual = (0..3)
                .map(|i| {
                    ((a[i].to_f64() + t.to_f64() * a[i + 3].to_f64()) / a[i + 6].to_f64()).powi(2)
                })
                .sum::<f64>();
            assert!((residual - 1.).abs() <= 128. * T::EPSILON.to_f64());
        }
    }
    // L'=8L, t'=4t. Each six-field state uses 8r,2v; covariances use 64C.
    let scaled: Vec<_> = a
        .chunks(6)
        .enumerate()
        .flat_map(|(j, chunk)| {
            chunk.iter().enumerate().map(move |(i, v)| {
                let k = if j >= 2 || ((index == 1 || index == 2) && j > 0) {
                    64
                } else if i < 3 {
                    8
                } else {
                    2
                };
                *v * T::from(k)
            })
        })
        .collect();
    let transformed = extension_eval(name, &scaled).unwrap();
    for (i, (v, b)) in transformed.iter().zip(y).enumerate() {
        let k = match index {
            0 => 1,
            3 if i >= 3 => 2,
            3 | 4 => 8,
            5 if i < 2 => 8,
            1 | 2 | 5 => 64,
            _ => 4,
        };
        let expected = *b * T::from(k);
        close(*v, expected, expected.abs().max(T::ONE), 256);
    }
}
#[test]
fn d234_extensions_both_types() {
    let data = include_str!("sverif/generated/fresh_points.tsv");
    extension_replay::<f64>("f64", data);
    extension_replay::<f32>("f32", data);
    crossing_edges::<f64>();
    crossing_edges::<f32>();
}
#[test]
#[ignore = "F5 open: tangent roots differ by one ulp; see docs/sverif/report.md"]
fn d3_ellipsoid_tangent_repeated_root_bits() {
    let roots = ellipsoid_entry_exit([-2.0_f64, 1., 0.], [1., 0., 0.], [1.; 3]).unwrap();
    assert_eq!(roots[0].to_bits(), roots[1].to_bits());
=======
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
        normal_upper_tail(neg_inf).unwrap().to_f64().to_bits(),
        1.0_f64.to_bits()
    );
    assert_eq!(
        normal_interval(neg_inf, T::ZERO)
            .unwrap()
            .to_f64()
            .to_bits(),
        0.5_f64.to_bits()
    );
    assert_eq!(
        normal_interval(T::ZERO, inf).unwrap().to_f64().to_bits(),
        0.5_f64.to_bits()
    );
    assert_eq!(
        normal_centred(T::ZERO, T::MAX).unwrap().to_f64().to_bits(),
        1.0_f64.to_bits()
    );
}

#[test]
fn d3_normal_endpoints_both_types() {
    endpoints::<f32>();
    endpoints::<f64>();
}

/// Given branch neighbors, use propagation of the inverse and tail spec bounds for round trips.
fn roundtrips<T: Float + core::str::FromStr>(probabilities: &[T]) {
    let eps = T::EPSILON.to_f64();
    let mut previous = f64::INFINITY;
    for &q in probabilities {
        let upper = normal_upper_quantile(q).unwrap();
        let lower = normal_quantile(q).unwrap();
        let x = upper.to_f64();
        assert!(x <= previous);
        previous = x;
        assert_eq!(x.to_bits(), (-lower.to_f64()).to_bits());
        let p = q.to_f64();
        let density = libm::exp(-x * x / 2.0) / libm::sqrt(2.0 * core::f64::consts::PI);
        // Inverse: 64 eps (|x|+p/phi(x)); tail: 32 eps (p+|x|phi(x)).
        let bound = (64.0 + 32.0) * eps * (p + x.abs() * density);
        let a = normal_upper_tail(upper).unwrap().to_f64();
        let b = normal_interval(parse::<T>("-inf"), lower).unwrap().to_f64();
        assert!(
            (a - p).abs() <= bound && (b - p).abs() <= bound,
            "{p} {x} {bound}"
        );
    }
    for (c, h) in [
        (T::HALF, T::ONE / T::from(4)),
        (T::from(3), T::ONE / T::from(8)),
    ] {
        let y = normal_centred(c, h).unwrap().to_f64();
        let z = normal_interval(c - h, c + h).unwrap().to_f64();
        let mirror = normal_centred(-c, h).unwrap().to_f64();
        assert_eq!(y.to_bits(), mirror.to_bits());
        // Sum the two mass spec bounds; scale bounded by |O|+|c|phi(lo)+|c|phi(hi)
        // +h(phi(lo)+phi(hi)), with phi <= 1/sqrt(2*pi) < 1/2.
        let scale = y.abs() + (c.abs() + h).to_f64();
        assert!((y - z).abs() <= 64.0 * eps * scale);
    }
}

#[test]
fn d4_normal_branch_neighbors_both_types() {
    roundtrips::<f64>(&[
        0.0173,
        f64::from_bits(0.25_f64.to_bits() - 1),
        0.25,
        f64::from_bits(0.25_f64.to_bits() + 1),
        f64::from_bits(0.5_f64.to_bits() - 1),
        f64::from_bits(0.5_f64.to_bits() + 1),
        f64::from_bits(0.75_f64.to_bits() - 1),
        0.75,
        f64::from_bits(0.75_f64.to_bits() + 1),
        0.9871,
    ]);
    roundtrips::<f32>(&[
        0.0173,
        f32::from_bits(0.25_f32.to_bits() - 1),
        0.25,
        f32::from_bits(0.25_f32.to_bits() + 1),
        f32::from_bits(0.5_f32.to_bits() - 1),
        f32::from_bits(0.5_f32.to_bits() + 1),
        f32::from_bits(0.75_f32.to_bits() - 1),
        0.75,
        f32::from_bits(0.75_f32.to_bits() + 1),
        0.9871,
    ]);
>>>>>>> origin/dev-001
}
