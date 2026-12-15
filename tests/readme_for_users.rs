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

// Given README.md, when the start is read, then the Languages line comes after the title and a plain description comes before Install.
#[test]
fn languages_line_and_description_come_before_install() {
    let mut blocks = README
        .split("\n\n")
        .map(str::trim)
        .filter(|b| !b.is_empty());
    assert_eq!(blocks.next(), Some("# ricemath-conjunction"));
    let languages = blocks.next().unwrap_or_default();
    assert!(languages.starts_with("**Languages:**"), "no Languages line");
    let description = blocks.next().unwrap_or_default();
    assert!(
        !description.starts_with('#'),
        "no description after Languages"
    );
    let install = heading("## Install").expect("missing ## Install");
    assert!(README[..install].contains("collision probability"));
    assert!(README[..install].contains("conjunction"));
}

// Given README.md, when the headings are located, then they come in the order of the page plan.
#[test]
fn main_headings_are_in_order() {
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut previous = 0;
    for title in order {
        let at = heading(title).unwrap_or_else(|| panic!("missing {title}"));
        assert!(at > previous, "{title} is out of order");
        previous = at;
    }
    assert!(
        heading("## Other languages").is_none(),
        "Other languages must go"
    );
}

// Given README.md, when the Install section is read, then it has the cargo add command, the versions and the import line.
#[test]
fn install_uses_cargo_add() {
    let install = heading("## Install").expect("missing ## Install");
    let quick = heading("## Quick start").expect("missing ## Quick start");
    let section = &README[install..quick];
    assert!(section.contains("cargo add ricemath-conjunction"));
    assert!(section.contains("1.85"));
    assert!(section.contains("use ricemath_conjunction::"));
}

// Given README.md, when the Release notes are read, then they have dates, newest first, and a link to the full CHANGELOG.md.
#[test]
fn release_notes_have_dates_newest_first() {
    let notes = heading("## Release notes").expect("missing ## Release notes");
    let help = heading("## Help").expect("missing ## Help");
    let section = &README[notes..help];
    let newest = section
        .find("### 0.1.2 (2026-12-14)")
        .expect("no 0.1.2 note");
    let newer = section
        .find("### 0.1.1 (2026-12-08)")
        .expect("no 0.1.1 note");
    assert!(newest < newer, "release notes are not newest first");
    let older = section
        .find("### 0.1.0 (2026-12-07)")
        .expect("no 0.1.0 note");
    assert!(newer < older, "release notes are not newest first");
    assert!(section.contains("/blob/main/CHANGELOG.md"));
}

// Given README.md, when the end is read, then the footer names justanyone.com, the copyright and the licences.
#[test]
fn footer_has_home_page_copyright_and_licence() {
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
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
        "not yet published",
        "factory",
        "progress table",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}
