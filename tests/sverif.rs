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
        if c.len() != 5 || c[0] != tag {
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

fn state<T: Copy>(a: &[T]) -> State<T> {
    State {
        r: a[..3].try_into().unwrap(),
        v: a[3..6].try_into().unwrap(),
    }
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
    if name.starts_with("ellipsoid_") {
        let dr = a[..3].try_into().unwrap();
        let dv = a[3..6].try_into().unwrap();
        let axes = a[6..].try_into().unwrap();
        return if name == "ellipsoid_entry_exit" {
            Ok(ellipsoid_entry_exit(dr, dv, axes)?.to_vec())
        } else {
            Ok(vec![ellipsoid_duration(dr, dv, axes)?])
        };
    }
    let s1 = state(&a[..6]);
    Ok(match name {
        "rtn_frame" => {
            let f = rtn_frame(s1)?;
            [f.x, f.y, f.z].concat()
        }
        "cov_rtn_to_inertial" => cov_parts(cov_rtn_to_inertial(s1, covariance(&a[6..]))?).to_vec(),
        "cov_inertial_to_rtn" => cov_parts(cov_inertial_to_rtn(s1, covariance(&a[6..]))?).to_vec(),
        "relative_state_rtn" => {
            let s = relative_state_rtn(s1, state(&a[6..12]))?;
            [s.r, s.v].concat()
        }
        "miss_vector_rtn" => miss_vector_rtn(s1, state(&a[6..12]))?.to_vec(),
        "encounter_plane_rtn" => encounter_parts(encounter_plane_rtn(
            s1,
            state(&a[6..12]),
            covariance(&a[12..18]),
            covariance(&a[18..24]),
        )?)
        .to_vec(),
        _ => panic!("unknown extension {name}"),
    })
}

fn numbers<T: core::str::FromStr>(text: &str) -> Vec<T> {
    text.split_whitespace()
        .map(|s| s.parse().ok().unwrap())
        .collect()
}
fn close<T: Float>(a: T, b: T, scale: T, k: u16) {
    assert!(
        (a - b).abs() <= T::from(k) * T::EPSILON * scale,
        "{a:?} vs {b:?}"
    );
}
fn extension_replay<T: Float + core::str::FromStr>(tag: &str, mode: u16, data: &str) {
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
        if mode == 0 {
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
        } else if part == 0 {
            if mode == 1 {
                extension_edges(index, &a);
            } else {
                extension_properties(index, &a, &y);
            }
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
    if index == 5 {
        for (i, field) in [(13, "c1"), (19, "c2")] {
            a[i] = T::from(100);
            fault(extension_eval(name, &a), field);
            a[i] = input[i];
        }
    }
    if index < 6 {
        a[..6].fill(T::ZERO);
    } else {
        a[3..6].fill(T::ZERO);
    }
    fault(extension_eval(name, &a), "NoValue");
}
fn crossing_edges<T: Float>() {
    let (z, o) = (T::ZERO, T::ONE);
    let s = State {
        r: [o, z, z],
        v: [z, o, z],
    };
    assert!(
        rtn_frame(State {
            v: [o, T::EPSILON, z],
            ..s
        })
        .is_ok()
    );
    let tie = o + T::EPSILON / T::TWO;
    fault(
        rtn_frame(State {
            r: [o, o, z],
            v: [o, tie, z],
        }),
        "NoValue",
    );
    let rel = relative_state_rtn(
        s,
        State {
            r: [T::TWO, o, z],
            ..s
        },
    )
    .unwrap();
    assert!(
        rel.v
            .iter()
            .all(|v| v.to_f64().to_bits() == 0.0_f64.to_bits())
    );
    fault(miss_vector_rtn(s, s), "NoValue");
    for y in [o - T::EPSILON, o, o + T::EPSILON] {
        let (p, v, axes) = ([-T::TWO, y, z], [o, z, z], [o; 3]);
        let d = ellipsoid_duration(p, v, axes).unwrap();
        let roots = ellipsoid_entry_exit(p, v, axes);
        if y > o {
            fault(roots, "NoValue");
        } else {
            let [lo, hi] = roots.unwrap();
            assert!(lo <= hi);
            if y >= o {
                close(lo, T::TWO, T::TWO, 4);
                close(hi, T::TWO, T::TWO, 4);
            }
        }
        assert_eq!(d > z, y < o);
    }
    for (x, signs) in [
        (-T::from(3), [true, true]),
        (z, [false, true]),
        (T::from(3), [false, false]),
    ] {
        let roots = ellipsoid_entry_exit([x, z, z], [o, z, z], [o; 3]).unwrap();
        assert_eq!(roots.map(|v| v > z), signs);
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
        let duration = ellipsoid_duration(
            a[..3].try_into().unwrap(),
            a[3..6].try_into().unwrap(),
            a[6..].try_into().unwrap(),
        )
        .unwrap();
        close(y[1] - y[0], duration, duration, 128);
        for t in y {
            let residual = (0..3)
                .map(|i| {
                    ((a[i].to_f64() + t.to_f64() * a[i + 3].to_f64()) / a[i + 6].to_f64()).powi(2)
                })
                .sum::<f64>();
            // Near tangencies and tiny speeds included: boundary positions remain bounded.
            assert!((residual - 1.).abs() <= 128. * T::EPSILON.to_f64());
        }
    }
    let factors: &[u16] = match index {
        0 => &[1],
        1 | 2 => &[64],
        3 => &[8, 8, 8, 2, 2, 2],
        4 => &[8],
        5 => &[8, 8, 64, 64, 64],
        _ => &[4],
    };
    // L'=8L, t'=4t; states use 8r,2v, covariances use 64C, axes use 8a.
    let scaled: Vec<_> = a
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let factor = if index >= 6 {
                if (3..6).contains(&i) { 2 } else { 8 }
            } else if i >= 12 || ((index == 1 || index == 2) && i >= 6) {
                64
            } else if i % 6 < 3 {
                8
            } else {
                2
            };
            *v * T::from(factor)
        })
        .collect();
    for ((v, expected), factor) in extension_eval(name, &scaled)
        .unwrap()
        .iter()
        .zip(y)
        .zip(factors.iter().cycle())
    {
        let expected = *expected * T::from(*factor);
        close(*v, expected, expected.abs().max(T::ONE), 256);
    }
}
fn check_extensions(mode: u16) {
    let data = include_str!("sverif/generated/fresh_points.tsv");
    extension_replay::<f64>("f64", mode, data);
    extension_replay::<f32>("f32", mode, data);
}
#[test]
fn d2_extensions_fresh_osx_both_types() {
    check_extensions(0);
}
#[test]
fn d3_extension_edges_both_types() {
    check_extensions(1);
    crossing_edges::<f64>();
    crossing_edges::<f32>();
}
#[test]
fn d4_extension_properties_both_types() {
    check_extensions(2);
}
#[test]
#[should_panic(expected = "missing fresh component rows")]
fn d2_extension_replay_rejects_missing_rows() {
    extension_replay::<f64>("f64", 0, "");
}
#[test]
#[ignore = "F5 open: tangent roots differ by one ulp; see docs/sverif/report.md"]
fn d3_ellipsoid_tangent_repeated_root_bits() {
    let roots = ellipsoid_entry_exit([-2.0_f64, 1., 0.], [1., 0., 0.], [1.; 3]).unwrap();
    assert_eq!(roots[0].to_bits(), roots[1].to_bits());
}
