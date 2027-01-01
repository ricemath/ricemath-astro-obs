//! Coverage of the C header by the Fortran module and the Excel XLL: each `rm_astroobs_<name>`
//! export of `capi/include/ricemath_astroobs.h` has a specific in `fortran/src/ricemath_astro_obs.f90`
//! and a `UDF` row in `excel-xll/src/udf_list.h`, or a named reason below. The check reads the
//! files as text; `folder_without` is the function that the tests below apply to a copy of the text.

use std::fs;
use std::path::Path;

/// Exports that a folder does not list, each with its reason. "Not written yet" is not a reason.
const FORTRAN_EXCEPTIONS: &[(&str, &str)] = &[];
const XLL_EXCEPTIONS: &[(&str, &str)] = &[];
/// Header functions that are not computing exports (they return a code or text).
const NOT_COMPUTING: &[&str] = &["error_kind"];

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// The C names of the header (without the prefix), each with its `_f32` form when it has one.
fn header_functions(header: &str) -> Vec<(String, bool)> {
    let mut names: Vec<(String, bool)> = Vec::new();
    // The forms of these languages come with their own tasks.
    let additions = read("capi/include/number_forms.inc");
    for line in header.lines() {
        if additions.lines().any(|added| added == line) {
            continue;
        }
        let Some(rest) = line.strip_prefix("int32_t rm_astroobs_") else {
            continue;
        };
        let Some(name) = rest.split('(').next() else {
            continue;
        };
        if NOT_COMPUTING.contains(&name) {
            continue;
        }
        if let Some(base) = name.strip_suffix("_f32") {
            if let Some(entry) = names.iter_mut().find(|(n, _)| n == base) {
                entry.1 = true;
            }
        } else {
            names.push((name.to_string(), false));
        }
    }
    names
}

/// The names that the Fortran module text lacks (a double specific, and a single one when C has it).
fn fortran_missing(header: &str, module: &str) -> Vec<String> {
    let mut missing = Vec::new();
    for (name, has_f32) in header_functions(header) {
        if FORTRAN_EXCEPTIONS.iter().any(|(n, _)| *n == name) {
            continue;
        }
        let lanes: &[&str] = if has_f32 { &["f64", "f32"] } else { &["f64"] };
        let ok = lanes
            .iter()
            .all(|l| module.contains(&format!("subroutine {name}_{l}(")));
        if !ok {
            missing.push(name);
        }
    }
    missing
}

/// The names that the XLL list lacks.
fn xll_missing(header: &str, list: &str) -> Vec<String> {
    header_functions(header)
        .into_iter()
        .map(|(n, _)| n)
        .filter(|n| !XLL_EXCEPTIONS.iter().any(|(e, _)| e == n))
        .filter(|n| !list.contains(&format!("\nUDF({n}, ")))
        .collect()
}

#[test]
fn given_the_header_when_fortran_is_read_then_each_function_has_a_specific() {
    let missing = fortran_missing(
        &read("capi/include/ricemath_astroobs.h"),
        &read("fortran/src/ricemath_astro_obs.f90"),
    );
    assert!(missing.is_empty(), "Fortran lacks: {missing:?}");
}

#[test]
fn given_the_header_when_the_xll_is_read_then_each_function_has_a_udf_row() {
    let missing = xll_missing(
        &read("capi/include/ricemath_astroobs.h"),
        &read("excel-xll/src/udf_list.h"),
    );
    assert!(missing.is_empty(), "XLL lacks: {missing:?}");
}

#[test]
fn given_a_copy_without_a_function_when_checked_then_the_test_names_it() {
    let header = read("capi/include/ricemath_astroobs.h");
    let module = read("fortran/src/ricemath_astro_obs.f90").replace(
        "subroutine air_refractivity_f64(",
        "subroutine renamed_f64(",
    );
    assert_eq!(fortran_missing(&header, &module), ["air_refractivity"]);
    let list = read("excel-xll/src/udf_list.h").replace("\nUDF(log10_nu_l_nu, ", "\nUDF(renamed, ");
    assert_eq!(xll_missing(&header, &list), ["log10_nu_l_nu"]);
}

#[test]
fn given_the_exception_lists_when_read_then_each_has_a_reason() {
    for (name, reason) in FORTRAN_EXCEPTIONS.iter().chain(XLL_EXCEPTIONS) {
        assert!(
            reason.len() > 12 && !reason.contains("not written yet"),
            "{name}"
        );
    }
}

#[test]
fn given_number_forms_when_xll_coverage_runs_then_only_known_families_are_deferred() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let replay = fs::read_to_string(root.join("excel-xll/tests/replay.h")).unwrap();
    let (coverage, _) = replay.split_once("#define RP_1 double").unwrap();
    let folder = std::env::temp_dir().join(format!("astroobs-xll-forms-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let source = folder.join("coverage.c");
    let binary = folder.join("coverage");
    fs::write(
        &source,
        format!(
            r#"#include <stdio.h>
#include <string.h>
static unsigned failures;
static void check(int condition, const char *message) {{
    if (!condition) {{ ++failures; fprintf(stderr, "%s\n", message); }}
}}
{coverage}
int main(void) {{
    (void)native_names;
    check(is_number_form("airmass_spherical_ratio"), "known ratio form");
    check(is_number_form("airmass_spherical_i64"), "known integer form");
    check(is_number_form("dust_extinction_ratio_with_ratio"), "settings ratio form");
    check(is_number_form("dust_extinction_ratio_with_i64"), "settings integer form");
    check(is_number_form("ab_magnitude_with_f32"), "settings float form");
    check(!is_number_form("missing_ratio"), "orphan ratio stays an error");
    check(!is_number_form("missing_i64"), "orphan integer stays an error");
    check(!is_number_form("missing_f32"), "orphan float stays an error");
    check(!is_number_form("missing_with_ratio"), "orphan settings form stays an error");
    check(!is_number_form("airmass_spherical_with_ratio"), "undeclared settings form stays an error");
    check(!is_number_form("airmass_spherical_ratio_extra"), "suffix must be terminal");
    check(!is_number_form("airmass_spherical"), "plain function stays checked");
    check(!is_number_form("dust_extinction_ratio"), "plain ratio name stays checked");
    coverage();
    return failures == 0 ? 0 : 1;
}}
"#
        ),
    )
    .unwrap();
    let built = std::process::Command::new("cc")
        .args(["-std=c11", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("excel-xll/src"))
        .arg(&source)
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let result = std::process::Command::new(&binary)
        .current_dir(root)
        .output()
        .unwrap();
    fs::remove_dir_all(&folder).unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
