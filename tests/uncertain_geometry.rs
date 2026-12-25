//! Given the geometry functions, when the `_u` and `_propagate` forms run, then they match the
//! 50-digit reference rows (`tests/data/uncertain_geometry.tsv`), follow the seam rule, and give
//! the `near_limit` warning and the unavailable output.
use ricemath_conjunction::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_conjunction::uncertain_geometry as g;
use std::fs;

fn numbers(text: &str) -> Vec<f64> {
    text.split_whitespace()
        .map(|s| s.parse::<f64>().expect("number"))
        .collect()
}

fn ar1<const N: usize>(rho: f64) -> [[f64; N]; N] {
    let mut m = [[1.0; N]; N];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, c) in row.iter_mut().enumerate() {
            if i != j {
                *c = rho.powi(i32::try_from(i.abs_diff(j)).unwrap());
            }
        }
    }
    m
}

fn arr<const N: usize>(v: &[f64]) -> [f64; N] {
    v.try_into().expect("length")
}

fn close(got: &[f64], expected: &[f64], tol: f64, what: &str) {
    assert_eq!(got.len(), expected.len(), "{what}");
    let top = expected.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
    for (a, b) in got.iter().zip(expected) {
        assert!((a - b).abs() <= tol * top + 1e-300, "{what}: {a} != {b}");
    }
}

fn check<const N: usize, const M: usize>(out: &g::Multi<f64, N, M>, cells: &[&str], name: &str) {
    close(&out.value, &numbers(cells[4]), 1e-12, name);
    let jac: Vec<f64> = out.jacobian.iter().flatten().copied().collect();
    close(&jac, &numbers(cells[5]), 1e-6, name);
    let cov: Vec<f64> = out.covariance.iter().flatten().copied().collect();
    close(&cov, &numbers(cells[6]), 1e-6, name);
    close(&out.std_dev, &numbers(cells[7]), 1e-6, name);
}

macro_rules! replay {
    ($cells:expr, $n:literal, $p:path, $u:path) => {{
        let cells = $cells;
        let v = arr::<$n>(&numbers(cells[2]));
        let s = arr::<$n>(&numbers(cells[3]));
        let rho: f64 = cells[1].parse().unwrap();
        let corr = (rho > 0.0).then(|| ar1::<$n>(rho));
        let out = $p(v, s, corr).unwrap();
        check(&out, cells, cells[0]);
        if corr.is_none() {
            let measured =
                $u(core::array::from_fn(|i| Measured::new(v[i], s[i]).unwrap())).unwrap();
            assert_eq!(measured, out, "{}", cells[0]);
        }
    }};
}

#[test]
fn correlated_case_matches_the_reference_row() {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/uncertain_geometry.tsv"
    ))
    .unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        seen.insert(c[0].to_string());
        replay_row(&c);
    }
    assert_eq!(seen.len(), 12);
}

fn replay_row(c: &[&str]) {
    {
        match c[0] {
            "closest_approach" => {
                replay!(c, 12, g::closest_approach_propagate, g::closest_approach_u);
            }
            "encounter_frame" => {
                replay!(c, 12, g::encounter_frame_propagate, g::encounter_frame_u);
            }
            "rtn_frame" => {
                replay!(c, 6, g::rtn_frame_propagate, g::rtn_frame_u);
            }
            "cov_rtn_to_inertial" => {
                replay!(
                    c,
                    12,
                    g::cov_rtn_to_inertial_propagate,
                    g::cov_rtn_to_inertial_u
                );
            }
            "cov_inertial_to_rtn" => {
                replay!(
                    c,
                    12,
                    g::cov_inertial_to_rtn_propagate,
                    g::cov_inertial_to_rtn_u
                );
            }
            "encounter_plane_rtn" => {
                replay!(
                    c,
                    24,
                    g::encounter_plane_rtn_propagate,
                    g::encounter_plane_rtn_u
                );
            }
            "encounter_plane" => {
                replay!(c, 24, g::encounter_plane_propagate, g::encounter_plane_u);
            }
            _ => replay_rest(c),
        }
    }
}

fn replay_rest(c: &[&str]) {
    match c[0] {
        "relative_state_rtn" => {
            replay!(
                c,
                12,
                g::relative_state_rtn_propagate,
                g::relative_state_rtn_u
            );
        }
        "miss_vector_rtn" => {
            replay!(c, 12, g::miss_vector_rtn_propagate, g::miss_vector_rtn_u);
        }
        "mahalanobis_2d" => {
            replay!(c, 5, g::mahalanobis_2d_propagate, g::mahalanobis_2d_u);
        }
        "ellipsoid_entry_exit" => {
            replay!(
                c,
                9,
                g::ellipsoid_entry_exit_propagate,
                g::ellipsoid_entry_exit_u
            );
        }
        "ellipsoid_duration" => {
            replay!(
                c,
                9,
                g::ellipsoid_duration_propagate,
                g::ellipsoid_duration_u
            );
        }
        other => panic!("unknown row {other}"),
    }
}

