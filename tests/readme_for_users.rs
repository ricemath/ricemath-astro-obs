//! Checks that README.md (the crates.io page) is written for users of the crate.

const README: &str = include_str!("../README.md");

/// The byte position of a line that is exactly `heading`.
fn heading_position(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn readme_starts_with_the_crate_name() {
    // Given README.md, when the first line is read, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-astro-obs"));
}

#[test]
fn readme_has_the_sections_in_the_user_order() {
    // Given README.md, when the headings are found, then they come in the user order.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let at = heading_position(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    let languages = README
        .find("**Languages:**")
        .expect("missing Languages line");
    let install = heading_position("## Install").unwrap_or_default();
    assert!(
        languages < install,
        "the Languages line comes before Install"
    );
    assert!(README.contains("cargo add ricemath-astro-obs"));
    assert!(heading_position("## Other languages").is_none());
}

#[test]
fn readme_has_dated_release_notes_and_the_footer() {
    // Given README.md, when it is searched, then it has dated release notes and the footer.
    for text in [
        "(2026-12-08)",
        "(2026-12-07)",
        "justanyone.com",
        "Copyright (c) 2026",
    ] {
        assert!(README.contains(text), "README.md lacks {text:?}");
    }
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn readme_has_no_table_with_four_or_more_columns() {
    // Given README.md, when its table rows are read, then none has four or more columns.
    for line in README.lines().filter(|line| line.starts_with('|')) {
        assert!(line.matches('|').count() <= 4, "wide table row: {line}");
    }
}

#[test]
fn readme_rust_lines_fit_the_narrow_column() {
    // Given each Rust block of README.md, when its lines are measured, then none is over 72.
    for block in README.split("\n```rust\n").skip(1) {
        let body = block.split("\n```").next().unwrap_or_default();
        for line in body.lines() {
            assert!(line.chars().count() <= 72, "long line: {line}");
        }
    }
}

#[test]
fn readme_has_no_text_about_repository_work() {
    // Given README.md, when it is searched, then no text about the repository work occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}
