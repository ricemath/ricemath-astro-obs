//! Public-function documentation coverage.

use std::fs;
use std::path::Path;

fn wikipedia_links(text: &str) -> impl Iterator<Item = &str> {
    text.split("](").skip(1).filter_map(|destination| {
        if !destination.starts_with("https://en.wikipedia.org/wiki/") {
            return None;
        }
        let mut depth = 0;
        for (end, character) in destination.char_indices() {
            match character {
                '(' => depth += 1,
                ')' if depth == 0 => return destination.get(..end),
                ')' => depth -= 1,
                _ => {}
            }
        }
        None
    })
}

#[test]
fn every_public_function_has_how_it_fits_with_related_function()
-> Result<(), Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The website reference is available in the checkout, but is not shipped in the crate.
    let page_path = root.join("docs/pages/functions.md");
    let page = if page_path.exists() {
        Some(fs::read_to_string(page_path)?)
    } else {
        None
    };
    let sources = root.join("src");
    let mut checked = 0;
    for entry in fs::read_dir(sources)? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let source = fs::read_to_string(&path)?;
        let mut docs = String::new();
        for line in source.lines() {
            if let Some(comment) = line.strip_prefix("///") {
                docs.push_str(comment.trim_start());
                docs.push('\n');
            } else if let Some(signature) = line.strip_prefix("pub fn ") {
                let name = signature
                    .split(['<', '('])
                    .next()
                    .ok_or("missing function name")?;
                let fits = docs
                    .split_once("# How it fits\n")
                    .and_then(|(_, rest)| rest.split_once("# See also"))
                    .map(|(paragraph, _)| paragraph);
                assert!(
                    fits.is_some(),
                    "{}::{name}: missing How it fits before See also",
                    path.display()
                );
                let paragraph = fits.ok_or("missing How it fits")?;
                assert!(
                    paragraph.contains("[`") && paragraph.contains("`]"),
                    "{}::{name}: missing related-function link",
                    path.display()
                );
                if let Some(page) = &page {
                    let heading = format!("### {name}\n");
                    let section = page
                        .split_once(&heading)
                        .and_then(|(_, rest)| rest.split("\n##").next())
                        .ok_or_else(|| format!("no function-page section for {name}"))?;
                    let links: Vec<_> = wikipedia_links(section).collect();
                    assert!(
                        links.is_empty() || links.iter().any(|link| paragraph.contains(link)),
                        "{name}: missing reading link from its function-page section"
                    );
                }
                checked += 1;
                docs.clear();
            } else if !line.trim().starts_with("#[") {
                docs.clear();
            }
        }
    }
    assert!(checked > 0, "no public functions checked");
    Ok(())
}
