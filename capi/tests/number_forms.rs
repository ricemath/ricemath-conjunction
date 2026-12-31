//! Generated number forms must agree with their plain C counterparts.
#[test]
fn generated_number_forms_are_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let status = std::process::Command::new("python3")
        .args(["-I", "tools/gen_capi_numbers.py", "--check"])
        .current_dir(root)
        .status()
        .expect("run number-form coverage");
    assert!(status.success());
}
