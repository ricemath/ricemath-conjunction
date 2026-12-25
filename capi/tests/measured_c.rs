//! Build the C99 measured test and the C and C++ header compatibility programs, and run them.
#![cfg(all(unix, not(target_env = "musl")))]

mod tool_present;
use tool_present::tool_present;

use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}
fn target_dir() -> PathBuf {
    std::env::var("CARGO_TARGET_DIR").map_or_else(|_| root().join("target"), PathBuf::from)
}
fn library() -> std::io::Result<PathBuf> {
    let build = Command::new("cargo")
        .args(["build", "--offline", "-p", "ricemath-conjunction-capi"])
        .current_dir(root())
        .status()?;
    assert!(build.success());
    Ok(target_dir().join("debug/libricemath_conjunction_capi.a"))
}
fn out_dir() -> std::io::Result<PathBuf> {
    let dir = target_dir().join("capi-measured-test");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Given the measured C99 test, when it is built with strict flags and run on the reference
/// rows, then it exits zero (layouts, signatures, replay, notes, errors, concurrency).
#[test]
fn c99_measured_test_passes() {
    if !tool_present("cc", "--version") {
        return;
    }
    let exe = out_dir()
        .expect("create the output folder")
        .join("measured");
    let compile = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(root().join("capi/tests/measured.c"))
        .arg(library().expect("build the library"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()
        .expect("run cc");
    assert!(compile.success());
    let run = Command::new(&exe)
        .arg(root().join("tests/data/uncertain_reference.tsv"))
        .output()
        .expect("run the C test");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// Given the optional header and the small types header, when C99 and C++ programs include
/// them in both orders, then each compiles, links and runs.
#[test]
fn headers_compile_in_both_orders_in_c_and_cpp() {
    if !tool_present("cc", "--version") {
        return;
    }
    if !tool_present("c++", "--version") {
        return;
    }
    let lib = library().expect("build the library");
    for (compiler, source, standard) in [
        ("cc", "measured_compat.c", "-std=c99"),
        ("c++", "measured_compat.cpp", "-std=c++11"),
    ] {
        for (order, define) in [("a", None), ("b", Some("-DSMALL_FIRST"))] {
            let exe = out_dir()
                .expect("create the output folder")
                .join(format!("compat-{compiler}-{order}"));
            let mut command = Command::new(compiler);
            command
                .args([standard, "-Wall", "-Wextra", "-Werror", "-I"])
                .arg(root().join("capi/include"));
            if let Some(d) = define {
                command.arg(d);
            }
            let status = command
                .arg(root().join("capi/tests").join(source))
                .arg(&lib)
                .args(["-ldl", "-lpthread", "-lm", "-o"])
                .arg(&exe)
                .status()
                .expect("run the compiler");
            assert!(status.success(), "{compiler} {order}");
            assert!(Command::new(&exe).status().expect("run").success());
        }
    }
}

/// Given the plain header, when the generator checks it, then it is unchanged and names no
/// measured type.
#[test]
fn plain_header_is_unchanged() {
    if !tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "tools/gen_capi.py", "--check"])
        .current_dir(root())
        .status()
        .expect("run python3");
    assert!(status.success());
    let plain =
        std::fs::read_to_string(root().join("capi/include/ricemath_conjunction.h")).unwrap();
    assert!(!plain.contains("rm_measured"));
}

/// Given the measured example, when it is built as C99 and run, then it reads note after a
/// successful call and exits zero.
#[test]
fn measured_example_reads_note() {
    if !tool_present("cc", "--version") {
        return;
    }
    let exe = out_dir()
        .expect("create the output folder")
        .join("measured_example");
    let compile = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(root().join("capi/examples/measured_example.c"))
        .arg(library().expect("build the library"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()
        .expect("run cc");
    assert!(compile.success());
    let run = Command::new(&exe).output().expect("run the example");
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "{text}");
    assert!(
        text.contains("pc_foster_u: 0.0389406 0.00256 note 0"),
        "{text}"
    );
    assert!(text.contains("note 257 near_limit"), "{text}");
}
