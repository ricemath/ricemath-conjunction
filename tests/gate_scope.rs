//! Runs the self-test of the gate's shorter-gate program (`tools/gate_scope.py`).
//! The crate package has no tools/ folder, so the test passes with a message when the file or python3 is absent.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "repository gate script is missing"
        );
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: python3"
            );
            eprintln!("skipped: python3 is not installed");
            return;
        }
    };
    let out = Command::new(python)
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
        .expect("run gate_scope self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
