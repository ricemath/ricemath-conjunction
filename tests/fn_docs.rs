//! Regression checks for the public-function documentation gate.

use std::process::Command;

/// Why `program` cannot run, or `None` when it can.
fn missing_tool(program: &str) -> Option<String> {
    match Command::new(program).arg("--version").output() {
        Ok(output) if output.status.success() => None,
        Ok(output) if output.status.code() == Some(127) => {
            Some(format!("{program} cannot start or returned exit status 127"))
        }
        Ok(output) => Some(format!("{program} --version failed: {}", output.status)),
        Err(error) => Some(format!("{program} cannot start: {error}")),
    }
}

fn run_checker(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 was present")
}

#[test]
fn missing_tool_names_the_program() {
    let reason = missing_tool("no-such-tool-for-fn-docs").expect("a missing program has a reason");
    assert!(
        reason.starts_with("no-such-tool-for-fn-docs cannot start"),
        "{reason}"
    );
}

#[test]
fn given_checker_when_self_test_then_missing_sections_are_rejected() {
    // This checks a lint tool of the repository, not the library.
    if let Some(reason) = missing_tool("python3") {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3: {reason}"
        );
        eprintln!("SKIP given_checker_when_self_test_then_missing_sections_are_rejected: {reason}");
        return;
    }
    let result = run_checker(&["-I", "tools/lint/check_fn_docs.py", "--self-test"]);
    assert!(result.status.success(), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stdout).contains("self-test: ok"));
}

#[test]
fn given_crate_when_docs_checked_then_all_sections_exist() {
    // This checks a lint tool of the repository, not the library.
    if let Some(reason) = missing_tool("python3") {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3: {reason}"
        );
        eprintln!("SKIP given_crate_when_docs_checked_then_all_sections_exist: {reason}");
        return;
    }
    let result = run_checker(&["-I", "tools/lint/check_fn_docs.py"]);
    assert!(result.status.success(), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stdout).contains("all sections present"));
}
