//! Checks `tools/cobol_uncertain_coverage.py`: a function with a `_propagate` form, its `_f32` form
//! and no -U entry is listed one time; a function with an entry is not listed; the real tree lists
//! no name that is missing.

use std::path::Path;
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn run(args: &[&Path]) -> String {
    let out = Command::new("python3")
        .current_dir(root())
        .args(["-I", "tools/cobol_uncertain_coverage.py"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn missing_form_is_listed_once() {
    let dir = root().join("target/cobol_uncertain_coverage_sample");
    let inc = dir.join("include");
    let src = dir.join("cobol/src");
    std::fs::create_dir_all(&inc).unwrap();
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        inc.join("a.h"),
        "int32_t rm_astroobs_zeta_propagate(void);\nint32_t rm_astroobs_zeta_f32_propagate(void);\n\
         int32_t rm_astroobs_zeta_u(void);\nint32_t rm_astroobs_zeta_f32_u(void);\n\
         int32_t rm_astroobs_alpha_propagate(void);\nint32_t rm_astroobs_done_propagate(void);\n",
    )
    .unwrap();
    std::fs::write(
        src.join("U.cob"),
        "WHEN \"done\"\n CALL STATIC \"rm_astroobs_done_propagate\"\n",
    )
    .unwrap();
    let out = run(&[&inc, &dir.join("cobol")]);
    assert_eq!(out, "alpha\nzeta\ntotal 2\n");
}

#[test]
fn real_tree_has_no_missing_form() {
    let out = run(&[]);
    assert_eq!(out, "total 0\n", "missing -U entries:\n{out}");
}
