//! Run the XLL harness's C export coverage without a Windows runtime.
use std::fs;
use std::process::Command;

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
    let built = Command::new("cc")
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
    let result = Command::new(&binary).current_dir(root).output().unwrap();
    fs::remove_dir_all(&folder).unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
