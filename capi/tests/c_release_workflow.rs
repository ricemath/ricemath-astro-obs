//! Checks the C release workflow file and the matching documentation.

#[cfg(test)]
mod tests {
    use std::fs;

    const TARGETS: [&str; 5] = [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ];

    fn read(path: &str) -> String {
        fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    /// Returns a list of problems found in the workflow text.
    fn check_workflow(text: &str) -> Vec<String> {
        let mut bad = Vec::new();
        for want in ["'v*'", "'c-v*'", "workflow_dispatch:", "SHA256SUMS.txt"] {
            if !text.contains(want) {
                bad.push(format!("missing {want}"));
            }
        }
        for t in TARGETS {
            if !text.contains(t) {
                bad.push(format!("missing target {t}"));
            }
        }
        for line in text.lines().filter(|l| {
            l.trim_start().starts_with("- uses:") || l.trim_start().starts_with("uses:")
        }) {
            let spec = line.split("uses:").nth(1).unwrap_or("").trim();
            let sha = spec.split('@').nth(1).unwrap_or("");
            let sha = sha.split_whitespace().next().unwrap_or("");
            if sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
                bad.push(format!("unpinned action: {line}"));
            }
        }
        let release = text.split("\n  release:").nth(1).unwrap_or("");
        let gate = "if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
        if !release.contains(gate) {
            bad.push("release job not gated on push tags".into());
        }
        bad
    }

    #[test]
    fn workflow_passes() {
        let bad = check_workflow(&read(".github/workflows/c-release.yml"));
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn workflow_fails_when_release_gate_is_loosened() {
        let text =
            read(".github/workflows/c-release.yml").replace("github.event_name == 'push' && ", "");
        assert_ne!(check_workflow(&text), Vec::<String>::new());
    }

    #[test]
    fn workflow_fails_when_pin_removed() {
        let text = read(".github/workflows/c-release.yml").replacen(
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            "actions/checkout@v7",
            1,
        );
        assert_ne!(check_workflow(&text), Vec::<String>::new());
    }

    #[test]
    fn docs_describe_prebuilt_archives() {
        let doc = read("docs/c-api.md");
        for want in [
            "## Prebuilt archives",
            "https://github.com/ricemath/ricemath-astro-obs/releases",
            "ricemath-astro-obs-capi-<version>-<target>",
            "sha256sum -c SHA256SUMS.txt",
        ] {
            assert!(doc.contains(want), "missing {want}");
        }
    }
}
