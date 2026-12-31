//! Checks printed results on the worked examples page against the public Rust API.

use ricemath_conjunction::{Encounter, apsis_gap, encounter_duration, mahalanobis_2d};

fn page() -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/pages/examples.md");
    if !root.join("docs/pages").is_dir() {
        eprintln!("docs/pages folder absent in unpacked crate; skipping page check");
        return None;
    }
    Some(std::fs::read_to_string(path).expect("worked examples page must exist"))
}

fn output_for<'a>(page: &'a str, heading: &str) -> &'a str {
    let (_, tail) = page.split_once(heading).expect("example heading exists");
    let (_, tail) = tail.split_once("```text\n").expect("printed result exists");
    tail.split_once("```")
        .expect("printed result closes")
        .0
        .trim()
}

fn blocks<'a>(page: &'a str, language: &str) -> Vec<&'a str> {
    let fence = format!("```{language}\n");
    page.split(&fence)
        .skip(1)
        .map(|tail| tail.split_once("```").expect("code block closes").0)
        .collect()
}

#[test]
fn worked_examples_show_current_outputs_for_rust_and_python() {
    let Some(page) = page() else { return };
    let rust = blocks(&page, "rust");
    let python = blocks(&page, "python");
    assert_eq!(rust.len(), 3);
    assert_eq!(python.len(), 3);
    for (rust, python) in rust.iter().zip(&python) {
        assert!(rust.contains("fn main()"));
        assert!(python.contains("print(f\""));
    }
    assert!(rust[0].contains("encounter_duration(3.0_f64, 2.0, 5.0)?"));
    assert!(python[0].contains("encounter_duration(3.0, 2.0, 5.0)"));
    assert!(rust[1].contains("apsis_gap(7_000_000.0_f64, 0.0, 7_100_000.0, 0.0)?"));
    assert!(python[1].contains("apsis_gap(7_000_000.0, 0.0, 7_100_000.0, 0.0)"));
    assert!(rust[2].contains("mahalanobis_2d(encounter)?"));
    assert!(python[2].contains("mahalanobis_2d(encounter)"));

    let duration = encounter_duration(3.0_f64, 2.0, 5.0).expect("valid duration");
    assert_eq!(
        output_for(&page, "## Check how long a close pass lasts"),
        format!("Time inside sphere = {duration:.1} s")
    );

    let gap = apsis_gap(7_000_000.0_f64, 0.0, 7_100_000.0, 0.0).expect("valid gap");
    assert_eq!(
        output_for(&page, "## Compare two orbit paths"),
        format!("Radial gap = {gap:.0} m")
    );

    let encounter = Encounter {
        xm: 3.0_f64,
        zm: 0.0,
        sxx: 4.0,
        sxz: 0.0,
        szz: 1.0,
    };
    let distance = mahalanobis_2d(encounter).expect("valid encounter");
    assert_eq!(
        output_for(&page, "## Measure miss against position uncertainty"),
        format!("Miss in standard deviations = {distance:.1}")
    );
}
