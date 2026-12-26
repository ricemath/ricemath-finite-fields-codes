//! Given release-ci.yml, when read, then each job tests the unpacked package.
#![cfg(test)]

use std::fs;
use std::path::Path;

/// Return the text of one top-level job, up to the next job.
fn job(text: &str, name: &str) -> String {
    let head = format!("  {name}:");
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if line == head {
            inside = true;
        } else if inside && line.starts_with("  ") && !line.starts_with("   ") {
            break;
        }
        if inside {
            out.push(line);
        }
    }
    assert!(inside, "job {name} is missing");
    out.join("\n")
}

fn workflow() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml");
    fs::read_to_string(path).expect("read release-ci.yml")
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no package step"
        );
        assert!(body.contains("tar -xzf"), "{name}: no unpack");
        assert!(
            body.contains("\"$LIB_CRATE\"-*"),
            "{name}: the unpacked folder is not used"
        );
    }
    assert!(job(&text, "native").contains(
        "CARGO_TARGET_DIR=\"$GITHUB_WORKSPACE/target/package-test\" cargo test --release"
    ));
    assert!(job(&text, "musl").contains("cargo test --release)"));
    assert!(job(&text, "emulated").contains("cross test --release --target ${{ matrix.target }})"));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
    assert!(job(&text, "emulated").contains("expected exactly one .crate file"));
}

#[test]
fn windows_path_goes_through_cygpath() {
    let body = job(&workflow(), "native");
    assert!(body.contains(
        "if [ \"$RUNNER_OS\" = Windows ]; then pkg_dir=\"$(cygpath -u \"$pkg_dir\")\"; fi"
    ));
}
