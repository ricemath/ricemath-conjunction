//! Given the scope page and the C header, when `tools/check_scope_header.py` runs, then it passes;
//! given a copy of the header with one form removed, then it fails and names the function.
#![cfg(unix)]

mod tool_present;
use tool_present::tool_present;

use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(extra: &[&std::ffi::OsStr]) -> Output {
    Command::new("python3")
        .args(["-I", "tools/check_scope_header.py"])
        .args(extra)
        .current_dir(root())
        .output()
        .expect("run python3")
}

const GEOMETRY: [&str; 12] = [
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

/// Scenario: gate check passes on the real header.
#[test]
fn gate_check_passes_on_the_real_header() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = run(&[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let header =
        std::fs::read_to_string(root().join("capi/include/ricemath_conjunction_uncertain.h"))
            .expect("read the header");
    for name in GEOMETRY {
        for text in [
            format!("rm_conjunction_{name}_propagate("),
            format!("rm_conjunction_{name}_propagate_f32("),
        ] {
            assert!(header.contains(&text), "{text}");
        }
    }
}

/// Scenario: the Rust-only tail form has an explicit C-header exemption.
#[test]
fn rust_only_tail_form_is_reported_as_a_c_header_exemption() {
    // Given the Rust-only tail form, when the header check runs, then it reports the C exemption.
    if !tool_present("python3", "--version") {
        return;
    }
    let out = run(&[]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("mahalanobis_3d_tail: Rust-only uncertainty form"),
        "{stdout}"
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Scenario: gate check fails when a form is removed (the real header is not changed).
#[test]
fn gate_check_fails_when_a_form_is_removed() {
    if !tool_present("python3", "--version") {
        return;
    }
    let real = root().join("capi/include/ricemath_conjunction_uncertain.h");
    let before = std::fs::read(&real).expect("read the header");
    let text = String::from_utf8(before.clone()).expect("utf-8");
    let dir = std::env::temp_dir().join(format!("scope-header-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create a folder");
    for name in GEOMETRY {
        let kept: Vec<&str> = text
            .lines()
            .filter(|l| !l.contains(&format!("rm_conjunction_{name}_propagate")))
            .collect();
        let copy = dir.join("copy.h");
        std::fs::write(&copy, kept.join("\n")).expect("write the copy");
        let out = run(&["--header".as_ref(), copy.as_os_str()]);
        assert!(!out.status.success(), "{name}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains(&format!("{name}: in scope")), "{name}: {err}");
    }
    let one_wide = dir.join("wide.h");
    let kept: Vec<&str> = text
        .lines()
        .filter(|l| !l.contains("rm_conjunction_rtn_frame_propagate("))
        .collect();
    std::fs::write(&one_wide, kept.join("\n")).expect("write the copy");
    let out = run(&["--header".as_ref(), one_wide.as_os_str()]);
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("rtn_frame: the propagate form is missing in f64")
    );
    assert_eq!(std::fs::read(&real).expect("read the header"), before);
    assert!(run(&["--self-test".as_ref()]).status.success());
}
