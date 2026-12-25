//! Plain Java calls keep working after the uncertainty binding. The tests compile the Java programs
//! with `javac --release 22 -Xlint:all -Werror` and run them against the C library; a test skips
//! when `javac`, `java` or the built C library is missing (the gate builds the library first).

mod tool_present;

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap()
}

fn library() -> Option<PathBuf> {
    ["release", "debug"]
        .iter()
        .map(|p| {
            root()
                .join("target")
                .join(p)
                .join("libricemath_astro_obs_capi.so")
        })
        .find(|p| p.exists())
}

/// Compile the library classes and the extra sources into a new folder; return the folder.
fn compile(tag: &str, extra: &[PathBuf]) -> Option<PathBuf> {
    if !tool_present::tool_present("javac", "-version")
        || !tool_present::tool_present("java", "-version")
        || library().is_none()
    {
        return None;
    }
    let out = std::env::temp_dir().join(format!("astroobs-java-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    let main = root().join("java/src/main/java/com/ricemath/astroobs");
    let mut files: Vec<PathBuf> = std::fs::read_dir(main)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "java"))
        .collect();
    files.extend_from_slice(extra);
    let done = Command::new("javac")
        .args(["--release", "22", "-Xlint:all", "-Werror", "-d"])
        .arg(&out)
        .args(&files)
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "javac: {}",
        String::from_utf8_lossy(&done.stderr)
    );
    Some(out)
}

fn run(classes: &Path, class: &str, args: &[&str]) -> String {
    let lib = library().unwrap();
    let done = Command::new("java")
        .arg("--enable-native-access=ALL-UNNAMED")
        .arg(format!("-Dricemath.astro-obs.lib={}", lib.display()))
        .arg("-cp")
        .arg(classes)
        .arg(class)
        .args(args)
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "{class}: {}{}",
        String::from_utf8_lossy(&done.stdout),
        String::from_utf8_lossy(&done.stderr)
    );
    String::from_utf8_lossy(&done.stdout).into_owned()
}

fn compat_source() -> PathBuf {
    root().join("java/src/test/java/com/ricemath/astroobs/PlainCompatTest.java")
}

/// Given plain double and float calls, when they compile and run without casts, then the
/// overloads resolve, the return types hold and the result bits equal the pinned bits.
#[test]
fn plain_double_and_float_calls_compile_and_keep_their_bits() {
    let Some(classes) = compile("bits", &[compat_source()]) else {
        return;
    };
    let text = run(
        &classes,
        "com.ricemath.astroobs.PlainCompatTest",
        &["tests/data/plain_api.txt", "docs/uncertainty-scope.md"],
    );
    assert!(
        text.contains("plain compatibility ok: 57 methods"),
        "{text}"
    );
}

/// Given the user page, when its examples are read, then the plain example comes first without
/// uncertainty words, a later section shows plain and measured calls, and the second example runs.
#[test]
fn java_readme_shows_plain_first_and_measured_later() {
    let page = read("java/README.md");
    let plain = page.find("## Example").unwrap();
    let later = page.find("## Uncertainty of a result").unwrap();
    assert!(plain < later);
    // The opening part of the page, up to the function reference, has no uncertainty words.
    // (The function reference has its own estimate function, magnitudeErrorFromSnr.)
    let opening = page.find("## Airmass").unwrap();
    assert!(opening < later);
    let before = page[..opening].to_lowercase();
    for word in [
        "uncertain",
        "std_dev",
        "stddev",
        "measuredresult",
        "standard deviation",
    ] {
        assert!(!before.contains(word), "the plain part names {word}");
    }
    assert!(page[later..].contains("Plain calls do not change"));
    let Some(classes) = compile("readme", &[]) else {
        return;
    };
    let block: Vec<&str> = page[later..]
        .lines()
        .skip_while(|l| *l != "```java")
        .skip(1)
        .take_while(|l| *l != "```")
        .collect();
    let dir = std::env::temp_dir().join(format!("astroobs-java-src-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("Compare.java");
    std::fs::write(&source, block.join("\n")).unwrap();
    let done = Command::new("javac")
        .args(["--release", "22", "-Xlint:all", "-Werror", "-cp"])
        .arg(&classes)
        .arg("-d")
        .arg(&classes)
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
    let got = run(&classes, "Compare", &[]);
    let want: Vec<&str> = page[later..]
        .lines()
        .skip_while(|l| *l != "```text")
        .skip(1)
        .take_while(|l| *l != "```")
        .collect();
    assert_eq!(got.trim_end(), want.join("\n"));
}

/// Given the pages tool, when it runs, then the pages pass.
#[cfg(unix)]
#[test]
fn page_checker_passes() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let done = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stdout)
    );
}

/// Given the gate script, when it is read, then it runs the compatibility program and ends green.
#[test]
fn gate_runs_the_compatibility_program() {
    let gate = read("tools/gate.sh");
    assert!(gate.contains("com.ricemath.astroobs.PlainCompatTest"));
    assert!(gate.contains("GATE GREEN"));
}
