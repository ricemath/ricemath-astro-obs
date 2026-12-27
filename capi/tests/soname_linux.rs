//! Checks on Linux that the shared library of the C crate has the SONAME `lib<name>.so`, so that a
//! program linked with the full path of the file records only the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const LIB_FILE: &str = "libricemath_astro_obs_capi.so";

fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../target"),
    }
}

/// Builds the release shared library (cargo does nothing when it is up to date) and returns its path.
fn shared_library() -> PathBuf {
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-astro-obs-capi",
        ])
        .status()
        .expect("cargo runs");
    assert!(status.success(), "cargo build of the C library failed");
    target_dir().join("release").join(LIB_FILE)
}

/// Returns the text of `readelf -d` for a file.
fn dynamic_section(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf runs");
    assert!(out.status.success(), "readelf -d failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Returns the text between the first `[` and the last `]` of a line.
fn bracketed(line: &str) -> Option<&str> {
    let start = line.find('[')? + 1;
    let end = line.rfind(']')?;
    line.get(start..end)
}

/// Returns the names listed on the lines of `readelf -d` that carry `tag`.
fn names_with_tag<'a>(text: &'a str, tag: &str) -> Vec<&'a str> {
    text.lines()
        .filter(|line| line.contains(tag))
        .filter_map(bracketed)
        .collect()
}

#[test]
fn given_linux_build_when_read_then_soname_is_the_short_name() {
    let lib = shared_library();
    let text = dynamic_section(&lib);
    assert_eq!(names_with_tag(&text, "Library soname"), [LIB_FILE]);
}

#[test]
fn given_program_linked_with_full_path_when_read_then_needed_has_only_the_short_name() {
    let lib = shared_library();
    let include = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    let dir = std::env::temp_dir().join(format!("soname-linux-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temporary folder");
    let src = dir.join("prog.c");
    std::fs::write(
        &src,
        "#include \"ricemath_astroobs.h\"\nint main(void) { (void)rm_astroobs_version(); return 0; }\n",
    )
    .expect("write the program");
    let prog = dir.join("prog");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg("-I")
        .arg(&include)
        .arg(&src)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&prog)
        .status()
        .expect("cc runs");
    assert!(status.success(), "linking with the full path failed");
    let text = dynamic_section(&prog);
    let needed = names_with_tag(&text, "Shared library");
    assert!(needed.contains(&LIB_FILE), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
