//! Given lint standard v1, the checker accepts the repository and rejects rule violations.

#[cfg(test)]
mod common;

use std::process::Command;

// Tests of the repository tools need Python 3. They skip with a reason when it is missing.
fn python_missing() -> bool {
    let found = Command::new("python3")
        .args(["-I", "-c", "pass"])
        .output()
        .is_ok_and(|output| output.status.success());
    if !found {
        eprintln!("skipped: python3 is not available");
    }
    !found
}

#[test]
fn given_repository_when_checked_then_configuration_and_baselines_match() {
    if python_missing() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|error| panic!("Python failed: {error}"));
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: ok,"));
}

#[test]
fn given_rule_violations_when_self_tested_then_each_is_rejected() {
    if python_missing() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|error| panic!("Python failed: {error}"));
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: self-test ok"));
}
