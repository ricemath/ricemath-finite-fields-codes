//! Given public functions, the documentation checker enforces their required sections.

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
fn given_missing_sections_when_checked_then_rejected() {
    if python_missing() {
        return;
    }
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    assert!(result.is_ok(), "Python must run: {result:?}");
    let output = result.unwrap_or_else(|error| panic!("Python failed: {error}"));
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("self-test ok"));
}

#[test]
fn given_crate_when_checked_then_all_public_functions_have_sections() {
    if python_missing() {
        return;
    }
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    assert!(result.is_ok(), "Python must run: {result:?}");
    let output = result.unwrap_or_else(|error| panic!("Python failed: {error}"));
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("public function docs: ok"));
}
