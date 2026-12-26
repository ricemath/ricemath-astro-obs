//! Checks that each job of `.github/workflows/release-ci.yml` tests the unpacked crate package.

use std::fs;

fn workflow() -> String {
    let path = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(path).unwrap_or_default()
}

/// The text of one job: from its `  name:` line to the next job (or the end).
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let start = text.find(&head).map_or(text.len(), |at| at + 1);
    let rest = &text[start..];
    let body = &rest[head.len().min(rest.len())..];
    let mut end = rest.len();
    let mut at = 0;
    for line in body.lines() {
        if line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':') {
            end = head.len() - 1 + at;
            break;
        }
        at += line.len() + 1;
    }
    &rest[..end.min(rest.len())]
}

#[test]
fn given_release_ci_when_read_then_each_of_the_three_jobs_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(!body.is_empty(), "job {name} is missing");
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(
            body.contains("tar -xzf"),
            "{name}: the package is not unpacked"
        );
        assert!(
            body.contains("package-test"),
            "{name}: no target folder for the package test"
        );
        assert!(
            !body.contains("cargo test --release --locked --workspace\n"),
            "{name}: still tests the whole repository"
        );
    }
    assert!(job(&text, "emulated").contains("cross test --release --target"));
}

#[test]
fn given_release_ci_when_read_then_native_and_alpine_check_for_exactly_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}: no check for one .crate file"
        );
    }
}

#[test]
fn given_release_ci_when_read_then_the_windows_path_goes_through_cygpath() {
    let body = job(&workflow(), "native").to_owned();
    assert!(!body.is_empty(), "job native is missing");
    assert!(body.contains("cygpath -u"), "no cygpath");
    assert!(
        body.contains("\"$RUNNER_OS\" = Windows"),
        "cygpath is not limited to Windows"
    );
}