#[test]
fn full_output_covariance_is_symmetric_and_matches_std_dev() {
    let v = [
        7000.0, 0.0, 0.0, 0.0, 7.5, 0.0, 7001.0, 2.0, 0.5, 0.0, 7.0, 0.1,
    ];
    let s = v.map(|x: f64| 1e-3 * x.abs().max(1.0));
    let out = g::encounter_frame_propagate(v, s, Some(ar1::<12>(0.5))).unwrap();
    for (i, row) in out.covariance.iter().enumerate() {
        for (j, c) in row.iter().enumerate() {
            assert!((c - out.covariance[j][i]).abs() <= 1e-12 * c.abs() + 1e-300);
        }
        assert!((row[i].sqrt() - out.std_dev[i]).abs() <= 1e-12 * out.std_dev[i]);
    }
}

#[test]
fn seam_case_zero_miss_has_no_frame_derivative() {
    // Relative position along the relative velocity: the miss is zero and the fallback axis is used.
    let v = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    for r in [
        g::encounter_frame_propagate(v, [0.0; 12], None).map(|_| ()),
        g::encounter_plane_rtn_propagate(
            [
                7000.0, 0.0, 0.0, 0.0, 7.5, 0.0, 7000.0, 0.0, 0.0, 0.0, 7.0, 0.0, 1.0, 0.0, 0.0,
                1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0,
            ],
            [0.0; 24],
            None,
        )
        .map(|_| ()),
    ] {
        assert!(matches!(r, Err(UncertainError::Unavailable(_))), "{r:?}");
    }
    // The miss itself is a corner at zero: a value with a near_limit warning.
    let w = g::closest_approach_propagate(
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        [0.0; 12],
        None,
    )
    .unwrap();
    assert_eq!(w.warning.unwrap().kind, WarningKind::NearLimit);
}

#[test]
fn near_limit_and_unavailable_outputs() {
    let hit = [-300.0, 10.0, 0.0, 10.0, 0.0, 0.0, 200.0, 150.0, 100.0];
    // dr_y near the tangent plane (|y| = 150): the uncertainty reaches the miss.
    let near = [-300.0, 149.0, 0.0, 10.0, 0.0, 0.0, 200.0, 150.0, 100.0];
    let mut s = [0.0; 9];
    s[1] = 1.0;
    assert!(
        g::ellipsoid_entry_exit_propagate(hit, s, None)
            .unwrap()
            .warning
            .is_none()
    );
    let w = g::ellipsoid_entry_exit_propagate(near, s, None)
        .unwrap()
        .warning
        .unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "dr_y"));
    // Exactly at the tangent: the stencil leaves the domain, so there is no output.
    let tangent = [-300.0, 150.0, 0.0, 10.0, 0.0, 0.0, 200.0, 150.0, 100.0];
    assert!(matches!(
        g::ellipsoid_entry_exit_propagate(tangent, [0.0; 9], None),
        Err(UncertainError::Unavailable(_))
    ));
    // A miss: the plain error for entry/exit; zero with a warning for the duration.
    let miss = [-300.0, 400.0, 0.0, 10.0, 0.0, 0.0, 200.0, 150.0, 100.0];
    assert!(matches!(
        g::ellipsoid_entry_exit_propagate(miss, s, None),
        Err(UncertainError::Plain(_))
    ));
    let d = g::ellipsoid_duration_propagate(miss, s, None).unwrap();
    assert_eq!((d.value, d.std_dev), ([0.0], [0.0]));
    assert!(d.warning.is_some());
    // Mahalanobis: a singular covariance has no value; a zero distance is a corner.
    assert!(g::mahalanobis_2d_propagate([1.0, 1.0, 1.0, 1.0, 1.0], [0.0; 5], None).is_err());
    let z = g::mahalanobis_2d_propagate([0.0, 0.0, 2.0, 0.0, 2.0], [0.1; 5], None).unwrap();
    assert!(z.warning.is_some());
    // Bad deviation and correlation are rejected.
    assert!(matches!(
        g::mahalanobis_2d_propagate([1.0, 1.0, 2.0, 0.0, 2.0], [-1.0; 5], None),
        Err(UncertainError::BadStdDev { .. })
    ));
}

#[test]
fn f32_forms_run() {
    let v = [7000.0_f32, 0.0, 0.0, 0.0, 7.5, 0.0];
    let out = g::rtn_frame_propagate(v, [0.1; 6], None).unwrap();
    assert_eq!(out.value[0].to_bits(), 1.0_f32.to_bits());
    assert!(out.std_dev.iter().all(|s| s.is_finite()));
}
