//! Takes the complete program of the `## Example` section of `fortran/README.md`, compiles it with
//! gfortran against the C library that the build made, runs it and compares its output with the
//! `text` block of the same section. It fails when the program does not compile, stops, or prints
//! something else (one changed number is enough). It skips when `gfortran` is absent.

mod tool_present;

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The fenced blocks (language, body) of the `## Example` section, in order.
fn example_blocks(readme: &str) -> Vec<(String, String)> {
    let start = readme
        .find("\n## Example\n")
        .expect("fortran/README.md has no `## Example` section")
        + 1;
    let rest = &readme[start..];
    let end = rest[3..].find("\n## ").map_or(rest.len(), |i| i + 3);
    let mut blocks = Vec::new();
    let mut open: Option<(String, String)> = None;
    for line in rest[..end].lines() {
        match open.as_mut() {
            None => {
                if let Some(lang) = line.strip_prefix("```") {
                    open = Some((lang.trim().to_string(), String::new()));
                }
            }
            Some(block) => {
                if line.starts_with("```") {
                    blocks.push(open.take().unwrap());
                } else {
                    block.1.push_str(line);
                    block.1.push('\n');
                }
            }
        }
    }
    blocks
}

fn block<'a>(blocks: &'a [(String, String)], lang: &str) -> &'a str {
    blocks
        .iter()
        .find(|(l, _)| l == lang)
        .map(|(_, body)| body.as_str())
        .unwrap_or_else(|| panic!("the `## Example` section has no `{lang}` block"))
}

#[test]
fn readme_example_program_prints_the_output_on_its_page() {
    if !tool_present::tool_present("gfortran", "--version") {
        return;
    }
    let readme = std::fs::read_to_string(root().join("fortran/README.md")).unwrap();
    let blocks = example_blocks(&readme);
    let program = block(&blocks, "fortran");
    let expected = block(&blocks, "text");
    let command = block(&blocks, "sh");
    assert!(
        command.contains("gfortran") && command.contains("./example"),
        "the command block must compile and run ./example:\n{command}"
    );

    let build = Command::new("cargo")
        .current_dir(root())
        .args(["build", "-p", "ricemath-astro-obs-capi", "--offline"])
        .output()
        .unwrap();
    assert!(build.status.success());

    let work: PathBuf = root().join("target/fortran_readme_example");
    std::fs::create_dir_all(&work).unwrap();
    std::fs::write(work.join("example.f90"), program).unwrap();
    let libdir = root().join("target/debug");
    let exe = work.join("example");
    let compile = Command::new("gfortran")
        .current_dir(&work)
        .args(["-Wall", "-Wextra", "-Werror"])
        .arg(format!("-J{}", work.display()))
        .arg("-o")
        .arg(&exe)
        .arg(root().join("fortran/src/ricemath_astro_obs.f90"))
        .arg(work.join("example.f90"))
        .arg(format!("-L{}", libdir.display()))
        .arg("-lricemath_astro_obs_capi")
        .arg(format!("-Wl,-rpath,{}", libdir.display()))
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "the example does not compile:\n{}",
        String::from_utf8_lossy(&compile.stderr)
    );

    let run = Command::new(&exe).output().unwrap();
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success(),
        "the example stopped with {}:\n{out}",
        run.status
    );
    assert_eq!(
        out.trim_end(),
        expected.trim_end(),
        "the output differs from the output block of fortran/README.md"
    );
}
