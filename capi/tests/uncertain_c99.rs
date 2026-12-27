//! Compile the C99 measured-call test against the packaged headers and the static library, then run it.
//! Given the reference file, When C99 replays it in both precisions, Then it exits 0.

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
use std::path::PathBuf;
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_measured_calls_replay_and_run_on_four_threads() {
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let built = Command::new(cargo)
        .args(["build", "--release", "--offline", "--locked"])
        .args(["-p", "ricemath-astro-obs-capi"])
        .current_dir(&root)
        .status()
        .unwrap();
    assert!(built.success(), "cargo build failed");
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    let archive = target.join("release/libricemath_astro_obs_capi.a");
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
