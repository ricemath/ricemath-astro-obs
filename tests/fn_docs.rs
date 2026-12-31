//! Given/When/Then regression checks for the public-function documentation gate.

use core::sync::atomic::{AtomicUsize, Ordering};
mod tool_present;

use std::path::Path;
use std::process::Command;

static NEXT_CASE: AtomicUsize = AtomicUsize::new(0);

fn python_missing() -> bool {
    !tool_present::tool_present("python3", "--version")
}

fn check(source: &str) -> std::process::Output {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let case = NEXT_CASE.fetch_add(1, Ordering::Relaxed);
    let temporary = std::env::temp_dir().join(format!("fn-docs-{}-{case}", std::process::id()));
    let nested = temporary.join("nested");
    std::fs::create_dir_all(&nested).unwrap();
    std::fs::write(nested.join("sample.rs"), source).unwrap();
    let generated = temporary.join("generated/nested");
    std::fs::create_dir_all(&generated).unwrap();
    std::fs::write(generated.join("forms.rs"), "pub fn sample_ratio() {}\n").unwrap();
    std::fs::write(
        temporary.join("generated/forms.rs"),
        "pub fn sample_f32() {}\n",
    )
    .unwrap();
    let result = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/lint/check_fn_docs.py"))
        .arg(&temporary)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&temporary).unwrap();
    result
}

const SECTIONS: &str = "/// # Usage\n/// Call it.\n/// # Examples\n/// An example.\n/// # See also\n/// Related functions.\n";

#[test]
fn given_missing_sections_when_checked_then_reports_each_section_and_location() {
    if python_missing() {
        return;
    }
    for section in ["Usage", "Examples", "See also"] {
        let docs = SECTIONS.replace(&format!("/// # {section}\n"), "");
        let output = check(&format!("{docs}pub fn sample() {{}}\n"));
        let message = String::from_utf8(output.stdout).unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(message.contains("nested/sample.rs:6:"), "{message}");
        assert!(message.contains(&format!("# {section}")), "{message}");
    }
    let output = check("pub fn bare() {}\n");
    let message = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1));
    for section in ["Usage", "Examples", "See also"] {
        assert!(message.contains(&format!("# {section}")), "{message}");
    }
}

#[test]
fn given_multiline_result_when_errors_missing_then_fails() {
    if python_missing() {
        return;
    }
    let function = "#[must_use]\npub fn sample<T>(\n value: T,\n) -> core::result::Result<T, ()>\nwhere T: Copy\n{ Ok(value) }\n";
    let output = check(&format!("{SECTIONS}{function}"));
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("# Errors")
    );
    let output = check(&format!(
        "{SECTIONS}/// # Errors\n/// Invalid input.\n{function}"
    ));
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_private_items_and_rust_text_when_checked_then_ignores_them() {
    if python_missing() {
        return;
    }
    let source = format!(
        "// pub fn comment() {{}}\n/* pub fn block() {{}} */\nconst TEXT: &str = r###\"pub fn raw() {{}}\"###;\nfn private() {{}}\npub(crate) fn internal() {{}}\n{SECTIONS}#[must_use]\npub const fn public() -> u32 {{ 1 }}\n"
    );
    let output = check(&source);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_headings_in_code_fence_when_checked_then_does_not_count_them() {
    if python_missing() {
        return;
    }
    let output = check(
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn sample() {}\n",
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn given_headings_inside_literals_or_comments_when_checked_then_fails() {
    if python_missing() {
        return;
    }
    for source in [
        format!("/* outer /* nested */\n{SECTIONS}*/\npub fn sample() {{}}\n"),
        format!("const TEXT: &str = r###\"\n{SECTIONS}\"###;\npub fn sample() {{}}\n"),
    ] {
        let output = check(&source);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
    }
}

#[test]
fn given_result_callback_when_function_returns_unit_then_errors_not_required() {
    if python_missing() {
        return;
    }
    let output = check(&format!(
        "{SECTIONS}pub fn callback(f: impl Fn() -> Result<(), ()>) {{}}\n"
    ));
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_current_crate_when_checked_then_passes() {
    if python_missing() {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/lint/check_fn_docs.py"))
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_generated_forms_when_checked_then_only_handwritten_docs_are_required() {
    if python_missing() {
        return;
    }
    let output = check(&format!("{SECTIONS}pub fn manual_f32() {{}}\n"));
    assert!(output.status.success(), "{output:?}");
    for name in ["manual_f32", "manual_ratio"] {
        let output = check(&format!("pub fn {name}() {{}}\n"));
        let message = String::from_utf8(output.stdout).unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(message.contains(name), "{message}");
    }
}
