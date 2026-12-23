//! Public-function documentation coverage.

use std::fs;
use std::path::Path;

#[test]
fn every_public_function_has_how_it_fits_with_related_function()
-> Result<(), Box<dyn core::error::Error>> {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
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
                    paragraph.contains("[`") && paragraph.contains("](crate::"),
                    "{}::{name}: missing related-function link",
                    path.display()
                );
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
