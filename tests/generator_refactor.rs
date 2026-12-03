//! Given generator helpers, route checks and deterministic sampling retain their behavior.

#[cfg(test)]
mod common;

use std::process::Command;

#[test]
fn given_generator_when_linted_then_no_baseline_is_needed() {
    let available = Command::new("ruff").arg("--version").output();
    if available.is_err() {
        return;
    }
    let output = Command::new("ruff")
        .args([
            "check",
            "--config",
            "tools/lint/ruff.toml",
            "tools/oracle/gen_fixtures.py",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|error| panic!("Ruff failed: {error}"));
    assert!(output.status.success(), "{output:?}");
}
