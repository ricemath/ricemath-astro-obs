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
