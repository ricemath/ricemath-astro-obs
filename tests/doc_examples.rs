//! README examples and checks for the documented public function index.

#[test]
fn readme_indexes_every_root_function_with_units() {
    // Given the root re-exports, when reading the index, then each function has a list item
    // with its return value and its inputs.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    let index = readme.split("\n### Index\n").nth(1).unwrap_or_default();
    let index = index.split("\n### ").next().unwrap_or_default();
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let (_, names) = declaration.rsplit_once("::").unwrap_or_default();
        for name in names.trim_matches(['{', '}', ' ', '\n']).split(',') {
            let name = name.trim();
            if name.starts_with(char::is_lowercase) {
                let start = format!("- [`{name}`](#{name}): returns ");
                let item = index.lines().find(|line| line.starts_with(&start));
                assert!(
                    item.is_some_and(|line| line.contains("; inputs ")),
                    "missing {name}"
                );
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
    // Given every task guide page, when read, then sections and runnable mirrors exist.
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
        "ab-st-magnitudes-and-flux-density",
        "ccd-signal-to-noise-and-exposure-time",
        "plate-scale-and-diffraction-limit",
        "zenith-distance-and-parallactic-angle",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let document = std::fs::read_to_string(path).expect("guide page must exist");
        assert!(document.lines().count() <= 70, "{page} exceeds 70 lines");
        for section in [
            "## Inputs",
            "## Errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(document.contains(section), "{page} lacks {section}");
        }
        let mut blocks = 0;
        for tail in document.split("```rust\n").skip(1) {
            let (body, _) = tail.split_once("```").expect("closed Rust fence");
            let normalized_body = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
            assert!(
                normalized_examples.contains(&normalized_body),
                "unmirrored block in {page}"
            );
            blocks += 1;
        }
        assert!(blocks > 0, "{page} needs an example");
    }
}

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

#[test]
fn ab_st_magnitudes_and_flux_density_block_1() -> Result<(), ricemath_astro_obs::Error> {
    use ricemath_astro_obs::{ab_magnitude, flux_density_from_ab, flux_density_from_st};
    use ricemath_astro_obs::{flux_lambda_from_nu, flux_nu_from_lambda, st_magnitude};
    let ab = 20.0_f64; // AB magnitude
    let wavelength = 5500.0; // angstrom
    let f_nu = flux_density_from_ab(ab)?; // Jy
    let f_lambda = flux_lambda_from_nu(f_nu, wavelength)?; // erg s^-1 cm^-2 A^-1
    let st = st_magnitude(f_lambda)?;
    let recovered_lambda = flux_density_from_st(st)?;
    let recovered_nu = flux_nu_from_lambda(recovered_lambda, wavelength)?;
    let recovered_ab = ab_magnitude(recovered_nu)?;
    assert!((recovered_ab - ab).abs() < 1e-10);
    Ok::<(), ricemath_astro_obs::Error>(())
}

#[test]
fn ccd_signal_to_noise_and_exposure_time_block_1() -> Result<(), ricemath_astro_obs::Error> {
    use ricemath_astro_obs::{exposure_time, limiting_source_rate, signal_to_noise};
    let source = 100.0_f64; // electrons per second, whole source
    let sky = 20.0; // electrons per pixel per second
    let dark = 0.01; // electrons per pixel per second
    let read = 5.0; // electrons rms per pixel
    let pixels = 25.0; // pixels in the aperture
    let exposure = 60.0; // seconds
    let snr = signal_to_noise(source, sky, dark, read, pixels, exposure)?;
    let time = exposure_time(snr, source, sky, dark, read, pixels)?;
    let faintest = limiting_source_rate(snr, exposure, sky, dark, read, pixels)?;
    assert!((time - exposure).abs() < 1e-9 && (faintest - source).abs() < 1e-9);
    Ok::<(), ricemath_astro_obs::Error>(())
}

#[test]
fn plate_scale_and_diffraction_limit_block_1() -> Result<(), ricemath_astro_obs::Error> {
    use ricemath_astro_obs::{angular_size, diffraction_limit, focal_plane_angle};
    use ricemath_astro_obs::{focal_plane_offset, plate_scale, size_from_angle};
    let focal_length = 8.0_f64; // metres
    let pixel = 15e-6; // metres
    let scale = plate_scale(focal_length)?; // radians per metre
    let pixel_angle = angular_size(pixel, focal_length)?; // radians
    let recovered_size = size_from_angle(pixel_angle, focal_length)?;
    let field = focal_plane_angle(0.02, focal_length)?; // offset in metres
    let offset = focal_plane_offset(field, focal_length)?;
    let limit = diffraction_limit(550e-9, 1.0)?; // wavelength and aperture in metres
    assert!((recovered_size - pixel).abs() < 1e-18 && (offset - 0.02).abs() < 1e-15);
    assert!(limit > 0.0 && scale > 0.0);
    Ok::<(), ricemath_astro_obs::Error>(())
}

#[test]
fn zenith_distance_and_parallactic_angle_block_1() -> Result<(), ricemath_astro_obs::Error> {
    use ricemath_astro_obs::{hour_angle_at_zenith_distance, parallactic_angle, zenith_distance};
    let hour_angle = 0.5_f64; // radians, positive to the west
    let declination = 0.3; // radians, positive north
    let latitude = 0.7; // radians, positive north
    let zenith = zenith_distance(hour_angle, declination, latitude)?;
    let angle = parallactic_angle(hour_angle, declination, latitude)?;
    let crossing = hour_angle_at_zenith_distance(zenith, declination, latitude)?;
    assert!((crossing - hour_angle).abs() < 1e-12 && angle > 0.0);
    Ok::<(), ricemath_astro_obs::Error>(())
}

#[test]
fn airmass_from_zenith_distance_block_1() -> Result<(), ricemath_astro_obs::Error> {
    use ricemath_astro_obs::{airmass_exponential, airmass_plane_parallel, airmass_spherical};
    let zenith = 1.2_f64; // radians from the zenith, not altitude
    let radius_ratio = 6371.0 / 8.4; // lengths in the same unit; height or scale height
    let flat = airmass_plane_parallel(zenith)?;
    let shell = airmass_spherical(zenith, radius_ratio)?;
    let exponential = airmass_exponential(zenith, radius_ratio)?;
    println!("airmass: plane={flat}, shell={shell}, exponential={exponential}");
    assert!(shell < flat && exponential < flat);
    Ok::<(), ricemath_astro_obs::Error>(())
}

#[test]
fn refraction_from_refractive_index_block_1() -> Result<(), ricemath_astro_obs::Error> {
    use ricemath_astro_obs::{
        differential_refraction, refraction_from_apparent, refraction_from_true,
    };
    let apparent = 1.0_f64; // radians
    let index = 1.000_293; // dimensionless refractive index at the observer
    let correction = refraction_from_apparent(apparent, index)?;
    let true_zenith = apparent + correction; // radians
    let reverse = refraction_from_true(true_zenith, index)?;
    let differential = differential_refraction(true_zenith, index, 1.000_293_1)?;
    println!(
        "true zenith={true_zenith} rad, correction={correction} rad, differential={differential} rad"
    );
    assert!(correction > 0.0 && differential > 0.0);
    assert!((reverse - correction).abs() < 1e-14);
    Ok::<(), ricemath_astro_obs::Error>(())
}

#[test]
fn extinction_and_langley_fit_block_1() -> Result<(), ricemath_astro_obs::Error> {
    use ricemath_astro_obs::{extra_atmospheric_magnitude, langley_fit, observed_magnitude};
    use ricemath_astro_obs::{optical_depth_from_extinction, transmission};
    let airmass = [1.0_f64, 2.0]; // dimensionless
    let magnitudes = [12.5, 13.0]; // observed mag
    let line = langley_fit(&airmass, &magnitudes)?;
    let observed = observed_magnitude(line.intercept, line.slope, airmass[0])?;
    let outside = extra_atmospheric_magnitude(observed, line.slope, airmass[0])?;
    let tau = optical_depth_from_extinction(line.slope)?; // per unit airmass
    let fraction = transmission(tau, airmass[0])?;
    println!(
        "extinction={} mag/airmass, outside={outside} mag, transmission={fraction}",
        line.slope
    );
    assert!((outside - line.intercept).abs() < 1e-14 && fraction > 0.0 && fraction < 1.0);
    Ok::<(), ricemath_astro_obs::Error>(())
}

#[test]
fn magnitudes_flux_ratios_and_distances_block_1() -> Result<(), ricemath_astro_obs::Error> {
    use ricemath_astro_obs::{absolute_magnitude, distance_modulus, flux_ratio_from_magnitude};
    use ricemath_astro_obs::{magnitude_from_flux_ratio, magnitude_sum};
    let ratio = 100.0_f64; // flux of source 1 / flux of source 2, in matching units
    let difference = magnitude_from_flux_ratio(ratio)?; // m1 - m2, mag
    let recovered = flux_ratio_from_magnitude(difference)?;
    let distance_pc = 100.0; // parsecs
    let modulus = distance_modulus(distance_pc)?;
    let absolute = absolute_magnitude(12.0, distance_pc)?; // apparent input in mag
    let combined = magnitude_sum(12.0_f64, 13.0)?; // two source magnitudes
    println!(
        "difference={difference} mag, ratio={recovered}, modulus={modulus} mag, absolute={absolute} mag, combined={combined} mag"
    );
    assert!((recovered - ratio).abs() < 1e-12 && combined < 12.0);
    Ok::<(), ricemath_astro_obs::Error>(())
}

#[test]
fn float_and_every_constant_have_doc_examples() {
    // Given src/float.rs, when scanning it, then Float and each listed constant has a doctest.
    let source = include_str!("../src/float.rs");
    let names = [
        "ZERO",
        "ONE",
        "TWO",
        "HALF",
        "PI",
        "FRAC_PI_2",
        "LN_10",
        "LOG10_E",
        "NAN",
        "EPSILON",
        "MAX",
        "MIN_POSITIVE",
        "MANTISSA_DIGITS",
    ];
    for name in names {
        let declaration = format!("    const {name}: ");
        let at = source.find(&declaration);
        assert!(at.is_some(), "missing {name}");
        let before = source.get(..at.unwrap_or_default()).unwrap_or_default();
        let doc_start = before.rfind("\n    ///\n    /// ```\n").unwrap_or(0);
        let block = before.get(doc_start..).unwrap_or_default();
        assert!(
            block.contains("use ricemath_astro_obs::Float;"),
            "no example for {name}"
        );
        assert!(
            block.matches("///\n").count() <= 3 || block.contains("assert"),
            "{name}"
        );
    }
    let head = source.split("pub trait Float").next().unwrap_or_default();
    assert!(head.contains("/// ```\n/// use ricemath_astro_obs::Float;"));
}

#[test]
fn airmass_horizon_example_checks_kind_and_name() {
    let source = include_str!("../src/airmass.rs");
    assert!(source.contains("InvalidInput { name: \"zenith\""));
    assert!(source.contains("(x - 2.0).abs() < 1e-15"));
}

fn first_invalid<T>(result: Result<T, ricemath_astro_obs::Error>) -> &'static str {
    match result.err() {
        Some(ricemath_astro_obs::Error::InvalidInput { name, .. }) => name,
        _ => "",
    }
}

