//! The release workflows install what they call: each used `$LIB_` name is defined, each job that
//! calls `cpanm` or `pytest` installs it earlier, and each Java job has the setup-java step.
//! The unpacked crate has no `.github/`: then the tests print a message and pass.

use std::fs;
use std::path::PathBuf;

fn workflows() -> Option<Vec<(String, String)>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        eprintln!("SKIP: no .github/workflows folder here");
        return None;
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).expect("workflow folder").flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("yml") {
            let text = fs::read_to_string(&path).expect("workflow text");
            out.push((entry.file_name().to_string_lossy().into_owned(), text));
        }
    }
    out.sort();
    Some(out)
}

/// Split a workflow into jobs: the text after each two-space `name:` line under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_job = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_owned(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn code_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.trim_start().starts_with('#'))
}

/// Names `LIB_*` that appear in `text`.
fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let boundary = i == 0
            || !bytes
                .get(i - 1)
                .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');
        if boundary && bytes.get(i..i + 4) == Some(b"LIB_") {
            let mut j = i + 4;
            while bytes
                .get(j)
                .is_some_and(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
            {
                j += 1;
            }
            if j > i + 4 {
                names.push(text.get(i..j).unwrap_or_default().to_owned());
            }
            i = j;
        } else {
            i += 1;
        }
    }
    names
}

fn lib_problems(name: &str, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let defined: Vec<String> = code_lines(text)
        .filter_map(|l| {
            let t = l.trim_start();
            let (key, _) = t.split_once(':')?;
            key.starts_with("LIB_").then(|| key.to_owned())
        })
        .collect();
    for line in code_lines(text) {
        for used in lib_names(line) {
            if !defined.contains(&used) && !line.trim_start().starts_with(&format!("{used}:")) {
                problems.push(format!("{name}: {used} is used and not defined"));
            }
        }
    }
    problems.sort();
    problems.dedup();
    problems
}

/// The step texts of a job before the first one that contains `needle`, and whether one exists.
fn tool_problems(name: &str, job: &str, tool: &str, installers: &[&str]) -> Vec<String> {
    let mut problems = Vec::new();
    let steps: Vec<&str> = job.split("\n      - ").collect();
    let call = |s: &str| {
        code_lines(s).any(|l| {
            let t = l.trim_start().trim_start_matches("run:").trim();
            t.starts_with(&format!("{tool} ")) || t.contains(&format!("python -m {tool}"))
        })
    };
    let Some(first) = steps.iter().position(|s| call(s)) else {
        return problems;
    };
    let before = steps.get(..first).unwrap_or_default().join("\n");
    if !installers.iter().all(|i| before.contains(i)) {
        problems.push(format!("{name}: {tool} is called with no earlier install"));
    }
    problems
}

fn all_problems(files: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (name, text) in files {
        problems.extend(lib_problems(name, text));
        for (job_name, job) in jobs(text) {
            let label = format!("{name}:{job_name}");
            problems.extend(tool_problems(
                &label,
                &job,
                "cpanm",
                &["install -y cpanminus", "PERL5LIB=", "GITHUB_PATH"],
            ));
            problems.extend(tool_problems(&label, &job, "pytest", &["pip install"]));
            let uses_java = code_lines(&job).any(|l| {
                let t = l.trim_start();
                ["javac ", "java ", "javadoc ", "mvn "]
                    .iter()
                    .any(|p| t.starts_with(p))
            });
            if uses_java && !job.contains("actions/setup-java@") {
                problems.push(format!("{label}: Java is used with no setup-java step"));
            }
            if job.contains("JAVA_HOME_") {
                problems.push(format!("{label}: names a machine JAVA_HOME_ variable"));
            }
        }
    }
    problems
}

#[test]
fn release_workflows_install_what_they_call() {
    let Some(files) = workflows() else { return };
    assert!(!files.is_empty(), "no workflow files found");
    let problems = all_problems(&files);
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn an_undefined_lib_name_fails_and_is_named() {
    let text =
        "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    let problems = lib_problems("t.yml", text);
    assert_eq!(problems, vec!["t.yml: LIB_MISSING is used and not defined"]);
}

#[test]
fn a_job_with_cpanm_and_no_install_fails() {
    let text = "jobs:\n  j:\n    steps:\n      - run: cpanm --notest X\n";
    let problems = all_problems(&[("t.yml".to_owned(), text.to_owned())]);
    assert_eq!(problems.len(), 1, "{problems:?}");
}

#[test]
fn a_java_job_without_setup_java_fails() {
    let text = "jobs:\n  j:\n    steps:\n      - run: |\n          javac A.java\n";
    let problems = all_problems(&[("t.yml".to_owned(), text.to_owned())]);
    assert_eq!(problems.len(), 1, "{problems:?}");
}
