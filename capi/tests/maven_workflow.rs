//! Checks the Maven workflow file: publish only on a `v*` tag, pinned actions, no foreign workflow.

#[cfg(test)]
mod tests {
    use std::fs;

    fn read(path: &str) -> String {
        fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    /// Returns a list of problems found in the workflow text.
    fn check_workflow(text: &str) -> Vec<String> {
        let mut bad = Vec::new();
        for want in [
            "tags: ['v*']",
            "workflow_dispatch:",
            "environment: maven-central",
        ] {
            if !text.contains(want) {
                bad.push(format!("missing {want}"));
            }
        }
        for target in [
            "x86_64-unknown-linux-gnu",
            "aarch64-unknown-linux-gnu",
            "x86_64-apple-darwin",
            "aarch64-apple-darwin",
            "x86_64-pc-windows-msvc",
        ] {
            if !text.contains(target) {
                bad.push(format!("missing target {target}"));
            }
        }
        let publish = text.split("\n  publish:").nth(1).unwrap_or("");
        if !publish
            .contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
        {
            bad.push("publish job not gated on a v tag".into());
        }
        for line in text
            .lines()
            .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
        {
            let spec = line.split("uses:").nth(1).unwrap_or("").trim();
            let sha = spec.split('@').nth(1).unwrap_or("");
            let sha = sha.split_whitespace().next().unwrap_or("");
            if sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
                bad.push(format!("unpinned action: {line}"));
            }
            if spec.starts_with("ricemath/") || spec.contains(".github/workflows") {
                bad.push(format!("workflow of another repository: {line}"));
            }
        }
        bad
    }

    #[test]
    fn workflow_passes() {
        let bad = check_workflow(&read(".github/workflows/maven.yml"));
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn workflow_fails_when_publish_gate_is_loosened() {
        let text = read(".github/workflows/maven.yml").replace(
            "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')",
            "true",
        );
        assert_ne!(check_workflow(&text), Vec::<String>::new());
    }

    #[test]
    fn workflow_fails_when_pin_removed() {
        let text = read(".github/workflows/maven.yml").replacen(
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            "actions/checkout@v7",
            1,
        );
        assert_ne!(check_workflow(&text), Vec::<String>::new());
    }

    #[test]
    fn workflow_fails_with_foreign_workflow() {
        let text = format!(
            "{}\n      - uses: ricemath/other/.github/workflows/x.yml@{}\n",
            read(".github/workflows/maven.yml"),
            "0".repeat(40)
        );
        assert_ne!(check_workflow(&text), Vec::<String>::new());
    }
}