#[test]
fn undocumented_order_functions_check_in_argument_order() {
    // Given every input invalid, when a function of the R3-4 order gap runs, then the
    // first argument is named: the code order is the argument order of docs/sverif/report.md.
    use ricemath_astro_obs::{chapman, horizon, platescale, refraction};
    let n = f64::NAN;
    let cases = [
        (
            first_invalid(ricemath_astro_obs::airmass::airmass_spherical(n, n)),
            "zenith",
        ),
        (first_invalid(chapman::airmass_exponential(n, n)), "zenith"),
        (
            first_invalid(horizon::zenith_distance(n, n, n)),
            "hour_angle",
        ),
        (
            first_invalid(horizon::parallactic_angle(n, n, n)),
            "hour_angle",
        ),
        (
            first_invalid(horizon::hour_angle_at_zenith_distance(n, n, n)),
            "zenith",
        ),
        (
            first_invalid(refraction::refraction_from_apparent(n, n)),
            "apparent_zenith",
        ),
        (
            first_invalid(refraction::refraction_from_true(n, n)),
            "true_zenith",
        ),
        (
            first_invalid(refraction::differential_refraction(n, n, n)),
            "true_zenith",
        ),
        (
            first_invalid(refraction::refraction_tan_series(n, n, n)),
            "apparent_zenith",
        ),
        (first_invalid(platescale::angular_size(n, n)), "size"),
        (first_invalid(platescale::size_from_angle(n, n)), "angle"),
        (first_invalid(platescale::focal_plane_angle(n, n)), "offset"),
        (first_invalid(platescale::focal_plane_offset(n, n)), "angle"),
        (
            first_invalid(platescale::diffraction_limit(n, n)),
            "wavelength",
        ),
    ];
    for (got, want) in cases {
        assert_eq!(got, want);
    }
    // The second argument is named when only it is invalid.
    assert_eq!(
        first_invalid(chapman::airmass_exponential(0.5, n)),
        "radius_ratio"
    );
    assert_eq!(
        first_invalid(horizon::zenith_distance(0.0, 0.1, n)),
        "latitude"
    );
    assert_eq!(
        first_invalid(refraction::differential_refraction(0.5, 1.0, n)),
        "index_2"
    );
    assert_eq!(
        first_invalid(platescale::diffraction_limit(1.0, n)),
        "aperture"
    );
}

