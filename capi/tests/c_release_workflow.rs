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
        if text.matches("            level: ").count() != 10 {
            bad.push("matrix must have 10 entries with a level".into());
        }
        for want in [
            "aarch64-pc-windows-msvc",
            "windows-11-arm",
            "level: x86-64-v3",
            "level: x86-64-v4",
            "-C target-cpu=$LEVEL -C target-feature=-fma",
            "-arch=$arch -host_arch=$arch",
            "-eq 10",
            "built and not run",
        ] {
            if !text.contains(want) {
                bad.push(format!("missing {want}"));
            }
        }
        if text.contains("target-cpu=native") || text.contains("-eq 5") {
            bad.push("native or old count".into());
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
    fn workflow_fails_when_fma_flag_removed() {
        let text = read(".github/workflows/c-release.yml").replace("-C target-feature=-fma", "");
        assert_ne!(check_workflow(&text), Vec::<String>::new());
    }

    /// Returns the public headers of `headers` that the workflow does not copy and check.
    /// The staging step copies `capi/include/*.h` and the listing step checks each of them.
    fn headers_left_out(text: &str, headers: &[String]) -> Vec<String> {
        let copies_all = text.contains("cp capi/include/*.h \"$package/include/\"");
        let checks_all = text.contains("for header in capi/include/*.h");
        if copies_all && checks_all {
            return Vec::new();
        }
        headers.to_vec()
    }

    /// The header names in `capi/include/`, sorted.
    fn public_headers() -> Vec<String> {
        let mut names: Vec<String> =
            fs::read_dir(format!("{}/../capi/include", env!("CARGO_MANIFEST_DIR")))
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .filter(|n| {
                    std::path::Path::new(n)
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("h"))
                })
                .collect();
        names.sort();
        names
    }

    #[test]
    fn workflow_archives_every_public_header() {
        let headers = public_headers();
        assert!(headers.len() >= 3, "too few headers: {headers:?}");
        let left_out = headers_left_out(&read(".github/workflows/c-release.yml"), &headers);
        assert!(left_out.is_empty(), "left out of the archive: {left_out:?}");
    }

    #[test]
    fn workflow_check_fails_when_a_header_is_left_out() {
        let headers = public_headers();
        let text = read(".github/workflows/c-release.yml");
        let no_glob = text.replace(
            "cp capi/include/*.h \"$package/include/\"",
            "cp capi/include/ricemath_astroobs.h \"$package/include/\"",
        );
        assert_ne!(headers_left_out(&no_glob, &headers), Vec::<String>::new());
        let no_check = text.replace(
            "for header in capi/include/*.h",
            "for header in capi/include/ricemath_astroobs.h",
        );
        assert_ne!(headers_left_out(&no_check, &headers), Vec::<String>::new());
    }

    #[test]
    fn docs_list_normal_archive_first() {
        let doc = read("docs/c-api.md");
        let normal = doc.find("normal (first, recommended)").unwrap();
        assert!(normal < doc.find("-x86-64-v3`").unwrap());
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
            "/lib64/ld-linux-x86-64.so.2 --help",
            "x86-64-v3",
        ] {
            assert!(doc.contains(want), "missing {want}");
        }
    }
}
