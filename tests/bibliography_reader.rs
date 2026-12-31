//! The bibliography checks handwritten functions; generated number forms inherit their sources.

use std::fs;
use std::process::Command;

mod tool_present;

#[test]
fn generated_forms_inherit_sources_but_handwritten_forms_need_entries() {
    // Given generated and handwritten forms, when scanned, then only generated forms are excluded.
    // The unpacked package has no python3, so the test skips there.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("bibliography-reader");
    fs::create_dir_all(root.join("src/generated/nested")).unwrap();
    fs::write(
        root.join("src/plain.rs"),
        "pub fn plain() {}\npub fn handwritten_f32() {}\npub fn handwritten_ratio() {}\n",
    )
    .unwrap();
    for file in ["src/generated/forms.rs", "src/generated/nested/forms.rs"] {
        fs::write(
            root.join(file),
            "pub fn plain_f32() {}\npub fn plain_ratio() {}\n",
        )
        .unwrap();
    }
    let script = r"
import pathlib
import runpy
import sys

reader = runpy.run_path(sys.argv[1])
funcs = reader['public_functions'](pathlib.Path(sys.argv[2]))
register = reader['Register'](pathlib.Path(sys.argv[2]), funcs=funcs)
for fault in reader['check_lists'](register):
    print(fault)
";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tools/bibliography.py"
        ))
        .arg(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let faults = String::from_utf8(output.stdout).unwrap();
    for name in ["plain", "handwritten_f32", "handwritten_ratio"] {
        assert!(faults.contains(&format!("{name}: public function has no entry")));
    }
    assert!(!faults.contains("plain_f32:"), "{faults}");
    assert!(!faults.contains("plain_ratio:"), "{faults}");
}
