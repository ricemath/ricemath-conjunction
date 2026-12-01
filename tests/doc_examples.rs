//! Executable README and guide examples, with checks that the published blocks match.

#[test]
fn readme_quick_start_block_1() {
    use ricemath_conjunction::{Encounter, pc_foster};
    let encounter = Encounter {
        xm: 3.0_f64,
        zm: 0.0,
        sxx: 4.0,
        sxz: 0.0,
        szz: 1.0,
    };
    let pc = pc_foster(encounter, 0.01);
    assert!(matches!(pc, Ok(value) if value > 0.0 && value < 1.0));
}

// Given the crate-root exports, when reading the README, then every function has an index row.
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    assert!(readme.contains("## Find a function by its inputs and result"));
    for export in include_str!("../src/lib.rs").split("pub use ").skip(1) {
        let Some((declaration, _)) = export.split_once(';') else {
            continue;
        };
        let Some((_, names)) = declaration.split_once("::") else {
            continue;
        };
        for name in names.trim_matches(['{', '}']).split(',').map(str::trim) {
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
}

// Given the first four README guides, when their Rust blocks are read, then each has an exact test body.
#[test]
fn guide_blocks_match_executable_examples() -> Result<(), Box<dyn core::error::Error>> {
    let tests = include_str!("doc_examples.rs");
    for page in [
        "closest-approach-and-encounter-plane",
        "collision-probability-foster-chan-square",
        "covariance-principal-axes-and-mahalanobis-distance",
        "normal-interval-probability",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path)?;
        let mut blocks = 0;
        for (index, tail) in guide.split("```rust\n").skip(1).enumerate() {
            blocks += 1;
            let Some((body, _)) = tail.split_once("```") else {
                return Err(format!("unclosed Rust block in {page}").into());
            };
            let name = format!("fn {}_block_{}()", page.replace('-', "_"), index + 1);
            let Some((_, function)) = tests.split_once(&name) else {
                return Err(format!("missing executable example {name}").into());
            };
            let Some((_, function)) = function.split_once(" {\n") else {
                return Err(format!("missing body for {name}").into());
            };
            let Some((function, _)) = function.split_once("\n}") else {
                return Err(format!("missing end for {name}").into());
            };
            let normalize = |text: &str| text.split_whitespace().collect::<String>();
            assert_eq!(normalize(body), normalize(function), "example drift: {name}");
        }
        assert!(blocks > 0, "missing Rust example in {page}");
    }
    Ok(())
}
