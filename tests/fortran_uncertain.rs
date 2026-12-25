//! Builds the Fortran module with the measured generic interfaces, links it to the C library and
//! runs the conformance program against `tests/data/uncertain_reference.tsv`. It skips when
//! `gfortran` is absent. Also checks that the generated Fortran files match the generator.

mod tool_present;

use std::path::Path;
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn fortran_generated_files_match_the_generator() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .current_dir(root())
        .args(["-I", "fortran/tools/gen_fortran.py", "--check"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn fortran_measured_generics_agree_with_the_reference() {
    if Command::new("gfortran").arg("--version").output().is_err() {
        eprintln!("SKIPPED: gfortran");
        return;
    }
    let build = Command::new("cargo")
        .current_dir(root())
        .args(["build", "-p", "ricemath-astro-obs-capi", "--offline"])
        .output()
        .unwrap();
    assert!(build.status.success());
    let work = root().join("target/fortran_uncertain");
    std::fs::create_dir_all(&work).unwrap();
    let exe = work.join("conformance");
    let libdir = root().join("target/debug");
    let compile = Command::new("gfortran")
        .current_dir(root())
        .args(["-Wall", "-Wextra", "-Werror"])
        .arg(format!("-J{}", work.display()))
        .args([
            "fortran/src/ricemath_astro_obs.f90",
            "fortran/test/uncertain_dispatch.f90",
            "fortran/test/uncertain_conformance.f90",
        ])
        .arg(format!("-L{}", libdir.display()))
        .arg("-lricemath_astro_obs_capi")
        .arg(format!("-Wl,-rpath,{}", libdir.display()))
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let run = Command::new(&exe)
        .arg(root().join("tests/data/uncertain_reference.tsv"))
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success() && out.contains("CONFORMANCE OK"),
        "{out}{}",
        String::from_utf8_lossy(&run.stderr)
    );
}
