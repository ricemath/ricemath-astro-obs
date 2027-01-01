//! Runs the self-test of `tools/gate_scope.py` (the shorter gate of a review).
#![cfg(unix)]

mod tool_present;

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_scope.py");
    if !script.is_file() {
        println!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    if !tool_present::tool_present("python3", "--version") {
        println!("skipped: python3 is not installed");
        return;
    }
    let out = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

fn check_scope_rules(code: &str) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_scope.py");
    if !script.is_file() || !tool_present::tool_present("python3", "--version") {
        println!("skipped: scope script or python3 is not installed");
        return;
    }
    let source = format!("import runpy, sys\nscope = runpy.run_path(sys.argv[1])\n{code}");
    let out = Command::new("python3")
        .args(["-I", "-c", &source])
        .arg(script)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "scope rule failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn language_changes_keep_dependencies_and_repository_checks() {
    check_scope_rules(
        r#"
assert scope['kept'](['php/src/example.php']) == {'php'}
assert scope['kept'](['excel/src/example.ts']) == {'excel', 'xll', 'wasm'}
assert scope['kept'](['kotlin/src/Example.kt']) == {'kotlin', 'java'}
assert scope['kept'](['vb/Example.vb']) == {'vb', 'csharp'}
text = scope['GATE'].read_text()
short, omitted = scope['shorten'](text, scope['kept'](['php/src/example.php']))
assert 'PHP package tests' not in omitted
assert 'Kotlin package tests' in omitted
assert 'cargo test' in omitted
assert 'Python lint v1' not in omitted
assert 'step "repository basics:' in short
assert scope['valid'](short)
"#,
    );
}

#[test]
fn tests_keep_rust_and_core_changes_keep_whole_gate() {
    check_scope_rules(
        r"
assert scope['kept'](['tests/horizon.rs']) == {'rust'}
assert scope['kept'](['src/horizon.rs']) is None
assert scope['kept'](['capi/tests/smoke.c']) is None
short, omitted = scope['shorten'](scope['GATE'].read_text(), {'rust'})
assert 'cargo test' not in omitted
assert 'C library: C99 smoke test' in omitted
assert 'C library: release build' not in omitted
assert 'cargo test --no-default-features (no_std mode on the host)' not in omitted
for title, _ in scope['sections'](short):
    assert scope['language'](title) is None or title in scope['REPOSITORY'], title
",
    );
}

#[test]
fn language_tooling_is_owned_and_shared_gate_parts_are_conservative() {
    check_scope_rules(
        r"
for prefix, suffix in [('tools/gate.d/30-', '.sh'), ('tools/language_gaps/', '.txt'),
                       ('tools/lint/', '.toml')]:
    assert scope['kept']([prefix + 'php' + suffix]) == {'php'}
    assert scope['owner'](prefix + 'excel-xll' + suffix) == 'xll'
assert scope['kept'](['tools/gate.d/30-repository.sh']) is None
assert scope['kept'](['tools/gate.d/30-java-php.sh']) is None
assert scope['kept'](['tools/lint/ruff.toml']) is None
assert scope['kept'](['tools/gen_java_propagate.py']) == {'java', 'kotlin'}
",
    );
}

#[test]
fn neutral_pages_keep_repository_checks_without_other_language_steps() {
    check_scope_rules(
        r#"
files = ['AGENTS.md', 'README.md', 'docs/methods/horizon.md']
assert scope['kept'](files) == set()
assert scope['kept'](files + ['php/README.md']) == {'php'}
assert scope['kept'](['docs/java.md']) == {'java', 'kotlin'}
short, omitted = scope['shorten'](scope['GATE'].read_text(), scope['kept'](files))
assert 'PHP package tests' in omitted
assert 'step "user pages match docs/pages/functions.md' in short
assert 'step "install lines of the documentation' in short
"#,
    );
}

#[test]
fn unknown_paths_and_absent_review_base_keep_whole_gate() {
    check_scope_rules(
        r"
import os
assert scope['kept'](['unknown.file']) is None
assert scope['kept'](['php/src/a.php', 'unknown.file']) is None
assert scope['kept']([]) is None
assert scope['changed_files']('not-a-commit') == []
os.environ.pop('SKYBUILD_REVIEW_BASE', None)
assert scope['main']() == scope['WHOLE']
",
    );
}
