//! Checks the C release workflow file and the matching section of docs/c-api.md.

use std::fs;

const WORKFLOW: &str = "../.github/workflows/c-release.yml";
const DOC: &str = "../docs/c-api.md";

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

/// Returns the first problem found in a workflow text, or None.
fn check_workflow(w: &str) -> Option<String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch"] {
        if !w.contains(t) {
            return Some(format!("trigger missing: {t}"));
        }
    }
    for line in w.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap().trim();
        let sha = spec.split('@').nth(1).unwrap_or("");
        let sha = sha.split_whitespace().next().unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(format!("unpinned action: {line}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "SHA256SUMS.txt",
    ] {
        if !w.contains(t) {
            return Some(format!("missing: {t}"));
        }
    }
    let release = w.split("\n  release:").nth(1).unwrap_or("");
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .unwrap_or("");
    if !cond.contains("github.event_name == 'push'") || cond.contains("workflow_dispatch") {
        return Some("release job is not gated on push".to_string());
    }
    None
}

#[test]
fn workflow_passes_the_check() {
    assert_eq!(check_workflow(&read(WORKFLOW)), None);
}

#[test]
fn check_fails_when_a_pin_is_removed() {
    let w = read(WORKFLOW).replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    assert!(check_workflow(&w).is_some());
}

#[test]
fn check_fails_when_release_can_run_on_dispatch() {
    let w = read(WORKFLOW).replacen(
        "github.event_name == 'push'",
        "github.event_name == 'workflow_dispatch'",
        1,
    );
    assert!(check_workflow(&w).is_some());
}

#[test]
fn docs_have_the_prebuilt_section() {
    let d = read(DOC);
    for t in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-conjunction/releases",
        "ricemath-conjunction-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(d.contains(t), "docs/c-api.md lacks {t}");
    }
}
