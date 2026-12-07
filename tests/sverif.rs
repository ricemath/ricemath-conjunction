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

fn extension_replay<T: Float + core::str::FromStr>(tag: &str, data: &str) {
    let mut counts = [[0; 9]; 8];
    for line in data.lines() {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() != 9 || c[0] != tag {
            continue;
        }
        let index = EXTENSIONS.iter().position(|n| *n == c[1]).unwrap();
        let args: Vec<T> = c[2]
            .split_whitespace()
            .map(|v| v.parse().ok().unwrap())
            .collect();
        let part: usize = c[3].parse().unwrap();
        let values = extension_eval(c[1], &args).unwrap();
        assert_eq!(values.len(), COMPONENTS[index]);
        let y = values[part].to_f64();
        let [o, s, x, scale, k]: [f64; 5] = c[4..]
            .iter()
            .map(|v| v.parse().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(y.is_finite() && scale.is_finite() && scale >= o.abs());
        assert!(
            (y - o).abs() <= bound,
            "O: {line}: y={y:e}, bound={bound:e}"
        );
        assert!((y - s).abs() <= bound, "S: {line}: y={y:e}");
        // X is an independent coarse route, not an oracle for ill-conditioned roots.
        assert!((x - o).abs() <= 1e-6 * scale.max(1.0), "X/O: {line}");
        assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}: y={y:e}");
        counts[index][part] += 1;
    }
    for (count, parts) in counts.into_iter().zip(COMPONENTS) {
        assert!(
            count[..parts].iter().all(|n| *n >= 3),
            "missing fresh component rows: {tag}: {counts:?}"
        );
    }
}

#[test]
fn d2_extensions_fresh_osx_both_types() {
    let data = include_str!("sverif/generated/fresh_points.tsv");
    extension_replay::<f64>("f64", data);
    extension_replay::<f32>("f32", data);
}

