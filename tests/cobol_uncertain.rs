//! Given the COBOL `-U` copybook entries, when the COBOL test driver and the example are built over the C
//! library and run, then the references, the errors, the notes and the unavailable outputs agree; and the
//! COBOL user page shows the plain example first and both calls later.

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Build the C library and compile one COBOL program; return its path.
#[cfg(unix)]
fn build(source: &str, name: &str) -> PathBuf {
    let release = root().join("target/release");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let built = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-conjunction-capi",
        ])
        .current_dir(root())
        .status()
        .expect("cargo build of the C library");
    assert!(built.success(), "the C library does not build");
    let out_dir = root().join("target/cobol_uncertain_test");
    std::fs::create_dir_all(&out_dir).expect("create the build folder");
    let exe = out_dir.join(name);
    let compiled = Command::new("cobc")
        .args(["-x", "-free", "-static", "-Wall", "-I"])
        .arg(root().join("cobol/copy"))
        .arg("-o")
        .arg(&exe)
        .arg(root().join(source))
        .arg(format!("-L{}", release.display()))
        .arg("-lricemath_conjunction_capi")
        .status()
        .expect("cobc must be installed");
    assert!(compiled.success(), "{source} does not compile");
    exe
}

#[cfg(unix)]
struct Case {
    name: String,
    linked: bool,
    value: Vec<f64>,
    std_dev: Vec<f64>,
}

#[cfg(unix)]
struct Out {
    status: i32,
    field: String,
    value: [f64; 3],
    std_dev: [f64; 3],
    gradient: Vec<f64>,
    note: [i32; 3],
    text: [String; 3],
}

#[cfg(unix)]
const IN_LEN: usize = 40 + 4 + 112;
#[cfg(unix)]
const OUT_LEN: usize = 4 + 32 + 24 + 24 + 168 + 12 + 120;

#[cfg(unix)]
fn run_cases(cases: &[Case], tag: &str) -> Vec<Out> {
    let exe = build("cobol/test/uncertain.cob", &format!("unctest_{tag}"));
    let dir = root().join("target/cobol_uncertain_test");
    let (inp, outp) = (
        dir.join(format!("{tag}.in")),
        dir.join(format!("{tag}.out")),
    );
    let mut bytes = Vec::new();
    for c in cases {
        let mut name = c.name.clone().into_bytes();
        name.resize(40, b' ');
        bytes.extend(name);
        bytes.extend(i32::from(c.linked).to_ne_bytes());
        for list in [&c.value, &c.std_dev] {
            for i in 0..7 {
                bytes.extend(list.get(i).copied().unwrap_or(0.0).to_ne_bytes());
            }
        }
    }
    assert_eq!(bytes.len(), IN_LEN * cases.len());
    std::fs::write(&inp, bytes).expect("write the input");
    let run = Command::new(&exe)
        .env("LD_LIBRARY_PATH", root().join("target/release"))
        .env("RM_UNC_IN", &inp)
        .env("RM_UNC_OUT", &outp)
        .output()
        .expect("run the COBOL driver");
    assert!(
        run.status.success(),
        "driver failed: {}",
        String::from_utf8_lossy(&run.stdout)
    );
    let data = std::fs::read(&outp).expect("read the output");
    assert_eq!(data.len(), OUT_LEN * cases.len(), "output size");
    let f64s = |b: &[u8]| -> Vec<f64> {
        b.chunks(8)
            .map(|x| f64::from_ne_bytes(x.try_into().unwrap()))
            .collect()
    };
    let text = |b: &[u8]| {
        String::from_utf8_lossy(b)
            .trim_matches(|c| c == ' ' || c == '\0')
            .to_owned()
    };
    data.chunks(OUT_LEN)
        .map(|r| {
            let value = f64s(&r[36..60]);
            let std_dev = f64s(&r[60..84]);
            let note: Vec<i32> = r[252..264]
                .chunks(4)
                .map(|x| i32::from_ne_bytes(x.try_into().unwrap()))
                .collect();
            Out {
                status: i32::from_ne_bytes(r[0..4].try_into().unwrap()),
                field: text(&r[4..36]),
                value: value.try_into().unwrap(),
                std_dev: std_dev.try_into().unwrap(),
                gradient: f64s(&r[84..252]),
                note: note.try_into().unwrap(),
                text: [text(&r[264..304]), text(&r[304..344]), text(&r[344..384])],
            }
        })
        .collect()
}

