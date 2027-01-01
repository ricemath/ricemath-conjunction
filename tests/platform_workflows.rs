//! The repository owns its platform workflows and wheel replay.

use std::path::Path;
use std::process::Command;

fn read(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&full)
        .unwrap_or_else(|error| panic!("read {}: {error}", full.display()))
}

#[test]
fn release_and_wheel_jobs_use_local_templates() {
    let release = read(".github/workflows/release-ci.yml");
    let wheels = read(".github/workflows/wheels.yml");
    for job in ["native", "musl", "emulated"] {
        assert!(release.contains(&format!("\n  {job}:")));
    }
    assert!(release.contains("tags: ['v*']"));
    assert!(release.contains("workflow_dispatch"));
    assert!(wheels.contains("LIB_PYTHON_PACKAGE: pyrmathconjunction"));
    assert!(wheels.contains("LIB_REPLAY_EXAMPLE: fixture_results"));
    assert_eq!(wheels.matches("python/tests/test_replay.py").count(), 3);
    assert_eq!(wheels.matches("RICEMATH_CONJUNCTION_RESULTS=").count(), 3);
    assert!(!wheels.contains("--features catalog"));
    assert!(!wheels.contains("catalog_results"));
    assert!(wheels.contains("RUSTUP_TOOLCHAIN=stable"));
    assert!(wheels.contains("RUSTUP_TOOLCHAIN: stable"));
    for image in [
        "manylinux2014_x86_64",
        "manylinux2014_aarch64",
        "manylinux2014_i686",
        "musllinux_1_2_x86_64",
        "musllinux_1_2_aarch64",
    ] {
        assert!(wheels.contains(image), "{image}");
    }
}

/// Given the wheel workflow, when publishing, then only its existing publishing job receives OIDC permission.
#[test]
fn wheel_publish_keeps_its_identity_and_permissions() {
    let wheels = read(".github/workflows/wheels.yml");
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
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: git"
        );
        eprintln!("SKIP git attribute check: git cannot start");
        return;
    };
    if !version.status.success() {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: git"
        );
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

/// Given repository workflows, when inspected, then all actions are pinned and all jobs are local.
#[test]
fn workflows_are_local_pinned_and_portable() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for retired in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(retired), "{}: {retired}", path.display());
        }
        for line in text.lines().filter(|line| {
            line.trim_start().starts_with("uses:") || line.trim_start().starts_with("- uses:")
        }) {
            let spec = line.split_once("uses:").unwrap().1.trim();
            let (action, revision) = spec.split_once('@').unwrap();
            assert!(!action.contains("/.github/workflows/"), "{line}");
            let pin = revision.split_whitespace().next().unwrap();
            assert_eq!(pin.len(), 40, "{line}");
            assert!(pin.bytes().all(|byte| byte.is_ascii_hexdigit()), "{line}");
        }
    }
}

/// The documented library addition to the C archive template: the optional uncertainty headers
/// are staged, listed and compiled with the compatibility examples.
fn add_uncertain_headers(template: &str) -> String {
    let pairs = [
        (
            "  LIB_HEADER: ricemath_conjunction.h\n",
            "  LIB_HEADER: ricemath_conjunction.h\n  LIB_HEADER_UNCERTAIN: ricemath_conjunction_uncertain.h\n  LIB_HEADER_TYPES: ricemath_measured_types.h\n",
        ),
        (
            "cp capi/include/\"$LIB_HEADER\" \"$package/include/\"",
            "cp capi/include/\"$LIB_HEADER\" capi/include/\"$LIB_HEADER_UNCERTAIN\" capi/include/\"$LIB_HEADER_TYPES\" \"$package/include/\"",
        ),
        (
            "          if [[ \"$TARGET\" != x86_64-apple-darwin ]]; then\n            target/capi-smoke-static",
            "          cc -std=c99 -Wall -Wextra -Werror -pedantic \"${flags[@]}\" -I \"$PACKAGE/include\" -c capi/tests/measured_compat.c -o target/capi-compat-c.o\n          c++ -std=c++11 -Wall -Wextra -Werror \"${flags[@]}\" -I \"$PACKAGE/include\" -c capi/tests/measured_compat.cpp -o target/capi-compat-cpp.o\n          if [[ \"$TARGET\" != x86_64-apple-darwin ]]; then\n            target/capi-smoke-static",
        ),
        (
            "            grep -q \"include/$LIB_HEADER\" listing.txt\n",
            "            grep -q \"include/$LIB_HEADER\" listing.txt\n            grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt\n            grep -q \"include/$LIB_HEADER_TYPES\" listing.txt\n",
        ),
    ];
    let mut text = template.to_string();
    for (from, to) in pairs {
        assert!(text.contains(from), "template lacks {from}");
        text = text.replacen(from, to, 1);
    }
    text
}

