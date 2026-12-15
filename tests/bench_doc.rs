//! Given docs/benchmarks.md, when it is read, then it has three measurements for each batch function
//! and the command that makes them. Given README.md, when it is read, then it shows the feature `simd`.

const FUNCTIONS: [&str; 2] = ["apsis_gap_batch", "encounter_duration_batch"];
const SIZES: [&str; 3] = ["64", "1000", "100000"];

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn table_has_three_sizes_for_each_function() {
    let doc = read("docs/benchmarks.md");
    assert!(doc.contains("cargo bench --features simd --bench batch"));
    for function in FUNCTIONS {
        for size in SIZES {
            let prefix = format!("| {function} | {size} | ");
            let line = doc
                .lines()
                .find(|l| l.starts_with(&prefix))
                .unwrap_or_else(|| panic!("no row for {function} at {size}"));
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 5, "{line}");
            for cell in cells.iter().skip(2) {
                let value: f64 = cell.parse().unwrap_or_else(|_| panic!("{line}"));
                assert!(value > 0.0, "{line}");
            }
        }
    }
}

#[test]
fn readme_shows_the_feature() {
    let readme = read("README.md");
    assert!(readme.contains("--features simd"));
    assert!(readme.contains("same bits"));
    assert!(readme.contains("docs/benchmarks.md"));
}