#[cfg(unix)]
fn numbers(text: &str) -> Vec<f64> {
    text.split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect()
}

#[cfg(unix)]
fn close(got: f64, want: f64, what: &str) {
    assert!(
        (got - want).abs() <= 1e-9 * want.abs() + 1e-300,
        "{what}: {got} != {want}"
    );
}

/// Given `tests/data/uncertain_reference.tsv`, when every row runs through its COBOL -U entry with the
/// default or the linked correlation, then value, `std_dev` and the gradient row agree with the reference.
#[cfg(unix)]
#[test]
fn cobol_agrees_with_uncertainty_references() {
    if !tool_present("cobc", "--version") {
        return;
    }
    let table = read("tests/data/uncertain_reference.tsv");
    let mut cases = Vec::new();
    let mut want = Vec::new();
    for line in table.lines().filter(|l| !l.starts_with('#')) {
        let cells: Vec<&str> = line.split('\t').collect();
        let name = cells[0]
            .trim_end_matches("_propagate")
            .trim_end_matches("_u");
        let (variant, output) = cells[1].split_once('/').unwrap_or((cells[1], ""));
        let index = match output {
            "k" | "hi" => 1,
            _ => 0,
        };
        cases.push(Case {
            name: name.to_owned(),
            linked: variant == "linked",
            value: numbers(cells[2]),
            std_dev: numbers(cells[3]),
        });
        want.push((
            index,
            numbers(cells[4]),
            cells[5].parse::<f64>().unwrap(),
            cells[6].parse::<f64>().unwrap(),
        ));
    }
    let outs = run_cases(&cases, "reference");
    for ((case, out), (index, gradient, std_dev, value)) in cases.iter().zip(&outs).zip(&want) {
        let what = format!("{} linked={}", case.name, case.linked);
        assert_eq!(out.status, 0, "{what}: status");
        close(out.value[*index], *value, &what);
        close(out.std_dev[*index], *std_dev, &what);
        let n = gradient.len();
        for (j, g) in gradient.iter().enumerate() {
            close(
                out.gradient[index * n + j],
                *g,
                &format!("{what} gradient {j}"),
            );
        }
    }
}

/// Given exact inputs, bad deviations and an out-of-range nominal value, when COBOL -U calls run, then exact
/// inputs give zero deviation, bad deviations give an error naming `std_dev` and a bad value names its input.
#[cfg(unix)]
#[test]
fn cobol_validates_measured_inputs() {
    if !tool_present("cobc", "--version") {
        return;
    }
    let case = |p: f64, s: f64| Case {
        name: "normal_quantile".into(),
        linked: false,
        value: vec![p],
        std_dev: vec![s],
    };
    let outs = run_cases(
        &[
            case(0.3, 0.0),
            case(0.3, -0.1),
            case(0.3, f64::NAN),
            case(0.3, f64::INFINITY),
            case(2.0, 0.0),
        ],
        "validate",
    );
    assert_eq!(outs[0].status, 0);
    assert_eq!(outs[0].std_dev[0], 0.0);
    for o in &outs[1..4] {
        assert_ne!(o.status, 0);
        assert_eq!(o.field, "std_dev");
    }
    assert_ne!(outs[4].status, 0);
    assert_ne!(outs[4].field, "std_dev");
}

