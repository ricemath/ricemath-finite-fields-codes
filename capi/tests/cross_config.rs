//! Given .github/cross.toml and release-ci.yml, when read, then s390x and powerpc64le use the native runner, each target has a table, and job emulated sets `CROSS_CONFIG`.
#![cfg(test)]

use std::fs;
use std::path::Path;

fn read_repo_file(rel: &str) -> String {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    fs::read_to_string(&base).unwrap_or_else(|e| panic!("cannot read {}: {e}", base.display()))
}

/// Return the text of one top-level job, up to the next top-level job.
fn job(text: &str, name: &str) -> String {
    let head = format!("  {name}:");
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if line == head {
            inside = true;
        } else if inside
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.ends_with(':')
        {
            break;
        }
        if inside {
            out.push(line);
        }
    }
    out.join("\n")
}

/// Return the lines of one [target.<triple>] table, up to the next table header.
fn target_table(toml: &str, triple: &str) -> Option<String> {
    let head = format!("[target.{triple}]");
    let mut out = Vec::new();
    let mut inside = false;
    for line in toml.lines() {
        if line.trim() == head {
            inside = true;
            continue;
        }
        if inside && line.trim_start().starts_with('[') {
            break;
        }
        if inside {
            out.push(line);
        }
    }
    if inside { Some(out.join("\n")) } else { None }
}

const TARGETS: [&str; 5] = [
    "i686-unknown-linux-gnu",
    "armv7-unknown-linux-gnueabihf",
    "s390x-unknown-linux-gnu",
    "riscv64gc-unknown-linux-gnu",
    "powerpc64le-unknown-linux-gnu",
];

#[test]
fn every_emulated_target_has_a_table() {
    let toml = read_repo_file(".github/cross.toml");
    for t in TARGETS {
        assert!(
            target_table(&toml, t).is_some(),
            "missing [target.{t}] table"
        );
    }
}

#[test]
fn s390x_and_powerpc64le_run_on_the_native_runner() {
    let toml = read_repo_file(".github/cross.toml");
    for t in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let table = target_table(&toml, t).unwrap_or_else(|| panic!("missing [target.{t}]"));
        assert!(
            table.lines().any(|l| l.trim() == "runner = \"native\""),
            "[target.{t}] lost runner = \"native\""
        );
    }
}

#[test]
fn the_other_targets_do_not_set_a_runner() {
    let toml = read_repo_file(".github/cross.toml");
    for t in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "riscv64gc-unknown-linux-gnu",
    ] {
        let table = target_table(&toml, t).unwrap_or_else(|| panic!("missing [target.{t}]"));
        assert!(
            !table.contains("runner"),
            "[target.{t}] must not set a runner"
        );
    }
}

#[test]
fn job_emulated_sets_cross_config_and_installs_qemu_first() {
    let wf = read_repo_file(".github/workflows/release-ci.yml");
    let job_text = job(&wf, "emulated");
    assert!(!job_text.is_empty(), "job emulated not found");
    assert!(
        job_text.contains("CROSS_CONFIG="),
        "job emulated does not set CROSS_CONFIG"
    );
    assert!(
        job_text.contains(".github/cross.toml"),
        "CROSS_CONFIG must point at .github/cross.toml"
    );
    let qemu = job_text
        .find("Install QEMU handlers and cross")
        .expect("QEMU step missing");
    let cross = job_text
        .find("cross test")
        .expect("cross test step missing");
    assert!(
        qemu < cross,
        "QEMU handler step must come before cross test"
    );
}
