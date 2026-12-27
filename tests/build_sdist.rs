//! The Python source package is built only by `tools/python/build_sdist.sh`. With copies of the
//! licence files in `python/`, the script still builds the package, the archive holds each licence
//! file once at its root, the copies are back after the run, and a failed build restores them too.
//! No workflow job runs `maturin sdist` directly.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

// The tests change the licence copies in python/, so they run one at a time.
static LOCK: Mutex<()> = Mutex::new(());

const LICENCES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

// The unpacked crate of `cargo package` has no tools/, python/ or .github/. These tests read
// those folders, so they run only in a full checkout and return early in the package test.
fn in_full_checkout() -> bool {
    repo().join("tools/python/build_sdist.sh").is_file()
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("build-sdist-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch folder");
    dir
}

fn run_script(out: &Path, maturin: Option<&str>) -> std::process::Output {
    let mut cmd = Command::new("bash");
    cmd.arg(repo().join("tools/python/build_sdist.sh")).arg(out);
    if let Some(tool) = maturin {
        cmd.env("MATURIN", tool);
    }
    cmd.output().expect("run tools/python/build_sdist.sh")
}

fn archive_of(out: &Path) -> PathBuf {
    let mut found: Vec<PathBuf> = fs::read_dir(out)
        .expect("output folder")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.to_string_lossy().ends_with(".tar.gz"))
        .collect();
    found.sort();
    found.pop().expect("a .tar.gz source package")
}

fn archive_names(archive: &Path) -> Vec<String> {
    let listing = Command::new("tar")
        .arg("-tzf")
        .arg(archive)
        .output()
        .expect("list the archive");
    assert!(listing.status.success(), "tar -tzf failed");
    String::from_utf8_lossy(&listing.stdout)
        .lines()
        .map(str::to_owned)
        .collect()
}

fn put_copies_in_python() {
    for name in LICENCES {
        fs::copy(repo().join(name), repo().join("python").join(name)).expect("copy licence file");
    }
}

fn assert_copies_restored() {
    for name in LICENCES {
        let root = fs::read(repo().join(name)).expect("root licence file");
        let copy = fs::read(repo().join("python").join(name))
            .unwrap_or_else(|_| panic!("python/{name} was not put back"));
        assert_eq!(
            root, copy,
            "python/{name} differs from the root file after the run"
        );
    }
}

#[test]
fn source_package_builds_with_licence_copies_present() {
    if !in_full_checkout() {
        return;
    }
    let _guard = LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    put_copies_in_python();
    let out = scratch("copies");
    let result = run_script(&out, None);
    assert!(
        result.status.success(),
        "build_sdist.sh failed with the copies present:\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let names = archive_names(&archive_of(&out));
    for name in LICENCES {
        let at_root = names
            .iter()
            .filter(|n| n.split_once('/').is_some_and(|(_, rest)| rest == name))
            .count();
        assert_eq!(at_root, 1, "{name} must be in the archive once at its root");
    }
    assert_copies_restored();
    let _ = fs::remove_dir_all(&out);
}

#[test]
fn failed_build_still_restores_licence_copies() {
    if !in_full_checkout() {
        return;
    }
    let _guard = LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    put_copies_in_python();
    let out = scratch("fail");
    let result = run_script(&out, Some("false"));
    assert!(
        !result.status.success(),
        "a failing maturin must fail the script"
    );
    assert_copies_restored();
    let _ = fs::remove_dir_all(&out);
}

#[test]
fn no_workflow_runs_maturin_sdist_directly() {
    if !in_full_checkout() {
        return;
    }
    let dir = repo().join(".github/workflows");
    let mut checked = 0;
    for entry in fs::read_dir(&dir).expect("workflow folder") {
        let path = entry.expect("workflow entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        checked += 1;
        let text = fs::read_to_string(&path).expect("workflow text");
        for (number, line) in text.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with('#') {
                continue;
            }
            assert!(
                !(code.contains("maturin")
                    && code.contains("sdist")
                    && !code.contains("build_sdist")),
                "{}:{} runs maturin sdist directly",
                path.display(),
                number + 1
            );
        }
    }
    assert!(checked > 0, "no workflow files found");
}

#[test]
fn sdist_job_copies_no_licence_file() {
    if !in_full_checkout() {
        return;
    }
    let text = fs::read_to_string(repo().join(".github/workflows/wheels.yml")).expect("wheels.yml");
    let start = text.find("\n  sdist:\n").expect("sdist job");
    let end = text.find("\n  freethreaded:\n").expect("freethreaded job");
    let job = &text[start..end];
    assert!(
        job.contains("tools/python/build_sdist.sh"),
        "sdist job calls the script"
    );
    for name in LICENCES {
        assert!(
            !job.contains(&format!("cp {name}")),
            "sdist job copies {name}"
        );
    }
}
