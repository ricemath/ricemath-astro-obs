//! Tests of the private assertion helpers in `mutants_2_run.rs`.
//!
//! No other module can call those helpers, and `include!` rejects the inner doc
//! comment of that file. So each test copies the helper text into a small probe
//! program, builds it with `rustc` and runs it. A change to a helper changes the probe.
mod tool_present;

use core::error::Error;
use std::process::Command;

const SOURCE: &str = include_str!("mutants_2_run.rs");

/// Declarations that the helper text needs. The detail type has the fields of the export.
const PRELUDE: &str = r"
use core::ffi::c_char;
mod c {
    pub struct RmAstroobsErrorDetail {
        pub code: i32,
        pub set: u32,
        pub expected: u64,
        pub found: u64,
        pub index: u64,
        pub expected_value: f64,
        pub found_value: f64,
        pub field: [core::ffi::c_char; 32],
        pub reason: [core::ffi::c_char; 128],
    }
}
fn text(bytes: &[u8]) -> Vec<c_char> {
    bytes.iter().map(|b| c_char::from_ne_bytes([*b])).collect()
}
fn rejects(check: impl FnOnce() + std::panic::UnwindSafe) -> bool {
    std::panic::catch_unwind(check).is_err()
}
fn clean() -> c::RmAstroobsErrorDetail {
    c::RmAstroobsErrorDetail { code: 257, set: 0, expected: 0, found: 0, index: 0,
        expected_value: 0.0, found_value: 0.0, ..dirty_detail() }
}
";

/// Builds the helpers of `mutants_2_run.rs` with `body` as `main`, then runs the program.
fn probe(name: &str, body: &str) -> Result<(), Box<dyn Error>> {
    let start = SOURCE.find("fn check_text").ok_or("no helper start")?;
    let end = SOURCE.find("#[test]").ok_or("no helper end")?;
    let helpers = SOURCE.get(start..end).ok_or("bad helper range")?;
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let source = folder.join(format!("{name}.rs"));
    let program = folder.join(format!("{name}.bin"));
    std::fs::write(
        &source,
        format!("{PRELUDE}{helpers}\nfn main() {{ {body} }}"),
    )?;
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let build = Command::new(rustc)
        .args(["--edition", "2024", "-A", "warnings", "-o"])
        .args([&program, &source])
        .status()?;
    assert!(build.success(), "the probe {name} did not build");
    let run = Command::new(&program).output()?;
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    Ok(())
}

#[test]
fn check_text_rejects_wrong_text_and_padding() -> Result<(), Box<dyn Error>> {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    // Given the helper, when text or padding is wrong, then it fails; exact text passes.
    probe(
        "check_text",
        r#"
        check_text(&text(b"ab\0\0"), "ab");
        check_text(&text(b"ab"), "ab");
        assert!(rejects(|| check_text(&text(b"ax\0"), "ab")), "wrong byte");
        assert!(rejects(|| check_text(&text(b"abc\0"), "ab")), "no final nul");
        assert!(rejects(|| check_text(&text(b"ab\0c"), "ab")), "dirty padding");
        "#,
    )
}

#[test]
fn dirty_detail_poisons_every_field() -> Result<(), Box<dyn Error>> {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    // Given the helper, when it makes a detail, then no field looks like a written result.
    probe(
        "dirty_detail",
        r#"
        let d = dirty_detail();
        assert_eq!(d.code, -1, "status codes are not negative");
        assert_eq!(d.set, u32::MAX);
        assert_eq!((d.expected, d.found, d.index), (1, 1, 1));
        assert_eq!((d.expected_value, d.found_value), (1.0, 1.0));
        assert!(d.field.iter().chain(&d.reason).all(|v| *v == 1));
        "#,
    )
}

#[test]
fn check_numbers_rejects_each_wrong_number() -> Result<(), Box<dyn Error>> {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    // Given the helper, when any one number is wrong, then it fails; a clean detail passes.
    probe(
        "check_numbers",
        r"
        check_numbers(&clean(), 257);
        assert!(rejects(|| check_numbers(&clean(), 0)));
        let wrong: [fn(&mut c::RmAstroobsErrorDetail); 7] = [
            |d| d.code = 0,
            |d| d.set = 1,
            |d| d.expected = 1,
            |d| d.found = 1,
            |d| d.index = 1,
            |d| d.expected_value = -0.0,
            |d| d.found_value = -0.0,
        ];
        for change in wrong {
            let mut detail = clean();
            change(&mut detail);
            assert!(rejects(move || check_numbers(&detail, 257)));
        }
        ",
    )
}
