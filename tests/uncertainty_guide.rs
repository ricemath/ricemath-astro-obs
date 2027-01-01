//! The examples of docs/guide/numbers-with-an-uncertainty.md run here and print what the page shows.

use ricemath_astro_obs::uncertain::UncertainError;

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
const THIS_FILE: &str = include_str!("uncertainty_guide.rs");

fn normalized(text: &str) -> String {
    text.lines().map(str::trim).collect::<Vec<_>>().join("\n")
}

/// The fenced blocks of one kind on the page, in order.
fn blocks(kind: &str) -> Vec<&'static str> {
    let fence = format!("```{kind}\n");
    PAGE.split(fence.as_str())
        .skip(1)
        .filter_map(|tail| tail.split_once("```").map(|(body, _)| body))
        .collect()
}

#[test]
fn every_rust_block_on_the_page_is_mirrored_below() {
    // Given the Rust blocks of the page, when compared with the mirrors in this file, then each is there.
    let mirrors = normalized(THIS_FILE);
    let found = blocks("rust");
    assert_eq!(found.len(), 4);
    for body in found {
        let inner = normalized(body.replace("?;", ".unwrap();").as_str());
        let first = inner.lines().next().unwrap_or_default();
        assert!(mirrors.contains(first), "block not mirrored: {first}");
    }
}

fn plain() -> Result<String, UncertainError> {
    // MIRROR-1
    use ricemath_astro_obs::airmass::airmass_spherical;
    let airmass = airmass_spherical(1.2_f64, 758.0)?;
    Ok(format!("airmass = {airmass:.4}"))
}

fn uncertain() -> Result<String, UncertainError> {
    // MIRROR-2
    use ricemath_astro_obs::airmass::airmass_spherical_u;
    use ricemath_astro_obs::uncertain::Measured;
    let zenith = Measured::new(1.2_f64, 0.01)?;
    let radius_ratio = Measured::exact(758.0_f64);
    let airmass = airmass_spherical_u(zenith, radius_ratio)?;
    Ok(format!(
        "airmass = {:.4} +/- {:.4}",
        airmass.value, airmass.std_dev
    ))
}

fn warned() -> Result<String, UncertainError> {
    // MIRROR-3
    use ricemath_astro_obs::airmass::airmass_spherical_u;
    use ricemath_astro_obs::uncertain::Measured;
    let zenith = Measured::new(1.565_f64, 0.01)?;
    let radius_ratio = Measured::exact(758.0_f64);
    let airmass = airmass_spherical_u(zenith, radius_ratio)?;
    let warning = airmass.warning.map(|w| w.to_string()).unwrap_or_default();
    Ok(format!(
        "airmass = {:.4} +/- {:.4} (warning: {warning})",
        airmass.value, airmass.std_dev
    ))
}

fn ratio() -> Result<String, UncertainError> {
    // MIRROR-4
    use ricemath_astro_obs::magnitude::magnitude_from_flux_ratio_u;
    use ricemath_astro_obs::uncertain::Measured;
    let ratio = Measured::new(4.0_f64, 0.4)?;
    let magnitude = magnitude_from_flux_ratio_u(ratio)?;
    Ok(format!(
        "magnitude = {:.4} +/- {:.4}",
        magnitude.value, magnitude.std_dev
    ))
}

#[test]
fn outputs_equal_the_text_blocks_of_the_page() -> Result<(), UncertainError> {
    // Given each example on the page, when it runs, then its output equals the output on the page.
    let texts = blocks("text");
    assert_eq!(texts.len(), 4);
    let plain_out = plain()?;
    assert_eq!(plain_out, "airmass = 2.7478");
    assert_eq!(texts.first().map(|t| t.trim()), Some(uncertain()?.as_str()));
    assert_eq!(texts.get(1).map(|t| t.trim()), Some(warned()?.as_str()));
    assert_eq!(
        texts.get(2).map(|t| t.trim()),
        Some(UncertainError::BadStdDev { input: "" }.to_string().as_str())
    );
    assert_eq!(texts.get(3).map(|t| t.trim()), Some(ratio()?.as_str()));
    Ok(())
}

#[test]
fn plain_value_and_uncertain_value_have_the_same_bits() -> Result<(), UncertainError> {
    // Given the plain and the uncertain call, then the values have the same bits.
    use ricemath_astro_obs::airmass::{airmass_spherical, airmass_spherical_u};
    use ricemath_astro_obs::uncertain::Measured;
    let p = airmass_spherical(1.2_f64, 758.0)?;
    let u = airmass_spherical_u(Measured::new(1.2, 0.01)?, Measured::exact(758.0))?;
    assert_eq!(p.to_bits(), u.value.to_bits());
    Ok(())
}

#[test]
fn page_has_plain_before_uncertain_and_the_second_section() {
    // Given the page, then the second section is the one that says nothing changes.
    let heads: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(
        heads.get(1),
        Some(&"## Without uncertainty nothing changes")
    );
    assert!(PAGE.contains("<!-- user-page -->"));
}

#[test]
fn readme_shows_the_plain_call_before_a_later_uncertainty_section() {
    // Given README.md, when a reader looks for the plain call, then it comes first.
    let readme = include_str!("../README.md");
    let plain_at = readme.find("## Quick start").unwrap_or(usize::MAX);
    let later = readme.find("## Numbers with an uncertainty").unwrap_or(0);
    assert!(plain_at < later);
    assert_eq!(readme.matches("## Numbers with an uncertainty").count(), 1);
    let section = readme[later..].split("\n## ").next().unwrap_or_default();
    assert!(section.contains("nothing changes"));
    assert!((5..=12).contains(&section.lines().filter(|l| !l.is_empty()).count()));
}
