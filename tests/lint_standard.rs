//! Given lint standard v1, the checker accepts the repository and rejects rule violations.

#[cfg(test)]
mod common;

use std::process::Command;

#[test]
fn given_repository_when_checked_then_configuration_and_baselines_match() {
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let Ok(output) = result else {
        eprintln!("SKIP: python3 could not start: {result:?}");
        return;
    };
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: ok,"));
}

#[test]
fn given_rule_violations_when_self_tested_then_each_is_rejected() {
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let Ok(output) = result else {
        eprintln!("SKIP: python3 could not start: {result:?}");
        return;
    };
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: self-test ok"));
}
