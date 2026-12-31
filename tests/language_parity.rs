//! Runs the self-test of `tools/check_language_functions.py`: one gap file for each language,
//! `--write` changes only the file of its language, a wrong file name and the old single file are
//! errors, and two branches that finish the same function in two languages merge with git.
#![cfg(unix)]

mod tool_present;

use std::path::Path;
use std::process::Command;

#[test]
fn language_gap_files_self_test_passes() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    if !script.is_file() {
        println!("skipped: tools/check_language_functions.py is not in this package");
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
        "language gaps self-test failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
