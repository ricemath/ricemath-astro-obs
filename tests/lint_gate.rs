//! Regression checks for the gate: lint steps and package versions.
#![cfg(unix)]

mod tool_present;

use std::process::Command;

fn python_missing() -> bool {
    !tool_present::tool_present("python3", "--version")
}

fn version_gate(name: &str, python_version: &str) -> std::process::Output {
    let gate = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"),
    )
    .unwrap();
    let (_, tail) = gate
        .split_once("step \"versions: python/pyproject.toml matches Cargo.toml\"\n")
        .unwrap();
    let (script, _) = tail.split_once("\nPY\n").unwrap();
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(root.join("python")).unwrap();
    std::fs::write(root.join("Cargo.toml"), "[package]\nversion = \"1.2.3\"\n").unwrap();
    std::fs::write(
        root.join("python/pyproject.toml"),
        format!("[project]\nversion = \"{python_version}\"\n"),
    )
    .unwrap();
    Command::new("/bin/bash")
        .args(["-c", &format!("set -euo pipefail\n{script}\nPY\n")])
        .current_dir(root)
        .output()
        .unwrap()
}

#[test]
fn version_gate_accepts_equal_versions() {
    if python_missing() {
        return;
    }
    // Given equal versions, when the version check runs, then it passes.
    let output = version_gate("version-equal", "1.2.3");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn version_gate_rejects_a_different_python_version() {
    if python_missing() {
        return;
    }
    // Given a Python version that differs from the crate, when the check runs, then it fails.
    for (name, python) in [("version-older", "1.2.2"), ("version-newer", "1.2.4")] {
        let output = version_gate(name, python);
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("differs from Cargo.toml version 1.2.3"),
            "{stderr}"
        );
    }
}

fn javascript_gate(files: &str, node_status: &str) -> std::process::Output {
    let gate = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"),
    )
    .unwrap();
    let (_, tail) = gate.split_once("step \"JavaScript lint v1\"").unwrap();
    let (javascript, _) = tail.split_once("step \"Python lint v1\"").unwrap();
    let script = if node_status == "missing" {
        let helpers = gate
            .split_once("fail() {")
            .unwrap()
            .1
            .split_once("\nrequire_target()")
            .unwrap()
            .0;
        format!(
            "set -euo pipefail\nADA_OBJ=/nonexistent\nmkdir() {{ :; }}\nfail() {{{helpers}\nrequire_tool node\n"
        )
    } else {
        format!(
            r#"set -euo pipefail
find() {{
  if [ "$1" != wasm/js ] && [ -n "$LINT_TEST_FILES" ]; then
    printf '%s\n' "$LINT_TEST_FILES"
  fi
}}
node() {{ return "$LINT_TEST_NODE_STATUS"; }}
{javascript}
"#
        )
    };
    let mut command = Command::new("/bin/bash");
    command
        .args(["-c", &script])
        .env("LINT_TEST_FILES", files)
        .env("LINT_TEST_NODE_STATUS", node_status);
    if node_status == "missing" {
        command.env("PATH", "/no-such-node-bin");
    }
    command.output().unwrap()
}

#[test]
fn javascript_gate_explains_when_no_files_exist() {
    if !tool_present::tool_present("sort", "--version") {
        return;
    }
    // Given no JavaScript sources, when the lint step runs, then it explains the skip.
    let output = javascript_gate("", "0");
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("No JavaScript files to check")
    );
}

#[test]
fn javascript_gate_fails_when_node_is_missing() {
    // Given no Node, when the prerequisite check runs, then the gate fails before a build.
    let output = javascript_gate("tools/example.js", "missing");
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("MISSING TOOL: node"), "{stderr}");
    let combined = stderr + &String::from_utf8(output.stdout).unwrap();
    assert!(!combined.contains("SKIPPED"));
}

#[test]
fn javascript_gate_rejects_invalid_syntax() {
    if !tool_present::tool_present("sort", "--version") {
        return;
    }
    // Given a failed syntax check, when the step runs, then the gate fails.
    let output = javascript_gate("tools/example.js", "1");
    assert!(!output.status.success());
}

