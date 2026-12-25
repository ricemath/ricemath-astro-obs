//! Regression checks for the gate step that forbids the Ada `'Epsilon` attribute.

#![cfg(unix)]

mod tool_present;

use std::process::Command;

/// The gate's Ada epsilon step, taken from tools/gate.sh so the test runs the real check.
fn epsilon_step() -> &'static str {
    let gate = include_str!("../tools/gate.sh");
    let start = gate.find("step \"Ada: no 'Epsilon attribute").unwrap();
    let rest = &gate[start..];
    let end = rest.find("\n\nstep ").unwrap();
    &rest[..end]
}

fn run_check(root: &std::path::Path) -> std::process::Output {
    let script = format!(
        "step() {{ printf '\\n== %s\\n' \"$*\"; }}\n\
         fail() {{ printf 'gate: ERROR: %s\\n' \"$*\" >&2; exit 1; }}\n\
         set -euo pipefail\n{}\n",
        epsilon_step()
    );
    Command::new("/bin/bash")
        .args(["-c", &script])
        .current_dir(root)
        .output()
        .unwrap()
}

fn scratch(name: &str, ada_file: &str, body: &str) -> std::path::PathBuf {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(root.join("ada")).unwrap();
    std::fs::write(root.join("ada").join(ada_file), body).unwrap();
    root
}

#[test]
fn gate_fails_on_the_epsilon_attribute_and_names_file_and_line() {
    if !tool_present::tool_present("grep", "--version") {
        return;
    }
    // Given an Ada file that uses Real'Epsilon on line 2, when the gate step runs, then it
    // fails and names the file and the line.
    let root = scratch(
        "epsilon-bad",
        "bad.adb",
        "procedure Bad is\n   E : constant Float := Float'Epsilon;\nbegin null; end Bad;\n",
    );
    let output = run_check(&root);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("ada/bad.adb:2:"), "{stderr}");
}

#[test]
fn gate_accepts_model_epsilon() {
    if !tool_present::tool_present("grep", "--version") {
        return;
    }
    // Given an Ada file that uses only Float'Model_Epsilon, when the gate step runs, then it passes.
    let root = scratch(
        "epsilon-good",
        "good.adb",
        "procedure Good is\n   E : constant Float := Float'Model_Epsilon;\nbegin null; end Good;\n",
    );
    let output = run_check(&root);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn repository_ada_has_no_epsilon_attribute() {
    if !tool_present::tool_present("grep", "--version") {
        return;
    }
    // Given the real ada/ tree, when the gate step runs there, then it passes.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = run_check(root);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
