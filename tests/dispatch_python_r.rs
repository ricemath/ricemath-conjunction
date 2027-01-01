//! Given the Python and R bindings, when their sources and stub are read, then the plain path stays
//! first and the measured path is reached only after the plain path fails.

use std::fs;

fn read(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("cannot read {full}: {e}"))
}

/// The plain number-form overload accepts floats and precedes the measured overload.
#[test]
fn stub_plain_overload_precedes_measured_overload() {
    let stub = read("python/pyrmathconjunction/__init__.pyi");
    assert!(
        stub.lines()
            .any(|line| line == "RealInput: TypeAlias = float | Fraction | Float32")
    );
    let lines: Vec<&str> = stub.lines().collect();
    let mut seen = 0;
    for (i, line) in lines.iter().enumerate() {
        if line.starts_with("def pc_foster(") && i > 0 && lines[i - 1] == "@overload" {
            if line.contains("Uncertain") {
                assert_eq!(
                    lines[i - 2],
                    "def pc_foster(e: Encounter, r: RealInput) -> float: ..."
                );
                assert_eq!(lines[i - 3], "@overload");
                seen += 1;
            } else {
                assert!(!lines[i + 1].contains("Uncertain") || lines[i + 1] == "@overload");
            }
        }
    }
    assert_eq!(
        seen, 1,
        "pc_foster has one measured overload after the plain one"
    );
}

/// The package never imports the uncertainty package and never probes on the plain path.
#[test]
fn python_plain_path_has_no_uncertainty_import_or_probe() {
    let module = read("python/pyrmathconjunction/_uncertain.py");
    assert!(!module.contains("import pyrmathuncertain"));
    assert!(!module.contains("from pyrmathuncertain"));
    let functions = read("python/pyrmathconjunction/_functions.py");
    let call = functions.find("def call(").expect("call wrapper");
    let probe = functions
        .find("_uncertain.fallback")
        .expect("fallback call");
    let plain = functions
        .find("_to_c(k, v, f32=f32)")
        .expect("plain conversion");
    assert!(
        call < plain && plain < probe,
        "the plain conversion runs before the measured path"
    );
    assert!(!functions[call..plain].contains("nominal"));
}

/// The R plain path runs first: the class is looked for only when an argument is not numeric.
#[test]
fn r_class_check_follows_numeric_check() {
    let r = read("r/R/conjunction.R");
    let numeric = r.find("is.numeric").expect("numeric check");
    let class = r.find(".is_uncertain").expect("class check");
    assert!(numeric < class);
    let measured = read("r/R/uncertain.R");
    assert!(measured.contains("inherits(x, \"uncertain\")"));
    assert!(measured.contains("std_dev"));
}

/// Every overloaded stub function lists the plain signature first, with no measured type in it, and
/// the measured overload second.
#[test]
fn every_overloaded_stub_function_lists_plain_first() {
    let stub = read("python/pyrmathconjunction/__init__.pyi");
    let mut groups: Vec<(String, Vec<&str>)> = Vec::new();
    for block in stub.split("@overload\n").skip(1) {
        let def = block.split("\n@overload").next().unwrap_or(block);
        let name = def
            .trim_start_matches("def ")
            .split('(')
            .next()
            .unwrap_or("")
            .to_string();
        match groups.last_mut() {
            Some((last, defs)) if *last == name => defs.push(def),
            _ => groups.push((name, vec![def])),
        }
    }
    assert!(
        groups.len() >= 18,
        "found {} overloaded functions",
        groups.len()
    );
    for (name, defs) in groups {
        assert!(
            defs.len() >= 2,
            "{name} has a plain and a measured overload"
        );
        assert!(
            !defs[0].contains("Uncertain") && !defs[0].contains("Measured"),
            "{name}: the first overload is the plain one"
        );
        assert!(
            defs[1].contains("Uncertain"),
            "{name}: the second overload is the measured one"
        );
    }
}

/// Given Python number dispatch, the language coverage check accepts its completed forms.
#[test]
fn python_number_forms_have_no_obsolete_coverage_exceptions() {
    let root = env!("CARGO_MANIFEST_DIR");
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root)
        .output()
        .expect("run the language coverage check");
    assert!(
        output.status.success(),
        "language coverage failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
