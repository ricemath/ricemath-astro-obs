//! Regression checks for the JavaScript lint gate.

use std::process::Command;

fn javascript_gate(files: &str, node_status: &str) -> std::process::Output {
    let gate = include_str!("../tools/gate.sh");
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
        format!("set -euo pipefail\nfail() {{{helpers}\nrequire_tool node\n")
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
    // Given no JavaScript sources, when the lint step runs, then it explains the skip.
    let output = javascript_gate("", "0");
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("SKIPPED: no JavaScript files")
    );
}

#[test]
fn javascript_gate_fails_when_node_is_missing() {
    // Given no Node, when the prerequisite check runs, then the gate fails before a build.
    let output = javascript_gate("tools/example.js", "missing");
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("required tool node is not installed"),
        "{stderr}"
    );
    let combined = stderr + &String::from_utf8(output.stdout).unwrap();
    assert!(!combined.contains("SKIPPED"));
}

#[test]
fn javascript_gate_rejects_invalid_syntax() {
    // Given a failed syntax check, when the step runs, then the gate fails.
    let output = javascript_gate("tools/example.js", "1");
    assert!(!output.status.success());
}

#[test]
fn python_lint_checks_ignored_sources_and_preserves_scope() {
    // Given ignored sources and excluded paths, when Ruff runs, then only source findings count.
    let script = r#"
import runpy
import shutil
import sys
import tempfile
from pathlib import Path

if shutil.which('ruff') is None:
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
