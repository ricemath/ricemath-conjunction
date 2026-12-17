//! The release and wheel workflows call the shared platform workflows.

use std::path::Path;
use std::process::Command;

const PIN: &str = "6cf2475ec82d46cb8d273a26d73ce2a2e5d3d3cb";

fn read(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&full)
        .unwrap_or_else(|error| panic!("read {}: {error}", full.display()))
}

#[test]
fn release_and_wheel_jobs_call_the_shared_workflows() {
    let release = read(".github/workflows/release-ci.yml");
    let wheels = read(".github/workflows/wheels.yml");
    let tests = format!("ricemath/ricemath-beams/.github/workflows/platform-tests.yml@{PIN}");
    let wheel_call = format!("ricemath/ricemath-beams/.github/workflows/platform-wheels.yml@{PIN}");
    assert!(release.contains(&tests), "{release}");
    assert!(release.contains("tags: ['v*']"), "{release}");
    assert!(release.contains("workflow_dispatch"), "{release}");
    assert!(wheels.contains(&wheel_call), "{wheels}");
    assert!(wheels.contains("python-package: pyrmathconjunction"));
    assert!(wheels.contains("replay-results-variable: RICEMATH_CONJUNCTION_RESULTS"));
    let mut parts = wheels.split("\n  publish:\n");
    let build = parts.next().expect("build jobs");
    let publish = parts.next().expect("publish job");
    assert!(!build.contains("pypa/gh-action-pypi-publish"), "{build}");
    assert!(!build.contains("id-token: write"), "{build}");
    assert!(publish.contains("name: publish to PyPI"));
    assert!(publish.contains("needs: wheels"));
    assert!(publish.contains("name: pypi"));
    assert!(publish.contains("id-token: write"));
    assert!(publish.contains("contents: read"));
    assert!(publish.contains(
        "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3"
    ));
    assert!(publish.contains("pattern: wheels-*"));
}

#[test]
fn gitattributes_checks_out_text_with_lf() {
    let text = read(".gitattributes");
    assert!(
        text.lines().any(|line| line.trim() == "* text=auto eol=lf"),
        "{text}"
    );
    assert!(
        text.lines().any(|line| line.trim() == "*.o binary"),
        "{text}"
    );
    let version = Command::new("git").arg("--version").output();
    let Ok(version) = version else {
        eprintln!("SKIP git attribute check: git cannot start");
        return;
    };
    if !version.status.success() {
        eprintln!(
            "SKIP git attribute check: git --version failed: {}",
            version.status
        );
        return;
    }
    let attr = Command::new("git")
        .args(["check-attr", "eol", "--", "README.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("git check-attr");
    assert!(attr.status.success(), "{attr:?}");
    let shown = String::from_utf8_lossy(&attr.stdout);
    assert!(shown.contains("eol: lf"), "{shown}");
}
