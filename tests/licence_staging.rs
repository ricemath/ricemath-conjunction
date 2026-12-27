//! Every wheel the release workflow builds carries the licence files: the build stages them first and the job checks them.

use std::path::Path;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

fn read(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&full)
        .unwrap_or_else(|error| panic!("read {}: {error}", full.display()))
}

/// The steps of a workflow text: each chunk starts at a line `      - ` and holds the step to the next one.
fn steps(text: &str) -> Vec<&str> {
    text.split("\n      - ").skip(1).collect()
}

/// The jobs of a workflow text: a key of two spaces and a colon, after the line `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let key = line
            .strip_prefix("  ")
            .filter(|rest| !rest.starts_with(' '))
            .and_then(|rest| rest.strip_suffix(':'))
            .filter(|name| {
                !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            });
        if let Some(name) = key {
            found.push((name.to_owned(), String::new()));
        } else if let Some((_, body)) = found.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    found
}

/// Steps that run `maturin build` without a call of the staging script before it, in the same step.
fn steps_missing_stage(text: &str) -> Vec<String> {
    steps(text)
        .into_iter()
        .filter(|step| step.contains("maturin build"))
        .filter(
            |step| match (step.find(STAGE), step.find("maturin build")) {
                (Some(stage), Some(build)) => stage > build,
                _ => true,
            },
        )
        .map(|step| step.lines().next().unwrap_or_default().to_owned())
        .collect()
}

/// Jobs that run `maturin build` without a call of the wheel check after it, in the same job.
fn jobs_missing_check(text: &str) -> Vec<String> {
    jobs(text)
        .into_iter()
        .filter(|(_, body)| body.contains("maturin build"))
        .filter(
            |(_, body)| match (body.find("maturin build"), body.find(CHECK)) {
                (Some(build), Some(check)) => check < build,
                _ => true,
            },
        )
        .map(|(name, _)| name)
        .collect()
}

/// Given the wheel workflow, when every maturin build is read, then each step stages the licence files first.
#[test]
fn each_maturin_build_step_stages_the_licence_files_first() {
    let wheels = read(".github/workflows/wheels.yml");
    let builds = steps(&wheels)
        .iter()
        .filter(|s| s.contains("maturin build"))
        .count();
    assert_eq!(
        builds, 3,
        "linux container, macOS and Windows, free-threaded"
    );
    assert!(
        steps_missing_stage(&wheels).is_empty(),
        "{:?}",
        steps_missing_stage(&wheels)
    );
}

/// Given the wheel workflow, when every wheel job is read, then each job checks its wheels after the build.
#[test]
fn each_wheel_job_checks_its_wheels_before_the_upload() {
    let wheels = read(".github/workflows/wheels.yml");
    let names: Vec<String> = jobs(&wheels).into_iter().map(|(name, _)| name).collect();
    assert!(names.contains(&"wheels".to_owned()) && names.contains(&"freethreaded".to_owned()));
    assert!(
        jobs_missing_check(&wheels).is_empty(),
        "{:?}",
        jobs_missing_check(&wheels)
    );
    assert!(
        !jobs(&wheels)
            .iter()
            .any(|(name, body)| name == "sdist" && body.contains(STAGE))
    );
}

/// Given a workflow whose build step has lost its staging call, when the check runs, then the step is refused.
#[test]
fn a_changed_copy_without_the_staging_call_is_refused() {
    let wheels = read(".github/workflows/wheels.yml");
    let changed = wheels.replacen("          bash tools/python/stage_licences.sh\n", "", 1);
    assert_ne!(changed, wheels);
    assert_eq!(
        steps_missing_stage(&changed).len(),
        1,
        "{:?}",
        steps_missing_stage(&changed)
    );
    assert!(
        steps_missing_stage(&changed)[0].contains("Build"),
        "{:?}",
        steps_missing_stage(&changed)
    );
}

/// Given a workflow whose wheel job has lost its check, when the check runs, then the job is refused.
#[test]
fn a_changed_copy_without_the_wheel_check_is_refused() {
    let wheels = read(".github/workflows/wheels.yml");
    let changed = wheels.replace("check_wheel_licences.py wheelhouse\n", "true\n");
    assert_ne!(changed, wheels);
    assert_eq!(
        jobs_missing_check(&changed),
        vec!["wheels".to_owned(), "freethreaded".to_owned()]
    );
}

/// Given the gate, when it builds the wheel, then it stages the licence files before maturin build.
#[test]
fn the_gate_stages_the_licence_files_before_maturin_build() {
    let gate = read("tools/gate.sh");
    let stage = gate.find(STAGE).expect("gate calls the staging script");
    let build = gate
        .find("maturin build --quiet")
        .expect("gate builds the wheel");
    assert!(stage < build);
}
