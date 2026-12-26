//! Given release-ci.yml, when its three jobs are read, then each tests the unpacked package.
#![cfg(test)]

use std::fs;

fn job(text: &str, name: &str) -> String {
    let start = text.find(&format!("\n  {name}:")).expect("job exists");
    let rest = &text[start + 1..];
    let end = rest[1..].find("\n  ").map_or(rest.len(), |_| {
        // The next job starts at a line with two spaces and a name, then a colon.
        rest.lines()
            .skip(1)
            .scan(
                rest.lines().next().map_or(0, |l| l.len() + 1),
                |pos, line| {
                    let at = *pos;
                    *pos += line.len() + 1;
                    Some((at, line))
                },
            )
            .find(|(_, l)| {
                l.starts_with("  ") && !l.starts_with("   ") && l.trim_end().ends_with(':')
            })
            .map_or(rest.len(), |(at, _)| at)
    });
    rest[..end].to_string()
}

fn workflow() -> String {
    fs::read_to_string("../.github/workflows/release-ci.yml").expect("read release-ci.yml")
}

/// Given each job, when read, then it unpacks the package and tests it there.
#[test]
fn each_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(
            body.contains("patch.crates-io.ricemath-core.path"),
            "{name}"
        );
        assert!(body.contains("unpacked"), "{name}");
    }
    assert!(job(&text, "emulated").contains("cross test --release --target"));
    assert!(!text.contains("cargo test --release --locked --workspace\n"));
}

/// Given the native and Alpine jobs, when read, then each checks for exactly one .crate file.
#[test]
fn native_and_alpine_check_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

/// Given the native job, when run on Windows, then the path goes through cygpath.
#[test]
fn windows_path_goes_through_cygpath() {
    assert!(job(&workflow(), "native").contains("cygpath -u"));
}
