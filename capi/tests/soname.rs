//! Checks on Linux that the shared library has its short SONAME, and that a program linked
//! with the full path of the file keeps only the short name in its NEEDED list.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_conjunction_capi.so";

/// Finds the shared library that cargo built next to this test binary (target/<profile>/).
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let profile_dir = exe
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    profile_dir.join(SHORT)
}

fn run(program: &str, args: &[&str]) -> String {
    let out = Command::new(program).args(args).output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).into_owned(),
        Err(e) => panic!("cannot run {program}: {e}"),
    }
}

#[test]
fn soname_is_the_short_name() {
    let lib = shared_library();
    assert!(lib.exists(), "shared library missing: {}", lib.display());
    let dynamic = run("readelf", &["-d", &lib.to_string_lossy()]);
    let wanted = format!("Library soname: [{SHORT}]");
    assert!(dynamic.contains(&wanted), "no SONAME {SHORT} in:\n{dynamic}");
}

#[test]
fn linked_program_needs_only_the_short_name() {
    let lib = shared_library();
    let out_dir = std::env::temp_dir().join(format!("soname-{}", std::process::id()));
    std::fs::create_dir_all(&out_dir).expect("temp folder");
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
        .expect("cc runs");
    assert!(status.success(), "linking with the full path failed");
    let needed = run("readelf", &["-d", &prog.to_string_lossy()]);
    let _ = std::fs::remove_dir_all(&out_dir);
    let names: Vec<&str> = needed
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .collect();
    assert!(
        names.iter().any(|l| l.contains(&format!("[{SHORT}]"))),
        "NEEDED lacks {SHORT}:\n{needed}"
    );
    assert!(
        names.iter().all(|l| !l.contains('/')),
        "NEEDED has a path:\n{needed}"
    );
}