#[test]
fn every_spec_function_is_a_documented_public_item() {
    // Given the 14 specs, when their function lists are read, then each name is a public
    // function of src/ with an Errors section, and src/ has no public function outside the specs.
    let specs = [
        include_str!("../spec/airmass.yaml"),
        include_str!("../spec/airmass_formulas.yaml"),
        include_str!("../spec/ccdeq.yaml"),
        include_str!("../spec/chapman.yaml"),
        include_str!("../spec/extinction.yaml"),
        include_str!("../spec/fluxdensity.yaml"),
        include_str!("../spec/horizon.yaml"),
        include_str!("../spec/horizonrate.yaml"),
        include_str!("../spec/magnitude.yaml"),
        include_str!("../spec/magsum.yaml"),
        include_str!("../spec/ozone.yaml"),
        include_str!("../spec/platescale.yaml"),
        include_str!("../spec/refraction.yaml"),
        include_str!("../spec/shellrefraction.yaml"),
        include_str!("../spec/snr.yaml"),
        include_str!("../spec/wavelaw.yaml"),
    ];
    let sources = [
        include_str!("../src/airmass.rs"),
        include_str!("../src/chapman.rs"),
        include_str!("../src/extinction.rs"),
        include_str!("../src/fluxdensity.rs"),
        include_str!("../src/horizon.rs"),
        include_str!("../src/magnitude.rs"),
        include_str!("../src/ozone.rs"),
        include_str!("../src/platescale.rs"),
        include_str!("../src/refraction.rs"),
        include_str!("../src/snr.rs"),
    ]
    .concat();
    let mut names = Vec::new();
    for spec in specs {
        let line = spec
            .lines()
            .find(|l| l.starts_with("functions: ["))
            .unwrap_or_default();
        let list = line
            .trim_start_matches("functions: [")
            .trim_end_matches(']');
        // A `_with` function is in the spec too; it is not generic and is tested in tests/settings.rs.
        names.extend(
            list.split(',')
                .map(str::trim)
                .filter(|n| !n.ends_with("_with")),
        );
    }
    assert_eq!(names.len(), 64);
    for name in &names {
        let at = sources.find(&format!("pub fn {name}<"));
        assert!(at.is_some(), "spec function {name} is not public in src/");
        let before = sources.get(..at.unwrap_or_default()).unwrap_or_default();
        let doc = before.rsplit("\n}\n").next().unwrap_or_default();
        assert!(doc.contains("/// # Errors"), "{name} has no Errors section");
    }
    // The uncertain forms (`_u`, `_u_f32`, `_propagate`) are tested in tests/uncertain.rs; the `_with` forms in tests/settings.rs.
    let plain = sources
        .lines()
        .filter_map(|l| l.strip_prefix("pub fn "))
        .map(|l| l.split(['<', '(']).next().unwrap_or_default())
        .filter(|n| {
            !(n.ends_with("_u")
                || n.ends_with("_u_f32")
                || n.ends_with("_propagate")
                || n.ends_with("_with"))
        })
        .count();
    assert_eq!(plain, names.len());
}