/// Given an input interval that leaves its range and a seam that cannot be linearised, when the COBOL driver
/// reads the note field and the note text, then success carries `near_limit` naming the input and a call with
/// no available output gives status 7.
#[cfg(unix)]
#[test]
fn cobol_reports_limits_and_unavailable_outputs() {
    if !tool_present("cobc", "--version") {
        return;
    }
    let outs = run_cases(
        &[
            Case {
                name: "normal_quantile".into(),
                linked: false,
                value: vec![0.001],
                std_dev: vec![0.0008],
            },
            Case {
                name: "principal_2d".into(),
                linked: false,
                value: vec![1.0, 0.0, 1.0],
                std_dev: vec![0.01; 3],
            },
        ],
        "notes",
    );
    assert_eq!(outs[0].status, 0);
    assert_eq!(outs[0].note[0], 1 + 256);
    assert_eq!(outs[0].text[0], "near_limit: input 1");
    assert_eq!(outs[1].status, 7);
}

/// Given the example program, when it is built and run, then it prints the plain value, the uncertain value,
/// the `near_limit` text and the `std_dev` error.
#[cfg(unix)]
#[test]
fn cobol_example_prints_notes() {
    if !tool_present("cobc", "--version") {
        return;
    }
    let exe = build("cobol/examples/uncertain.cob", "uncertain");
    let run = Command::new(exe)
        .env("LD_LIBRARY_PATH", root().join("target/release"))
        .output()
        .expect("run the example");
    let text = String::from_utf8_lossy(&run.stdout).into_owned();
    assert!(run.status.success(), "{text}");
    for want in [
        "plain     =  0.818594",
        "value     =  0.818594",
        "note text = near_limit: input 1",
        "error     = std_dev",
    ] {
        assert!(text.contains(want), "missing {want:?} in:\n{text}");
    }
}

/// Given docs/uncertainty-scope.md and the C header, when the copybook is read, then every function in
/// scope that the C library propagates has a -U entry and the copybooks are current.
#[test]
#[cfg(unix)]
fn cobol_copybook_covers_the_declared_scope() {
    let copy = read("cobol/copy/RMUNC.cpy");
    let scope = read("docs/uncertainty-scope.md");
    let header = read("capi/include/ricemath_conjunction_uncertain.h");
    let mut count = 0;
    for line in scope.lines().filter(|l| l.contains("| in scope |")) {
        let name = line.split('`').nth(1).unwrap();
        if header.contains(&format!("rm_conjunction_{name}_propagate(")) {
            let entry = format!(
                "RM-{}-U VALUE \"rm_conjunction_{name}_propagate\"",
                name.to_uppercase().replace('_', "-")
            );
            assert!(copy.contains(&entry), "no entry for {name}");
            count += 1;
        }
    }
    assert_eq!(count, 30);
    if !tool_present("python3", "--version") {
        return;
    }
    let check = Command::new("python3")
        .args(["-I", "tools/gen_cobol_uncertain.py", "--check"])
        .current_dir(root())
        .output()
        .expect("run the generator");
    assert!(check.status.success(), "copybooks are stale");
}

/// Given the COBOL user page, when it is read, then the first code block has no uncertainty terms and a later
/// section shows both calls, the note access and the sentence that plain calls do not change.
#[test]
fn cobol_page_documents_both_call_forms() {
    let page = read("cobol/README.md");
    let first = page.find("```cobol").expect("a first COBOL example");
    let end = first
        + 10
        + page[first + 10..]
            .find("```")
            .expect("end of the first example");
    let block = page[first..end].to_lowercase();
    for word in [
        "measured",
        "std_dev",
        "uncertain",
        "note_text",
        "correlation",
        "-u",
    ] {
        assert!(!block.contains(word), "the first example uses {word}");
    }
    let section = page
        .find("## Measured inputs")
        .expect("the section Measured inputs");
    assert!(section > end, "the section comes before the plain example");
    let tail = &page[section..];
    assert!(
        tail.contains("*> Plain call.") && tail.contains("*> Measured call"),
        "no side by side calls"
    );
    assert!(tail.contains("rm_conjunction_note_text"), "no note access");
    assert!(
        tail.contains("A plain call does not change"),
        "no sentence on plain calls"
    );
}
