//! Checks that the distance3 uncertainty decisions remain documented.
#![cfg(test)]

use std::path::Path;

const FUNCTIONS: [(&str, &str); 3] = [
    ("distance3", "mahalanobis_3d"),
    ("distance3", "mahalanobis_3d_batch"),
    ("distance3", "mahalanobis_3d_combined"),
];

#[test]
fn named_functions_have_resolved_uncertainty_marks() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::env::var("CARGO_MANIFEST_DIR")?;
    let lists = Path::new(&root).join("docs/number-forms");
    if !lists.is_dir() {
        eprintln!("docs/number-forms is absent in the unpacked package; skipping repository marks");
        return Ok(());
    }
    for (module, name) in FUNCTIONS {
        let table = std::fs::read_to_string(lists.join(format!("{module}.tsv")))?;
        let mut lines = table.lines();
        let header = lines.next().ok_or("number-form table has no header")?;
        let reason_column = header
            .split('\t')
            .position(|column| column == "reason")
            .ok_or("number-form table has no reason column")?;
        let row = lines
            .find(|line| line.split('\t').next() == Some(name))
            .ok_or_else(|| format!("{module}::{name}: missing number-form row"))?;
        let reason = row
            .split('\t')
            .nth(reason_column)
            .ok_or_else(|| format!("{module}::{name}: missing reason column"))?;
        assert!(
            !reason.contains("to do"),
            "{module}::{name}: unresolved reason: {reason}"
        );
    }
    Ok(())
}
