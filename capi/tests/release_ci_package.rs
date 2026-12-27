//! Checks that each job of `.github/workflows/release-ci.yml` tests the unpacked crate package.

use std::fs;
use std::path::Path;

fn workflow() -> String {
    let path = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(path).unwrap_or_default()
}

fn capi_test_files() -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut names = fs::read_dir(path)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .filter_map(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .collect::<Vec<_>>();
    names.sort();
    names
}

fn missing_test_files(text: &str, tests: &[String]) -> Vec<String> {
    let exceptions = text
        .lines()
        .find_map(|line| line.strip_prefix("  LIB_CAPI_TEST_EXCEPTIONS: "))
        .unwrap_or("");
    let mut missing = Vec::new();
    for test in tests {
        let listed = exceptions.split(';').any(|exception| {
            exception.trim_start().starts_with(&format!("{test} (")) && exception.contains(':')
        });
        let in_every_job = ["native", "musl", "emulated"].into_iter().all(|name| {
            let body = job(text, name);
            body.contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                || body.contains("cross test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
        });
        if !listed && !in_every_job {
            missing.push(test.clone());
        }
    }
    missing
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

#[test]
fn given_c_test_files_when_release_ci_is_checked_then_each_runs_or_has_a_reasoned_exception() {
    let text = workflow();
    let tests = capi_test_files();
    assert_ne!(tests, Vec::<String>::new(), "no C integration tests found");
    let missing = missing_test_files(&text, &tests);
    assert!(
        missing.is_empty(),
        "C integration tests omitted from jobs and exceptions: {missing:?}"
    );
}

#[test]
fn given_a_new_unlisted_c_test_when_release_ci_is_checked_then_the_check_fails() {
    let text = workflow().replace(
        "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"",
        "--test dust_spectra",
    );
    let tests = capi_test_files();
    assert_ne!(tests, Vec::<String>::new(), "no C integration tests found");
    assert_ne!(missing_test_files(&text, &tests), Vec::<String>::new());
}