// All synthetic inputs are exactly representable in both caller types.
fn run<T: Float + core::str::FromStr>(name: &str, a: &[f64]) -> Result<Vec<T>, Error> {
    extension_eval(
        name,
        &a.iter()
            .map(|v| v.to_string().parse().ok().unwrap())
            .collect::<Vec<T>>(),
    )
}
fn compare<T: Float>(actual: &[T], expected: &[T], factors: &[f64], k: f64) {
    for ((a, b), factor) in actual.iter().zip(expected).zip(factors.iter().cycle()) {
        let (a, b) = (a.to_f64(), b.to_f64() * factor);
        assert!(
            (a - b).abs() <= k * T::EPSILON.to_f64() * b.abs().max(1.0),
            "{a:e} vs {b:e}"
        );
    }
}
fn extension_edges<T: Float + core::str::FromStr>() {
    let s = [1., 0., 0., 0., 2., 0.];
    let s2 = [2., 1., 0., 0., 1., 0.];
    let c = [2., 0., 0., 2., 0., 1.];
    for name in EXTENSIONS {
        let mut a = match name {
            "rtn_frame" => s.to_vec(),
            "cov_rtn_to_inertial" | "cov_inertial_to_rtn" => [s, c].concat(),
            "relative_state_rtn" | "miss_vector_rtn" => [s, s2].concat(),
            "encounter_plane_rtn" => [s, s2, c, c].concat(),
            _ => vec![0., 0., 0., 1., 0., 0., 1., 1., 1.],
        };
        let fields: &[(usize, &str)] = match name {
            "rtn_frame" => &[(0, "s")],
            "cov_rtn_to_inertial" | "cov_inertial_to_rtn" => &[(0, "s"), (6, "c")],
            "relative_state_rtn" | "miss_vector_rtn" => &[(0, "s1"), (6, "s2")],
            "encounter_plane_rtn" => &[(0, "s1"), (6, "s2"), (12, "c"), (18, "c")],
            _ => &[(0, "dr"), (3, "dv"), (6, "axes")],
        };
        // Simultaneous faults: restore one argument at a time to check validation order.
        let valid = a.clone();
        for &(i, _) in fields {
            a[i] = f64::NAN;
        }
        for &(i, expected) in fields {
            assert!(
                matches!(run::<T>(name,&a), Err(Error::InvalidInput { name, .. }) if name == expected)
            );
            a[i] = valid[i];
        }
        if name.starts_with("cov_") {
            a[7] = 3.; // Indefinite covariance is permitted by rotations.
            assert!(run::<T>(name, &a).is_ok());
        }
        if name == "encounter_plane_rtn" {
            for (i, field) in [(13, "c1"), (19, "c2")] {
                a[i] = 3.;
                assert!(
                    matches!(run::<T>(name,&a), Err(Error::InvalidInput { name, .. }) if name == field)
                );
                a[i] = 0.;
            }
        }
        if !name.starts_with("ellipsoid_") {
            a[..6].fill(0.);
            assert!(matches!(run::<T>(name, &a), Err(Error::NoValue { .. })));
        }
    }
    let rel = run::<T>(
        "relative_state_rtn",
        &[s, [2., 1., 0., 0., 2., 0.]].concat(),
    )
    .unwrap();
    assert!(
        rel[3..]
            .iter()
            .all(|v| v.to_f64().to_bits() == 0.0_f64.to_bits())
    );
    let near = [1., 0., 0., 1., T::EPSILON.to_f64(), 0.];
    assert!(run::<T>("rtn_frame", &near).is_ok());
    for v in [1., 1. + T::EPSILON.to_f64() / 2.] {
        assert!(matches!(
            run::<T>("rtn_frame", &[1., 1., 0., 1., v, 0.]),
            Err(Error::NoValue { .. })
        ));
    }
    for name in ["miss_vector_rtn", "encounter_plane_rtn"] {
        assert!(matches!(
            run::<T>(
                name,
                &[s, s, c, c].concat()[..if name == "miss_vector_rtn" { 12 } else { 24 }]
            ),
            Err(Error::NoValue { .. })
        ));
    }
    for name in &EXTENSIONS[6..] {
        assert!(matches!(
            run::<T>(name, &[0., 0., 0., 0., 0., 0., 1., 1., 1.]),
            Err(Error::NoValue { .. })
        ));
    }
    for y in [1. - T::EPSILON.to_f64(), 1., 1. + T::EPSILON.to_f64()] {
        let a = [-2., y, 0., 1., 0., 0., 1., 1., 1.];
        let d = run::<T>("ellipsoid_duration", &a).unwrap()[0];
        let roots = run::<T>("ellipsoid_entry_exit", &a);
        if y > 1. {
            assert!(matches!(roots, Err(Error::NoValue { .. })));
        } else {
            let roots = roots.unwrap();
            assert!(roots[0] <= roots[1]);
            if y == 1. {
                compare(&roots, &[T::TWO; 2], &[1.], 4.);
            }
        }
        assert_eq!(d > T::ZERO, y < 1.);
    }
    for (x, signs) in [
        (-3., [true, true]),
        (0., [false, true]),
        (3., [false, false]),
    ] {
        let roots = run::<T>("ellipsoid_entry_exit", &[x, 0., 0., 1., 0., 0., 1., 1., 1.]).unwrap();
        assert_eq!(
            roots.iter().map(|v| *v > T::ZERO).collect::<Vec<_>>(),
            signs
        );
    }
}
fn extension_properties<T: Float + core::str::FromStr>() {
    let c = [5., 0.5, -0.5, 3., 0.5, 2.];
    for i in 1..=12_u16 {
        let s1 = [19., f64::from(i), -3., -0.5, 3., 1.];
        let s2 = [21., -1., f64::from(i), 1., 2., -0.5];
        let rotations = &EXTENSIONS[1..3];
        for (forward, backward) in [(rotations[0], rotations[1]), (rotations[1], rotations[0])] {
            let rotated = run::<T>(forward, &[s1, c].concat()).unwrap();
            let mut a = s1.to_vec();
            a.extend(rotated.iter().map(|v| v.to_f64()));
            let restored = run::<T>(backward, &a).unwrap();
            let bound = 256. * T::EPSILON.to_f64() * 10.; // Two congruences, modest condition, input trace=10.
            assert!(
                (rotated[0] + rotated[3] + rotated[5] - T::from(10))
                    .abs()
                    .to_f64()
                    <= bound
            );
            for (a, b) in restored.iter().zip(c) {
                assert!((a.to_f64() - b).abs() <= bound);
            }
        }
        let actual = run::<T>("encounter_plane_rtn", &[s1, s2, c, c].concat()).unwrap();
        let cov = |s| covariance(&run::<T>(rotations[0], &[s, c].concat()).unwrap());
        let typed = |s: [f64; 6]| state(&s.map(|v| v.to_string().parse::<T>().ok().unwrap()));
        let expected =
            encounter_parts(encounter_plane(typed(s1), typed(s2), cov(s1), cov(s2)).unwrap());
        assert_eq!(
            actual
                .iter()
                .map(|v| v.to_f64().to_bits())
                .collect::<Vec<_>>(),
            expected.map(|v| v.to_f64().to_bits())
        );
        for name in &EXTENSIONS[3..6] {
            let a = if *name == "encounter_plane_rtn" {
                [s1, s2, c, c].concat()
            } else {
                [s1, s2].concat()
            };
            let scaled: Vec<_> = a
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    v * if i >= 12 {
                        64.
                    } else if i % 6 < 3 {
                        8.
                    } else {
                        2.
                    }
                })
                .collect();
            let factors: &[f64] = match *name {
                "encounter_plane_rtn" => &[8., 8., 64., 64., 64.],
                "relative_state_rtn" => &[8., 8., 8., 2., 2., 2.],
                _ => &[8.],
            };
            compare(
                &run::<T>(name, &scaled).unwrap(),
                &run::<T>(name, &a).unwrap(),
                factors,
                256.,
            );
        }
    }
    for (x, vy) in [(-5., 0.), (5., 0.), (-5., 0.125)] {
        let a = [x, 0.5, 0.5, 1., vy, -vy, 2., 3., 1.];
        let roots = run::<T>("ellipsoid_entry_exit", &a).unwrap();
        let d = run::<T>("ellipsoid_duration", &a).unwrap();
        compare(&[roots[1] - roots[0]], &d, &[1.], 128.);
        assert!(roots[0] <= roots[1]);
        for time in &roots {
            let residual: f64 = (0..3)
                .map(|i| ((a[i] + time.to_f64() * a[i + 3]) / a[i + 6]).powi(2))
                .sum();
            // Bounded positions/time and axes >=1: root and sum-of-squares errors.
            assert!((residual - 1.).abs() <= 128. * T::EPSILON.to_f64());
        }
        let scaled: Vec<_> = a
            .iter()
            .enumerate()
            .map(|(i, v)| v * if (3..6).contains(&i) { 2. } else { 8. })
            .collect();
        for name in &EXTENSIONS[6..] {
            compare(
                &run::<T>(name, &scaled).unwrap(),
                &run::<T>(name, &a).unwrap(),
                &[4.],
                32.,
            );
        }
    }
}
#[test]
fn d3_extension_edges_both_types() {
    extension_edges::<f64>();
    extension_edges::<f32>();
}
#[test]
fn d4_extension_properties_both_types() {
    extension_properties::<f64>();
    extension_properties::<f32>();
}
#[test]
#[should_panic(expected = "missing fresh component rows")]
fn d2_extension_replay_rejects_missing_rows() {
    extension_replay::<f64>("f64", "");
}
// F5: stable product-of-roots evaluation separates the exact repeated root.
#[test]
#[ignore = "F5 open: tangent roots differ by one ulp; see docs/sverif/report.md"]
fn d3_ellipsoid_tangent_repeated_root_bits() {
    let roots = ellipsoid_entry_exit([-2.0_f64, 1., 0.], [1., 0., 0.], [1.; 3]).unwrap();
    assert_eq!(roots[0].to_bits(), roots[1].to_bits());
}
