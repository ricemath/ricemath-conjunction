//! Given a small sample of the register, when `tools/bibliography.py --check` runs, then each
//! rule of the register fails with the name of the function and passes when the sample is right.
#![cfg(unix)]

#[path = "../tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SRC: &str = "/// Doc.\npub fn pc_a() {}\n";
const WORKS: &str =
    "[w1]\nkind = \"paper\"\nauthors = [\"A, B.\"]\ntitle = \"T\"\nyear = 2000\nchecked = \"no\"\n";
const FUNCS: &str = "[\"pc_a\"]\nkind = \"published\"\nmethod = \"docs/methods/alfano.md#pc_a\"\nrefs = [{ work = \"w1\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";
const METHODS: &str = "# Methods\n\n## pc_a\n\nText.\n";

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
    fs::write(p, text).expect("write");
}

fn tool(root: &Path, mode: &str) -> (bool, String) {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !manifest.join("tools").exists() {
        eprintln!("SKIP bibliography check: tools/ folder is absent");
        return (true, String::new());
    }
    let script = manifest.join("tools/bibliography.py");
    assert!(
        script.exists(),
        "tools/ exists but tools/bibliography.py is absent"
    );
    let out = Command::new("python3")
        .args(["-I"])
        .arg(script)
        .args([mode, "--root"])
        .arg(root)
        .output()
        .expect("run python3");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// A right sample: one gap function, written with `--write`.
fn sample(name: &str) -> Option<PathBuf> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !manifest.join("tools").is_dir() {
        static SKIP: std::sync::Once = std::sync::Once::new();
        SKIP.call_once(|| eprintln!("SKIP bibliography tests: tools/ folder is absent"));
        return None;
    }
    if !tool_present("python3", "--version") {
        return None;
    }
    let root = std::env::temp_dir().join(format!("bib-{}-{name}", std::process::id()));
    drop(fs::remove_dir_all(&root));
    put(&root, "src/alfano.rs", SRC);
    put(&root, "docs/bibliography/works.toml", WORKS);
    put(&root, "docs/bibliography/functions.toml", FUNCS);
    put(&root, "docs/methods/alfano.md", METHODS);
    put(&root, "docs/missing-citations.txt", "pc_a\tnot read\n");
    put(&root, "docs/bibliography/first-gaps.txt", "pc_a\n");
    let (ok, text) = tool(&root, "--write");
    assert!(ok, "{text}");
    Some(root)
}

fn fails_with(name: &str, change: impl Fn(&Path), word: &str) {
    let Some(root) = sample(name) else { return };
    change(&root);
    let (ok, text) = tool(&root, "--check");
    assert!(
        !ok && text.contains(word),
        "wanted failure with {word}: {text}"
    );
    drop(fs::remove_dir_all(&root));
}

#[test]
fn right_sample_passes() {
    let Some(root) = sample("right") else { return };
    let (ok, text) = tool(&root, "--check");
    assert!(ok, "{text}");
    drop(fs::remove_dir_all(&root));
}

#[test]
fn new_function_without_entry_fails() {
    fails_with(
        "noentry",
        |r| put(r, "src/alfano.rs", &format!("{SRC}pub fn pc_b() {{}}\n")),
        "pc_b: public function has no entry",
    );
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    fails_with(
        "firstgaps",
        |r| put(r, "docs/bibliography/first-gaps.txt", "other\n"),
        "pc_a: gap name is not in",
    );
}

#[test]
fn incomplete_function_outside_gap_list_fails() {
    fails_with(
        "nogap",
        |r| put(r, "docs/missing-citations.txt", ""),
        "pc_a: not complete",
    );
}

#[test]
fn complete_function_in_gap_list_fails() {
    fails_with(
        "completegap",
        |r| {
            let f = FUNCS
                .replace("\"none\"", "\"direct\"")
                .replace("\"missing\"", "\"p. 3\"");
            put(r, "docs/bibliography/functions.toml", &f);
        },
        "pc_a: complete function is in",
    );
}

#[test]
fn gap_name_not_in_src_fails() {
    fails_with(
        "nosrc",
        |r| put(r, "docs/missing-citations.txt", "pc_a\tx\npc_z\tx\n"),
        "pc_z: gap name does not exist",
    );
}

#[test]
fn ref_with_unknown_work_fails() {
    fails_with(
        "nowork",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &FUNCS.replace("w1", "w9"),
            );
        },
        "ref names no work",
    );
}

#[test]
fn direct_ref_without_locator_fails() {
    fails_with(
        "nolocator",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &FUNCS.replace("\"none\"", "\"direct\""),
            );
        },
        "needs a locator",
    );
}

#[test]
fn via_without_work_fails() {
    fails_with(
        "novia",
        |r| {
            let f = FUNCS
                .replace("\"none\"", "\"via\"")
                .replace("\"missing\"", "\"p. 3\"");
            put(r, "docs/bibliography/functions.toml", &f);
        },
        "via is missing",
    );
}

#[test]
fn missing_heading_fails() {
    fails_with(
        "noheading",
        |r| put(r, "docs/methods/alfano.md", "# Methods\n"),
        "heading of",
    );
}

#[test]
fn written_file_that_differs_fails() {
    fails_with(
        "differs",
        |r| put(r, "src/alfano.rs", SRC),
        "alfano.rs differs",
    );
}

#[test]
fn check_writes_the_made_files_and_does_not_compare_them() {
    let Some(root) = sample("made") else { return };
    put(&root, "docs/bibliography/works.bib", "changed\n");
    put(&root, "docs/pages/bibliography.md", "changed\n");
    let (ok, text) = tool(&root, "--check");
    assert!(ok, "{text}");
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    assert!(bib.contains("@misc{"), "{bib}");
    drop(fs::remove_dir_all(&root));
}

#[test]
fn spec_read_above_register_fails() {
    fails_with(
        "spec",
        |r| {
            put(
                r,
                "spec/alfano.yaml",
                "citations:\n  - source: \"x\"\n    work: w1\n    locator: \"p. 1\"\n    read: direct\n",
            );
        },
        "more than the register says",
    );
}
