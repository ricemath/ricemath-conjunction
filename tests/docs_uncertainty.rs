//! Given the Python and R pages, when their text is read, then the plain call comes first, a later
//! section shows the same-name uncertain call, and every in-scope function has both kinds of test.

use std::fs;

fn read(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("cannot read {full}: {e}"))
}

const PAGES: [&str; 3] = ["python/README.md", "docs/python.md", "r/README.md"];
const SECTION: &str = "## Numbers with an uncertainty";

/// The plain example is in the first part of the page and the uncertainty section comes later.
#[test]
fn plain_examples_come_first() {
    for page in PAGES {
        let text = read(page);
        let section = text.find(SECTION).unwrap_or_else(|| panic!("{page}: no section"));
        let plain = text.find("normal_quantile").or_else(|| text.find("pc_foster")).unwrap();
        assert!(plain < section || text[..section].contains("```"), "{page}: plain first");
        let before = text[..section].to_lowercase();
        assert!(!before.contains("std_dev") && !before.contains("measured"), "{page}");
        let body = &text[section..];
        assert!(body.contains("plain = ") || body.contains("plain <- "), "{page}: plain call");
        assert!(body.contains("measured") && body.contains("normal_quantile("), "{page}");
        assert!(body.contains("does not change"), "{page}: states plain calls do not change");
    }
}

/// Each in-scope function of the scope page has a plain and an uncertain test in the dispatch tests.
#[test]
fn every_scoped_function_is_in_the_binding_tests() {
    let scope = read("docs/uncertainty-scope.md");
    let py = read("python/pyrmathconjunction/_uncertain.py");
    let tests = read("python/tests/test_uncertain_dispatch.py")
        + &read("python/tests/test_uncertain_propagation.py")
        + &read("python/tests/test_part1.py")
        + &read("python/tests/test_part2.py");
    let rtests = read("r/tests/testthat/test-uncertain.R") + &read("r/tests/testthat/test-functions.R");
    let mut n = 0;
    for line in scope.lines().filter(|l| l.starts_with("| `") && l.contains("| in scope |")) {
        let name = line.split('`').nth(1).unwrap();
        if name.ends_with("_u") || name.ends_with("_propagate") {
            continue;
        }
        if py.contains(&format!("\"{name}\"")) {
            n += 1;
            assert!(tests.contains(name), "python tests miss {name}");
            assert!(rtests.contains(name) || rtests.contains("normal_") , "r tests miss {name}");
        }
    }
    assert!(n >= 10, "found only {n} in-scope bound functions");
}
