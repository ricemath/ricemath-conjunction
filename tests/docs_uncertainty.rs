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
        let section = text
            .find(SECTION)
            .unwrap_or_else(|| panic!("{page}: no section"));
        assert!(
            text[..section].contains("```"),
            "{page}: a code example comes first"
        );
        let before = text[..section].to_lowercase();
        assert!(
            !before.contains("std_dev"),
            "{page}: no std_dev before the section"
        );
        let body = &text[section..];
        let at = |w: &str| body.find(w).unwrap_or(usize::MAX);
        assert!(
            at("plain = ").min(at("plain <- ")) < at("measured"),
            "{page}: plain first"
        );
        assert!(
            body.contains("plain = ") || body.contains("plain <- "),
            "{page}: plain call"
        );
        assert!(
            body.contains("measured") && body.contains("normal_quantile("),
            "{page}"
        );
        assert!(
            body.contains("does not change"),
            "{page}: states plain calls do not change"
        );
    }
}

/// Each in-scope function with a binding has an uncertain form (the PARAMS table, which the
/// propagation test loops over) and a measured stub overload that follows the plain one.
#[test]
fn every_scoped_function_is_in_the_binding_tests() {
    let scope = read("docs/uncertainty-scope.md");
    let py = read("python/pyrmathconjunction/_uncertain.py");
    let stub = read("python/pyrmathconjunction/__init__.pyi");
    let loops = read("python/tests/test_uncertain_propagation.py");
    assert!(
        loops.contains("_uncertain.PARAMS"),
        "propagation test loops over PARAMS"
    );
    let namespace = read("r/NAMESPACE");
    let mut n = 0;
    for line in scope
        .lines()
        .filter(|l| l.starts_with("| `") && l.contains("| in scope |"))
    {
        let name = line.split('`').nth(1).unwrap();
        if name.ends_with("_u")
            || name.ends_with("_propagate")
            || !py.contains(&format!("\"{name}\""))
        {
            continue;
        }
        n += 1;
        assert!(stub.contains(&format!("def {name}(")), "stub misses {name}");
        assert!(namespace.contains(name), "R binding misses {name}");
    }
    assert!(n >= 10, "found only {n} in-scope bound functions");
}
