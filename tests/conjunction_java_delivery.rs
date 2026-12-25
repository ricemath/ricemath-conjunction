//! Given the Java page and binding, when they are read, then the page teaches the plain call first, the
//! measured call comes later, and every in-scope conjunction method has a measured overload and a
//! Propagate method.

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn camel(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in name.chars() {
        if c == '_' {
            up = true;
        } else if up {
            out.extend(c.to_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

// Given java/README.md, when read in order, then the plain example comes before any uncertainty word.
#[test]
fn plain_call_comes_first() {
    let page = read("java/README.md");
    let quick = page.find("## Quick start").expect("Quick start");
    let errors = page.find("## Errors").expect("Errors");
    let section = page.find("## Uncertainty propagation").expect("section");
    assert!(quick < errors && errors < section);
    let example = page[quick..errors].to_lowercase();
    for word in ["uncertain", "measured"] {
        assert!(!example.contains(word), "{word} in the plain quick start");
    }
    let tail = &page[section..];
    assert!(tail.contains("Plain calls do not change"));
    assert!(tail.contains("side by side"));
    assert!(tail.contains("Conjunction.normalQuantile(0.975)"));
    assert!(tail.contains("new Measured(0.975, 0.001)"));
}

// Given docs/uncertainty-scope.md and the C library, when each in-scope function that has a C propagate
// function is looked up, then Conjunction.java has a same-name Measured overload and an array-based
// Propagate method. The in-scope functions with record inputs have no C propagate function yet, so no
// Java method can call one; they are not checked here.
#[test]
fn every_in_scope_method_has_overload_and_propagate() {
    let scope = read("docs/uncertainty-scope.md");
    let java = read("java/src/main/java/com/ricemath/conjunction/Conjunction.java");
    let capi = read("capi/src/uncertain.rs") + &read("capi/src/lib.rs");
    let mut checked = 0;
    for line in scope.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let [_, name, status, ..] = cells.as_slice() else {
            continue;
        };
        let Some(name) = name.strip_prefix('`').and_then(|n| n.strip_suffix('`')) else {
            continue;
        };
        if *status != "in scope" || name.ends_with("_u") || name.ends_with("_propagate") {
            continue;
        }
        let method = camel(name);
        if !capi.contains(&format!("rm_conjunction_{name}_propagate")) {
            continue;
        }
        // Vector results (adapter `multi`, the geometry functions) have no Java result type yet.
        let export = format!("rm_conjunction_{name}_propagate,");
        if capi
            .lines()
            .any(|l| l.contains(&export) && l.contains(", multi, "))
        {
            continue;
        }
        assert!(
            java.contains(&format!(" {method}(Measured")),
            "{method}: no Measured overload"
        );
        assert!(
            java.contains(&format!(
                " {method}Propagate(double[] value, double[] stdDev)"
            )),
            "{method}: no Propagate method"
        );
        checked += 1;
    }
    assert!(checked >= 10, "only {checked} methods checked");
}
