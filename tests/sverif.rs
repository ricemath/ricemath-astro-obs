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
#[test]
fn fresh_points_cover_every_function_and_langley_component() {
    let mut seen = std::collections::BTreeMap::<(String, String), usize>::new();
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(2)
    {
        let c: Vec<_> = line.split('\t').collect();
        *seen.entry((c[0].to_owned(), c[1].to_owned())).or_default() += 1;
    }
    let functions: std::collections::BTreeSet<_> = seen.keys().map(|k| k.0.as_str()).collect();
    assert_eq!(functions.len(), 53, "{functions:?}");
    for part in ["slope", "intercept"] {
        assert!(seen.contains_key(&("langley_fit".to_owned(), part.to_owned())));
    }
    assert!(seen.values().all(|n| *n >= 4), "thin coverage: {seen:?}");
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

fn invalid_name<T: core::fmt::Debug>(r: Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn error_kind_and_first_argument_name() {
    assert_eq!(
        invalid_name(obs::transmission(-1.0_f64, 1.0)),
        "optical_depth"
    );
    assert_eq!(
        invalid_name(obs::transmission(f64::NAN, -1.0)),
        "optical_depth"
    );
    assert_eq!(invalid_name(obs::transmission(1.0_f64, -1.0)), "airmass");
    assert_eq!(
        invalid_name(obs::transmission(1.0_f32, f32::NAN)),
        "airmass"
    );
    assert_eq!(invalid_name(obs::plate_scale(0.0_f64)), "focal_length");
    assert_eq!(invalid_name(obs::plate_scale(-1.0_f32)), "focal_length");
    assert_eq!(
        invalid_name(obs::magnitude_from_flux_ratio(0.0_f64)),
        "ratio"
    );
    assert_eq!(
        invalid_name(obs::extinction_from_optical_depth(f64::INFINITY)),
        "optical_depth"
    );
    assert_eq!(
        invalid_name(obs::langley_fit(&[1.0_f64, 2.0], &[1.0])),
        "magnitude"
    );
    assert_eq!(
        invalid_name(obs::langley_fit(&[1.0_f64], &[1.0])),
        "airmass"
    );
    assert_eq!(
        invalid_name(obs::langley_fit(&[1.0_f64, f64::NAN], &[1.0, 2.0])),
        "airmass"
    );
    assert_eq!(
        invalid_name(obs::langley_fit(&[1.0_f64, 2.0], &[1.0, f64::NAN])),
        "magnitude"
    );
    assert!(matches!(
        obs::langley_fit(&[2.0_f64, 2.0], &[1.0, 2.0]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn boundary_neighbors() {
    let down = |x: f64| f64::from_bits(x.to_bits() - 1);
    let up = |x: f64| f64::from_bits(x.to_bits() + 1);
    // transmission: optical depth and airmass accept 0, reject the negative neighbor.
    assert_eq!(obs::transmission(0.0_f64, 0.0), Ok(1.0));
    assert_eq!(
        invalid_name(obs::transmission(-f64::MIN_POSITIVE, 1.0)),
        "optical_depth"
    );
    assert_eq!(
        invalid_name(obs::transmission(1.0, -f64::MIN_POSITIVE)),
        "airmass"
    );
    // flux ratio: smallest positive accepted, zero rejected.
    assert!(obs::magnitude_from_flux_ratio(f64::MIN_POSITIVE).is_ok());
    assert!(obs::magnitude_from_flux_ratio(0.0_f64).is_err());
    // horizon: just below pi/2 accepted, pi/2 and the next float rejected.
    let edge = core::f64::consts::FRAC_PI_2;
    assert!(obs::airmass_plane_parallel(down(edge)).is_ok());
    assert!(obs::airmass_plane_parallel(edge).is_err());
    assert!(obs::airmass_plane_parallel(up(edge)).is_err());
    assert!(obs::airmass_plane_parallel(0.0_f64).is_ok());
    assert!(obs::airmass_plane_parallel(-f64::MIN_POSITIVE).is_err());
}

#[test]
fn transmission_and_regression_properties() {
    // Independent identities: T(a+b, X) = T(a, X) T(b, X); T(tau, X) = exp(-tau X).
    for &(a, b, x) in &[
        (0.1_f64, 0.25, 1.0),
        (0.5, 0.5, 2.5),
        (0.0, 0.3, 4.0),
        (1.2, 0.01, 1.5),
    ] {
        let t = obs::transmission(a + b, x).unwrap();
        let p = obs::transmission(a, x).unwrap() * obs::transmission(b, x).unwrap();
        assert!(
            (t - p).abs() <= 8.0 * f64::EPSILON * t,
            "product {a} {b} {x}"
        );
        assert!((t - (-(a + b) * x).exp()).abs() <= 8.0 * f64::EPSILON * t);
        assert!(t <= obs::transmission(a, x).unwrap());
    }
    // Regression: an exact line is recovered; shifting y moves only the intercept;
    // scaling y scales both; swapping point order changes nothing material.
    let xs = [1.0_f64, 1.5, 2.0, 3.0, 4.5];
    let line = |m: f64, c: f64| -> Vec<f64> { xs.iter().map(|x| m * x + c).collect() };
    let base = obs::langley_fit(&xs, &line(0.25, 12.0)).unwrap();
    assert!((base.slope - 0.25).abs() < 1e-13 && (base.intercept - 12.0).abs() < 1e-12);
    let shifted = obs::langley_fit(&xs, &line(0.25, 15.0)).unwrap();
    assert!((shifted.slope - base.slope).abs() < 1e-13);
    assert!((shifted.intercept - base.intercept - 3.0).abs() < 1e-12);
    let scaled = obs::langley_fit(&xs, &line(0.75, 36.0)).unwrap();
    assert!((scaled.slope - 3.0 * base.slope).abs() < 1e-12);
    let rx: Vec<f64> = xs.iter().rev().copied().collect();
    let ry: Vec<f64> = line(0.25, 12.0).into_iter().rev().collect();
    let rev = obs::langley_fit(&rx, &ry).unwrap();
    assert!((rev.slope - base.slope).abs() < 1e-13);
}
