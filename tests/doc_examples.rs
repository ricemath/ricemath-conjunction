//! Executable README examples and checks for the README task index.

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
