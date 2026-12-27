//! Checks the C release workflow file and the matching section of docs/c-api.md.

use std::fs;

const WORKFLOW: &str = "../.github/workflows/c-release.yml";
const DOC: &str = "../docs/c-api.md";

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

/// Returns the first problem found in a workflow text, or None.
fn check_workflow(w: &str) -> Option<String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch"] {
        if !w.contains(t) {
            return Some(format!("trigger missing: {t}"));
        }
    }
    for line in w.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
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

#[test]
fn workflow_ships_both_headers() {
    let w = read(WORKFLOW);
    for t in [
        "LIB_HEADER_UNCERTAIN: ricemath_conjunction_uncertain.h",
        "LIB_HEADER_TYPES: ricemath_measured_types.h",
        "capi/include/\"$LIB_HEADER_UNCERTAIN\"",
        "grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt",
        "capi/tests/measured_compat.c",
        "capi/tests/measured_compat.cpp",
    ] {
        assert!(w.contains(t), "workflow lacks {t}");
    }
}

#[test]
fn uncertainty_section_comes_last_with_its_parts() {
    let d = read(DOC);
    let plain = d.find("## Prebuilt archives").unwrap_or(usize::MAX);
    let tail_at = d.find("## Numbers with an uncertainty").unwrap_or(0);
    assert!(plain < tail_at, "section missing or before the plain part");
    let tail = d.get(tail_at..).unwrap_or("");
    let tail = tail.split("\n## Technical notes").next().unwrap_or("");
    assert_eq!(
        tail.matches("\n## ").count(),
        0,
        "the section is not the last"
    );
    let order = [
        "rm_conjunction_normal_upper_tail(",
        "rm_conjunction_normal_upper_tail_u(",
        "Units of the standard deviation",
        "temperature",
        "near_limit",
        "Unavailable",
        "Error:",
        "_propagate(",
    ];
    let mut at = 0;
    for t in order {
        let p = tail.get(at..).and_then(|s| s.find(t));
        assert!(p.is_some(), "section lacks {t} in order");
        at += p.unwrap_or(0);
    }
}

/// The build matrix entries as (target, level) pairs, read from the text of the workflow.
fn matrix_entries(w: &str) -> Vec<(String, String)> {
    let mut entries = Vec::new();
    let mut target = String::new();
    for line in w.lines() {
        let line = line.trim();
        if let Some(t) = line.strip_prefix("- target: ") {
            target = t.to_string();
        } else if let Some(l) = line.strip_prefix("level: ") {
            entries.push((target.clone(), l.to_string()));
        }
    }
    entries
}

#[test]
fn matrix_has_ten_entries_with_levels() {
    let e = matrix_entries(&read(WORKFLOW));
    assert_eq!(e.len(), 10, "{e:?}");
    let base = e.iter().filter(|(_, l)| l == "baseline").count();
    assert_eq!(base, 6);
    assert!(e.contains(&("aarch64-pc-windows-msvc".into(), "baseline".into())));
    for t in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for l in ["x86-64-v3", "x86-64-v4"] {
            assert!(e.contains(&(t.into(), l.into())), "{t} {l}");
        }
    }
    assert!(read(WORKFLOW).contains("os: windows-11-arm"));
}

#[test]
fn level_builds_turn_fma_off_and_are_replayed() {
    let w = read(WORKFLOW);
    for t in [
        "RUSTFLAGS=\"-C target-cpu=$LEVEL -C target-feature=-fma\"",
        "test_replay.py",
        "python/pyrmathconjunction/_lib/",
        "--example \"$LIB_REPLAY_EXAMPLE\"",
        "built and not run",
        "tests/c-archives/cpu.rs",
        "-arch=$arch -host_arch=$arch",
        "Microsoft.VisualStudio.Component.VC.Tools.ARM64",
        "name: c-archive-${{ matrix.target }}-${{ matrix.level }}",
        "test \"${#archives[@]}\" -eq 10",
    ] {
        assert!(w.contains(t), "workflow lacks {t}");
    }
    assert!(!w.contains("target-cpu=native"));
    assert!(!w.contains("-arch=x64 "));
}

#[test]
fn docs_list_the_archives_with_the_normal_one_first() {
    let d = read(DOC);
    let at = |t: &str| d.find(t).unwrap_or(usize::MAX);
    let normal = at("| `ricemath-conjunction-capi-<version>-x86_64-unknown-linux-gnu` |");
    let level = at("-x86_64-unknown-linux-gnu-x86-64-v3` |");
    assert!(normal < level, "normal archive is not first");
    assert!(at("aarch64-pc-windows-msvc") < usize::MAX);
    assert!(d.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(d.contains("A program stops on a processor below the level"));
}
