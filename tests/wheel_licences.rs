//! The wheel jobs stage the licence files before `maturin build` and check the wheels before upload.
//! The tests read `.github/workflows/wheels.yml` and refuse a copy of it that drops a call.

use std::fs;
use std::path::PathBuf;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

fn workflow_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/wheels.yml")
}

fn workflow() -> String {
    fs::read_to_string(workflow_path()).expect("read wheels.yml")
}

/// Returns the steps (text from one `- ` step marker to the next) of the workflow that run
/// `maturin build` without a staging call before it in the same step.
fn steps_without_stage(text: &str) -> Vec<String> {
    text.split("\n      - ")
        .filter(|step| match step.find("maturin build") {
            Some(at) => !step[..at].contains(STAGE),
            None => false,
        })
        .map(|step| step.lines().next().unwrap_or("").to_string())
        .collect()
}

/// Returns the wheel jobs whose upload comes before a licence check.
fn jobs_without_check(text: &str) -> Vec<String> {
    let mut missing = Vec::new();
    for job in ["wheels", "freethreaded"] {
        let start = text.find(&format!("\n  {job}:\n")).expect("job present");
        // The job body runs to the next job key: a line with exactly two spaces, then a name.
        let rest = &text[start + 1..];
        let mut end = rest.len();
        let mut offset = 0;
        for line in rest.split_inclusive('\n') {
            let is_job_key = line.starts_with("  ")
                && !line.starts_with("   ")
                && line.trim_end().ends_with(':');
            if offset > 0 && is_job_key {
                end = offset;
                break;
            }
            offset += line.len();
        }
        let body = &rest[..end];
        let upload = body.find("upload-artifact").unwrap_or(body.len());
        let check = body.find(CHECK);
        if check.map_or(true, |at| at > upload) {
            missing.push(job.to_string());
        }
    }
    missing
}

#[test]
fn every_maturin_build_step_stages_the_licences_first() {
    let text = workflow();
    assert!(text.contains("maturin build"), "wheels.yml builds wheels");
    let missing = steps_without_stage(&text);
    assert!(
        missing.is_empty(),
        "steps without {STAGE} before maturin build: {missing:?}"
    );
}

#[test]
fn every_wheel_job_checks_its_wheels_before_upload() {
    let missing = jobs_without_check(&workflow());
    assert!(
        missing.is_empty(),
        "wheel jobs without {CHECK} before upload: {missing:?}"
    );
}

#[test]
fn sdist_job_does_not_stage_the_licences() {
    let text = workflow();
    let start = text.find("\n  sdist:\n").expect("sdist job");
    let end = text.find("\n  freethreaded:\n").expect("freethreaded job");
    assert!(
        !text[start..end].contains(STAGE),
        "the source package job does not call the staging script"
    );
}

#[test]
fn a_changed_copy_without_the_stage_call_is_refused() {
    let text = workflow();
    // Drop the staging call from the free-threaded step: the test must refuse the copy.
    let changed = text.replacen(&format!("bash {STAGE}\n          python -m pip install \"maturin>=1.7,<2\" pytest\n          (cd python"), "python -m pip install \"maturin>=1.7,<2\" pytest\n          (cd python", 1);
    assert_ne!(changed, text, "the mutation applied");
    assert!(
        steps_without_stage(&changed)
            .iter()
            .any(|step| step.contains("Build the free-threaded wheel")),
        "a step without the call is refused"
    );
}

#[test]
fn a_changed_copy_without_the_check_is_refused() {
    let text = workflow();
    let changed = text.replace(&format!("python3 -I {CHECK} wheelhouse"), "true");
    assert_ne!(changed, text, "the mutation applied");
    assert!(jobs_without_check(&changed).contains(&"wheels".to_string()));
}
