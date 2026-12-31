//! Generated number forms must agree with their plain C counterparts.
#[test]
fn generated_number_forms_are_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let status = std::process::Command::new("python3")
        .args(["-I", "tools/gen_capi_numbers.py", "--check"])
        .current_dir(&root)
        .status()
        .expect("run number-form coverage");
    assert!(status.success());
}

/// Given generated examples, when the C99 caller runs, then all forms agree and edges fail.
#[test]
fn c99_number_forms_examples_and_edges() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let profile = std::env::var("CARGO_TARGET_DIR")
        .map_or_else(|_| root.join("target"), std::path::PathBuf::from)
        .join("debug");
    let build = std::process::Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "-j",
            "2",
            "-p",
            "ricemath-conjunction-capi",
        ])
        .current_dir(&root)
        .status()
        .expect("build C library");
    assert!(build.success());
    let exe = profile.join("c-number-forms");
    let compile = std::process::Command::new("cc")
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-I",
            "capi/include",
            "capi/tests/number_forms.c",
        ])
        .arg(profile.join("libricemath_conjunction_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .current_dir(&root)
        .status()
        .expect("compile C examples");
    assert!(compile.success());
    assert!(
        std::process::Command::new(exe)
            .status()
            .expect("run C examples")
            .success()
    );
}

/// Given either public header as entry point, the header-include-cycle lint is clean.
#[test]
fn number_form_headers_have_no_include_cycle() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    // The generated examples include the number header; smoke includes the main header.
    for source in ["capi/tests/number_forms.c", "capi/tests/smoke.c"] {
        let status = std::process::Command::new("clang-tidy")
            .args([
                "--checks=-*,misc-header-include-cycle",
                "--warnings-as-errors=*",
                "--quiet",
                source,
                "--",
                "-std=c99",
                "-Icapi/include",
            ])
            .current_dir(&root)
            .status()
            .expect("check header include cycles");
        assert!(status.success(), "header include cycle in {source}");
    }
}
