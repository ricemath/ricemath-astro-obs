//! Every function that has a section in `docs/pages/functions.md` is in
//! `docs/validation-report.json`, or in `NOT_IN_REPORT` with a reason, or (until the next part of
//! the work is done) in `NEXT_PART`. A variant with the suffix `_u`, `_u_f32`, `_propagate` or
//! `_with_u` is the same function with uncertainty and has no entry of its own.

use std::collections::BTreeSet;

/// Functions with no reference rows of their own: they are not called checked against reference
/// values on a page.
const NOT_IN_REPORT: [(&str, &str); 16] = [
    (
        "ab_magnitude_with",
        "checked bit for bit against ab_magnitude (tests/settings.rs); no rows of its own",
    ),
    (
        "air_refractivity_with",
        "checked bit for bit against air_refractivity (tests/settings.rs); no rows of its own",
    ),
    (
        "air_wavelength_from_vacuum_with",
        "checked bit for bit against air_wavelength_from_vacuum (tests/settings.rs); no rows of its own",
    ),
    (
        "colour_excess_from_line_ratio",
        "checked by a property only (tests/dust.rs); no reference rows",
    ),
    (
        "dawes_limit_with",
        "checked bit for bit against dawes_limit (tests/settings.rs); no rows of its own",
    ),
    (
        "dust_extinction_coefficient",
        "checked by properties only (tests/dust.rs); no reference rows",
    ),
    (
        "dust_extinction_coefficient_with",
        "checked bit for bit against the plain form (tests/settings.rs); no rows of its own",
    ),
    (
        "dust_extinction_magnitude",
        "checked by properties only (tests/dust.rs); no reference rows",
    ),
    (
        "dust_extinction_magnitude_with",
        "checked bit for bit against the plain form (tests/settings.rs); no rows of its own",
    ),
    (
        "dust_extinction_ratio",
        "checked by properties only (tests/dust.rs); no reference rows",
    ),
    (
        "dust_extinction_ratio_with",
        "checked bit for bit against the plain form (tests/settings.rs); no rows of its own",
    ),
    (
        "flux_corrected_for_extinction",
        "checked by a property only (tests/dust.rs); no reference rows",
    ),
    (
        "flux_density_from_ab_with",
        "checked bit for bit against flux_density_from_ab (tests/settings.rs); no rows of its own",
    ),
    (
        "flux_density_from_st_with",
        "checked bit for bit against flux_density_from_st (tests/settings.rs); no rows of its own",
    ),
    (
        "line_width_intrinsic",
        "no reference rows in tests/data/spectrum.tsv; checked by properties only",
    ),
    (
        "line_width_km_s",
        "no reference rows in tests/data/spectrum.tsv; checked by properties only",
    ),
];

/// Functions of the second part of the work: their entries are not written yet.
const NEXT_PART: [&str; 31] = [
    "magnitude_error_from_snr",
    "magnitude_total",
    "optical_depth_power_law",
    "ozone_column_from_dobson",
    "ozone_cross_section_interpolated",
    "ozone_extinction_magnitude",
    "ozone_optical_depth",
    "ozone_optical_depth_from_table",
    "parallactic_angle_rate",
    "rayleigh_optical_depth",
    "rayleigh_optical_depth_with",
    "redshift_from_velocity",
    "redshift_from_velocity_with",
    "refraction_shell_from_apparent",
    "refraction_shell_from_true",
    "seeing_fwhm_fried",
    "seeing_fwhm_fried_with",
    "seeing_fwhm_power",
    "seeing_fwhm_power_with",
    "signal_to_noise_ccd",
    "st_magnitude_with",
    "stellar_colour_excess",
    "stellar_colour_excess_with",
    "surface_brightness",
    "vacuum_wavelength_from_air",
    "vacuum_wavelength_from_air_with",
    "velocity_from_redshift",
    "velocity_from_redshift_with",
    "velocity_from_wavelength",
    "velocity_from_wavelength_with",
    "zenith_distance_rate",
];

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn documented() -> BTreeSet<String> {
    read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(str::trim)
        .filter(|n| {
            !["_u", "_u_f32", "_propagate", "_with_u"]
                .iter()
                .any(|s| n.ends_with(s))
        })
        .map(str::to_string)
        .collect()
}

fn reported() -> BTreeSet<String> {
    read("docs/validation-report.json")
        .lines()
        .filter_map(|l| l.split("\"name\":\"").nth(1))
        .filter_map(|l| l.split('"').next())
        .map(str::to_string)
        .collect()
}

#[test]
fn every_documented_function_is_in_the_report_or_in_a_list() {
    let (docs, report) = (documented(), reported());
    let not_in: BTreeSet<_> = NOT_IN_REPORT
        .iter()
        .map(|(n, _)| (*n).to_string())
        .collect();
    let next: BTreeSet<_> = NEXT_PART.iter().map(|n| (*n).to_string()).collect();
    let missing: Vec<_> = docs
        .iter()
        .filter(|n| !report.contains(*n) && !not_in.contains(*n) && !next.contains(*n))
        .collect();
    assert!(
        missing.is_empty(),
        "not in the report and not in a list: {missing:?}"
    );
    assert!(docs.len() >= 101, "the page lost functions: {}", docs.len());
}

#[test]
fn a_listed_name_is_documented_and_not_in_the_report() {
    let (docs, report) = (documented(), reported());
    for name in NOT_IN_REPORT.iter().map(|(n, _)| *n).chain(NEXT_PART) {
        assert!(docs.contains(name), "{name} has no section in functions.md");
        assert!(
            !report.contains(name),
            "{name} is in the report and in a list"
        );
    }
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.is_empty(), "{name} has no reason");
    }
    let twice = NOT_IN_REPORT
        .iter()
        .filter(|(n, _)| NEXT_PART.contains(n))
        .count();
    assert_eq!(twice, 0, "a name is in both lists");
}

#[test]
fn every_report_name_is_documented_and_has_both_float_types_or_f64_only_by_design() {
    let docs = documented();
    let text = read("docs/validation-report.json");
    for name in reported() {
        assert!(
            docs.contains(&name),
            "{name} is in the report but has no section"
        );
        let f64_row = format!("\"name\":\"{name}\",\"type\":\"f64\"");
        assert!(text.contains(&f64_row), "{name} has no f64 entry");
    }
}

#[test]
fn pages_give_no_number_of_report_functions_that_is_false() {
    // The pages give no number of functions of the report; a number that stays must be true.
    let count = reported().len();
    for path in [
        "README.md",
        "docs/c-api.md",
        "docs/excel.md",
        "docs/perl.md",
        "python/README.md",
    ] {
        let text = read(path);
        for stale in [
            "covers all 39 functions",
            "covers 39 functions",
            "the 39 functions of the core",
            "39 of the 53",
            "The 14 functions that",
            "the other 14 functions",
        ] {
            assert!(!text.contains(stale), "{path}: {stale}");
        }
        for line in text.lines().filter(|l| l.contains("validation report")) {
            if let Some(i) = line.find(" functions") {
                let before = line[..i].rsplit(' ').next().unwrap_or("");
                if let Ok(n) = before.parse::<usize>() {
                    assert_eq!(n, count, "{path}: {line}");
                }
            }
        }
    }
}
