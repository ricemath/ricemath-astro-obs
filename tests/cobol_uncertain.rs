//! Builds the COBOL -U entries (`RMUNC64`), links them to the C library and runs the conformance
//! program against `tests/data/uncertain_reference.tsv` and the note example. It skips when `cobc`
//! is absent outside the repository gate. Also checks that the generated COBOL files match the generator and that the COBOL
//! page keeps plain usage before the uncertainty section.

mod tool_present;

use std::path::Path;
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn have_cobc() -> bool {
    tool_present::tool_present("cobc", "--version")
}

/// Build the C library and one COBOL program; return the path of the program.
fn build(program: &str, sources: &[&str]) -> Option<std::path::PathBuf> {
    let cargo = Command::new("cargo")
        .current_dir(root())
        .args([
            "build",
            "--release",
            "-p",
            "ricemath-astro-obs-capi",
            "--offline",
        ])
        .output()
        .unwrap();
    assert!(cargo.status.success());
    let work = root().join("target/cobol_uncertain");
    std::fs::create_dir_all(&work).unwrap();
    let exe = work.join(program);
    let libdir = root().join("target/release");
    let compile = Command::new("cobc")
        .current_dir(root())
        .env("COB_CC", "/usr/bin/gcc")
        .args(["-x", "-free", "-I", "cobol/copy", "-o"])
        .arg(&exe)
        .args(sources)
        .arg("-L")
        .arg(&libdir)
        .args(["-l", "ricemath_astro_obs_capi", "-Q"])
        .arg(format!("-Wl,-rpath,{}", libdir.display()))
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&compile.stderr);
    if err.contains("libcob.h") || err.contains("gmp.h") {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: COBOL runtime headers (libcob.h or gmp.h)"
        );
        return None;
    }
    assert!(compile.status.success(), "{err}");
    Some(exe)
}

#[test]
fn cobol_generated_files_match_the_generator() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .current_dir(root())
        .args(["-I", "cobol/tools/gen_cobol.py", "--check"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn cobol_uncertain_entries_agree_with_the_reference() {
    if !have_cobc() {
        return;
    }
    let Some(exe) = build(
        "uncertain64",
        &[
            "cobol/tests/uncertain_conformance.cob",
            "cobol/src/RMUNC64.cob",
            "cobol/src/RMCALL64.cob",
        ],
    ) else {
        return;
    };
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

#[test]
fn cobol_example_reads_the_input_warning() {
    if !have_cobc() {
        return;
    }
    let Some(exe) = build(
        "note_example",
        &["cobol/tests/note_example.cob", "cobol/src/RMUNC64.cob"],
    ) else {
        return;
    };
    let run = Command::new(&exe).output().unwrap();
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success() && out.contains("NOTE EXAMPLE OK"),
        "{out}"
    );
}

#[test]
fn cobol_covers_every_in_scope_function() {
    let scope = std::fs::read_to_string(root().join("docs/uncertainty-scope.md")).unwrap();
    let cob = std::fs::read_to_string(root().join("cobol/src/RMUNC64.cob")).unwrap();
    let mut count = 0;
    for line in scope.lines().filter(|l| l.starts_with("| `")) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if cells.get(3) == Some(&"in scope") {
            let name = cells[1].trim_matches('`');
            assert!(
                cob.contains(&format!("WHEN \"{name}\"")),
                "{name} has no -U entry"
            );
            count += 1;
        }
    }
    assert!(count > 40);
}

#[test]
fn cobol_page_puts_plain_usage_first() {
    let page = std::fs::read_to_string(root().join("cobol/README.md")).unwrap();
    let plain = page.find("RMCALL64").unwrap();
    let section = page.find("## Measured calls").unwrap();
    assert!(plain < section, "plain usage comes first");
    let before = page[..section].to_lowercase();
    for word in ["uncertain", "std_dev", "near_limit", "-u "] {
        assert!(
            !before.contains(word),
            "{word} before the uncertainty section"
        );
    }
    let after = &page[section..];
    assert!(after.contains("plain calls do not change"));
    assert!(after.contains("RMU-NOTE-TEXT"));
}

#[test]
fn cobol_dispatchers_leave_number_forms_to_their_own_task() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let script = r#"
import runpy
parse = runpy.run_path('cobol/tools/gen_cobol.py')['parse_header']
header = '''
int32_t rm_astroobs_plate_scale(double x, double *out);
int32_t rm_astroobs_plate_scale_f32(float x, float *out);
int32_t rm_astroobs_plate_scale_ratio(rm_ratio x, rm_ratio *out);
int32_t rm_astroobs_plate_scale_i64(int64_t x, rm_ratio *out);
int32_t rm_astroobs_dust_extinction_ratio(double x, double *out);
int32_t rm_astroobs_dust_extinction_ratio_ratio(rm_ratio x, double *out);
int32_t rm_astroobs_dust_extinction_ratio_i64(int64_t x, double *out);
int32_t rm_astroobs_plate_scale_with_ratio(const void *settings, rm_ratio x, rm_ratio *out);
int32_t rm_astroobs_plate_scale_with_i64(const void *settings, int64_t x, rm_ratio *out);
'''
settings = 'int32_t rm_astroobs_plate_scale_with(const void *settings, double x, double *out);'
_, functions = parse(header, settings)
assert [name for name, _, _ in functions] == [
    'rm_astroobs_plate_scale', 'rm_astroobs_dust_extinction_ratio'
], functions
assert [count for _, count, _ in functions] == [1, 2], functions
"#;
    let out = Command::new("python3")
        .current_dir(root())
        .args(["-I", "-c", script])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
