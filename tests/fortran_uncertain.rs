//! Given the Fortran measured interfaces, when the Fortran test program is built over the C library and
//! run, then the references, the errors, the notes and the unavailable outputs agree; and the Fortran
//! user page shows the plain example first and both calls later.

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Given the Fortran sources, when the module and `test/test_measured.f90` are compiled and run against the
/// C library and the reference file, then the program exits 0 and prints its ok line.
#[cfg(unix)]
#[test]
fn fortran_measured_program_agrees_with_references() {
    if !tool_present("gfortran", "--version") {
        return;
    }
    let release = root().join("target/release");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let built = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-conjunction-capi",
        ])
        .current_dir(root())
        .status()
        .expect("cargo build of the C library");
    assert!(built.success(), "the C library does not build");
    let out_dir = root().join("target/fortran_uncertain_test");
    std::fs::create_dir_all(&out_dir).expect("create the build folder");
    let exe = out_dir.join("test_measured");
    let compiled = Command::new("gfortran")
        .args(["-std=f2008", "-Wall", "-Wextra", "-Wno-compare-reals", "-J"])
        .arg(&out_dir)
        .arg(root().join("fortran/src/ricemath_conjunction.f90"))
        .arg(root().join("fortran/test/test_measured.f90"))
        .arg("-o")
        .arg(&exe)
        .arg(format!("-L{}", release.display()))
        .arg("-lricemath_conjunction_capi")
        .status()
        .expect("gfortran must be installed");
    assert!(compiled.success(), "the Fortran sources do not compile");
    let run = Command::new(&exe)
        .env("LD_LIBRARY_PATH", &release)
        .env(
            "RICEMATH_UNCERTAIN_REFERENCE",
            root().join("tests/data/uncertain_reference.tsv"),
        )
        .output()
        .expect("run the Fortran test");
    let text = String::from_utf8_lossy(&run.stdout).into_owned();
    assert!(
        run.status.success(),
        "Fortran test failed:\n{text}{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(text.contains("test_measured: ok"), "no ok line:\n{text}");
}

/// Given the original plain procedures, when the module source is read, then every plain specific
/// procedure is still there and is named in a same-name generic with its measured form.
#[test]
fn fortran_generics_keep_the_plain_procedures() {
    let src = read("fortran/src/ricemath_conjunction.f90");
    for name in [
        "pc_foster",
        "pc_chan",
        "pc_small_radius",
        "pc_equal_area_square",
        "pc_max_small_radius",
        "pc_max_major_axis",
        "pc_max_orientation_scale",
        "pc_orientation_bounds",
        "pc_small_radius_scaled",
        "pc_dilution_scales",
        "principal_2d",
        "normal_interval",
        "normal_centred",
        "normal_upper_tail",
        "normal_upper_quantile",
        "normal_quantile",
        "apsis_gap",
        "encounter_duration",
    ] {
        assert!(
            src.contains(&format!("  subroutine {name}(")),
            "{name}: plain procedure is gone"
        );
        assert!(
            src.contains(&format!("module procedure {name}, {name}_m")),
            "{name}: no generic with the measured form"
        );
        assert!(
            src.contains(&format!("rm_conjunction_{name}_propagate")),
            "{name}: no C binding"
        );
    }
    let toml = read("fortran/fpm.toml");
    assert!(
        !toml.contains("[dependencies]"),
        "the package got a dependency"
    );
}

/// Given the Fortran user page, when it is read, then the first code block has no uncertainty terms and a
/// later section shows both calls, the note access and the sentence that plain calls do not change.
#[test]
fn fortran_page_documents_both_call_forms() {
    let page = read("fortran/README.md");
    let first = page.find("```fortran").expect("a first Fortran example");
    let end = first
        + 10
        + page[first + 10..]
            .find("```")
            .expect("end of the first example");
    let block = page[first..end].to_lowercase();
    for word in [
        "measured",
        "std_dev",
        "uncertain",
        "note_text",
        "correlation",
    ] {
        assert!(!block.contains(word), "the first example uses {word}");
    }
    let section = page
        .find("## Measured inputs")
        .expect("the section Measured inputs");
    assert!(section > end, "the section comes before the plain example");
    let tail = &page[section..];
    assert!(
        tail.contains("! Plain call.") && tail.contains("! Measured call"),
        "no side by side calls"
    );
    assert!(tail.contains("note_text(res)"), "no note access");
    assert!(
        tail.contains("A plain call does not change"),
        "no statement on plain calls"
    );
}
