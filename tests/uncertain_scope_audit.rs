//! Given the 12 audited functions, when the scope page and the sources are read, then each name has
//! exactly one row, marked as having Rust forms, and the C header has the propagate form in f64 and f32.
use std::fs;

const NAMES: [&str; 12] = [
    "closest_approach",
    "cov_inertial_to_rtn",
    "cov_rtn_to_inertial",
    "ellipsoid_duration",
    "ellipsoid_entry_exit",
    "encounter_frame",
    "encounter_plane",
    "encounter_plane_rtn",
    "mahalanobis_2d",
    "miss_vector_rtn",
    "relative_state_rtn",
    "rtn_frame",
];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file")
}

fn sources() -> String {
    let mut all = String::new();
    for e in fs::read_dir(format!("{}/src", env!("CARGO_MANIFEST_DIR"))).expect("src") {
        let p = e.expect("entry").path();
        if p.extension().is_some_and(|x| x == "rs") {
            all.push_str(&fs::read_to_string(p).expect("source"));
        }
    }
    all
}

#[test]
fn each_named_function_has_one_audit_result() {
    let doc = read("docs/uncertainty-scope.md");
    for n in NAMES {
        let key = format!("| `{n}` | ");
        let rows: Vec<&str> = doc.lines().filter(|l| l.starts_with(&key)).collect();
        assert_eq!(rows.len(), 1, "{n}");
        assert!(
            rows[0].contains("has Rust _u and _propagate forms"),
            "{}",
            rows[0]
        );
    }
}

#[test]
fn rust_forms_exist_and_capi_has_them() {
    let src = sources();
    let hdr = read("capi/include/ricemath_conjunction_uncertain.h");
    for n in NAMES {
        assert!(
            src.contains(&format!("pub fn {n}(")) || src.contains(&format!("pub fn {n}<")),
            "{n}"
        );
        for suffix in ["_u", "_propagate"] {
            assert!(src.contains(&format!("{n}{suffix}")), "{n}{suffix}");
        }
        for form in [
            format!("rm_conjunction_{n}_propagate("),
            format!("rm_conjunction_{n}_propagate_f32("),
        ] {
            assert!(hdr.contains(&form), "{form}");
        }
    }
}

#[test]
fn out_items_have_a_technical_reason() {
    let doc = read("docs/uncertainty-scope.md");
    for l in doc.lines().filter(|l| l.contains(" | not in scope | ")) {
        assert!(!l.to_lowercase().contains("not written yet"), "{l}");
    }
}