/// Given the pinned source copies, when adapted, then only the documented library substitutions differ.
#[test]
fn release_and_c_archives_match_pinned_sources() {
    for name in ["release-ci.yml", "c-release.yml"] {
        let source = read(&format!("docs/sources/ci-template/{name}"));
        let mut expected = source
            .replace("ricemath-roots", "ricemath-conjunction")
            .replace("ricemath_roots", "ricemath_conjunction")
            .replace("pyrmathroots", "pyrmathconjunction")
            .replace("catalog_results", "fixture_results");
        if name == "release-ci.yml" {
            expected = expected
                .replace(
                    "      - name: Test all tests of the C package\n        run: cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"\n      - name: Build the C library\n        if: hashFiles('capi/tests/smoke.c') != ''\n        run: cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"",
                    "      - name: Build the C library for tests\n        run: cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"\n      - name: Test all tests of the C package\n        run: cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"",
                )
                .replace(
                    "              cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"\n              cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"",
                    "              cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\"\n              cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"",
                )
                .replace(
                    "      - name: Test all tests of the C package with cross\n        run: cross test --release --locked --target ${{ matrix.target }} -p \"$LIB_CAPI_PACKAGE\" --config 'patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"'",
                    "      - name: Test all tests of the C package with cross\n        run: |\n          cross build --release --locked --target ${{ matrix.target }} -p \"$LIB_CAPI_PACKAGE\" --config 'patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"'\n          cross test --release --locked --target ${{ matrix.target }} -p \"$LIB_CAPI_PACKAGE\" --config 'patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"'",
                );
        }
        if name == "c-release.yml" {
            expected = add_uncertain_headers(&expected);
        }
        let actual = read(&format!(".github/workflows/{name}"));
        if name == "c-release.yml" {
            // This workflow adds Windows ARM64 and the x86-64 levels, so it no longer equals the
            // pinned copy. The header and every pinned action line must still come from the copy.
            let head = |t: &str| t.split("\njobs:\n").next().unwrap_or("").to_string();
            let head_expected = head(&expected).replace(
                "  LIB_HEADER: ",
                "  LIB_WASM_PACKAGE: ricemath-conjunction-wasm\n  LIB_REPLAY_EXAMPLE: fixture_results\n  LIB_HEADER: ",
            );
            assert_eq!(head(&actual), head_expected);
            for line in expected.lines().filter(|l| l.contains("uses:")) {
                assert!(actual.contains(line), "pinned line lost: {line}");
            }
            continue;
        }
        assert_eq!(actual, expected);
    }
}

