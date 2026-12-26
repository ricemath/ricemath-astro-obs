//! Checks that each job of `.github/workflows/release-ci.yml` tests the unpacked crate package.

use std::fs;

fn workflow() -> String {
    let path = format!("{}/../.github/workflows/release-ci.yml", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(path).unwrap()
}

/// The text of one job: from its `  name:` line to the next job (or the end).
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let start = text.find(&head).unwrap_or_else(|| panic!("job {name} is missing"));
    let rest = &text[start + 1..];
    let end = rest[head.len() - 1..]
        .find("\n  ")
        .and_then(|_| {
            rest[head.len()..]
                .lines()
                .scan(head.len(), |at, line| {
                    let here = *at;
                    *at += line.len() + 1;
                    Some((here, line))
                })
                .find(|(_, l)| l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':'))
                .map(|(at, _)| at)
        })
        .unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn given_release_ci_when_read_then_each_of_the_three_jobs_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(body.contains("cargo package --no-verify --allow-dirty --locked"), "{name}");
        assert!(body.contains("tar -xzf"), "{name}: the package is not unpacked");
        assert!(body.contains("package-test"), "{name}: no target folder for the package test");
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
    assert!(body.contains("cygpath -u"), "no cygpath");
    assert!(body.contains("\"$RUNNER_OS\" = Windows"), "cygpath is not limited to Windows");
}