#[test]
fn python_lint_checks_ignored_sources_and_preserves_scope() {
    if python_missing() {
        return;
    }
    // Given ignored sources and excluded paths, when Ruff runs, then only source findings count.
    let script = r#"
import runpy
import shutil
import sys
import tempfile
from pathlib import Path

if shutil.which('ruff') is None:
    assert __import__('os').environ.get('RICEMATH_REPO_TESTS') != '1', 'MISSING TOOL: ruff'
    sys.exit(0)
checker = runpy.run_path(str(Path(sys.argv[1]) / 'tools/lint/check_lints.py'))['check_ruff']
with tempfile.TemporaryDirectory(prefix='lint-scope-') as tmp:
    root = Path(tmp)
    (root / 'tools/lint').mkdir(parents=True)
    (root / '.git').mkdir()
    (root / '.gitignore').write_text('tools/ignored.py\n', encoding='utf-8')
    (root / 'tools/lint/ruff.toml').write_text('[lint]\nselect = ["F821"]\n', encoding='utf-8')
    (root / 'tools/lint/ruff-baseline.toml').write_text(
        'extend = "ruff.toml"\n[lint.extend-per-file-ignores]\n'
        '\"tools/ignored.py\" = ["F821"]\n'
        '\"tests/.hidden/source.py\" = ["F821"]\n', encoding='utf-8')
    paths = ['tools/ignored.py', 'tests/.hidden/source.py', 'examples/outside.py',
             'tools/types.pyi', 'tests/notebook.ipynb']
    paths += [f'tools/{skip}/excluded.py' for skip in checker.__globals__['SKIP']]
    for name in paths:
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text('undefined_name\n', encoding='utf-8')
    faults = []
    assert checker(root, faults) == 2
    assert faults == [], faults
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script, env!("CARGO_MANIFEST_DIR")])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn aunit_step(stubs: &str) -> std::process::Output {
    let gate = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"),
    )
    .unwrap();
    let (_, tail) = gate
        .split_once("step \"Ada: AUnit tests for Float and Long_Float\"\n")
        .unwrap();
    let (script, _) = tail.split_once("\nstep \"Ada: settings").unwrap();
    let program = format!(
        "set -euo pipefail\nADA_OBJ=/nonexistent\nmkdir() {{ :; }}\nfail() {{ printf 'gate: ERROR: %s\\n' \"$*\" >&2; exit 1; }}\n{stubs}\n{script}\n"
    );
    Command::new("/bin/bash")
        .args(["-c", &program])
        .output()
        .unwrap()
}

#[test]
fn aunit_step_fails_and_names_gprbuild_when_it_is_missing() {
    // Given no gprbuild, when the AUnit step runs, then it fails, names gprbuild and does not skip.
    let output = aunit_step("require_tool() { fail \"MISSING TOOL: $1\"; }");
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("MISSING TOOL: gprbuild"), "{stderr}");
    assert!(
        !String::from_utf8(output.stdout)
            .unwrap()
            .contains("SKIPPED")
    );
}

#[test]
fn aunit_step_fails_and_names_aunit_when_the_project_is_missing() {
    // Given no AUnit project, when the AUnit step runs, then it fails and names AUnit.
    let output = aunit_step("require_tool() { :; }\ngprls() { return 1; }");
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("MISSING TOOL: AUnit"), "{stderr}");
    assert!(
        !String::from_utf8(output.stdout)
            .unwrap()
            .contains("SKIPPED")
    );
}

#[test]
fn python_lint_fails_when_ruff_is_missing() {
    if python_missing() {
        return;
    }
    // Given no Ruff, when the lint checker runs, then it reports a missing tool.
    let script = r#"
import runpy
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch

checker = runpy.run_path(str(Path(sys.argv[1]) / 'tools/lint/check_lints.py'))['check_ruff']
with tempfile.TemporaryDirectory(prefix='lint-missing-') as tmp:
    root = Path(tmp)
    (root / 'tools/lint').mkdir(parents=True)
    (root / 'tools/lint/ruff-baseline.toml').write_text(
        'extend = "ruff.toml"\n[lint.extend-per-file-ignores]\n', encoding='utf-8')
    faults = []
    with patch('shutil.which', return_value=None):
        checker(root, faults)
    assert faults == ['MISSING TOOL: ruff'], faults
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script, env!("CARGO_MANIFEST_DIR")])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_program_fails_in_the_gate_and_is_optional_for_package_users() {
    // Given an absent program, when checked, then only repository mode must fail.
    if std::env::var_os("RICEMATH_MISSING_TOOL_PROBE").is_some() {
        assert!(!tool_present::tool_present(
            "ricemath-missing-tool-for-test",
            "--version"
        ));
        return;
    }
    for (mode, success) in [("1", false), ("0", true)] {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "missing_program_fails_in_the_gate_and_is_optional_for_package_users",
            ])
            .env("RICEMATH_MISSING_TOOL_PROBE", "1")
            .env("RICEMATH_REPO_TESTS", mode)
            .output()
            .unwrap();
        assert_eq!(output.status.success(), success);
        if !success {
            assert!(
                String::from_utf8_lossy(&output.stdout)
                    .contains("MISSING TOOL: ricemath-missing-tool-for-test")
            );
        }
    }
}
