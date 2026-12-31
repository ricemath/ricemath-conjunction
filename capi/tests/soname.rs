//! Checks on Linux that the shared library has its short SONAME, and that a program linked
//! with the full path of the file keeps only the short name in its NEEDED list.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::io::Write as _;

const SHORT: &str = "libricemath_conjunction_capi.so";

/// Finds the shared library in cargo target and release output folders.
fn shared_library() -> Option<PathBuf> {
    let exe = std::env::current_exe().unwrap_or_default();
    let profile_dir = exe
        .ancestors()
        .find(|p| {
            matches!(
                p.file_name().and_then(|n| n.to_str()),
                Some("debug" | "release")
            )
        })
        .unwrap_or_else(|| Path::new("target/debug"))
        .to_path_buf();
    let target_root = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target"),
        PathBuf::from,
    );
    let triple = std::env::var("TARGET").unwrap_or_default();
    let mut candidates = Vec::new();
    if !triple.is_empty() {
        candidates.push(target_root.join(&triple).join("release").join(SHORT));
        candidates.push(target_root.join(&triple).join("debug").join(SHORT));
    }
    candidates.push(target_root.join("release").join(SHORT));
    candidates.push(target_root.join("debug").join(SHORT));
    candidates.push(profile_dir.join(SHORT));
    candidates.push(PathBuf::from("release").join(SHORT));
    candidates.into_iter().find(|path| path.exists())
}

fn library_or_skip() -> Option<PathBuf> {
    if let Some(path) = shared_library() {
        return Some(path);
    }
    let cross_target = std::env::var("TARGET")
        .is_ok_and(|target| std::env::var("HOST").is_ok_and(|host| target != host));
    let emulated_arch = cfg!(any(
        target_arch = "s390x",
        target_arch = "riscv64",
        target_arch = "powerpc64",
        target_arch = "arm",
        target_arch = "x86"
    ));
    if cfg!(target_env = "musl") || cross_target || emulated_arch {
        drop(writeln!(std::io::stdout(), "shared C library is absent; SONAME check skipped on this target"));
        None
    } else {
        assert!(
            shared_library().is_some(),
            "shared C library missing on native Linux"
        );
        None
    }
}

/// Returns the standard output of a tool, or an empty text when the tool does not start.
fn run(program: &str, args: &[&str]) -> String {
    let out = Command::new(program).args(args).output();
    out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

#[test]
fn soname_is_the_short_name() {
    let Some(lib) = library_or_skip() else { return };
    assert!(lib.exists(), "shared library missing: {}", lib.display());
    let dynamic = run("readelf", &["-d", &lib.to_string_lossy()]);
    let wanted = format!("Library soname: [{SHORT}]");
    assert!(
        dynamic.contains(&wanted),
        "no SONAME {SHORT} in:\n{dynamic}"
    );
}

#[test]
fn linked_program_needs_only_the_short_name() {
    let Some(lib) = library_or_skip() else { return };
    let out_dir = std::env::temp_dir().join(format!("soname-{}", std::process::id()));
    let made = std::fs::create_dir_all(&out_dir).is_ok();
    assert!(made, "cannot make a temporary folder");
    let prog = out_dir.join("needed-check");
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header = manifest.join("include");
    let smoke = manifest.join("tests").join("smoke.c");
    let status = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(&header)
        .arg(&smoke)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&prog)
        .status()
        .is_ok_and(|s| s.success());
    assert!(status, "linking with the full path failed");
    let needed = run("readelf", &["-d", &prog.to_string_lossy()]);
    let _ = std::fs::remove_dir_all(&out_dir);
    let names: Vec<&str> = needed.lines().filter(|l| l.contains("(NEEDED)")).collect();
    assert!(
        names.iter().any(|l| l.contains(&format!("[{SHORT}]"))),
        "NEEDED lacks {SHORT}:\n{needed}"
    );
    assert!(
        names.iter().all(|l| !l.contains('/')),
        "NEEDED has a path:\n{needed}"
    );
}
