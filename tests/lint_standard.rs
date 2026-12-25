//! Given lint standard v1, the checker accepts the repository and rejects rule violations.

#[cfg(test)]
mod common;
mod tool_present;
use tool_present::tool_present;

use std::process::Command;

#[cfg(unix)]
#[test]
fn given_repository_when_checked_then_configuration_and_baselines_match() {
    if !tool_present("python3", "--version") {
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

#[cfg(unix)]
#[test]
fn given_rule_violations_when_self_tested_then_each_is_rejected() {
    if !tool_present("python3", "--version") {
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