/// Given maven.yml, when read, then only a `v*` tag publishes, actions are pinned and no workflow of another repository is used.
#[test]
fn maven_workflow_publishes_only_on_version_tags() {
    let text = read(".github/workflows/maven.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("environment: maven-central"));
    assert_eq!(
        text.matches("startsWith(github.ref, 'refs/tags/v')")
            .count(),
        1
    );
    assert!(!text.contains("uses: ricemath/"));
    let c_release = read(".github/workflows/c-release.yml");
    for target in c_release
        .lines()
        .filter(|l| l.trim_start().starts_with("- target:"))
        // The Maven and NuGet packages do not bundle the Windows ARM64 library yet.
        .filter(|l| !l.contains("aarch64-pc-windows-msvc"))
    {
        assert!(text.contains(target.trim()), "{target}");
    }
}

/// Given nuget.yml, when read, then only a `v*` tag publishes, each action has a full commit id, and no `uses:` line names a workflow of another repository.
#[test]
fn nuget_workflow_publishes_only_on_version_tags() {
    let text = read(".github/workflows/nuget.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("name: nuget-package"));
    for word in [
        "environment:",
        "secrets.",
        "API_KEY",
        "nuget push",
        "id-token",
    ] {
        assert!(!text.contains(word), "{word}");
    }
    assert!(!text.contains("uses: ricemath/"));
    for line in text.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split_once("uses:").unwrap().1.trim();
        let (action, revision) = spec.split_once('@').unwrap();
        assert!(!action.contains("/.github/workflows/"), "{line}");
        let pin = revision.split_whitespace().next().unwrap();
        assert_eq!(pin.len(), 40, "{line}");
        assert!(pin.bytes().all(|b| b.is_ascii_hexdigit()), "{line}");
    }
    let c_release = read(".github/workflows/c-release.yml");
    for target in c_release
        .lines()
        .filter(|l| l.trim_start().starts_with("- target:"))
        // The Maven and NuGet packages do not bundle the Windows ARM64 library yet.
        .filter(|l| !l.contains("aarch64-pc-windows-msvc"))
    {
        assert!(text.contains(target.trim()), "{target}");
    }
}

/// The jobs of release-ci.yml that test the C package.
const CAPI_JOBS: [&str; 3] = ["native", "musl", "emulated"];

/// The lines of one job of a workflow, from its name line to the next job name line.
fn job_body(text: &str, name: &str) -> String {
    let mut body = String::new();
    let mut inside = false;
    for line in text.lines() {
        let is_job_header = line.len() > 2
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.ends_with(':');
        if is_job_header {
            inside = line.trim() == format!("{name}:");
        }
        if inside {
            body.push_str(line);
            body.push('\n');
        }
    }
    body
}

/// True for a command that runs every test of the C package (no `--test` or `--lib` filter).
fn is_full_capi_run(line: &str) -> bool {
    let t = line.trim();
    t.contains("test --release")
        && t.contains("-p \"$LIB_CAPI_PACKAGE\"")
        && !t.contains(" --test ")
        && !t.contains(" --lib")
}

/// The exceptions of `CAPI_TEST_EXCEPTIONS` as (job, test file, reason).
fn capi_exceptions(text: &str) -> Vec<(String, String, String)> {
    let mut found = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if line.trim_start().starts_with("CAPI_TEST_EXCEPTIONS:") {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        let Some(entry) = line.strip_prefix("    ") else {
            break;
        };
        let Some((head, reason)) = entry.split_once(':') else {
            continue;
        };
        let mut words = head.split_whitespace();
        if let (Some(job), Some(stem)) = (words.next(), words.next()) {
            found.push((job.to_string(), stem.to_string(), reason.trim().to_string()));
        }
    }
    found
}

/// Returns each problem: a C test file that runs in no job and is in no exception, or a bad exception.
fn capi_test_problems(text: &str, stems: &[String]) -> Vec<String> {
    let exceptions = capi_exceptions(text);
    let mut problems = Vec::new();
    for job in CAPI_JOBS {
        let body = job_body(text, job);
        if body.is_empty() {
            problems.push(format!("job {job} is missing"));
            continue;
        }
        let full_run = body.lines().any(is_full_capi_run);
        for stem in stems {
            let named = body.contains(&format!("--test {stem}"));
            let excepted = exceptions
                .iter()
                .any(|(j, s, r)| j == job && s == stem && !r.is_empty());
            if !(full_run || named || excepted) {
                problems.push(format!(
                    "{job}: {stem} runs in no job and is in no exception"
                ));
            }
        }
    }
    for (job, stem, reason) in &exceptions {
        if !CAPI_JOBS.contains(&job.as_str()) || !stems.contains(stem) || reason.is_empty() {
            problems.push(format!("bad exception: {job} {stem}"));
        }
    }
    problems
}

/// The file stems of capi/tests/*.rs.
fn capi_test_stems() -> Vec<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/tests");
    let mut stems: Vec<String> = std::fs::read_dir(folder)
        .expect("read capi/tests")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension()? != "rs" {
                return None;
            }
            Some(path.file_stem()?.to_string_lossy().into_owned())
        })
        .collect();
    stems.sort();
    stems
}

/// Given release-ci.yml and capi/tests, when read, then each test file runs in each job or is in the exception list with a reason.
#[test]
fn every_capi_test_file_runs_in_each_job_or_is_excepted() {
    let text = read(".github/workflows/release-ci.yml");
    let problems = capi_test_problems(&text, &capi_test_stems());
    assert!(problems.is_empty(), "{problems:?}");
}

/// Given the job commands with only the old named list of tests, when checked, then the file `geometry_c` is reported in no job.
#[test]
fn check_fails_when_a_capi_test_file_is_in_no_job() {
    let text = read(".github/workflows/release-ci.yml")
        .replace(
            "-p \"$LIB_CAPI_PACKAGE\"\n",
            "-p \"$LIB_CAPI_PACKAGE\" --test distance3\n",
        )
        .replace(
            "-p \"$LIB_CAPI_PACKAGE\" --config",
            "-p \"$LIB_CAPI_PACKAGE\" --test distance3 --config",
        );
    let problems = capi_test_problems(&text, &capi_test_stems());
    assert!(
        problems.iter().any(|p| p.contains("geometry_c")),
        "{problems:?}"
    );
    assert!(
        problems.iter().any(|p| p.starts_with("native:")),
        "{problems:?}"
    );
}

/// Given an exception with no reason, when checked, then the check reports it.
#[test]
fn check_fails_for_an_exception_without_a_reason() {
    let text = read(".github/workflows/release-ci.yml")
        .lines()
        .map(|line| {
            if line.trim_start().starts_with("musl geometry_c:") {
                "    musl geometry_c:"
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let problems = capi_test_problems(&text, &capi_test_stems());
    assert!(
        problems.iter().any(|p| p.contains("bad exception")),
        "{problems:?}"
    );
}