// ---- README function examples: each call below is shown in README.md with its printed result.

/// A README example: the call text and the `Debug` text of its result.
macro_rules! ex {
    ($call:expr) => {
        (stringify!($call), format!("{:?}", $call))
    };
}

fn readme_function_examples() -> Vec<(&'static str, String)> {
    use ricemath_astro_obs::*;
    vec![
        ex!(airmass_plane_parallel(0.5_f64)),
        ex!(airmass_spherical(1.2_f64, 758.0)),
        ex!(airmass_exponential(1.2_f64, 758.0)),
        ex!(observed_magnitude(12.0_f64, 0.2, 1.5)),
        ex!(extra_atmospheric_magnitude(12.3_f64, 0.2, 1.5)),
        ex!(transmission(0.1_f64, 1.5)),
        ex!(extinction_from_optical_depth(0.1_f64)),
        ex!(optical_depth_from_extinction(0.108_f64)),
        ex!(langley_fit(
            &[1.0_f64, 1.5, 2.0, 2.5],
            &[12.2, 12.31, 12.39, 12.52]
        )),
        ex!(magnitude_from_flux_ratio(100.0_f64)),
        ex!(flux_ratio_from_magnitude(5.0_f64)),
        ex!(magnitude_sum(10.0_f64, 10.0)),
        ex!(distance_modulus(100.0_f64)),
        ex!(distance_from_modulus(5.0_f64)),
        ex!(absolute_magnitude(8.0_f64, 100.0)),
        ex!(magnitude_per_pixel(21.0_f64, 0.25)),
        ex!(count_rate(15.0_f64, 25.0)),
        ex!(ab_magnitude(3631.0_f64)),
        ex!(flux_density_from_ab(8.9_f64)),
        ex!(st_magnitude(3.63e-9_f64)),
        ex!(flux_density_from_st(21.1_f64)),
        ex!(flux_nu_from_lambda(1.0e-9_f64, 5000.0)),
        ex!(flux_lambda_from_nu(1.0_f64, 5000.0)),
        ex!(signal_to_noise(100.0_f64, 5.0, 0.1, 5.0, 25.0, 60.0)),
        ex!(exposure_time(10.0_f64, 100.0, 5.0, 0.1, 5.0, 25.0)),
        ex!(limiting_source_rate(10.0_f64, 60.0, 5.0, 0.1, 5.0, 25.0)),
        ex!(plate_scale(2000.0_f64)),
        ex!(angular_size(10.0_f64, 2000.0)),
        ex!(size_from_angle(0.005_f64, 2000.0)),
        ex!(focal_plane_angle(10.0_f64, 2000.0)),
        ex!(focal_plane_offset(0.005_f64, 2000.0)),
        ex!(diffraction_limit(550.0e-9_f64, 0.2)),
        ex!(zenith_distance(0.5_f64, 0.3, 0.7)),
        ex!(parallactic_angle(0.5_f64, 0.3, 0.7)),
        ex!(hour_angle_at_zenith_distance(0.8_f64, 0.3, 0.7)),
        ex!(refraction_from_apparent(1.0_f64, 1.0003)),
        ex!(refraction_from_true(1.0_f64, 1.0003)),
        ex!(differential_refraction(1.0_f64, 1.0003, 1.0004)),
        ex!(refraction_tan_series(1.0_f64, 2.9e-4, -3.0e-7)),
        ex!(dawes_limit(100.0_f64)),
        ex!(seeing_fwhm_fried(5.5e-7_f64, 0.1)),
        ex!(seeing_fwhm_power(1.0e-5_f64, 5.5e-7, 5.0e-7)),
    ]
}

