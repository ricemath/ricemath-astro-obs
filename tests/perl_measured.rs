//! Runs the Perl measured-input checks (`perl/t/30-measured.t`) and checks the Perl page.
//! The Perl run skips when `perl` or `Test2::V0` is missing. The checks use a stand-in for the
//! native call, so no native library is loaded.

mod tool_present;

use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Scenarios "Preserve plain Perl calls", "Reject invalid Perl inputs", "Warn at Perl input
/// limits" and "Report Perl jumps": the argument checks, notes and results of the Perl layer.
#[test]
fn perl_measured_layer_passes_its_checks() {
    if !tool_present::tool_present("perl", "--version") {
        return;
    }
    let ready = Command::new("perl")
        .args(["-MTest2::V0", "-e", "1"])
        .output();
    if !ready.is_ok_and(|o| o.status.success()) {
        return;
    }
    let run = Command::new("perl")
        .arg(format!("-I{}", root().join("perl/lib").display()))
        .arg(root().join("perl/t/30-measured.t"))
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

/// Scenario "Explain Perl measured calls": plain usage first, then a separate section.
#[test]
fn perl_page_shows_plain_usage_before_measured_calls() {
    let page = std::fs::read_to_string(root().join("docs/perl.md")).unwrap();
    let plain = page.find("## Quick start").unwrap();
    let measured = page.find("## Calls with measured numbers").unwrap();
    assert!(plain < measured);
    assert!(!page[..measured].to_lowercase().contains("uncertainty"));
    let section = &page[measured..];
    for needle in [
        "Plain calls do not change",
        "independent",
        "gradient",
        "std_dev",
        "unavailable",
        "near_limit",
    ] {
        assert!(section.contains(needle), "missing: {needle}");
    }
}
