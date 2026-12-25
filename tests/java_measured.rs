//! Compiles the measured-input classes of the Java binding with `javac` and runs `MeasuredTest`
//! (no native library is loaded). The test skips when `javac` is not installed.

mod tool_present;

use std::path::PathBuf;
use std::process::Command;

#[test]
fn java_measured_classes_pass_their_checks() {
    if !tool_present::tool_present("javac", "-version")
        || !tool_present::tool_present("java", "-version")
    {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("java/src");
    let out = std::env::temp_dir().join(format!("astroobs-java-measured-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&out);
    let main = root.join("main/java/com/ricemath/astroobs");
    let files = [
        main.join("Measured.java"),
        main.join("MeasuredResult.java"),
        main.join("AstroObsException.java"),
        root.join("test/java/com/ricemath/astroobs/MeasuredTest.java"),
    ];
    let Ok(compile) = Command::new("javac")
        .arg("-d")
        .arg(&out)
        .args(&files)
        .output()
    else {
        return;
    };
    assert!(
        compile.status.success(),
        "javac failed: {}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let run = Command::new("java")
        .arg("-cp")
        .arg(&out)
        .arg("com.ricemath.astroobs.MeasuredTest")
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(String::from_utf8_lossy(&run.stdout).contains("MEASURED OK"));
}
