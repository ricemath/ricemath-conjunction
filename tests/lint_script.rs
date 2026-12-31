//! `tools/lint.sh` picks the languages of a change, names a language with a finding and fails on a missing tool.
//! The tests use a temporary git repository and a small PATH of fake linters, so they need no real tool.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The unpacked crate omits `tools/gate.d/`, which owns this repository check.
fn script() -> Option<String> {
    script_in(Path::new(env!("CARGO_MANIFEST_DIR")))
}

fn script_in(root: &Path) -> Option<String> {
    let path = root.join("tools/lint.sh");
    if !root.join("tools/gate.d").is_dir() {
        println!("lint_script: tools/gate.d is not in this tree (crate package); test not run");
        return None;
    }
    Some(fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display())))
}

fn run(dir: &Path, program: &str, args: &[&str], path: &str) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .unwrap_or_else(|e| panic!("run {program}: {e}"))
}

fn git(dir: &Path, args: &[&str]) {
    let out = run(dir, "git", args, "/usr/bin:/bin");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

struct Setup {
    root: PathBuf,
    work: PathBuf,
    bin: PathBuf,
}

impl Drop for Setup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A clone with the script and the folders `go` and `perl`; `exit_code` is the code of the fake linters.
fn setup(name: &str, text: &str, exit_code: i32) -> Setup {
    let root = std::env::temp_dir().join(format!("lint_script_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let origin = root.join("origin");
    let work = root.join("work");
    let bin = root.join("bin");
    for dir in [
        origin.join("tools"),
        origin.join("go"),
        origin.join("perl"),
        bin.clone(),
    ] {
        fs::create_dir_all(&dir).unwrap();
    }
    fs::write(origin.join("tools/lint.sh"), text).unwrap();
    fs::write(origin.join("go/a.go"), "package a\n").unwrap();
    fs::write(origin.join("perl/a.pl"), "1;\n").unwrap();
    // Only shell utilities are real; no installed linter can leak into the test PATH.
    for tool in [
        "sh", "git", "dirname", "mktemp", "cut", "sort", "grep", "cat", "touch", "rm", "tee",
    ] {
        fs::copy(Path::new("/usr/bin").join(tool), bin.join(tool)).unwrap();
    }
    for tool in ["gofmt", "go", "golangci-lint", "perlcritic", "podchecker"] {
        let code = if tool == "gofmt" { 0 } else { exit_code };
        fs::write(bin.join(tool), format!("#!/bin/sh\nexit {code}\n")).unwrap();
        run(&bin, "chmod", &["+x", tool], "/usr/bin:/bin");
    }
    git(&origin, &["init", "-q", "-b", "main"]);
    git(&origin, &["add", "-A"]);
    git(&origin, &["commit", "-q", "-m", "start"]);
    git(&root, &["clone", "-q", "origin", "work"]);
    Setup { root, work, bin }
}

fn lint(s: &Setup, args: &[&str]) -> (Option<i32>, String) {
    let path = s.bin.display().to_string();
    let out = run(
        &s.work,
        "sh",
        [&["tools/lint.sh"], args].concat().as_slice(),
        &path,
    );
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code(), text)
}

/// Given a clean branch, when the script runs with no argument, then it names no language.
#[test]
fn clean_branch_lints_nothing() {
    let Some(text) = script() else { return };
    let s = setup("clean", &text, 0);
    let (code, out) = lint(&s, &[]);
    assert_eq!(code, Some(0), "{out}");
    assert!(!out.contains("lint: "), "{out}");
}

/// Given a new file of one language, when the script runs, then it lints that language only.
#[test]
fn new_file_lints_its_language_only() {
    let Some(text) = script() else { return };
    let s = setup("new", &text, 0);
    fs::write(s.work.join("perl/b.pl"), "1;\n").unwrap();
    let (code, out) = lint(&s, &[]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("lint: perl is done"), "{out}");
    assert!(!out.contains("lint: go"), "{out}");
}

/// Given a finding, when the script runs, then it exits 1 and names the language.
#[test]
fn finding_exits_one_and_names_language() {
    let Some(text) = script() else { return };
    let s = setup("finding", &text, 1);
    let (code, out) = lint(&s, &["go"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("lint: go has findings"), "{out}");
    assert!(!out.contains("lint: perl"), "{out}");
}

/// Given a tool that is not installed, when the script needs it, then it fails.
#[test]
fn missing_tool_fails() {
    let Some(text) = script() else { return };
    let s = setup("missing", &text, 0);
    fs::remove_file(s.bin.join("perlcritic")).unwrap();
    let (code, out) = lint(&s, &["perl"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("required tool perlcritic is missing"), "{out}");
    assert!(out.contains("lint: perl has findings"), "{out}");
}

/// Given an unpacked crate, when the gate folder is absent, then no repository tool is needed.
#[test]
fn package_without_gate_folder_skips_repository_check() {
    let Some(text) = script() else { return };
    let s = setup("package", &text, 0);
    assert!(script_in(&s.root).is_none());
}

/// Given a checkout with the gate folder, when its script is missing, then the check fails.
#[test]
fn checkout_with_missing_script_fails() {
    let Some(text) = script() else { return };
    let s = setup("broken_checkout", &text, 0);
    fs::create_dir_all(s.root.join("tools/gate.d")).unwrap();
    assert!(std::panic::catch_unwind(|| script_in(&s.root)).is_err());
}

/// Given a formatter error without output, when Go lint runs, then the language fails.
#[test]
fn formatter_failure_is_not_hidden() {
    let Some(text) = script() else { return };
    let s = setup("formatter", &text, 0);
    fs::write(s.bin.join("gofmt"), "#!/bin/sh\nexit 1\n").unwrap();
    let (code, out) = lint(&s, &["go"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("lint: go has findings"), "{out}");
}

/// Given a commit changing one language, when the script runs, then other languages stay out.
#[test]
fn committed_change_lints_its_language_only() {
    let Some(text) = script() else { return };
    let s = setup("committed", &text, 0);
    fs::write(s.work.join("perl/b.pl"), "1;\n").unwrap();
    git(&s.work, &["add", "perl/b.pl"]);
    git(&s.work, &["commit", "-q", "-m", "change"]);
    let (code, out) = lint(&s, &[]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("lint: perl is done"), "{out}");
    assert!(!out.contains("lint: go"), "{out}");
}
