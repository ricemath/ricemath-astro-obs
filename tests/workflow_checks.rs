//! Reads `.github/workflows/` and checks the faults that stopped trial runs: a program that no step
//! installs, an undefined `LIB_` name, a missing Java set-up. The folder is not in the unpacked crate
//! file: then each test that needs it prints a message and passes.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn workflow_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        println!("skipped: .github/workflows is not in this package");
        None
    }
}

fn workflows(dir: &PathBuf) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).expect("read workflow folder") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            out.push((name, fs::read_to_string(&path).expect("read workflow")));
        }
    }
    out.sort();
    out
}

/// Text lines of each job: split at the keys with two spaces of indent under `jobs:`.
fn jobs(text: &str) -> Vec<(String, Vec<&str>)> {
    let mut out: Vec<(String, Vec<&str>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
        } else if !line.starts_with(' ') && !line.is_empty() && !line.starts_with('#') {
            in_jobs = false;
        } else if in_jobs {
            let is_key = line.starts_with("  ")
                && !line.starts_with("   ")
                && line.trim_end().ends_with(':');
            if is_key {
                out.push((line.trim().trim_end_matches(':').to_string(), Vec::new()));
                continue;
            }
            if let Some((_, lines)) = out.last_mut() {
                lines.push(line);
            }
        }
    }
    out
}

fn code_lines<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    lines
        .iter()
        .copied()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect()
}

fn calls(line: &str, program: &str) -> bool {
    let words: Vec<&str> = line
        .split(|c: char| c.is_whitespace() || ";&|()\"'`".contains(c))
        .filter(|w| !w.is_empty())
        .collect();
    words.iter().enumerate().any(|(i, w)| {
        *w == program
            && words
                .get(i + 1)
                .is_some_and(|next| next.starts_with('-') || !next.contains('/'))
    })
}

fn first_use(lines: &[&str], program: &str) -> Option<usize> {
    lines
        .iter()
        .position(|l| calls(l, program) && !l.contains("install"))
}

fn lib_problems(text: &str) -> Vec<String> {
    let mut defined = BTreeSet::new();
    let mut used = BTreeSet::new();
    for line in code_lines(&text.lines().collect::<Vec<_>>()) {
        let t = line.trim_start();
        if let Some(name) = t.split(':').next()
            && name.starts_with("LIB_")
            && name
                .chars()
                .all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit())
            && t.contains(':')
        {
            defined.insert(name.to_string());
        }
        let bytes: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i + 4 <= bytes.len() {
            let before_ok =
                i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_');
            if before_ok && bytes[i..i + 4] == ['L', 'I', 'B', '_'] {
                let mut j = i;
                while j < bytes.len()
                    && (bytes[j].is_ascii_uppercase()
                        || bytes[j] == '_'
                        || bytes[j].is_ascii_digit())
                {
                    j += 1;
                }
                let name: String = bytes[i..j].iter().collect();
                let is_def = line.trim_start().starts_with(&format!("{name}:"));
                if !is_def {
                    used.insert(name);
                }
                i = j;
            } else {
                i += 1;
            }
        }
    }
    used.difference(&defined)
        .map(|n| format!("undefined {n}"))
        .collect()
}

fn job_problems(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (job, lines) in jobs(text) {
        let lines = code_lines(&lines);
        let before = |at: usize| lines[..at].join("\n");
        if let Some(at) = first_use(&lines, "cpanm") {
            let b = before(at);
            let ok = b.contains("install -y cpanminus")
                && b.contains("PERL5LIB=$HOME/perl5/lib/perl5")
                && b.contains("GITHUB_ENV");
            if !ok {
                out.push(format!("job {job}: cpanm without install and PERL5LIB"));
            }
        }
        if let Some(at) = first_use(&lines, "pytest") {
            let b = before(at);
            let ok = b
                .lines()
                .any(|l| l.contains("pip install") && l.contains("pytest"));
            if !ok {
                out.push(format!("job {job}: pytest is not installed"));
            }
        }
        for program in ["javac", "java", "mvn"] {
            if let Some(at) = first_use(&lines, program) {
                if !before(at).contains("actions/setup-java@") {
                    out.push(format!("job {job}: {program} without setup-java"));
                }
                break;
            }
        }
    }
    out
}

#[test]
fn every_lib_name_is_defined_and_every_program_is_installed() {
    let Some(dir) = workflow_dir() else { return };
    let mut problems = Vec::new();
    for (name, text) in workflows(&dir) {
        problems.extend(
            lib_problems(&text)
                .into_iter()
                .map(|p| format!("{name}: {p}")),
        );
        problems.extend(
            job_problems(&text)
                .into_iter()
                .map(|p| format!("{name}: {p}")),
        );
    }
    assert!(
        problems.is_empty(),
        "workflow faults:\n{}",
        problems.join("\n")
    );
}

#[test]
fn an_undefined_lib_name_fails_and_is_named() {
    let bad =
        "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    assert_eq!(lib_problems(bad), vec!["undefined LIB_MISSING".to_string()]);
}

#[test]
fn a_job_without_its_installs_fails() {
    let bad = "jobs:\n  j:\n    steps:\n      - run: cpanm --notest X\n      - run: python -m pytest -q\n      - run: mvn -B package\n";
    assert_eq!(job_problems(bad).len(), 3);
}

/// The `run:` text of the step named `name`.
fn step_run(text: &str, name: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.trim_start().starts_with(&format!("- name: {name}")))
        .expect("step exists");
    let run = (start..lines.len())
        .find(|&i| lines[i].trim() == "run: |")
        .expect("run block");
    let indent = lines[run + 1].len() - lines[run + 1].trim_start().len();
    let mut out = String::new();
    for l in &lines[run + 1..] {
        if !l.trim().is_empty() && l.len() - l.trim_start().len() < indent {
            break;
        }
        out.push_str(l.get(indent..).unwrap_or(""));
        out.push('\n');
    }
    out
}

fn run_tag_check(script: &str, tag: &str) -> bool {
    let tmp = std::env::temp_dir().join(format!("wf-tag-{}-{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("dist")).expect("make dist");
    fs::write(tmp.join("dist/Math-RiceMath-AstroObs-v0.2.0.tar.gz"), "").expect("empty file");
    let status = Command::new("bash")
        .args(["-c", script])
        .env("GITHUB_REF_NAME", tag)
        .current_dir(&tmp)
        .output()
        .expect("run bash")
        .status;
    let _ = fs::remove_dir_all(&tmp);
    status.success()
}

#[test]
fn cpan_tag_check_accepts_the_matching_tags_only() {
    let Some(dir) = workflow_dir() else { return };
    let Ok(text) = fs::read_to_string(dir.join("cpan.yml")) else {
        panic!("cpan.yml is missing from a present workflow folder");
    };
    let script = step_run(&text, "Check tag and archive versions");
    assert!(run_tag_check(&script, "v0.2.0"));
    assert!(run_tag_check(&script, "perl-v0.2.0"));
    assert!(!run_tag_check(&script, "v0.2.1"));
}
