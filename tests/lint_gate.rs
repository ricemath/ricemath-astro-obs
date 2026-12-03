//! Regression checks for the optional JavaScript lint gate.

use std::process::Command;

fn javascript_gate(files: &str, node_status: &str) -> std::process::Output {
    let gate = include_str!("../tools/gate.sh");
    let (_, tail) = gate.split_once("step \"JavaScript lint v1\"").unwrap();
    let (javascript, _) = tail.split_once("step \"Python lint v1\"").unwrap();
    let script = format!(
        r#"set -euo pipefail
find() {{
  if [ "$1" != wasm/js ] && [ -n "$LINT_TEST_FILES" ]; then
    printf '%s\n' "$LINT_TEST_FILES"
  fi
}}
have() {{
  if [ "$LINT_TEST_NODE_STATUS" = missing ]; then
    echo "SKIPPED: $1 is not installed"
    return 1
  fi
}}
node() {{ return "$LINT_TEST_NODE_STATUS"; }}
{javascript}
"#
    );
    Command::new("bash")
        .args(["-c", &script])
        .env("LINT_TEST_FILES", files)
        .env("LINT_TEST_NODE_STATUS", node_status)
        .output()
        .unwrap()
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
fn javascript_gate_skips_when_node_is_missing() {
    // Given a source and no Node, when the step runs, then the gate continues with a reason.
    let output = javascript_gate("tools/example.js", "missing");
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("SKIPPED: node is not installed")
    );
}

#[test]
fn javascript_gate_rejects_invalid_syntax() {
    // Given a failed syntax check, when the step runs, then the gate fails.
    let output = javascript_gate("tools/example.js", "1");
    assert!(!output.status.success());
}

#[test]
fn python_lint_checks_each_discovered_source() {
    // Given discovered Python sources, when Ruff runs, then it checks each explicit path.
    let script = r#"
import json
import runpy
import sys
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

root = Path(sys.argv[1])
checker = runpy.run_path(str(root / 'tools/lint/check_lints.py'))['check_ruff']
files = ['tools/oracle/ignored.py', 'tests/hidden.py']
paths = [root / name for name in [*files, 'examples/other.py', 'tools/data.txt']]
expected = ['/ruff', 'check', '--config', 'tools/lint/ruff.toml', '--output-format',
            'json', '--', *files]
with patch.dict(checker.__globals__, walk=lambda _: paths):
    with patch('shutil.which', return_value='/trusted/ruff'):
        with patch('subprocess.run') as run:
            run.return_value = SimpleNamespace(stdout=json.dumps([]), stderr='')
            faults = []
            assert checker(root, faults) == 0
            assert faults == [], faults
            run.assert_called_once_with(expected, executable='/trusted/ruff', cwd=root,
                                        capture_output=True, text=True, check=False)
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
