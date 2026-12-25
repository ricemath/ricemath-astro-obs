//! Checks of the fixture files themselves: both value files hold every function of the plan (the seeing functions are in seeing*.tsv, see below), each
//! value row has a bound, and the hard cases of `PLAN.md` have rows.

use std::fs;

const PLAN: [&str; 39] = [
    "ab_magnitude",
    "absolute_magnitude",
    "airmass_exponential",
    "airmass_hardie",
    "airmass_kasten_young",
    "airmass_pickering",
    "airmass_plane_parallel",
    "airmass_rozenberg",
    "airmass_spherical",
    "airmass_young",
    "airmass_young_irvine",
    "angular_size",
    "count_rate",
    "differential_refraction",
    "diffraction_limit",
    "distance_from_modulus",
    "distance_modulus",
    "exposure_time",
    "extinction_from_optical_depth",
    "extra_atmospheric_magnitude",
    "flux_density_from_ab",
    "flux_density_from_st",
    "flux_lambda_from_nu",
    "flux_nu_from_lambda",
    "flux_ratio_from_magnitude",
    "focal_plane_angle",
    "focal_plane_offset",
    "hour_angle_at_zenith_distance",
    "langley_fit",
    "limiting_source_rate",
    "magnitude_from_flux_ratio",
    "magnitude_per_pixel",
    "magnitude_sum",
    "observed_magnitude",
    "optical_depth_from_extinction",
    "parallactic_angle",
    "plate_scale",
    "refraction_from_apparent",
    "refraction_from_true",
    "refraction_tan_series",
    "signal_to_noise",
    "size_from_angle",
    "st_magnitude",
    "transmission",
    "zenith_distance",
];

/// The data rows of a fixture file as fields (column line first).
fn rows(name: &str) -> Result<Vec<Vec<String>>, String> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    Ok(text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect())
}

const FILES: [&str; 2] = ["values.tsv", "values_f32.tsv"];

#[test]
fn both_files_hold_the_plan() {
    for name in FILES {
        let t = rows(name).unwrap();
        let mut names: Vec<&str> = t[1..].iter().map(|r| r[0].as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names, PLAN, "{name}");
    }
}

/// The seeing functions have their own fixture files (`seeing.tsv`, `seeing_f32.tsv`), so the
/// cross-language replays, which read only `values*.tsv`, do not need the seeing names.
#[test]
fn seeing_files_hold_the_seeing_functions() {
    for name in ["seeing.tsv", "seeing_f32.tsv"] {
        let t = rows(name).unwrap();
        let mut names: Vec<&str> = t[1..].iter().map(|r| r[0].as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(
            names,
            ["dawes_limit", "seeing_fwhm_fried", "seeing_fwhm_power"],
            "{name}"
        );
    }
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for name in FILES {
        let t = rows(name).unwrap();
        let col = |c: &str| t[0].iter().position(|x| x == c).unwrap();
        let (e, o, s, k) = (col("error"), col("o"), col("scale"), col("k"));
        for r in &t[1..] {
            if r[e] == "-" {
                let (ov, sv, kv): (f64, f64, f64) = (
                    r[o].parse().unwrap(),
                    r[s].parse().unwrap(),
                    r[k].parse().unwrap(),
                );
                assert!(
                    kv >= 32.0 && sv >= ov.abs() && sv.is_finite(),
                    "{name}: {r:?}"
                );
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{name}: {r:?}");
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{name}: {r:?}"
                );
            }
        }
    }
}

/// The hard cases of `PLAN.md` have value rows in the f64 file: the spherical airmass near the
/// zenith for the Earth, the exponential atmosphere at the horizon with a large radius ratio,
/// the refraction index of air, two close indices, the zenith distance near the zenith, the
/// sum of very bright magnitudes, a near-singular Langley fit and a read-noise-free exposure.
#[test]
fn the_hard_cases_have_rows() {
    let t = rows("values.tsv").unwrap();
    let col = |c: &str| t[0].iter().position(|x| x == c).unwrap();
    let (f, a1, a2, a3) = (col("function"), col("a1"), col("a2"), col("a3"));
    let er = col("error");
    let has = |function: &str, c: usize, v: f64| {
        t[1..].iter().any(|r| {
            r[f] == function
                && r[er] == "-"
                && r[c]
                    .parse::<f64>()
                    .is_ok_and(|x| x.to_bits() == v.to_bits())
        })
    };
    assert!(has("airmass_spherical", a1, 1e-8) && has("airmass_spherical", a2, 758.0));
    assert!(has("airmass_exponential", a1, core::f64::consts::FRAC_PI_2));
    assert!(has("airmass_exponential", a2, 1e6));
    assert!(has("refraction_from_true", a2, 1.000_293));
    assert!(has("differential_refraction", a3, 1.000_293_1));
    assert!(has("zenith_distance", a1, 1e-9) && has("zenith_distance", a3, 0.6981));
    assert!(has("magnitude_sum", a1, -300.0));
    assert!(has("langley_fit", a2, 1.000_000_1));
    assert!(has("exposure_time", a1, 100.0));
}
