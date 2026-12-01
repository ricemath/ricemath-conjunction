//! Checks of the fixture files themselves: both files hold every function of the plan, each
//! value row has a bound, and the hard cases of `PLAN.md` have rows.

use std::fs;

const PLAN: [&str; 14] = [
    "apsis_gap",
    "closest_approach",
    "encounter_duration",
    "encounter_frame",
    "encounter_plane",
    "mahalanobis_2d",
    "normal_centred",
    "normal_interval",
    "pc_chan",
    "pc_equal_area_square",
    "pc_foster",
    "pc_max_small_radius",
    "pc_small_radius",
    "principal_2d",
];

/// The data rows of a fixture file as fields (column line first).
fn rows(name: &str) -> Result<Vec<Vec<String>>, String> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    Ok(text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect())
}

const FILES: [&str; 2] = ["values.tsv", "values_f32.tsv"];

#[test]
fn both_files_hold_the_plan() {
    for name in FILES {
        let t = rows(name).unwrap();
        let mut names: Vec<&str> = t[1..].iter().map(|r| r[0].as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names, PLAN, "{name}");
    }
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for name in FILES {
        let t = rows(name).unwrap();
        let col = |c: &str| t[0].iter().position(|x| x == c).unwrap();
        let (e, o, s, k) = (col("error"), col("o"), col("scale"), col("k"));
        for r in &t[1..] {
            if r[e] == "-" {
                let (ov, sv, kv): (f64, f64, f64) = (
                    r[o].parse().unwrap(),
                    r[s].parse().unwrap(),
                    r[k].parse().unwrap(),
                );
                assert!(
                    kv >= 32.0 && sv >= ov.abs() && sv.is_finite(),
                    "{name}: {r:?}"
                );
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{name}: {r:?}");
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{name}: {r:?}"
                );
            }
        }
    }
}

/// The hard cases of `PLAN.md` have value rows in the f64 file: a small miss far from the
/// start, a zero miss vector (the frame rule), a thin covariance, a far tail and a short
/// interval of the normal mass, a deep tail and a radius much larger than the deviations for
/// Foster's integral, and a path that only touches the screening sphere.
#[test]
fn the_hard_cases_have_rows() {
    let t = rows("values.tsv").unwrap();
    let col = |c: &str| t[0].iter().position(|x| x == c).unwrap();
    let (f, a, er) = (col("function"), col("args"), col("error"));
    let has = |function: &str, i: usize, v: f64| {
        t[1..].iter().any(|r| {
            r[f] == function
                && r[er] == "-"
                && r[a]
                    .split(' ')
                    .nth(i)
                    .and_then(|x| x.parse::<f64>().ok())
                    .is_some_and(|x| x.to_bits() == v.to_bits())
        })
    };
    assert!(has("closest_approach", 7, 1e-3) && has("encounter_frame", 7, 1e-12));
    assert!(has("encounter_frame", 6, 10.0) && has("encounter_plane", 6, 10.0));
    assert!(has("principal_2d", 2, 1e-20) && has("principal_2d", 1, 0.5 - 1e-12));
    assert!(has("normal_interval", 0, 30.0) && has("normal_interval", 1, 1.0 + 1e-10));
    assert!(has("normal_centred", 1, 8.566_853_739_155_889e-5));
    assert!(has("pc_foster", 0, 30.0) && has("pc_foster", 2, 1e-4) && has("pc_chan", 0, 30.0));
    assert!(has("pc_equal_area_square", 4, 0.01) && has("mahalanobis_2d", 3, 0.999));
    assert!(has("encounter_duration", 0, 1.0 - 1.0 / 1_073_741_824.0));
}
