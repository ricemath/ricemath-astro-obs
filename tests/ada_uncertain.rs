//! Runs the Ada conformance program for the Measured overloads against
//! `tests/data/uncertain_reference.tsv`. It skips when `gprbuild` is absent.

use std::path::Path;
use std::process::Command;

#[test]
fn ada_measured_overloads_agree_with_the_reference() {
    if Command::new("gprbuild").arg("--version").output().is_err() {
        eprintln!("SKIPPED: gprbuild");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let obj = root.join("target/ada_uncertain");
    let build = Command::new("gprbuild")
        .current_dir(root)
        .args(["-P", "ada/examples/example.gpr", "-p", "-q"])
        .arg(format!("-XRICEMATH_ADA_OBJ={}", obj.display()))
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(obj.join("example/uncertain_conformance"))
        .arg(root.join("tests/data/uncertain_reference.tsv"))
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success() && out.contains("CONFORMANCE OK"),
        "{out}"
    );

    let first = Command::new(obj.join("example/uncertain_first_half_main"))
        .arg(root.join("tests/data/uncertain_reference.tsv"))
        .output()
        .unwrap();
    let first_out = String::from_utf8_lossy(&first.stdout);
    assert!(
        first.status.success() && first_out.contains("FIRST HALF OK"),
        "{first_out}"
    );

    let rest = Command::new(obj.join("example/uncertain_remaining_main"))
        .arg(root.join("tests/data/uncertain_reference.tsv"))
        .output()
        .unwrap();
    let rest_out = String::from_utf8_lossy(&rest.stdout);
    assert!(
        rest.status.success() && rest_out.contains("REMAINING OK"),
        "{rest_out}"
    );
}