fn quick_start_result() -> String {
    use ricemath_astro_obs::airmass_spherical;
    match airmass_spherical(1.2_f64, 758.0) {
        Ok(airmass) => format!("airmass = {airmass:.4}"),
        Err(error) => format!("error: {error}"),
    }
}

fn quick_start_error() -> String {
    use ricemath_astro_obs::airmass_plane_parallel;
    match airmass_plane_parallel(1.7_f64) {
        Ok(airmass) => format!("airmass = {airmass:.4}"),
        Err(error) => format!("error: {error}"),
    }
}

/// The text of the first fenced block with `fence` that follows `anchor` in `text`.
fn block_after<'a>(text: &'a str, anchor: &str, fence: &str) -> Option<&'a str> {
    let start = text.find(anchor)?;
    let rest = text.get(start..)?;
    let open = rest.find(&format!("```{fence}\n"))? + fence.len() + 4;
    let body = rest.get(open..)?;
    body.split("\n```").next()
}

#[test]
#[ignore = "prints the data that README.md shows; run by hand with --nocapture"]
fn print_readme_example_outputs() {
    for (call, output) in readme_function_examples() {
        println!("EXAMPLE\t{call}\t{output}");
    }
    println!("EXAMPLE\tquick_start_result\t{}", quick_start_result());
    println!("EXAMPLE\tquick_start_error\t{}", quick_start_error());
}

