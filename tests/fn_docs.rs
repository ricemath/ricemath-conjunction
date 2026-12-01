//! Regression checks for the public-function documentation gate.

use std::process::Command;

#[test]
fn given_checker_when_self_test_then_missing_sections_are_rejected() {
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the standard-library documentation checker");
    assert!(result.status.success(), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stdout).contains("self-test: ok"));
}

#[test]
fn given_crate_when_docs_checked_then_all_sections_exist() {
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the standard-library documentation checker");
    assert!(result.status.success(), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stdout).contains("all sections present"));
}
