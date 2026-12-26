//! Link checks of README.md and docs/guide/: they follow links to files outside the crate package,
//! so `Cargo.toml` leaves this file out of the package (the gate still runs it).

/// The targets of the inline Markdown links, without any `#fragment`.
fn link_targets(document: &str) -> impl Iterator<Item = &str> {
    document
        .split("](")
        .skip(1)
        .filter_map(|tail| tail.split_once(')'))
        .map(|(target, _)| target.split('#').next().unwrap_or_default())
        .filter(|target| !target.is_empty() && !target.starts_with("https://"))
}

#[test]
fn readme_and_guide_links_resolve_and_index_lists_every_page() -> std::io::Result<()> {
    // Given README.md and docs/guide/, when each link is followed, then it names a file,
    // and the index links every guide page and every guide page the README names.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let guide = root.join("docs/guide");
    let index = std::fs::read_to_string(guide.join("index.md"))?;
    let mut documents = vec![root.join("README.md")];
    for entry in std::fs::read_dir(&guide)? {
        documents.push(entry?.path());
    }
    for path in documents {
        let text = std::fs::read_to_string(&path)?;
        let folder = path.parent().unwrap_or(root);
        for target in link_targets(&text) {
            assert!(
                folder.join(target).is_file(),
                "broken link {target} in {}",
                path.display()
            );
        }
        let name = path.file_name().and_then(|name| name.to_str());
        let name = name.unwrap_or_default();
        if path.starts_with(&guide) && name != "index.md" {
            assert!(
                link_targets(&index).any(|target| target == name),
                "index lacks {name}"
            );
        }
    }
    assert!(index.contains("## Which function do I need?"));
    assert!(index.contains("## Pages still to write"));
    Ok(())
}
