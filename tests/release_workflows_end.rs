//! Release workflows must run to their end: tools installed, names defined, tag check right.

use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;

fn workflows_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("no .github/workflows folder here (unpacked crate); skipped");
        None
    }
}

fn read_all(dir: &PathBuf) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).expect("read workflows folder") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let text = std::fs::read_to_string(&path).expect("read workflow");
            out.push((
                path.file_name().unwrap().to_string_lossy().into_owned(),
                text,
            ));
        }
    }
    out.sort();
    out
}

/// Split a workflow into (job name, job text) pieces.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn lib_names(text: &str) -> Vec<String> {
    let bytes: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_');
        if word_start && bytes[i..i + 4] == ['L', 'I', 'B', '_'] {
            let mut j = i + 4;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == '_')
            {
                j += 1;
            }
            out.push(bytes[i..j].iter().collect());
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let defined: HashSet<String> = text
        .lines()
        .filter_map(|l| {
            let t = l.trim_start();
            let (name, _) = t.split_once(':')?;
            name.starts_with("LIB_").then(|| name.to_string())
        })
        .collect();
    let mut bad: Vec<String> = lib_names(text)
        .into_iter()
        .filter(|n| !defined.contains(n))
        .collect();
    bad.sort();
    bad.dedup();
    bad
}

/// Given a workflow with an undefined `$LIB_` name, when the check runs, then it fails and names it.
#[test]
fn undefined_lib_name_is_found() {
    let text = "env:\n  LIB_A: 1\njobs:\n  x:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
}

/// Given each workflow, when read, then each `$LIB_` name used is defined.
#[test]
fn every_lib_name_is_defined() {
    let Some(dir) = workflows_dir() else { return };
    for (file, text) in read_all(&dir) {
        let bad = undefined_lib_names(&text);
        assert!(bad.is_empty(), "{file}: undefined {bad:?}");
    }
}

/// Given each job, when read, then each program it calls is installed earlier in the job.
#[test]
fn tools_are_installed_before_use() {
    let Some(dir) = workflows_dir() else { return };
    for (file, text) in read_all(&dir) {
        for (job, body) in jobs(&text) {
            if let Some(pos) = body.find("cpanm --notest") {
                let before = &body[..pos];
                assert!(
                    before.contains("install -y cpanminus"),
                    "{file}:{job}: cpanm not installed"
                );
                assert!(
                    before.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                    "{file}:{job}: no PERL5LIB"
                );
            }
            {
                let tool = "pytest";
                let uses = body.lines().any(|l| {
                    let t = l.trim();
                    !t.starts_with('#') && (t.contains("-m pytest") || t.starts_with("pytest "))
                });
                if uses {
                    let first_use = body
                        .find("-m pytest")
                        .or_else(|| body.find("pytest "))
                        .unwrap();
                    assert!(
                        body[..first_use].contains("pip install")
                            && body[..first_use].contains(tool),
                        "{file}:{job}: {tool} not installed"
                    );
                }
            }
            let java = body.lines().any(|l| {
                let t = l.trim();
                t.starts_with("javac ")
                    || t.starts_with("java ")
                    || t.starts_with("mvn ")
                    || t.contains("; mvn ")
            });
            if java {
                assert!(
                    body.contains("actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961"),
                    "{file}:{job}: no setup-java"
                );
                assert!(
                    !body.contains("JAVA_HOME_"),
                    "{file}:{job}: machine JAVA_HOME name used"
                );
            }
        }
    }
}

/// Given c-release, when the cpu probe is built, then `target` is made first.
#[test]
fn c_release_makes_target_before_probe() {
    let Some(dir) = workflows_dir() else { return };
    let text = std::fs::read_to_string(dir.join("c-release.yml")).expect("read c-release.yml");
    let m = text.find("mkdir -p target\n").expect("mkdir -p target");
    let r = text.find("-o target/cpu-level").expect("rustc cpu-level");
    assert!(m < r);
}

fn tag_step_script(text: &str) -> String {
    let start = text
        .find("- name: Check tag version against tarball")
        .expect("step");
    let rest = &text[start..];
    let run = rest.find("run: |\n").expect("run") + "run: |\n".len();
    let mut out = String::new();
    for line in rest[run..].lines() {
        if let Some(l) = line.strip_prefix("          ") {
            out.push_str(l);
            out.push('\n');
        } else if line.trim().is_empty() {
            out.push('\n');
        } else {
            break;
        }
    }
    out
}

fn tag_check(script: &str, tag: &str) -> bool {
    let tmp = std::env::temp_dir().join(format!("cpan-tag-{}-{}", std::process::id(), tag));
    let dist = tmp.join("dist");
    std::fs::create_dir_all(&dist).expect("mkdir");
    std::fs::write(dist.join("Math-RiceMath-Conjunction-v0.2.0.tar.gz"), "").expect("touch");
    let status = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&tmp)
        .env("GITHUB_REF_NAME", tag)
        .status()
        .expect("run bash");
    let _ = std::fs::remove_dir_all(&tmp);
    status.success()
}

/// Given the tag check step, when run for v0.2.0 and perl-v0.2.0 it passes; for v0.2.1 it fails.
#[test]
fn cpan_tag_check_compares_without_v() {
    let Some(dir) = workflows_dir() else { return };
    let text = std::fs::read_to_string(dir.join("cpan.yml")).expect("read cpan.yml");
    let script = tag_step_script(&text);
    assert!(tag_check(&script, "v0.2.0"));
    assert!(tag_check(&script, "perl-v0.2.0"));
    assert!(!tag_check(&script, "v0.2.1"));
    assert!(text.contains("Math-RiceMath-Conjunction-$version"));
    assert!(text.contains("version=\"v${version}\""));
}
