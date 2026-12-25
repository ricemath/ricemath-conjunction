//! Build `capi/tests/propagate.c` against the library and run it on the reference table.
#![cfg(all(unix, not(target_env = "musl")))]

mod tool_present;
use tool_present::tool_present;

use std::path::PathBuf;
use std::process::Command;

/// Given the C99 propagation test, when it is built with strict flags and run on the reference
/// rows, then it exits zero.
#[test]
fn c99_propagation_test_passes() {
    if !tool_present("cc", "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let target = std::env::var("CARGO_TARGET_DIR")
        .map_or_else(|_| root.join("target"), PathBuf::from)
        .join("capi-propagate-test");
    std::fs::create_dir_all(&target).expect("create the output folder");
    let exe = target.join("propagate");
    let build = Command::new("cargo")
        .args(["build", "--offline", "-p", "ricemath-conjunction-capi"])
        .current_dir(&root)
        .status()
        .expect("run cargo");
    assert!(build.success());
    let profile_dir = std::env::var("CARGO_TARGET_DIR")
        .map_or_else(|_| root.join("target"), PathBuf::from)
        .join("debug");
    let compile = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(root.join("capi/tests/propagate.c"))
        .arg(profile_dir.join("libricemath_conjunction_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()
        .expect("run cc");
    assert!(compile.success());
    let run = Command::new(&exe)
        .arg(root.join("tests/data/uncertain_reference.tsv"))
        .output()
        .expect("run the C test");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}
