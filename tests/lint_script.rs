//! Tests `tools/lint.sh` in a temporary git repository with a false linter on a small PATH.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let st = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(dir)
        .status()
        .expect("run git");
    assert!(st.success(), "git {args:?} failed");
}

fn run(dir: &Path, bin: &Path, args: &[&str]) -> Output {
    Command::new("/bin/sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(dir)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("HOME", dir)
        .output()
        .expect("run lint.sh")
}

#[test]
fn lint_script_selects_changed_languages_and_reports_findings() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/lint.sh");
    if !root.join("tools").is_dir() {
        eprintln!("skip: tools/ is not here (crate package has no tools/)");
        return;
    }
    let script_text = fs::read_to_string(&script).expect("tools/lint.sh is absent or unreadable");
    let have = |t: &str| {
        Command::new(t)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    };
    if !have("git") {
        eprintln!("skip: git is not installed");
        return;
    }
    let tmp = std::env::temp_dir().join(format!("lint_script_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let bin = tmp.join("bin");
    let repo = tmp.join("repo");
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(repo.join("tools")).unwrap();
    fs::create_dir_all(repo.join("matlab")).unwrap();
    fs::create_dir_all(repo.join("perl")).unwrap();
    fs::write(repo.join("tools/lint.sh"), script_text).unwrap();
    fs::write(repo.join("matlab/a.m"), "x = 1;\n").unwrap();
    fs::write(repo.join("perl/a.pl"), "1;\n").unwrap();
    // A false linter: fails when the file ok.flag is absent in the folder given last.
    for tool in ["mh_lint", "mh_style", "perlcritic", "podchecker"] {
        let path = bin.join(tool);
        fs::write(&path, "#!/bin/sh\ntest ! -e \"$PWD/FAIL\"\n").unwrap();
        Command::new("chmod").arg("+x").arg(&path).status().unwrap();
    }
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    // The commit above is on no remote, so mark it shared by a remote ref.
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);

    let clean = run(&repo, &bin, &[]);
    assert!(clean.status.success());
    assert!(!String::from_utf8_lossy(&clean.stdout).contains("is done"));

    fs::write(repo.join("perl/new.pl"), "1;\n").unwrap();
    let one = run(&repo, &bin, &[]);
    let text = String::from_utf8_lossy(&one.stdout).to_string();
    assert!(one.status.success());
    assert!(
        text.contains("lint: perl is done") && !text.contains("matlab"),
        "{text}"
    );

    fs::write(repo.join("FAIL"), "").unwrap();
    let bad = run(&repo, &bin, &[]);
    let text = String::from_utf8_lossy(&bad.stdout).to_string();
    assert_eq!(bad.status.code(), Some(1));
    assert!(text.contains("lint: perl has findings"), "{text}");

    // A missing tool is an error, not a skip.
    fs::remove_file(bin.join("perlcritic")).unwrap();
    let missing = run(&repo, &bin, &["perl"]);
    assert_eq!(missing.status.code(), Some(1));
    let _ = fs::remove_dir_all(&tmp);
}
