//! Additional SVERIF replay and acceptance checks.
mod common;
use core::str::FromStr;
use ricemath_astro_obs::{self as obs, Error, Float};
fn call<T: Float>(name: &str, part: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "observed_magnitude" => obs::extinction::observed_magnitude(a[0], a[1], a[2]),
        "extra_atmospheric_magnitude" => {
            obs::extinction::extra_atmospheric_magnitude(a[0], a[1], a[2])
        }
        "transmission" => obs::extinction::transmission(a[0], a[1]),
        "extinction_from_optical_depth" => obs::extinction::extinction_from_optical_depth(a[0]),
        "optical_depth_from_extinction" => obs::extinction::optical_depth_from_extinction(a[0]),
        "langley_fit" => obs::langley_fit(&a[..a.len() / 2], &a[a.len() / 2..]).map(|v| {
            if part == "slope" {
                v.slope
            } else {
                v.intercept
            }
        }),
        "optical_depth_power_law" => {
            obs::extinction::optical_depth_power_law(a[0], a[1], a[2], a[3])
        }
        "angstrom_exponent" => obs::extinction::angstrom_exponent(a[0], a[1], a[2], a[3]),
        "rayleigh_optical_depth" => {
            obs::extinction::rayleigh_optical_depth(a[0], a[1], a[2], a[3], a[4])
        }
        "magnitude_from_flux_ratio" => obs::magnitude::magnitude_from_flux_ratio(a[0]),
        "flux_ratio_from_magnitude" => obs::magnitude::flux_ratio_from_magnitude(a[0]),
        "magnitude_sum" => obs::magnitude::magnitude_sum(a[0], a[1]),
        "distance_modulus" => obs::magnitude::distance_modulus(a[0]),
        "distance_from_modulus" => obs::magnitude::distance_from_modulus(a[0]),
        "absolute_magnitude" => obs::magnitude::absolute_magnitude(a[0], a[1]),
        "magnitude_per_pixel" => obs::magnitude::magnitude_per_pixel(a[0], a[1]),
        "count_rate" => obs::magnitude::count_rate(a[0], a[1]),
        "magnitude_total" => obs::magnitude::magnitude_total(a),
        "surface_brightness" => obs::magnitude::surface_brightness(a[0], a[1]),
        "apparent_magnitude" => obs::magnitude::apparent_magnitude(a[0], a[1]),
        "magnitude_error_from_snr" => obs::magnitude::magnitude_error_from_snr(a[0]),
        "refraction_from_apparent" => obs::refraction::refraction_from_apparent(a[0], a[1]),
        "refraction_from_true" => obs::refraction::refraction_from_true(a[0], a[1]),
        "differential_refraction" => obs::refraction::differential_refraction(a[0], a[1], a[2]),
        "refraction_tan_series" => obs::refraction::refraction_tan_series(a[0], a[1], a[2]),
        "refraction_shell_from_apparent" => {
            obs::refraction::refraction_shell_from_apparent(a[0], a[1], a[2])
        }
        "refraction_shell_from_true" => {
            obs::refraction::refraction_shell_from_true(a[0], a[1], a[2])
        }
        "plate_scale" => obs::platescale::plate_scale(a[0]),
        "angular_size" => obs::platescale::angular_size(a[0], a[1]),
        "size_from_angle" => obs::platescale::size_from_angle(a[0], a[1]),
        "focal_plane_angle" => obs::platescale::focal_plane_angle(a[0], a[1]),
        "focal_plane_offset" => obs::platescale::focal_plane_offset(a[0], a[1]),
        "diffraction_limit" => obs::platescale::diffraction_limit(a[0], a[1]),
        "ab_magnitude" => obs::fluxdensity::ab_magnitude(a[0]),
        "flux_density_from_ab" => obs::fluxdensity::flux_density_from_ab(a[0]),
        "st_magnitude" => obs::fluxdensity::st_magnitude(a[0]),
        "flux_density_from_st" => obs::fluxdensity::flux_density_from_st(a[0]),
        "flux_nu_from_lambda" => obs::fluxdensity::flux_nu_from_lambda(a[0], a[1]),
        "flux_lambda_from_nu" => obs::fluxdensity::flux_lambda_from_nu(a[0], a[1]),
        "zenith_distance" => obs::horizon::zenith_distance(a[0], a[1], a[2]),
        "parallactic_angle" => obs::horizon::parallactic_angle(a[0], a[1], a[2]),
        "hour_angle_at_zenith_distance" => {
            obs::horizon::hour_angle_at_zenith_distance(a[0], a[1], a[2])
        }
        "zenith_distance_rate" => obs::horizon::zenith_distance_rate(a[0], a[1], a[2]),
        "parallactic_angle_rate" => obs::horizon::parallactic_angle_rate(a[0], a[1], a[2]),
        "airmass_plane_parallel" => obs::airmass::airmass_plane_parallel(a[0]),
        "airmass_spherical" => obs::airmass::airmass_spherical(a[0], a[1]),
        "airmass_exponential" => obs::chapman::airmass_exponential(a[0], a[1]),
        "signal_to_noise" => obs::snr::signal_to_noise(a[0], a[1], a[2], a[3], a[4], a[5]),
        "exposure_time" => obs::snr::exposure_time(a[0], a[1], a[2], a[3], a[4], a[5]),
        "limiting_source_rate" => {
            obs::snr::limiting_source_rate(a[0], a[1], a[2], a[3], a[4], a[5])
        }
        "signal_to_noise_ccd" => {
            obs::snr::signal_to_noise_ccd(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
        }
        "exposure_time_ccd" => {
            obs::snr::exposure_time_ccd(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
        }
        "limiting_source_rate_ccd" => {
            obs::snr::limiting_source_rate_ccd(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
        }
        _ => panic!("unknown function {name}"),
    }
}
fn fresh<T: Float + FromStr>() {
    let mut count = 0;
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(2)
    {
        let c: Vec<_> = line.split('\t').collect();
        if c[10] == "f64" && T::MANTISSA_DIGITS != 53 {
            continue;
        }
        let a: Vec<T> = c[2..10]
            .iter()
            .filter(|v| **v != "-")
            .map(|v| v.parse().ok().unwrap())
            .collect();
        let got = call(c[0], c[1], &a).unwrap().to_f64();
        let [o, scale, k] = [c[11], c[12], c[13]].map(|v| v.parse::<f64>().unwrap());
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(
            (got - o).abs() <= bound,
            "{line}: actual={got:e}, bound={bound:e}"
        );
        if c[14] != "-" {
            let x: f64 = c[14].parse().unwrap();
            assert!((got - x).abs() <= bound + (x - o).abs(), "route X: {line}");
        }
        count += 1;
    }
    assert!(count >= 159, "insufficient fresh coverage: {count}");
}
#[test]
fn fresh_f64() {
    fresh::<f64>();
}
#[test]
fn fresh_f32() {
    fresh::<f32>();
}
#[test]
fn fixture_helper_checks_both_lanes() {
    assert!(
        common::replay::<f64, _>("airmass_spherical", |_, _, a| call(
            "airmass_spherical",
            "-",
            a
        ))
        .unwrap()
        .rows
            > 0
    );
    assert!(
        common::replay::<f32, _>("airmass_spherical", |_, _, a| call(
            "airmass_spherical",
            "-",
            a
        ))
        .unwrap()
        .rows
            > 0
    );
}
#[test]
fn adjacent_horizon_and_error_order() {
    let edge = core::f64::consts::FRAC_PI_2;
    assert!(obs::airmass_plane_parallel(f64::from_bits(edge.to_bits() - 1)).is_ok());
    assert!(matches!(
        obs::airmass_plane_parallel(edge),
        Err(Error::InvalidInput { name: "zenith", .. })
    ));
    assert!(matches!(
        obs::airmass_spherical(f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "zenith", .. })
    ));
    assert!(matches!(
        obs::distance_from_modulus(f64::MAX),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn fresh_inputs_are_absent_from_existing_tables() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut old = std::collections::BTreeSet::new();
    for dir in ["fixtures", "data"] {
        for entry in std::fs::read_dir(root.join(dir)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|v| v != "tsv") {
                continue;
            }
            for line in std::fs::read_to_string(path)
                .unwrap()
                .lines()
                .filter(|l| !l.starts_with('#'))
                .skip(1)
            {
                let c: Vec<_> = line.split('\t').collect();
                let bits: Vec<_> = c[2..10]
                    .iter()
                    .filter(|v| **v != "-")
                    .map(|v| v.parse::<f32>().unwrap().to_bits())
                    .collect();
                old.insert((c[0].to_owned(), bits));
            }
        }
    }
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(2)
    {
        let c: Vec<_> = line.split('\t').collect();
        let bits: Vec<_> = c[2..10]
            .iter()
            .filter(|v| **v != "-")
            .map(|v| v.parse::<f32>().unwrap().to_bits())
            .collect();
        assert!(!old.contains(&(c[0].to_owned(), bits)), "duplicate {line}");
    }
}
