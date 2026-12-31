//! Checks `tools/cobol_uncertain_coverage.py`: a function with a `_propagate` form, its `_f32` form
//! and no -U entry is listed one time; a function with an entry is not listed; the real tree lists
//! no name that is missing. Also the gate checks: the real tree has no missing form once the short list
//! of functions that cannot have one (empty today) is applied, a removed form is named, a bad
//! exception is named, and the page examples print what `docs/cobol.md` shows.

mod tool_present;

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
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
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
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (ok, out) = run_with(CANNOT_HAVE_FORM, &[], "cobol_cov_tree.tsv");
    assert!(ok && out == "total 0\n", "missing -U entries:\n{out}");
}

/// Functions that cannot have a -U entry, each with its reason. A reason is never "not written yet".
const CANNOT_HAVE_FORM: &[(&str, &str)] = &[
    (
        "dust_extinction_magnitude_with",
        "the call takes a settings block pointer; the -U entry has no argument for a block",
    ),
    (
        "stellar_colour_excess_with",
        "the call takes a settings block pointer; the -U entry has no argument for a block",
    ),
];

/// Run the tool with an exception file; return (exit success, stdout).
fn run_with(exceptions: &[(&str, &str)], dirs: &[&Path], name: &str) -> (bool, String) {
    let file = root().join("target").join(name);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let mut text = String::new();
    for (n, r) in exceptions {
        text.push_str(n);
        text.push('\t');
        text.push_str(r);
        text.push('\n');
    }
    std::fs::write(&file, text).unwrap();
    let out = Command::new("python3")
        .current_dir(root())
        .args(["-I", "tools/cobol_uncertain_coverage.py"])
        .args(dirs)
        .arg("--exceptions")
        .arg(&file)
        .output()
        .unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap())
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}

#[test]
fn all_uncertainty_forms_are_present() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (ok, out) = run_with(CANNOT_HAVE_FORM, &[], "cobol_cov_real.tsv");
    assert!(ok, "missing -U entries:\n{out}");
    assert!(CANNOT_HAVE_FORM.iter().all(|(_, why)| !why.is_empty()));
}

#[test]
fn a_removed_form_fails_the_check() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let tmp = root().join("target/cobol_cov_copy");
    let _ = std::fs::remove_dir_all(&tmp);
    copy_dir(&root().join("cobol"), &tmp.join("cobol"));
    let file = tmp.join("cobol/src/RMUNC64.cob");
    let text = std::fs::read_to_string(&file).unwrap();
    let cut = text
        .replace("WHEN \"plate_scale\"", "WHEN \"plate_scale_removed\"")
        .replace(
            "rm_astroobs_plate_scale_propagate",
            "rm_astroobs_plate_scale_x",
        );
    assert_ne!(cut, text);
    std::fs::write(&file, cut).unwrap();
    let inc = root().join("capi/include");
    let (ok, out) = run_with(&[], &[&inc, &tmp.join("cobol")], "cobol_cov_removed.tsv");
    assert!(!ok, "{out}");
    assert!(out.lines().any(|l| l == "plate_scale"), "{out}");
}

#[test]
fn a_bad_exception_fails_the_check() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (ok, out) = run_with(
        &[("no_reason_fn", ""), ("plate_scale", "has an entry")],
        &[],
        "cobol_cov_bad.tsv",
    );
    assert!(!ok, "{out}");
    assert!(
        out.contains("bad exception no_reason_fn: empty reason"),
        "{out}"
    );
    assert!(
        out.contains("bad exception plate_scale: has a -U entry"),
        "{out}"
    );
}

#[test]
fn page_names_each_uncertain_function() {
    let page = std::fs::read_to_string(root().join("docs/cobol.md")).unwrap();
    let cob = std::fs::read_to_string(root().join("cobol/src/RMUNC64.cob")).unwrap();
    let mut count = 0;
    for part in cob.split("WHEN \"").skip(1) {
        let name = part.split('"').next().unwrap();
        assert!(
            page.contains(&format!("- `{name}`")),
            "{name} not on the page"
        );
        count += 1;
    }
    assert!(count > 40);
}

#[test]
fn page_examples_run() {
    if !tool_present::tool_present("cobc", "--version") {
        return;
    }
    let page = std::fs::read_to_string(root().join("docs/cobol.md")).unwrap();
    let libdir = root().join("target/release");
    let work = root().join("target/cobol_page");
    std::fs::create_dir_all(&work).unwrap();
    for (name, entry) in [("page_plain", "RMCALL64"), ("page_uncertain", "RMUNC64")] {
        let src = format!("cobol/tests/{name}.cob");
        let text = std::fs::read_to_string(root().join(&src)).unwrap();
        assert!(page.contains(&text), "{src} is not on the page");
        let exe = work.join(name);
        let mut cmd = Command::new("cobc");
        cmd.current_dir(root())
            .env("COB_CC", "/usr/bin/gcc")
            .args(["-x", "-free", "-I", "cobol/copy", "-o"])
            .arg(&exe)
            .arg(&src)
            .arg(format!("cobol/src/{entry}.cob"))
            .arg("-L")
            .arg(&libdir)
            .args(["-l", "ricemath_astro_obs_capi", "-Q"])
            .arg(format!("-Wl,-rpath,{}", libdir.display()));
        let built = cmd.output().unwrap();
        let err = String::from_utf8_lossy(&built.stderr);
        if err.contains("libcob.h") || err.contains("gmp.h") {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: COBOL runtime headers (libcob.h or gmp.h)"
            );
            return;
        }
        assert!(built.status.success(), "{err}");
        let run = Command::new(&exe).output().unwrap();
        assert!(run.status.success());
        let out = String::from_utf8(run.stdout).unwrap();
        for line in out.lines() {
            assert!(page.contains(line), "page lacks the printed line: {line}");
        }
    }
}