#[test]
fn readme_function_examples_run_and_give_the_printed_result() {
    // Given each README function example, when its call runs, then the printed result is
    // the output block that follows the example in the function section.
    let readme = include_str!("../README.md");
    let examples = readme_function_examples();
    assert_eq!(examples.len(), 42, "one example for each function");
    for (call, output) in examples {
        let name = call.split('(').next().unwrap_or_default();
        let section = readme
            .split(&format!("\n### `{name}`\n"))
            .nth(1)
            .unwrap_or_else(|| panic!("no section for {name}"));
        let section = section.split("\n### ").next().unwrap_or_default();
        let code = block_after(section, "**Example:**", "rust")
            .unwrap_or_else(|| panic!("no example for {name}"));
        // The README breaks long calls the rustfmt way, so compare without layout.
        let flat = |text: &str| {
            let joined: String = text.split_whitespace().collect();
            joined.replace(",)", ")")
        };
        assert!(
            flat(code).contains(&flat(&format!("let result = {call};"))),
            "example of {name} does not hold the tested call"
        );
        let shown = block_after(section, "**Example:**", "text")
            .unwrap_or_else(|| panic!("no output for {name}"));
        assert_eq!(shown, output, "printed result of {name}");
    }
}

#[test]
fn readme_quick_start_programs_run_and_give_the_printed_result() {
    // Given the two Quick start programs, when they run, then each prints its output block.
    let readme = include_str!("../README.md");
    let quick = readme
        .split("\n## Quick start\n")
        .nth(1)
        .unwrap_or_default();
    let quick = quick.split("\n## ").next().unwrap_or_default();
    let first = block_after(quick, "", "rust").expect("no first program");
    assert!(first.contains("airmass_spherical(1.2_f64, 758.0)"));
    let second_start = quick
        .find("airmass_plane_parallel")
        .expect("no error program");
    let tail = quick.get(second_start..).unwrap_or_default();
    assert!(tail.contains("airmass_plane_parallel(1.7_f64)"));
    let first_out = block_after(quick, "", "text").expect("no first output");
    assert_eq!(first_out, quick_start_result());
    let second_out = block_after(tail, "", "text").expect("no second output");
    assert_eq!(second_out, quick_start_error());
}
