//! README examples and checks for the documented public function index.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_astro_obs::Error> {
    use ricemath_astro_obs::{airmass_plane_parallel, airmass_spherical, observed_magnitude};
    let zenith = 1.2_f64; // radians
    let radius_ratio = 6371.0 / 8.4; // planet radius / atmosphere height
    let flat = airmass_plane_parallel(zenith)?;
    let spherical = airmass_spherical(zenith, radius_ratio)?;
    let outside = 12.0; // magnitude above the atmosphere
    let coefficient = 0.2; // magnitudes per unit airmass
    let observed = observed_magnitude(outside, coefficient, spherical)?;
    assert!(spherical < flat && observed > outside);
    Ok::<(), ricemath_astro_obs::Error>(())
}

#[test]
fn readme_indexes_every_root_function_with_units() {
    // Given the root re-exports, when reading the index, then each function has a row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    assert!(readme.contains("| Function | Returns (units) | Main inputs (units) | Note |"));
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let (_, names) = declaration.rsplit_once("::").unwrap_or_default();
        for name in names.trim_matches(['{', '}', ' ', '\n']).split(',') {
            let name = name.trim();
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
}

fn quoted_values<'a>(document: &'a str, key: &str) -> Vec<&'a str> {
    let prefix = format!("{key} = ");
    let position = document.find(&prefix);
    assert!(position.is_some(), "missing metadata key {key}");
    let start = position.unwrap_or_default() + prefix.len();
    let tail = document.get(start..).unwrap_or_default();
    let end = if tail.starts_with('[') {
        tail.find(']').unwrap_or_default()
    } else {
        tail.find('\n').unwrap_or(tail.len())
    };
    tail.get(..end)
        .unwrap_or_default()
        .split('"')
        .skip(1)
        .step_by(2)
        .collect()
}

#[test]
fn metadata_has_bounded_search_fields() {
    // Given package and repository metadata, then discovery fields obey their limits.
    let package = include_str!("../Cargo.toml");
    let repository = include_str!("../docs/metadata.toml");
    let package_description = quoted_values(package, "description");
    assert_eq!(package_description.len(), 1);
    assert!(package_description.iter().all(|text| text.len() <= 200));
    let keywords = quoted_values(package, "keywords");
    assert!(!keywords.is_empty() && keywords.len() <= 5);
    let categories = quoted_values(package, "categories");
    assert!(categories.contains(&"science"));
    assert!(categories.iter().all(|category| {
        [
            "science",
            "mathematics",
            "no-std",
            "embedded",
            "simulation",
            "algorithms",
        ]
        .contains(category)
    }));
    let description = quoted_values(repository, "description");
    assert_eq!(description.len(), 1);
    assert!(description.iter().all(|text| text.len() <= 350));
    let topics = quoted_values(repository, "topics");
    assert!(!topics.is_empty() && topics.len() <= 20);
    assert!(keywords.iter().chain(&topics).all(|word| {
        !word.is_empty()
            && word
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    }));
    let phrases = quoted_values(repository, "search_phrases");
    assert!((10..=20).contains(&phrases.len()));
}

#[test]
fn guide_pages_have_sections_and_mirrored_rust_blocks() {
    // Given the first four guide targets, when read, then sections and runnable mirrors exist.
    let examples = include_str!("doc_examples.rs");
    let normalized_examples = examples
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n");
    for page in [
        "airmass-from-zenith-distance",
        "refraction-from-refractive-index",
        "extinction-and-langley-fit",
        "magnitudes-flux-ratios-and-distances",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let document = std::fs::read_to_string(path).expect("guide page must exist");
        assert!(document.lines().count() <= 70, "{page} exceeds 70 lines");
        for section in ["## Inputs", "## Errors", "## Accuracy", "## Pitfalls", "## Related"] {
            assert!(document.contains(section), "{page} lacks {section}");
        }
        let mut blocks = 0;
        for tail in document.split("```rust\n").skip(1) {
            let (body, _) = tail.split_once("```").expect("closed Rust fence");
            let normalized_body = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
            assert!(normalized_examples.contains(&normalized_body), "unmirrored block in {page}");
            blocks += 1;
        }
        assert!(blocks > 0, "{page} needs an example");
    }
}
