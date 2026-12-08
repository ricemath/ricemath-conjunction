//! Checks that README.md, the crate page on crates.io, is written for users of the crate.

const README: &str = include_str!("../README.md");

/// Returns the byte offset of a heading line, or `None` when the heading is absent.
fn heading(text: &str) -> Option<usize> {
    README
        .match_indices(text)
        .map(|(offset, _)| offset)
        .find(|&offset| {
            (offset == 0 || README[..offset].ends_with('\n'))
                && README[offset + text.len()..].starts_with(['\n', '\r'])
        })
}

// Given README.md, when its first line is read, then it is the crate name heading.
#[test]
fn first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-conjunction"));
}

// Given README.md, when the second block is read, then it is a plain description and not a heading.
#[test]
fn description_follows_title() {
    let mut blocks = README
        .split("\n\n")
        .map(str::trim)
        .filter(|b| !b.is_empty());
    assert_eq!(blocks.next(), Some("# ricemath-conjunction"));
    let description = blocks.next().unwrap_or_default();
    assert!(!description.starts_with('#'), "no description after title");
    assert!(description.contains("collision probability"));
}

// Given README.md, when the headings are located, then Install, Example and Citations come in order.
#[test]
fn main_headings_are_in_order() {
    let install = heading("## Install").expect("missing ## Install");
    let example = heading("## Example").expect("missing ## Example");
    let citations = heading("## Citations and licence").expect("missing ## Citations and licence");
    assert!(install < example && example < citations);
    if let Some(languages) = heading("## Other languages") {
        assert!(example < languages, "## Other languages before ## Example");
    }
}

// Given README.md, when the Install section is read, then it has the cargo add command.
#[test]
fn install_uses_cargo_add() {
    let install = heading("## Install").expect("missing ## Install");
    let example = heading("## Example").expect("missing ## Example");
    assert!(README[install..example].contains("cargo add ricemath-conjunction"));
}

// Given README.md, when it is searched, then no text about repository work or publish state occurs.
#[test]
fn no_repository_work_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

// Given README.md, when Other languages is read, then each language has a header, a status and a link.
#[test]
fn each_language_has_header_status_and_link() {
    let languages = heading("## Other languages").expect("missing ## Other languages");
    let section = &README[languages..];
    let expected = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut previous = 0;
    for (title, document) in expected {
        let start = heading(title).unwrap_or_else(|| panic!("missing {title}"));
        assert!(
            start > languages && start > previous,
            "{title} is out of order"
        );
        previous = start;
        let body = README[start + title.len()..]
            .split("\n#")
            .next()
            .unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "no status under {title}"
        );
        assert!(
            body.contains(&format!("]({document})")),
            "no link under {title}"
        );
    }
    assert!(section.contains("### MATLAB and Octave"));
}
