//! Given docs/uncertainty-scope.md, when a test compares it with the public functions of src/, then
//! each function is in the table with "in scope" or a reason.

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The names of the `pub fn` at the start of a line in `src/*.rs` (not `src/simd/`).
fn public_functions() -> Vec<String> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(format!("{}/src", env!("CARGO_MANIFEST_DIR"))).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if std::path::Path::new(&name)
            .extension()
            .is_none_or(|x| x != "rs")
        {
            continue;
        }
        for line in read(&format!("src/{name}")).lines() {
            let rest = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("pub const fn "));
            if let Some(rest) = rest {
                let fn_name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                names.push(fn_name);
            }
        }
    }
    names
}

#[test]
fn each_public_function_is_in_the_table_with_a_scope_or_a_reason() {
    let doc = read("docs/uncertainty-scope.md");
    let functions = public_functions();
    assert!(
        functions.len() >= 35,
        "too few functions found: {}",
        functions.len()
    );
    for name in &functions {
        let prefix = format!("| `{name}` | ");
        let line = doc
            .lines()
            .find(|l| l.starts_with(&prefix))
            .unwrap_or_else(|| panic!("{name} is not in docs/uncertainty-scope.md"));
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 3, "{line}");
        let scope = cells.get(1).copied().unwrap_or("");
        let reason = cells.get(2).copied().unwrap_or("");
        assert!(scope == "in scope" || scope == "not in scope", "{line}");
        assert!(reason.len() > 3, "{name} has no limits or reason");
    }
}

#[test]
fn the_table_has_no_function_that_src_lacks() {
    let doc = read("docs/uncertainty-scope.md");
    let functions = public_functions();
    for line in doc.lines().filter(|l| {
        l.starts_with("| `") && l.contains(" | in scope | ")
            || l.starts_with("| `") && l.contains(" | not in scope | ")
    }) {
        let name = line
            .trim_start_matches("| `")
            .split('`')
            .next()
            .unwrap_or("");
        assert!(
            functions.iter().any(|f| f == name),
            "{name} is not a public function of src/"
        );
    }
}
