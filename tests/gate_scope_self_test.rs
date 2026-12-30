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
