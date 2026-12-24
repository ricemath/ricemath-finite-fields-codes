//! Given the C release workflow and its page, when read, then the release rules hold.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// Return the lines of the `release:` job, up to the next top-level job.
fn release_job(text: &str) -> String {
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with("  release:") {
            inside = true;
        } else if inside && line.starts_with("  ") && !line.starts_with("   ") {
            break;
        }
        if inside {
            out.push(line);
        }
    }
    out.join("\n")
}

/// Check the workflow text and the page; return the list of failed rules.
fn problems(text: &str, page: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for need in [
        "'v*'",
        "'c-v*'",
        "workflow_dispatch:",
        "SHA256SUMS.txt",
        "permissions:\n  contents: read",
    ] {
        if !text.contains(need) {
            bad.push(format!("workflow lacks {need}"));
        }
    }
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !text.contains(target) {
            bad.push(format!("workflow lacks target {target}"));
        }
    }
    for line in text.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        let hex = sha.len() == 40 && sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        if !hex {
            bad.push(format!("unpinned action: {line}"));
        }
    }
    let job = release_job(text);
    if !job.contains("if: github.event_name == 'push' &&") {
        bad.push("release job is not gated on push".into());
    }
    if job.contains("workflow_dispatch") {
        bad.push("release job names workflow_dispatch".into());
    }
    for need in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-finite-fields-codes/releases",
        "ricemath-finite-fields-codes-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        if !page.contains(need) {
            bad.push(format!("page lacks {need}"));
        }
    }
    bad
}

#[test]
fn workflow_and_page_pass() {
    let bad = problems(
        &read(".github/workflows/c-release.yml"),
        &read("docs/c-api.md"),
    );
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn removed_pin_is_found() {
    let text = read(".github/workflows/c-release.yml");
    let pin = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1";
    let broken = text.replacen(pin, "actions/checkout@v7", 1);
    let bad = problems(&broken, &read("docs/c-api.md"));
    assert!(bad.iter().any(|b| b.contains("unpinned")), "{bad:?}");
}

#[test]
fn dispatch_reaching_release_is_found() {
    let text = read(".github/workflows/c-release.yml");
    let gate = "if: github.event_name == 'push' &&";
    let broken = text.replace(gate, "if: github.event_name == 'workflow_dispatch' ||");
    let bad = problems(&broken, &read("docs/c-api.md"));
    assert!(bad.iter().any(|b| b.contains("not gated")), "{bad:?}");
}

#[test]
fn matrix_levels_flags_and_count_hold() {
    let text = read(".github/workflows/c-release.yml");
    let entries = text.matches("          - target: ").count();
    assert_eq!(entries, 10, "matrix entries");
    assert_eq!(text.matches("level: baseline").count(), 6);
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            let entry = format!("          - target: {target}\n");
            let found = text.split(&entry).skip(1).any(|rest| {
                rest.lines()
                    .take(5)
                    .any(|l| l.trim() == format!("level: {level}"))
            });
            assert!(found, "{target} {level}");
        }
    }
    assert!(text.contains("aarch64-pc-windows-msvc"));
    assert!(text.contains("windows-11-arm"));
    assert!(text.contains("-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!text.contains("target-cpu=native"));
    assert!(text.contains("-arch=$arch -host_arch=$arch"));
    assert!(text.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(text.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(text.contains("built and not run"));
    assert!(text.contains("RICEMATH_FINITE_FIELDS_CODES_LIB"));
    assert!(text.contains("PYRMATHFINITEFIELDSCODES_BACKEND=ctypes"));
    let page = read("docs/c-api.md");
    let normal = page.find("| `<target>` (no level)").expect("normal row");
    let v3 = page.find("| `<target>-x86-64-v3`").expect("v3 row");
    assert!(normal < v3, "normal archive first");
}
