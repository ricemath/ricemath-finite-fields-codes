//! Given public functions, the documentation checker enforces their required sections.

#[cfg(test)]
mod common;
mod tool_present;
use tool_present::tool_present;

use std::process::Command;

#[cfg(unix)]
#[test]
fn given_missing_sections_when_checked_then_rejected() {
    if !tool_present("python3", "--version") {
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

#[cfg(unix)]
#[test]
fn given_crate_when_checked_then_all_public_functions_have_sections() {
    if !tool_present("python3", "--version") {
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
