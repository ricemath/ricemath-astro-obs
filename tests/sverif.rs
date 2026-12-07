//! Additional SVERIF replay and acceptance checks.
mod common;
use core::str::FromStr;
use ricemath_astro_obs::{self as obs, Error, Float};
macro_rules! dispatch {
    ($name:expr, $a:expr; $($module:ident { $($fun:ident($($i:literal),*)),* })*) => {
        match $name {
            $( $(stringify!($fun) => obs::$module::$fun($($a[$i]),*),)* )*
            _ => panic!("unknown function {}", $name),
        }
    };
}
fn call<T: Float>(name: &str, part: &str, a: &[T]) -> Result<T, Error> {
    if name == "langley_fit" {
        return obs::langley_fit(&a[..a.len() / 2], &a[a.len() / 2..]).map(|v| {
            if part == "slope" {
                v.slope
            } else {
                v.intercept
            }
        });
    }
    if name == "magnitude_total" {
        return obs::magnitude::magnitude_total(a);
    }
    dispatch!(name, a;
        extinction { observed_magnitude(0,1,2), extra_atmospheric_magnitude(0,1,2), transmission(0,1), extinction_from_optical_depth(0), optical_depth_from_extinction(0), optical_depth_power_law(0,1,2,3), angstrom_exponent(0,1,2,3), rayleigh_optical_depth(0,1,2,3,4) }
        magnitude { magnitude_from_flux_ratio(0), flux_ratio_from_magnitude(0), magnitude_sum(0,1), distance_modulus(0), distance_from_modulus(0), absolute_magnitude(0,1), magnitude_per_pixel(0,1), count_rate(0,1), surface_brightness(0,1), apparent_magnitude(0,1), magnitude_error_from_snr(0) }
        refraction { refraction_from_apparent(0,1), refraction_from_true(0,1), differential_refraction(0,1,2), refraction_tan_series(0,1,2), refraction_shell_from_apparent(0,1,2), refraction_shell_from_true(0,1,2) }
        platescale { plate_scale(0), angular_size(0,1), size_from_angle(0,1), focal_plane_angle(0,1), focal_plane_offset(0,1), diffraction_limit(0,1) }
        fluxdensity { ab_magnitude(0), flux_density_from_ab(0), st_magnitude(0), flux_density_from_st(0), flux_nu_from_lambda(0,1), flux_lambda_from_nu(0,1) }
        horizon { zenith_distance(0,1,2), parallactic_angle(0,1,2), hour_angle_at_zenith_distance(0,1,2), zenith_distance_rate(0,1,2), parallactic_angle_rate(0,1,2) }
        airmass { airmass_plane_parallel(0), airmass_spherical(0,1) }
        chapman { airmass_exponential(0,1) }
        snr { signal_to_noise(0,1,2,3,4,5), exposure_time(0,1,2,3,4,5), limiting_source_rate(0,1,2,3,4,5), signal_to_noise_ccd(0,1,2,3,4,5,6,7), exposure_time_ccd(0,1,2,3,4,5,6,7), limiting_source_rate_ccd(0,1,2,3,4,5,6,7) }
    )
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
        let got = call(c[0], c[1], &a)
            .unwrap_or_else(|e| panic!("{line}: {e}"))
            .to_f64();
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
    let mut old = std::collections::BTreeSet::new();
    for dir in ["fixtures", "data"] {
        for entry in
            std::fs::read_dir(format!("{}/tests/{dir}", env!("CARGO_MANIFEST_DIR"))).unwrap()
        {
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
                old.insert(input_key(line));
            }
        }
    }
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(2)
    {
        assert!(!old.contains(&input_key(line)), "duplicate {line}");
    }
}
fn input_key(line: &str) -> (String, Vec<u32>) {
    let c: Vec<_> = line.split('\t').collect();
    (
        c[0].to_owned(),
        c[2..10]
            .iter()
            .filter(|v| **v != "-")
            .map(|v| v.parse::<f32>().unwrap().to_bits())
            .collect(),
    )
}
