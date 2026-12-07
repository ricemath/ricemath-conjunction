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
    let [rx, ry, rz, vx, vy, vz] = a.try_into().unwrap();
    State {
        r: [rx, ry, rz],
        v: [vx, vy, vz],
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

fn invalid<T: Copy>(result: Result<T, Error>, expected: &str) {
    assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
}

fn no_value<T: Copy>(result: Result<T, Error>) {
    assert!(matches!(result, Err(Error::NoValue { .. })));
}

fn rtn_edges<T: Float>() {
    let s = State {
        r: [T::ONE, T::ZERO, T::ZERO],
        v: [T::ZERO, T::TWO, T::ZERO],
    };
    let zero = State {
        r: [T::ZERO; 3],
        v: [T::ZERO; 3],
    };
    let bad = State {
        r: [T::NAN; 3],
        ..s
    };
    let c = Cov3 {
        xx: T::TWO,
        xy: T::ZERO,
        xz: T::ZERO,
        yy: T::TWO,
        yz: T::ZERO,
        zz: T::ONE,
    };
    let bad_c = Cov3 {
        xx: -T::ONE,
        xy: T::NAN,
        ..c
    };
    let indefinite = Cov3 {
        xy: T::from(3),
        ..c
    };
    // Rotation permits indefinite covariances; encounter projection validates the rotated sum inputs.
    for rotate in [cov_rtn_to_inertial::<T>, cov_inertial_to_rtn::<T>] {
        invalid(rotate(bad, bad_c), "s");
        invalid(rotate(zero, bad_c), "c");
        assert!(rotate(s, indefinite).is_ok());
        no_value(rotate(zero, c));
    }
    let s2 = State {
        r: [T::TWO, T::ONE, T::ZERO],
        v: [T::ZERO, T::ONE, T::ZERO],
    };
    invalid(encounter_plane_rtn(bad, bad, bad_c, bad_c), "s1");
    invalid(encounter_plane_rtn(zero, bad, bad_c, bad_c), "s2");
    invalid(encounter_plane_rtn(s, zero, bad_c, bad_c), "c");
    invalid(encounter_plane_rtn(s, s2, indefinite, c), "c1");
    invalid(encounter_plane_rtn(s, s2, c, indefinite), "c2");
    {
        let project = relative_state_rtn::<T>;
        invalid(project(bad, bad), "s1");
        invalid(project(zero, bad), "s2");
        no_value(project(zero, s));
    }
    invalid(miss_vector_rtn(bad, bad), "s1");
    invalid(miss_vector_rtn(zero, bad), "s2");
    no_value(miss_vector_rtn(zero, s));
    no_value(miss_vector_rtn(s, s));
    no_value(encounter_plane_rtn(s, s, c, c));
    // Equal velocities project to zero, even with nonzero relative position: no omega cross dr.
    let rel = relative_state_rtn(s, State { r: s2.r, ..s }).unwrap();
    for v in rel.v {
        assert_eq!(v.to_f64().to_bits(), 0.0_f64.to_bits());
    }
    let near_state = State {
        r: s.r,
        v: [T::ONE, T::EPSILON, T::ZERO],
    };
    let f = rtn_frame(near_state).unwrap();
    assert_eq!(f.z[2].to_f64().to_bits(), 1.0_f64.to_bits());
    no_value(rtn_frame(State { v: s.r, ..s }));
    // This angular separation survives f64 but rounds away in f32 (D3.19 subset).
    let r = T::ONE + T::EPSILON / T::TWO;
    no_value(rtn_frame(State {
        r: [T::ONE, T::ONE, T::ZERO],
        v: [T::ONE, r, T::ZERO],
    }));
}

fn ellipsoid_edges<T: Float>() {
    let axes = [T::ONE; 3];
    let velocity = [T::ONE, T::ZERO, T::ZERO];
    {
        let evaluate = ellipsoid_entry_exit::<T>;
        invalid(evaluate([T::NAN; 3], [T::NAN; 3], [T::ZERO; 3]), "dr");
        invalid(evaluate([T::ZERO; 3], [T::NAN; 3], [T::ZERO; 3]), "dv");
        invalid(evaluate([T::ZERO; 3], [T::ZERO; 3], [T::ZERO; 3]), "axes");
        no_value(evaluate([T::ZERO; 3], [T::ZERO; 3], axes));
    }
    invalid(
        ellipsoid_duration([T::NAN; 3], [T::NAN; 3], [T::ZERO; 3]),
        "dr",
    );
    invalid(
        ellipsoid_duration([T::ZERO; 3], [T::NAN; 3], [T::ZERO; 3]),
        "dv",
    );
    invalid(
        ellipsoid_duration([T::ZERO; 3], [T::ZERO; 3], [T::ZERO; 3]),
        "axes",
    );
    no_value(ellipsoid_duration([T::ZERO; 3], [T::ZERO; 3], axes));
    for y in [T::ONE - T::EPSILON, T::ONE, T::ONE + T::EPSILON] {
        let p = [-T::TWO, y, T::ZERO];
        let duration = ellipsoid_duration(p, velocity, axes).unwrap();
        if y > T::ONE {
            no_value(ellipsoid_entry_exit(p, velocity, axes));
            assert!(duration.abs() <= T::ZERO);
        } else {
            let roots = ellipsoid_entry_exit(p, velocity, axes).unwrap();
            assert!(roots[0] <= roots[1]);
            if y < T::ONE {
                assert!(duration > T::ZERO);
            } else {
                for root in roots {
                    near(root, T::TWO, 4.0);
                }
                assert!(duration.abs() <= T::ZERO);
            }
        }
    }
    for (x, signs) in [
        (-T::from(3), [true, true]),
        (T::ZERO, [false, true]),
        (T::from(3), [false, false]),
    ] {
        let roots = ellipsoid_entry_exit([x, T::ZERO, T::ZERO], velocity, axes).unwrap();
        assert_eq!(roots.map(|v| v > T::ZERO), signs);
    }
}

#[test]
fn d3_extension_edges_both_types() {
    rtn_edges::<f64>();
    rtn_edges::<f32>();
    ellipsoid_edges::<f64>();
    ellipsoid_edges::<f32>();
    assert!(
        rtn_frame(State {
            r: [1.0_f64, 1.0, 0.0],
            v: [1.0, 1.0 + f64::from(f32::EPSILON) / 2.0, 0.0]
        })
        .is_ok()
    );
}

// F5: exact tangency has a repeated root, but the product-of-roots evaluation separates it.
#[test]
#[ignore = "F5 open: tangent roots differ by one ulp; see docs/sverif/report.md"]
fn d3_ellipsoid_tangent_repeated_root_bits() {
    let roots = ellipsoid_entry_exit([-2.0_f64, 1.0, 0.0], [1.0, 0.0, 0.0], [1.0; 3]).unwrap();
    assert_eq!(roots[0].to_bits(), roots[1].to_bits());
}

fn near<T: Float>(actual: T, expected: T, factor: f64) {
    let (a, b) = (actual.to_f64(), expected.to_f64());
    assert!(
        (a - b).abs() <= factor * T::EPSILON.to_f64() * b.abs().max(1.0),
        "{a:e} vs {b:e}"
    );
}

fn frame_properties<T: Float>(s: State<T>) {
    let f = rtn_frame(s).unwrap();
    let dot = |a: [T; 3], b: [T; 3]| {
        a.into_iter()
            .zip(b)
            .map(|(a, b)| a.to_f64() * b.to_f64())
            .sum::<f64>()
    };
    let bound = 32.0 * T::EPSILON.to_f64();
    for axis in [f.x, f.y, f.z] {
        assert!((dot(axis, axis) - 1.0).abs() <= bound);
    }
    for (a, b) in [(f.x, f.y), (f.y, f.z), (f.z, f.x)] {
        assert!(dot(a, b).abs() <= bound);
    }
    let ([a, b, c], [d, e, g]) = (f.x, f.y);
    let cross = [b * g - c * e, c * d - a * g, a * e - b * d];
    for (a, b) in cross.into_iter().zip(f.z) {
        near(a, b, 32.0);
    }
}

#[test]
#[should_panic(expected = "missing fresh component rows")]
fn d2_extension_replay_rejects_missing_rows() {
    extension_replay::<f64>("f64", "");
}

type Rotate<T> = fn(State<T>, Cov3<T>) -> Result<Cov3<T>, Error>;

fn extension_properties<T: Float>() {
    let c = covariance(&[T::from(5), T::HALF, -T::HALF, T::from(3), T::HALF, T::TWO]);
    for i in 1..=12_u16 {
        let s1 = State {
            r: [T::from(19), T::from(i), -T::from(3)],
            v: [-T::HALF, T::from(3), T::ONE],
        };
        let s2 = State {
            r: [T::from(21), -T::ONE, T::from(i)],
            v: [T::ONE, T::TWO, -T::HALF],
        };
        frame_properties(s1);
        // Each rotation uses two matrix products; inverse residual is bounded by
        // 256 eps times the input trace (positive definite, modest condition).
        let trace = c.xx + c.yy + c.zz;
        let rotations: [(Rotate<T>, Rotate<T>); 2] = [
            (cov_rtn_to_inertial::<T>, cov_inertial_to_rtn::<T>),
            (cov_inertial_to_rtn::<T>, cov_rtn_to_inertial::<T>),
        ];
        for (forward, backward) in rotations {
            let rotated = forward(s1, c).unwrap();
            let restored = backward(s1, rotated).unwrap();
            let bound = 256.0 * T::EPSILON.to_f64() * trace.to_f64();
            assert!(
                (rotated.xx + rotated.yy + rotated.zz - trace)
                    .abs()
                    .to_f64()
                    <= bound
            );
            for (a, b) in cov_parts(restored).into_iter().zip(cov_parts(c)) {
                assert!((a - b).abs().to_f64() <= bound);
            }
        }
        let actual = encounter_plane_rtn(s1, s2, c, c).unwrap();
        let expected = encounter_plane(
            s1,
            s2,
            cov_rtn_to_inertial(s1, c).unwrap(),
            cov_rtn_to_inertial(s2, c).unwrap(),
        )
        .unwrap();
        assert_eq!(
            encounter_parts(actual).map(|v| v.to_f64().to_bits()),
            encounter_parts(expected).map(|v| v.to_f64().to_bits())
        );
        // L' = 8 L, t' = 4 t: r -> 8r, v -> 2v, covariance -> 64C.
        let scale_state = |s: State<T>| State {
            r: s.r.map(|v| v * T::from(8)),
            v: s.v.map(|v| v * T::TWO),
        };
        let scaled_c = covariance(&cov_parts(c).map(|v| v * T::from(64)));
        let scaled =
            encounter_plane_rtn(scale_state(s1), scale_state(s2), scaled_c, scaled_c).unwrap();
        for (a, b) in encounter_parts(scaled).into_iter().zip(
            encounter_parts(actual)
                .into_iter()
                .zip([8_u16, 8, 64, 64, 64]),
        ) {
            near(a, b.0 * T::from(b.1), 256.0);
        }
        let rel = relative_state_rtn(s1, s2).unwrap();
        let scaled_rel = relative_state_rtn(scale_state(s1), scale_state(s2)).unwrap();
        for (a, b) in scaled_rel.r.into_iter().zip(rel.r) {
            near(a, b * T::from(8), 128.0);
        }
        for (a, b) in scaled_rel.v.into_iter().zip(rel.v) {
            near(a, b * T::TWO, 128.0);
        }
        let miss = miss_vector_rtn(s1, s2).unwrap();
        let scaled_miss = miss_vector_rtn(scale_state(s1), scale_state(s2)).unwrap();
        for (a, b) in scaled_miss.into_iter().zip(miss) {
            near(a, b * T::from(8), 128.0);
        }
    }
}

fn ellipsoid_properties<T: Float>() {
    let axes = [T::TWO, T::from(3), T::ONE];
    for (sign, velocity) in [
        (-T::ONE, [T::ONE, T::ZERO, T::ZERO]),
        (T::ONE, [T::ONE, T::ZERO, T::ZERO]),
        (-T::ONE, [T::ONE, T::ONE / T::from(8), -T::ONE / T::from(8)]),
    ] {
        let p = [sign * T::from(5), T::HALF, T::HALF];
        let roots = ellipsoid_entry_exit(p, velocity, axes).unwrap();
        let duration = ellipsoid_duration(p, velocity, axes).unwrap();
        near(roots[1] - roots[0], duration, 128.0);
        for time in roots {
            let residual: f64 = p
                .into_iter()
                .zip(velocity)
                .zip(axes)
                .map(|((r, v), a)| ((r.to_f64() + time.to_f64() * v.to_f64()) / a.to_f64()).powi(2))
                .sum();
            // Bounded positions/time and axes >=1: root, multiply/add and
            // sum-of-squares errors are covered by 128 eps in this family.
            assert!((residual - 1.0).abs() <= 128.0 * T::EPSILON.to_f64());
        }
        let scaled_roots = ellipsoid_entry_exit(
            p.map(|v| v * T::from(8)),
            velocity.map(|v| v * T::TWO),
            axes.map(|v| v * T::from(8)),
        )
        .unwrap();
        for (a, b) in scaled_roots.into_iter().zip(roots) {
            near(a, b * T::from(4), 32.0);
        }
        let scaled_duration = ellipsoid_duration(
            p.map(|v| v * T::from(8)),
            velocity.map(|v| v * T::TWO),
            axes.map(|v| v * T::from(8)),
        )
        .unwrap();
        near(scaled_duration, duration * T::from(4), 32.0);
    }
}

#[test]
fn d4_extension_properties_both_types() {
    extension_properties::<f64>();
    extension_properties::<f32>();
    ellipsoid_properties::<f64>();
    ellipsoid_properties::<f32>();
}
