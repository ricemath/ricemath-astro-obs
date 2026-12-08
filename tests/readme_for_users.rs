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
fn readme_has_install_example_and_citations_in_order() {
    // Given README.md, when the headings are found, then they come in the user order.
    let install = heading_position("## Install").expect("missing ## Install");
    let example = heading_position("## Example").expect("missing ## Example");
    let citations =
        heading_position("## Citations and licence").expect("missing ## Citations and licence");
    assert!(install < example, "## Install must come before ## Example");
    assert!(example < citations, "## Example must come before citations");
    assert!(README.contains("cargo add ricemath-astro-obs"));
    if let Some(other) = heading_position("## Other languages") {
        assert!(
            example < other,
            "## Other languages must come after ## Example"
        );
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

#[test]
fn readme_links_each_language_document_under_its_header() {
    // Given README.md, when ## Other languages is read, then each language has a header,
    // a status and a link to its document.
    let start = heading_position("## Other languages").expect("missing ## Other languages");
    let section = README.get(start..).unwrap_or_default();
    for (header, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let marker = format!("\n{header}\n");
        let position = section
            .find(&marker)
            .unwrap_or_else(|| panic!("missing {header}"));
        let body = section.get(position + marker.len()..).unwrap_or_default();
        let body = body.split("\n#").next().unwrap_or_default();
        assert!(body.contains("Status: "), "{header} has no status");
        assert!(
            body.contains(&format!("]({document})")),
            "{header} has no link to {document}"
        );
    }
}
