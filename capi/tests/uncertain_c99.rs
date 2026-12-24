//! Compile the C99 measured-call test against the packaged headers and the static library, then run it.
//! Given the reference file, When C99 replays it in both precisions, Then it exits 0.

use std::path::PathBuf;
use std::process::Command;

#[test]
fn c99_measured_calls_replay_and_run_on_four_threads() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let test_exe = std::env::current_exe().unwrap();
    let archive = test_exe
        .ancestors()
        .map(|d| d.join("libricemath_astro_obs_capi.a"))
        .find(|p| p.exists())
        .expect("static archive next to the target profile directory");
    let exe = std::env::temp_dir().join(format!("uncertain_smoke_c99_{}", std::process::id()));
    let cc = Command::new("cc")
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-D_POSIX_C_SOURCE=200809L",
            "-I",
        ])
        .arg(root.join("capi/include"))
        .arg(root.join("capi/tests/uncertain_smoke.c"))
        .arg(&archive)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()
        .unwrap();
    assert!(cc.success());
    let run = Command::new(&exe)
        .arg(root.join("tests/data/uncertain_reference.tsv"))
        .status()
        .unwrap();
    assert!(run.success());
}
