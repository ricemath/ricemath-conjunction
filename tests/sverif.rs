//! SVERIF-2 checks: fresh oracle points, signatures, error variants and properties.
use ricemath_conjunction::approach::{
    cov_inertial_to_rtn, cov_rtn_to_inertial, encounter_plane_rtn, miss_vector_rtn,
    relative_state_rtn, rtn_frame,
};
use ricemath_conjunction::normal::{
    normal_centred, normal_interval, normal_quantile, normal_upper_quantile, normal_upper_tail,
};
use ricemath_conjunction::screen::{ellipsoid_duration, ellipsoid_entry_exit};
use ricemath_conjunction::{
    Cov3, Encounter, Error, Float, State, apsis_gap, closest_approach, encounter_duration,
    encounter_frame, encounter_plane, mahalanobis_2d, pc_small_radius, principal_2d,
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
        if c[0] != tag
            || !c[1].starts_with("normal_")
            || matches!(c.last(), Some(&"invalid" | &"boundary"))
        {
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

/// Given C=I and rho=4, when both maxima run, then both/major equals 2 s1/(rho sqrt(E)) and major is larger.
#[test]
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
    let s1 = principal_2d(encounter.sxx, encounter.sxz, encounter.szz)
        .unwrap()
        .var_major
        .sqrt();
    let rho = encounter.xm.hypot(encounter.zm);
    let ratio = 2.0 * s1 / (rho * core::f64::consts::E.sqrt());
    assert!(
        (both.pc / major.pc - ratio).abs() <= 1e-12 * ratio,
        "both={both:?}, major={major:?}, ratio={ratio}"
    );
    // The universal order fails here: rho=4 exceeds 2 s1/sqrt(E), so ratio < 1.
    assert!(ratio < 1.0 && both.pc < major.pc);
}

use ricemath_conjunction::alfano::{
    pc_dilution_scales, pc_max_major_axis, pc_max_orientation_scale, pc_orientation_bounds,
    pc_small_radius_scaled,
};
use ricemath_conjunction::{pc_chan, pc_equal_area_square, pc_foster, pc_max_small_radius};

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

fn pc_replay<T: Float + core::str::FromStr>(tag: &str) {
    let text = std::fs::read_to_string(FRESH).unwrap();
    let mut coverage = std::collections::BTreeMap::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        // Rows ending in `osx` are the remaining-API rows of `osx_replay`.
        if c[0] != tag
            || !c[1].starts_with("pc_")
            || c.last() == Some(&"osx")
            || matches!(c.last(), Some(&"invalid" | &"boundary"))
        {
            continue;
        }
        assert_eq!(c.len(), 10, "{line}");
        let a: Vec<T> = c[2].split(' ').map(|s| s.parse().ok().unwrap()).collect();
        let [o, scale, k, independent, x]: [f64; 5] =
            [3, 6, 7, 8, 9].map(|i| c[i].parse().unwrap());
        let field = usize::from(["k", "high", "max"].contains(&c[5]));
        let y = pc_fields(c[1], &a).unwrap()[field].to_f64();
        if c[1] == PC_NAMES[8] && field == 0 {
            let e = pc_encounter(&a);
            let s1 = principal_2d(e.sxx, e.sxz, e.szz).unwrap().var_major.sqrt();
            let expected = T::TWO * s1 / (e.xm.hypot(e.zm) * T::E.sqrt());
            let major = pc_max_major_axis(e, a[5]).unwrap();
            close(pc_fields(c[1], &a).unwrap()[0] / major.pc, expected, 64);
        }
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
    let a = pc_encounter(&[T::TWO, T::ZERO, T::from(4), T::ZERO, T::ONE]);
    let b = pc_encounter(&[T::TWO.sqrt(), T::ZERO, T::TWO, T::ZERO, T::TWO]);
    let chan = pc_chan(a, T::HALF).unwrap();
    close(chan, pc_chan(b, T::HALF).unwrap(), 128);
    close(chan, pc_foster(b, T::HALF).unwrap(), 256);
}

/// Given Pc boundaries, when both precisions run, then errors, thresholds and unclipped outputs are observed.
#[test]
fn d3_pc_errors_thresholds_both_types() {
    pc_edges::<f32>();
    pc_edges::<f64>();
}
fn pc_edges<T: Float>() {
    let base = [1, 1, 4, 1, 2, 1, 1].map(T::from);
    for name in PC_NAMES {
        for (i, value, field) in [(0, T::NAN, "xm"), (5, T::ZERO, "r"), (3, T::from(3), "sxz")] {
            let mut a = base;
            a[i] = value;
            invalid(name, &a, field);
        }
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
        let result = pc_fields(name, &a);
        assert!(matches!(result, Err(Error::NoValue { .. })), "{name}");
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
        let p = pc_small_radius_scaled(e, T::HALF, k).unwrap();
        close(p, threshold, 64);
    }
}
fn invalid<T: Float>(name: &str, a: &[T], field: &str) {
    assert!(
        matches!(pc_fields(name,a),Err(Error::InvalidInput { name:n,.. }) if n == field),
        "{name}: {field}"
    );
}

/// Given fresh shape cases and F4, when both types run, then the ratio follows the formulas.
#[test]
fn d4_orientation_scale_major_axis_ratio() {
    pc_replay::<f32>("f32");
    pc_replay::<f64>("f64");
}

/// Given a bounded public Chan case, when its Poisson limit is reached, then `NoConvergence` is observed.
#[test]
fn d3_pc_chan_public_convergence_limit() {
    for result in [
        pc_chan(pc_encounter(&[1500.0_f64, 0.0, 1.0, 0.0, 1.0]), 0.1),
        pc_chan(pc_encounter(&[1500.0_f32, 0.0, 1.0, 0.0, 1.0]), 0.1).map(f64::from),
    ] {
        assert_eq!(
            result,
            Err(Error::NoConvergence {
                reason: "the Chan Poisson mixture"
            })
        );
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
fn encounter_parts<T>(e: Encounter<T>) -> [T; 5] {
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
fn close_scaled<T: Float>(a: T, b: T, scale: T, k: u16) {
    assert!((a - b).abs() <= T::from(k) * T::EPSILON * scale);
}
fn extension_replay<T: Float + core::str::FromStr>(tag: &str, data: &str) {
    let mut counts = [[0; 9]; 8];
    for line in data.split(['\n', '|']) {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() != 9 || c[0] != tag || c.last() == Some(&"boundary") {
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
                close_scaled(lo, T::TWO, T::TWO, 4);
                close_scaled(hi, T::TWO, T::TWO, 4);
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
        close_scaled(y[0] + y[3] + y[5], trace, trace, 256);
        for (v, expected) in restored.iter().zip(&a[6..]) {
            close_scaled(*v, *expected, trace, 256);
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
        close_scaled(y[1] - y[0], duration, y[0].abs() + y[1].abs(), 128);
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
        close_scaled(*v, expected, expected.abs().max(T::ONE), 256);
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
fn d3_ellipsoid_tangent_repeated_root_bits() {
    let roots = ellipsoid_entry_exit([-2.0_f64, 1., 0.], [1., 0., 0.], [1.; 3]).unwrap();
    assert_eq!(roots[0].to_bits(), roots[1].to_bits());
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
        if c.len() != 5 || c[0] != tag || c[1].starts_with("normal_") || c[1].starts_with("pc_") {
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
fn d2_geometry_fresh_points_f64() {
    let (n, bad) = geo_replay::<f64>("f64", f64::EPSILON);
    assert!(n > 0 && bad.is_empty(), "{n} rows, failures: {bad:?}");
}

#[test]
fn d2_geometry_fresh_points_f32() {
    let (n, bad) = geo_replay::<f32>("f32", f64::from(f32::EPSILON));
    assert!(n > 0 && bad.is_empty(), "{n} rows, failures: {bad:?}");
}

/// The APIs of the `osx` rows: they had no fresh independent O/S/X sample before.
const OSX_NAMES: [&str; 8] = [
    "closest_approach",
    "encounter_frame",
    "encounter_plane",
    "principal_2d",
    "mahalanobis_2d",
    "pc_small_radius",
    "apsis_gap",
    "encounter_duration",
];

/// The fields of one remaining API, by the field names of `tools/oracle/formulas.py`.
fn osx_eval<T: Float>(name: &str, a: &[T]) -> Result<Vec<(&'static str, f64)>, Error> {
    let e = |a: &[T]| Encounter {
        xm: a[0],
        zm: a[1],
        sxx: a[2],
        sxz: a[3],
        szz: a[4],
    };
    let one = |v: T| vec![("-", v.to_f64())];
    Ok(match name {
        "encounter_plane" => {
            let p = encounter_plane(
                st(&a[..6]),
                st(&a[6..12]),
                covariance(&a[12..18]),
                covariance(&a[18..24]),
            )?;
            let names = ["xm", "zm", "sxx", "sxz", "szz"];
            names
                .into_iter()
                .zip(encounter_parts(p).map(Float::to_f64))
                .collect()
        }
        "pc_small_radius" => one(pc_small_radius(e(a), a[5])?),
        "mahalanobis_2d" => one(mahalanobis_2d(e(a))?),
        "apsis_gap" | "encounter_duration" => vec![("-", geo_eval(name, a)?[0])],
        _ => {
            let names: &[&'static str] = match name {
                "closest_approach" => &["t", "miss", "speed"],
                "principal_2d" => &["var_major", "var_minor", "angle"],
                _ => &[
                    "x_x", "x_y", "x_z", "y_x", "y_y", "y_z", "z_x", "z_y", "z_z",
                ],
            };
            names.iter().copied().zip(geo_eval(name, a)?).collect()
        }
    })
}

/// Replays every `osx` row of one type: `|y - o|` within `k eps scale`, `|y - s|` within
/// `k eps scale + |s - o|`, and
/// `|y - x|` within `k eps scale + |x - o|` (the rule of `tests/common/mod.rs`; scale 0 is exact).
fn osx_replay<T: Float + core::str::FromStr>(tag: &str) -> [usize; 8] {
    let text = std::fs::read_to_string(FRESH).unwrap();
    let mut counts = [0; 8];
    for line in text.lines().filter(|l| l.ends_with("\tosx")) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 11, "{line}");
        if c[0] != tag {
            continue;
        }
        assert_eq!(c[9], "true", "{line}");
        let index = OSX_NAMES.iter().position(|n| *n == c[1]).unwrap();
        let a = numbers::<T>(c[2]);
        let y = osx_eval(c[1], &a).unwrap();
        let got = y.iter().find(|(f, _)| *f == c[3]).unwrap().1;
        let [o, s, scale, k]: [f64; 4] = [4, 5, 7, 8].map(|i| c[i].parse().unwrap());
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(scale >= o.abs() && got.is_finite(), "{line}");
        assert!((got - o).abs() <= bound, "O: {line}: got {got:e}");
        // S keeps its own 60-digit residual |s - o| (nonzero for an exact-zero field).
        assert!(
            (got - s).abs() <= bound + (s - o).abs(),
            "S: {line}: got {got:e}"
        );
        if let Ok(x) = c[6].parse::<f64>() {
            assert!(
                (got - x).abs() <= bound + (x - o).abs(),
                "X: {line}: got {got:e}"
            );
        }
        counts[index] += 1;
    }
    counts
}

#[test]
fn d2_remaining_apis_fresh_osx_both_types() {
    let f64_counts = osx_replay::<f64>("f64");
    let f32_counts = osx_replay::<f32>("f32");
    for (name, (n64, n32)) in OSX_NAMES.iter().zip(f64_counts.into_iter().zip(f32_counts)) {
        assert!(n64 >= 3 && n32 >= 3, "{name}: {n64} f64 and {n32} f32 rows");
    }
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
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert!(matches!(
        apsis_gap(one, one, one, z),
        Err(Error::InvalidInput { name: "e1", .. })
    ));
    assert!(matches!(
        apsis_gap(one, z, z, z),
        Err(Error::InvalidInput { name: "a2", .. })
    ));
    assert_eq!(apsis_gap(one, z, T::TWO, z).unwrap().to_f64(), 1.0);
    assert_eq!(apsis_gap(T::TWO, z, one, z).unwrap().to_f64(), 1.0);
}

#[test]
fn d3_geometry_edges_both_types() {
    geo_edges::<f32>();
    geo_edges::<f64>();
}

fn dot3<T: Float>(p: [T; 3], q: [T; 3]) -> f64 {
    (0..3).map(|i| p[i].to_f64() * q[i].to_f64()).sum()
}

/// D4: frame, projection, distance, unit and duration identities; a perturbed output must fail.
fn geo_props<T: Float + core::str::FromStr>() {
    let c = |v: f64| -> T { format!("{v:e}").parse().ok().unwrap() };
    let tol = 512.0 * T::EPSILON.to_f64();
    let s1 = State {
        r: [c(1.3), c(-0.7), c(2.1)],
        v: [c(0.11), c(0.23), c(-0.05)],
    };
    let s2 = State {
        r: [c(7.9), c(3.3), c(-4.4)],
        v: [c(-0.62), c(0.17), c(0.41)],
    };
    let a = closest_approach(s1, s2).unwrap();
    let f = encounter_frame(s1, s2).unwrap();
    for (u, v, w) in [
        (f.x, f.x, 1.0),
        (f.y, f.y, 1.0),
        (f.z, f.z, 1.0),
        (f.x, f.y, 0.0),
        (f.y, f.z, 0.0),
        (f.x, f.z, 0.0),
    ] {
        assert!((dot3(u, v) - w).abs() < tol);
    }
    let dv = [s2.v[0] - s1.v[0], s2.v[1] - s1.v[1], s2.v[2] - s1.v[2]];
    let dr = [s2.r[0] - s1.r[0], s2.r[1] - s1.r[1], s2.r[2] - s1.r[2]];
    let (sp, miss) = (a.speed.to_f64(), a.miss.to_f64());
    assert!((dot3(dv, f.y) - sp).abs() < tol * sp);
    assert!((dot3(dr, f.x).abs() - miss).abs() < tol * 16.0);
    let n2 = dot3(dr, dr);
    let sum = dot3(dr, f.x).powi(2) + dot3(dr, f.y).powi(2) + dot3(dr, f.z).powi(2);
    assert!((n2 - sum).abs() < tol * n2);
    let lhs = miss * miss + (a.t.to_f64() * sp).powi(2);
    assert!((lhs - n2).abs() < tol * 4.0 * n2);
    let perturbed = (miss * 1.01).powi(2) + (a.t.to_f64() * sp).powi(2);
    assert!((perturbed - n2).abs() > tol * 4.0 * n2);
    // Units: lengths x 1000 keep t and scale miss and speed by 1000.
    let k = c(1000.0);
    let sc = |s: State<T>| State {
        r: [s.r[0] * k, s.r[1] * k, s.r[2] * k],
        v: [s.v[0] * k, s.v[1] * k, s.v[2] * k],
    };
    let b = closest_approach(sc(s1), sc(s2)).unwrap();
    assert!((b.t.to_f64() - a.t.to_f64()).abs() < tol * 4.0 * a.t.to_f64().abs());
    assert!((b.miss.to_f64() - 1000.0 * miss).abs() < tol * 4.0 * 1000.0 * miss);
    // Duration scales as 1 / speed.
    let d1 = encounter_duration(c(0.5), c(2.0), c(1.5)).unwrap().to_f64();
    let d2 = encounter_duration(c(0.5), c(4.0), c(1.5)).unwrap().to_f64();
    assert!((d1 - 2.0 * d2).abs() < tol * d1);
    assert!((d1 - 2.02 * d2).abs() > tol * d1);
    // Trace and determinant of principal_2d.
    let p = principal_2d(c(2.3), c(0.71), c(1.1)).unwrap();
    let tr = p.var_major.to_f64() + p.var_minor.to_f64();
    assert!((tr - (c(2.3).to_f64() + c(1.1).to_f64())).abs() < tol * 4.0);
    let det = p.var_major.to_f64() * p.var_minor.to_f64();
    let want = c(2.3).to_f64() * c(1.1).to_f64() - c(0.71).to_f64() * c(0.71).to_f64();
    assert!((det - want).abs() < tol * 8.0);
    // Identity covariance: Mahalanobis distance is the Euclidean length.
    let e = Encounter {
        xm: c(3.0),
        zm: c(4.0),
        sxx: T::ONE,
        sxz: T::ZERO,
        szz: T::ONE,
    };
    let m = mahalanobis_2d(e).unwrap().to_f64();
    assert!((m - 5.0).abs() < tol * 5.0);
    assert!((m * 1.01 - 5.0).abs() > tol * 5.0);
}

#[test]
fn d4_geometry_properties_both_types() {
    geo_props::<f32>();
    geo_props::<f64>();
}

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
}

// D1.12/D1.14: root-import inventory of the seven public types, the error type and VERSION.
#[test]
fn d1_root_types_fields_and_traits_both_types() {
    use ricemath_conjunction::{Approach, Cov3, Encounter, Frame, PcMax, Principal2, State};
    fn needs<X: Copy + Clone + core::fmt::Debug + PartialEq>(_: X) {}
    fn build<T: Float>() {
        let z = T::ZERO;
        let o = T::ONE;
        needs(State {
            r: [z; 3],
            v: [o; 3],
        });
        needs(Cov3 {
            xx: z,
            xy: z,
            xz: z,
            yy: z,
            yz: z,
            zz: z,
        });
        needs(Approach {
            t: z,
            miss: z,
            speed: z,
        });
        needs(Frame {
            x: [z; 3],
            y: [z; 3],
            z: [z; 3],
        });
        needs(Encounter {
            xm: z,
            zm: z,
            sxx: z,
            sxz: z,
            szz: z,
        });
        needs(Principal2 {
            var_major: z,
            var_minor: z,
            angle: z,
        });
        needs(PcMax { pc: z, k: z });
    }
    build::<f32>();
    build::<f64>();
    let e = Error::NoValue { reason: "r" };
    assert_eq!(e, e);
    assert_ne!(ricemath_conjunction::VERSION, "");
}

fn report() -> String {
    std::fs::read_to_string("docs/sverif/report.md").expect("report.md readable")
}

// D1/D6/D7 omissions stay SKIPPED in the report; an omission is never counted as agreement.
#[test]
fn d6_omissions_stay_inventoried_in_report() {
    let text = report();
    for id in [
        "D1.18", "D6.1", "D6.2", "D6.3", "D6.4", "D6.5", "D6.6", "D7.4", "D7.5", "D7.6",
    ] {
        let prefix = format!("| {id} |");
        let row = text
            .lines()
            .find(|l| l.starts_with(&prefix))
            .unwrap_or_else(|| panic!("row {id} missing"));
        assert!(row.contains("SKIPPED"), "{id} must stay SKIPPED: {row}");
    }
}

// Retain the historical grade without assigning a new grade during a repair.
#[test]
fn d7_report_claims_no_grade_a_or_full_coverage() {
    let text = report();
    let last = text
        .lines()
        .rev()
        .find(|l| l.starts_with("SVERIF: "))
        .unwrap();
    assert!(last.starts_with("SVERIF: "), "last line: {last}");
    let grade = last.split_whitespace().nth(1).unwrap();
    assert!(
        grade != "A",
        "grade A is not allowed while findings are open"
    );
    assert!(text.contains("| D7.3 | no |"), "open F1/F3 row must stay");
    let lower = text.to_lowercase();
    for claim in ["full coverage achieved", "complete coverage achieved"] {
        assert!(!lower.contains(claim), "unsupported claim: {claim}");
    }
}

// Document links under tests/sverif are packaged as regular files by Cargo.
// This keeps the canonical document assertions active in the unpacked crate.
// Given the shape domains, the written property must state their conditional order.
#[test]
fn d6_shape_ordering_contract() {
    let spec = std::fs::read_to_string("spec/pc_shape.yaml").unwrap();
    let dod = std::fs::read_to_string("tests/sverif/dod.md").unwrap();
    assert!(spec.contains("rho <= 2 s1/sqrt(E)"));
    let row = dod
        .lines()
        .find(|line| line.starts_with("| D4.16 |"))
        .unwrap();
    assert!(row.contains("rho <= 2 s1/sqrt(E)"));
}

fn matrix_call<T: Float>(name: &str, a: &[T]) -> Result<(), Error> {
    if name.starts_with("normal_") {
        eval(name, a).map(|_| ())
    } else if EXTENSIONS.contains(&name) {
        extension_eval(name, a).map(|_| ())
    } else if PC_NAMES.contains(&name) {
        pc_fields(name, a).map(|_| ())
    } else {
        osx_eval(name, a).map(|_| ())
    }
}

fn invalid_matrix<T: Float + core::str::FromStr>(tag: &str) {
    let data = std::fs::read_to_string(FRESH).unwrap();
    let mut covered = std::collections::HashSet::new();
    let mut count = 0;
    for line in data.split(['\n', '|']) {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() != 6 || c[0] != tag || c[5] != "invalid" {
            continue;
        }
        let a = numbers::<T>(c[2]);
        fault(matrix_call(c[1], &a), c[3]);
        covered.insert(c[1]);
        count += 1;
    }
    assert_eq!(covered.len(), 30, "each original API needs a fault row");
    assert_eq!(count, 876, "per-component nonfinite and multifault rows");
}

// Each row is independently classified by oracle input-domain rules, never by Rust output.
#[test]
fn d3_all_api_nonfinite_and_multifault_matrix() {
    invalid_matrix::<f32>("f32");
    invalid_matrix::<f64>("f64");
}

// A finite scan supplies witnesses, never a claim that an iteration limit is unreachable.
#[test]
fn d3_inverse_bounded_endpoint_scan() {
    let mut wide = Vec::new();
    let mut narrow = Vec::new();
    for center in [0.0_f64, 0.25, 0.5, 0.75, 1.0] {
        let bits = center.to_bits();
        for offset in 0..=64 {
            for b in [bits.checked_sub(offset), bits.checked_add(offset)]
                .into_iter()
                .flatten()
            {
                let p = f64::from_bits(b);
                if p > 0.0 && p < 1.0 {
                    wide.push(p);
                }
            }
        }
    }
    for center in [0.0_f32, 0.25, 0.5, 0.75, 1.0] {
        let bits = center.to_bits();
        for offset in 0..=64 {
            for b in [bits.checked_sub(offset), bits.checked_add(offset)]
                .into_iter()
                .flatten()
            {
                let p = f32::from_bits(b);
                if p > 0.0 && p < 1.0 {
                    narrow.push(p);
                }
            }
        }
    }
    let wide_failures = scan_inverse(&wide);
    let narrow_failures = scan_inverse(&narrow);
    assert_eq!(wide_failures, 0, "bounded f64 scan has no failure witness");
    assert!(
        narrow_failures > 0,
        "endpoint scan must retain its f32 witness"
    );
}

fn scan_inverse<T: Float>(inputs: &[T]) -> usize {
    let mut failures = 0;
    for &p in inputs {
        for name in ["normal_quantile", "normal_upper_quantile"] {
            match eval(name, &[p]) {
                Ok(x) => assert!(x.is_finite()),
                Err(Error::NoValue { reason }) => {
                    assert_eq!(
                        reason,
                        "normal upper quantile did not converge in eight steps"
                    );
                    if failures == 0 {
                        eprintln!("inverse witness: p={:?}; {name}: {reason}", p.to_f64());
                    }
                    failures += 1;
                }
                other => panic!("unexpected inverse result at {:?}: {other:?}", p.to_f64()),
            }
        }
    }
    eprintln!(
        "inverse scan: {} inputs, {failures} iteration failures",
        inputs.len()
    );
    failures
}

// Adjacent binary inputs are selected by the oracle, including invalid-side rows.
#[test]
fn d3_fresh_geometry_boundary_neighbors() {
    boundary_replay::<f32>("f32");
    boundary_replay::<f64>("f64");
}

fn boundary_replay<T: Float + core::str::FromStr>(tag: &str) {
    let text = std::fs::read_to_string(FRESH).unwrap();
    let mut count = 0;
    for line in text.lines() {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() != 9 || c[0] != tag || c[8] != "boundary" {
            continue;
        }
        let a = numbers::<T>(c[2]);
        if c[4] == "-" {
            let values = osx_eval(c[1], &a).unwrap();
            let y = values.iter().find(|(name, _)| *name == c[3]).unwrap().1;
            let o = c[5].parse::<f64>().unwrap();
            let scale = c[6].parse::<f64>().unwrap();
            let k = c[7].parse::<f64>().unwrap();
            assert!(
                (y - o).abs() <= k * T::EPSILON.to_f64() * scale,
                "{line}: {y}"
            );
        } else {
            fault(matrix_call(c[1], &a), c[4]);
        }
        count += 1;
    }
    assert!(
        count >= 40,
        "missing adjacent boundary rows for {tag}: {count}"
    );
}

// Every incomplete statement needs an explicit disposition; historical prose is insufficient.
#[test]
fn d7_open_findings_have_dispositions() {
    let current = report();
    let followups = std::fs::read_to_string("tests/sverif/followups.md").unwrap();
    for line in current.lines().filter(|l| l.starts_with("| D")) {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        if ["SKIPPED", "no"].contains(&cells[2]) {
            let prefix = format!("| {} |", cells[1]);
            assert!(
                followups.lines().any(|l| l.starts_with(&prefix)),
                "missing disposition: {}",
                cells[1]
            );
        }
    }
    assert!(followups.contains("F4 | repaired"));
}

// D1.12/D1.14: exact public error text, standard error trait, and package metadata.
#[test]
fn d1_error_and_version_contract() {
    fn standard_error<E: core::error::Error>(error: &E, expected: &str) {
        assert_eq!(error.to_string(), expected);
        assert!(error.source().is_none());
    }
    for (error, expected) in [
        (
            Error::InvalidInput {
                name: "sxx",
                reason: "must be positive",
            },
            "invalid input sxx: must be positive",
        ),
        (Error::NoValue { reason: "overflow" }, "no value: overflow"),
        (
            Error::NoConvergence {
                reason: "iteration",
            },
            "no convergence: iteration",
        ),
    ] {
        standard_error(&error, expected);
        assert_eq!(error, error);
        assert_ne!(format!("{error:?}"), "");
    }
    assert_eq!(ricemath_conjunction::VERSION, env!("CARGO_PKG_VERSION"));
}

// C6: compare the projected coordinate axis, independently of the cross-product path.
fn fallback_ties<T: Float>(neighbors: [T; 3]) {
    let zero = State {
        r: [T::ZERO; 3],
        v: [T::ZERO; 3],
    };
    let identity = covariance(&[T::ONE, T::ZERO, T::ZERO, T::ONE, T::ZERO, T::ONE]);
    assert!(matches!(
        encounter_plane(zero, zero, identity, identity),
        Err(Error::NoValue { .. })
    ));
    // All three pairwise ties, a three-way tie, both signs, and both adjacent sides.
    for pair in [[0, 1], [0, 2], [1, 2]] {
        for sign in [T::ONE, -T::ONE] {
            for neighbor in neighbors {
                let mut velocity = [T::TWO; 3];
                velocity[pair[0]] = sign;
                velocity[pair[1]] = neighbor * sign;
                let moving = State {
                    r: [T::ZERO; 3],
                    v: velocity,
                };
                let frame = encounter_frame(zero, moving).unwrap();
                let chosen = if neighbor < T::ONE { pair[1] } else { pair[0] };
                let yk = frame.y[chosen];
                let projected = core::array::from_fn::<_, 3, _>(|j| {
                    (if j == chosen { T::ONE } else { T::ZERO }) - yk * frame.y[j]
                });
                let norm = projected.iter().fold(T::ZERO, |s, v| s + *v * *v).sqrt();
                for (actual, expected) in frame.x.into_iter().zip(projected) {
                    assert!((actual - expected / norm).abs() <= T::from(16) * T::EPSILON);
                }
                let mut c = [T::ZERO; 6];
                c[0] = T::ONE;
                c[3] = T::ONE;
                c[5] = T::ONE;
                let e = encounter_plane(zero, moving, covariance(&c), covariance(&c)).unwrap();
                close(e.sxx, T::TWO, 32);
                close(e.szz, T::TWO, 32);
                assert!(e.xm.abs() <= T::EPSILON && e.zm.abs() <= T::EPSILON);
            }
        }
    }
    let frame = encounter_frame(
        zero,
        State {
            r: [T::ZERO; 3],
            v: [T::ONE; 3],
        },
    )
    .unwrap();
    assert!(frame.x[0] > T::ZERO && frame.x[1] < T::ZERO && frame.x[2] < T::ZERO);
}

#[test]
fn d3_fallback_smallest_axis_tie_neighbors() {
    fallback_ties([
        f32::from_bits(1.0_f32.to_bits() - 1),
        1.0,
        f32::from_bits(1.0_f32.to_bits() + 1),
    ]);
    fallback_ties([
        f64::from_bits(1.0_f64.to_bits() - 1),
        1.0,
        f64::from_bits(1.0_f64.to_bits() + 1),
    ]);
}

// D3.12: every encounter field precedes radius/extra arguments for every Pc method.
fn pc_validation_inventory<T: Float>() {
    let good = [
        T::ONE,
        T::HALF,
        T::from(4),
        T::ONE,
        T::TWO,
        T::HALF,
        T::from(1) / T::from(100),
    ];
    for name in PC_NAMES {
        for (index, field) in [
            (0, "xm"),
            (1, "zm"),
            (2, "sxx"),
            (3, "sxz"),
            (4, "szz"),
            (5, "r"),
        ] {
            let mut a = good;
            a[index] = T::NAN;
            invalid(name, &a, field);
            // Every earlier field wins when all later fields also contain NaNs.
            for value in &mut a[index + 1..] {
                *value = T::NAN;
            }
            invalid(name, &a, field);
        }
        for (index, field) in [(2, "sxx"), (4, "szz")] {
            for value in [T::ZERO, -T::ZERO, -T::ONE] {
                let mut a = good;
                a[index] = value;
                invalid(name, &a, field);
            }
        }
        // A positive determinant alone does not make negative variances valid.
        let mut a = good;
        a[2] = -T::from(4);
        a[4] = -T::TWO;
        invalid(name, &a, "sxx");
        // Determinant failure is checked after both diagonal field domains.
        a = good;
        a[3] = T::from(3);
        a[5] = T::ZERO;
        invalid(name, &a, "sxz");
    }
}

#[test]
fn d3_pc_complete_field_precedence_and_negative_definite() {
    pc_validation_inventory::<f32>();
    pc_validation_inventory::<f64>();
}

// Reflecting a coordinate also changes the sign of the cross covariance.
fn pc_mirrors<T: Float>() {
    let a = [
        T::ONE,
        T::HALF,
        T::from(4),
        T::ONE,
        T::TWO,
        T::HALF,
        T::ONE / T::from(100),
    ];
    let small = pc_small_radius(pc_encounter(&a), a[5]).unwrap();
    close(
        pc_small_radius(pc_encounter(&a), a[5] * T::TWO).unwrap(),
        small * T::from(4),
        64,
    );
    let mut reversed = a;
    reversed[0] = -a[0];
    reversed[1] = -a[1];
    close(
        pc_small_radius(pc_encounter(&reversed), a[5]).unwrap(),
        small,
        64,
    );
    assert!(pc_small_radius(pc_encounter(&a), T::from(100)).unwrap() > T::ONE);
    for name in PC_NAMES {
        let expected = pc_fields(name, &a).unwrap();
        for (xsign, zsign) in [(T::ONE, -T::ONE), (-T::ONE, T::ONE), (-T::ONE, -T::ONE)] {
            let mut reflected = a;
            reflected[0] = a[0] * xsign;
            reflected[1] = a[1] * zsign;
            reflected[3] = a[3] * xsign * zsign;
            for (actual, reference) in pc_fields(name, &reflected)
                .unwrap()
                .into_iter()
                .zip(&expected)
            {
                close(actual, *reference, 128);
            }
        }
    }
}

#[test]
fn d4_all_pc_coordinate_reflections() {
    pc_mirrors::<f32>();
    pc_mirrors::<f64>();
}

// The log-density variation on a disk is bounded by |C^-1 m| r + ||C^-1|| r^2/2.
// Integrating the pointwise bound gives exp(-b) <= Pc/(area*density(0)) <= exp(b).
fn foster_density_limit<T: Float>() {
    let e = Encounter {
        xm: T::ONE,
        zm: T::HALF,
        sxx: T::from(4),
        sxz: T::ONE,
        szz: T::TWO,
    };
    let determinant = e.sxx * e.szz - e.sxz * e.sxz;
    let qx = (e.szz * e.xm - e.sxz * e.zm) / determinant;
    let qz = (e.sxx * e.zm - e.sxz * e.xm) / determinant;
    let qnorm = (qx * qx + qz * qz).sqrt();
    // lambda_min(C) >= det(C)/trace(C), so trace/det bounds ||C^-1||.
    let inverse_norm_bound = (e.sxx + e.szz) / determinant;
    let mut previous = T::ONE;
    for denominator in [16, 64, 256, 1024] {
        let radius = T::ONE / T::from(denominator);
        let leading = pc_small_radius(e, radius).unwrap();
        let probability = pc_foster(e, radius).unwrap();
        let ratio = probability / leading;
        let b = qnorm * radius + inverse_norm_bound * radius * radius * T::HALF;
        // k=256 is Foster's spec budget; 64 is the density approximation's budget.
        let rounding = T::from(256 + 64) * T::EPSILON;
        assert!(ratio >= (-b).exp() - rounding && ratio <= b.exp() + rounding);
        let error = (ratio - T::ONE).abs();
        assert!(error <= previous + rounding);
        previous = error;
    }
}

#[test]
fn d4_foster_propagated_density_limit() {
    foster_density_limit::<f32>();
    foster_density_limit::<f64>();
}

// Repairs of verification documents must be observable, not unsupported status changes.
#[test]
fn d7_repaired_contracts_have_current_proof() {
    let text = report();
    for id in [
        "D1.12", "D1.14", "D3.3", "D3.5", "D3.11", "D3.13", "D4.4", "D4.7",
    ] {
        let prefix = format!("| {id} |");
        let row = text.lines().find(|line| line.starts_with(&prefix)).unwrap();
        assert!(
            row.contains("| yes |"),
            "missing repaired contract {id}: {row}"
        );
    }
}

// F4: the public usage contract must agree with the repaired conditional spec.
#[test]
fn d6_public_shape_ordering_contract() {
    let source = include_str!("../src/alfano.rs");
    assert!(!source.contains("Result is at least that maximum and [`pc_max_major_axis`]"));
    assert!(source.contains("rho <= 2 s1/sqrt(E)"));
}

/// Given both correlation signs near a singular covariance, all consumers retain O/S/X bounds.
#[test]
fn d3_pc_both_correlation_signs() {
    correlation_replay::<f32>("f32");
    correlation_replay::<f64>("f64");
}

fn correlation_replay<T: Float + core::str::FromStr>(tag: &str) {
    let text = std::fs::read_to_string("tests/sverif/generated/correlation_points.tsv").unwrap();
    let mut coverage = std::collections::BTreeSet::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        if c[0] != tag {
            continue;
        }
        let a: Vec<T> = c[2]
            .split_whitespace()
            .map(|s| s.parse().ok().unwrap())
            .collect();
        let [o, scale, k, s, x]: [f64; 5] = [3, 6, 7, 8, 9].map(|i| c[i].parse().unwrap());
        let field = usize::from(["k", "high", "max"].contains(&c[5]));
        let y = match c[1] {
            "mahalanobis_2d" => mahalanobis_2d(pc_encounter(&a)).unwrap(),
            "pc_small_radius" => pc_small_radius(pc_encounter(&a), a[5]).unwrap(),
            name => pc_fields(name, &a).unwrap()[field],
        }
        .to_f64();
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(scale.is_finite() && scale > 0.0 && y.is_finite());
        assert!((y - o).abs() <= bound, "O: {line}: {y}");
        assert!((y - s).abs() <= bound, "S: {line}: {y}");
        assert!((x - o).abs() <= 1e-6 * scale, "independent X: {line}");
        assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}: {y}");
        coverage.insert((c[1], c[5], a[3] > T::ZERO));
    }
    assert_eq!(
        coverage.len(),
        32,
        "eleven consumers, sixteen fields, both signs"
    );
}

/// Given the Chan method page, iteration exhaustion names the public error variant.
#[test]
fn d6_chan_method_iteration_error() {
    let doc = include_str!("sverif/chan-method.md");
    assert!(doc.contains("NoConvergence if the series does not converge"));
    assert!(!doc.contains("NoValue if the series does not converge"));
}

/// Fixed Foster nodes have no input; the gamma tail bound stops before its inner limit.
#[test]
fn d3_inner_iteration_reachability_bound() {
    let chan = include_str!("../src/chan.rs");
    for premise in [
        "for _ in 0..1_048_576",
        "if y < m + T::TWO",
        "let shape = m + T::ONE",
        "m = shape;",
        "let mut denominator = shape;",
        "let mut term = T::ONE;",
        "let mut sum = T::ONE;",
        "for _ in 0..100_000",
        "denominator = denominator + T::ONE",
        "term = term * y / denominator",
        "term <= T::EPSILON * sum",
    ] {
        assert!(chan.contains(premise), "changed premise: {premise}");
    }
    let ratio = 1_048_577.0 / 1_055_577.0;
    let log_bound = 7000.0 * libm::log(ratio) + 28_000.0 * libm::log1p(f64::from(f32::EPSILON));
    assert!(libm::exp(log_bound) < f64::EPSILON);
    let foster = include_str!("../src/foster.rs");
    assert!(foster.contains("fn quadrature<T: Float>()"));
    for result in [
        pc_foster(pc_encounter(&[1.0_f32, 0.0, 1.0, 0.0, 1.0]), 0.1).map(f64::from),
        pc_foster(pc_encounter(&[1.0_f64, 0.0, 1.0, 0.0, 1.0]), 0.1),
    ] {
        assert!(result.is_ok());
    }
}

// D3.18: public witnesses found by independently bounded IEEE-input scans.
#[test]
fn d3_inverse_iteration_witnesses_both_types() {
    fn witness<T: Float>(p: T) {
        for name in ["normal_quantile", "normal_upper_quantile"] {
            assert_eq!(
                eval(name, &[p]),
                Err(Error::NoValue {
                    reason: "normal upper quantile did not converge in eight steps"
                })
            );
            // Failure has no shared state: the exact midpoint still succeeds.
            assert_eq!(eval(name, &[T::HALF]).unwrap(), T::ZERO);
        }
    }
    witness(f64::from_bits(78));
    witness(f32::from_bits(3));
}

// A public witness replaces the obsolete claim that D3.18 lacks f64 evidence.
#[test]
fn d7_inverse_iteration_disposition_matches_witnesses() {
    for (text, prefix) in [
        (report(), "| D3.18 | yes |"),
        (
            std::fs::read_to_string("tests/sverif/followups.md").unwrap(),
            "| D3.18 | repaired:",
        ),
    ] {
        assert!(
            text.lines().any(|line| line.starts_with(prefix)),
            "{prefix}"
        );
        assert!(text.contains("d3_inverse_iteration_witnesses_both_types"));
    }
}

// D5.14: the complete two-precision Go record inventory replaces partial evidence.
#[test]
fn d7_go_type_inventory_disposition() {
    let text = report();
    assert!(text.lines().any(|line| line.starts_with("| D5.14 | yes |")));
    let followups = std::fs::read_to_string("tests/sverif/followups.md").unwrap();
    assert!(
        followups
            .lines()
            .any(|line| line.starts_with("| D5.14 | repaired:"))
    );
    for doc in [&text, &followups] {
        assert!(doc.contains("TestAllPublicRecordsBothPrecisions"));
    }
}

// D5: binding evidence must describe every supported native API and real error witnesses.
#[test]
fn d7_binding_replay_and_error_dispositions() {
    let text = report();
    let followups = std::fs::read_to_string("tests/sverif/followups.md").unwrap();
    assert!(text.lines().any(|line| line.starts_with("| D5.17 | yes |")));
    assert!(
        followups
            .lines()
            .any(|line| line.starts_with("| D5.17 | repaired:"))
    );
    for document in [&text, &followups] {
        for proof in [
            "test_native_catalog_complete",
            "test_public_keyword_signatures_and_results",
            "test_real_null_pointer_transport_details",
            "TestPublicConvergenceDetails",
        ] {
            assert!(document.contains(proof), "missing binding proof: {proof}");
        }
    }
}
