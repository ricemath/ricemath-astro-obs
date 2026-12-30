//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_astro_obs::airmass::*;
use ricemath_astro_obs::chapman::*;
use ricemath_astro_obs::dust::*;
use ricemath_astro_obs::extinction::*;
use ricemath_astro_obs::fluxdensity::*;
use ricemath_astro_obs::horizon::*;
use ricemath_astro_obs::magnitude::*;
use ricemath_astro_obs::ozone::*;
use ricemath_astro_obs::platescale::*;
use ricemath_astro_obs::refraction::*;
use ricemath_astro_obs::seeing::*;
use ricemath_astro_obs::settings::Settings;
use ricemath_astro_obs::snr::*;
use ricemath_astro_obs::spectrum::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn airmass_models() {
    sweeps! {
        airmass_plane_parallel(z = 0.5) => airmass_plane_parallel(z);
        airmass_spherical(z = 0.5, r = 758.0) => airmass_spherical(z, r);
        airmass_young_irvine(z = 0.5) => airmass_young_irvine(z);
        airmass_hardie(z = 0.5) => airmass_hardie(z);
        airmass_rozenberg(z = 0.5) => airmass_rozenberg(z);
        airmass_kasten_young(z = 0.5) => airmass_kasten_young(z);
        airmass_young(z = 0.5) => airmass_young(z);
        airmass_pickering(z = 0.5) => airmass_pickering(z);
        airmass_exponential(z = 0.5, r = 758.0) => airmass_exponential(z, r);
    }
}

#[test]
fn extinction_and_dust() {
    sweeps! {
        observed_magnitude(m = 10.0, k = 0.2, x = 1.5) => observed_magnitude(m, k, x);
        extra_atmospheric_magnitude(m = 10.0, k = 0.2, x = 1.5) => extra_atmospheric_magnitude(m, k, x);
        transmission(t = 0.2, x = 1.5) => transmission(t, x);
        extinction_from_optical_depth(t = 0.2) => extinction_from_optical_depth(t);
        optical_depth_from_extinction(k = 0.2) => optical_depth_from_extinction(k);
        optical_depth_power_law(t = 0.2, l = 400.0, r = 550.0, e = 1.3) => optical_depth_power_law(t, l, r, e);
        angstrom_exponent(t1 = 0.3, l1 = 400.0, t2 = 0.2, l2 = 550.0) => angstrom_exponent(t1, l1, t2, l2);
        rayleigh_optical_depth(t = 0.1, l = 400.0, r = 550.0, p = 900.0, q = 1000.0) => rayleigh_optical_depth(t, l, r, p, q);
        langley_fit(a = 1.0, b = 2.0, c = 12.0, d = 13.0) => langley_fit(&[a, b], &[c, d]);
        dust_extinction_ratio(l = 0.55, r = 3.1) => dust_extinction_ratio(&CCM89.into(), l, r);
        dust_extinction_ratio_calzetti(l = 0.55, r = 4.05) => dust_extinction_ratio(&CALZETTI00.into(), l, r);
        dust_extinction_coefficient(l = 0.55, r = 3.1) => dust_extinction_coefficient(&CCM89.into(), l, r);
        dust_extinction_magnitude(l = 0.55, r = 3.1, e = 0.2) => dust_extinction_magnitude(&CCM89.into(), l, r, e);
        flux_corrected_for_extinction(f = 1.0, m = 0.3) => flux_corrected_for_extinction(f, m);
        colour_excess_from_line_ratio(o = 3.0, i = 2.86, a = 3.3, b = 2.5) => colour_excess_from_line_ratio(o, i, a, b);
        stellar_colour_excess(e = 0.3, s = 0.44) => stellar_colour_excess(e, s);
    }
}

#[test]
fn settings_forms() {
    let s = Settings::default();
    sweeps! {
        dust_extinction_ratio_with(l = 0.55) => dust_extinction_ratio_with(&s, l);
        dust_extinction_coefficient_with(l = 0.55) => dust_extinction_coefficient_with(&s, l);
        dust_extinction_magnitude_with(l = 0.55, e = 0.2) => dust_extinction_magnitude_with(&s, l, e);
        stellar_colour_excess_with(e = 0.3) => stellar_colour_excess_with(&s, e);
        rayleigh_optical_depth_with(t = 0.1, l = 400.0, r = 550.0, p = 900.0, q = 1000.0) => rayleigh_optical_depth_with(&s, t, l, r, p, q);
        ab_magnitude_with(f = 3631.0) => ab_magnitude_with(&s, f);
        flux_density_from_ab_with(m = 10.0) => flux_density_from_ab_with(&s, m);
        st_magnitude_with(f = 1.0e-9) => st_magnitude_with(&s, f);
        flux_density_from_st_with(m = 10.0) => flux_density_from_st_with(&s, m);
        dawes_limit_with(a = 0.2) => dawes_limit_with(&s, a);
        seeing_fwhm_fried_with(l = 5.0e-7, r = 0.1) => seeing_fwhm_fried_with(&s, l, r);
        seeing_fwhm_power_with(f = 1.0, l = 600.0, r = 500.0) => seeing_fwhm_power_with(&s, f, l, r);
        air_refractivity_with(l = 5500.0) => air_refractivity_with(&s, l);
        air_wavelength_from_vacuum_with(l = 5500.0) => air_wavelength_from_vacuum_with(&s, l);
        vacuum_wavelength_from_air_with(l = 5500.0) => vacuum_wavelength_from_air_with(&s, l);
        velocity_from_redshift_with(z = 0.1) => velocity_from_redshift_with(&s, z);
        redshift_from_velocity_with(v = 1000.0) => redshift_from_velocity_with(&s, v);
        velocity_from_wavelength_with(l = 5500.0, r = 5000.0) => velocity_from_wavelength_with(&s, l, r);
    }
}

#[test]
fn flux_and_magnitude() {
    sweeps! {
        ab_magnitude(f = 3631.0) => ab_magnitude(f);
        flux_density_from_ab(m = 10.0) => flux_density_from_ab(m);
        st_magnitude(f = 1.0e-9) => st_magnitude(f);
        flux_density_from_st(m = 10.0) => flux_density_from_st(m);
        flux_nu_from_lambda(f = 1.0e-9, l = 5500.0) => flux_nu_from_lambda(f, l);
        flux_lambda_from_nu(f = 1.0, l = 5500.0) => flux_lambda_from_nu(f, l);
        magnitude_from_flux_ratio(r = 2.0) => magnitude_from_flux_ratio(r);
        flux_ratio_from_magnitude(d = 2.0) => flux_ratio_from_magnitude(d);
        magnitude_sum(a = 10.0, b = 11.0) => magnitude_sum(a, b);
        distance_modulus(d = 100.0) => distance_modulus(d);
        distance_from_modulus(m = 5.0) => distance_from_modulus(m);
        absolute_magnitude(m = 10.0, d = 100.0) => absolute_magnitude(m, d);
        magnitude_per_pixel(s = 20.0, a = 0.25) => magnitude_per_pixel(s, a);
        count_rate(m = 10.0, z = 25.0) => count_rate(m, z);
        magnitude_total(a = 10.0, b = 11.0, c = 12.0) => magnitude_total(&[a, b, c]);
        surface_brightness(m = 20.0, a = 0.25) => surface_brightness(m, a);
        apparent_magnitude(m = 5.0, d = 100.0) => apparent_magnitude(m, d);
        magnitude_error_from_snr(s = 20.0) => magnitude_error_from_snr(s);
    }
}

#[test]
fn horizon_and_refraction() {
    sweeps! {
        zenith_distance(h = 0.3, d = 0.5, l = 0.7) => zenith_distance(h, d, l);
        parallactic_angle(h = 0.3, d = 0.5, l = 0.7) => parallactic_angle(h, d, l);
        hour_angle_at_zenith_distance(z = 0.8, d = 0.5, l = 0.7) => hour_angle_at_zenith_distance(z, d, l);
        zenith_distance_rate(h = 0.3, d = 0.5, l = 0.7) => zenith_distance_rate(h, d, l);
        parallactic_angle_rate(h = 0.3, d = 0.5, l = 0.7) => parallactic_angle_rate(h, d, l);
        refraction_from_apparent(z = 0.5, n = 1.000_293) => refraction_from_apparent(z, n);
        refraction_from_true(z = 0.5, n = 1.000_293) => refraction_from_true(z, n);
        differential_refraction(z = 0.5, a = 1.000_293, b = 1.000_296) => differential_refraction(z, a, b);
        refraction_tan_series(z = 0.5, a = 6.0e-5, b = -6.0e-8) => refraction_tan_series(z, a, b);
        refraction_shell_from_apparent(z = 0.5, n = 1.000_293, r = 758.0) => refraction_shell_from_apparent(z, n, r);
        refraction_shell_from_true(z = 0.5, n = 1.000_293, r = 758.0) => refraction_shell_from_true(z, n, r);
    }
}

#[test]
fn ozone_plate_scale_and_seeing() {
    sweeps! {
        ozone_column_from_dobson(d = 300.0) => ozone_column_from_dobson(d);
        ozone_optical_depth(c = 1.0e-21, d = 300.0) => ozone_optical_depth(c, d);
        ozone_cross_section_interpolated(w = 500.0, c1 = 1.0e-21, c2 = 2.0e-21, x = 550.0)
            => ozone_cross_section_interpolated(&[w, 600.0], &[c1, c2], x);
        ozone_optical_depth_from_table(w = 500.0, c1 = 1.0e-21, c2 = 2.0e-21, x = 550.0, d = 300.0)
            => ozone_optical_depth_from_table(&[w, 600.0], &[c1, c2], x, d);
        ozone_extinction_magnitude(t = 0.02, x = 1.5) => ozone_extinction_magnitude(t, x);
        plate_scale(f = 10.0) => plate_scale(f);
        angular_size(s = 0.01, f = 10.0) => angular_size(s, f);
        size_from_angle(a = 0.001, f = 10.0) => size_from_angle(a, f);
        focal_plane_angle(o = 0.01, f = 10.0) => focal_plane_angle(o, f);
        focal_plane_offset(a = 0.001, f = 10.0) => focal_plane_offset(a, f);
        diffraction_limit(l = 5.5e-7, a = 8.2) => diffraction_limit(l, a);
        dawes_limit(a = 0.2) => dawes_limit(a);
        seeing_fwhm_fried(l = 5.0e-7, r = 0.1) => seeing_fwhm_fried(l, r);
        seeing_fwhm_power(f = 1.0, l = 600.0, r = 500.0) => seeing_fwhm_power(f, l, r);
    }
}

#[test]
fn signal_to_noise_functions() {
    sweeps! {
        signal_to_noise(s = 100.0, k = 20.0, d = 0.01, r = 5.0, p = 9.0, t = 60.0) => signal_to_noise(s, k, d, r, p, t);
        exposure_time(n = 10.0, s = 100.0, k = 20.0, d = 0.01, r = 5.0, p = 9.0) => exposure_time(n, s, k, d, r, p);
        limiting_source_rate(n = 10.0, t = 60.0, k = 20.0, d = 0.01, r = 5.0, p = 9.0) => limiting_source_rate(n, t, k, d, r, p);
        signal_to_noise_ccd(s = 100.0, k = 20.0, d = 0.01, r = 5.0, g = 0.3, p = 9.0, q = 100.0, t = 60.0)
            => signal_to_noise_ccd(s, k, d, r, g, p, q, t);
        exposure_time_ccd(n = 10.0, s = 100.0, k = 20.0, d = 0.01, r = 5.0, g = 0.3, p = 9.0, q = 100.0)
            => exposure_time_ccd(n, s, k, d, r, g, p, q);
        limiting_source_rate_ccd(n = 10.0, t = 60.0, k = 20.0, d = 0.01, r = 5.0, g = 0.3, p = 9.0, q = 100.0)
            => limiting_source_rate_ccd(n, t, k, d, r, g, p, q);
    }
}

#[test]
fn spectrum_functions() {
    let sets = [
        AIR_CIDDOR_1996,
        AIR_PECK_REEDER,
        AIR_EDLEN_1953,
        AIR_IUGG_1999,
    ];
    let conventions = [
        VelocityConvention::Radio,
        VelocityConvention::Optical,
        VelocityConvention::Relativistic,
    ];
    for set in &sets {
        sweeps! {
            air_refractivity(l = 5500.0) => air_refractivity(set, l);
            air_wavelength_from_vacuum(l = 5500.0) => air_wavelength_from_vacuum(set, l);
            vacuum_wavelength_from_air(l = 5500.0) => vacuum_wavelength_from_air(set, l);
        }
    }
    for c in conventions {
        sweeps! {
            velocity_from_redshift(z = 0.1) => velocity_from_redshift(c, z);
            redshift_from_velocity(v = 1000.0) => redshift_from_velocity(c, v);
            velocity_from_wavelength(l = 5500.0, r = 5000.0) => velocity_from_wavelength(c, l, r);
        }
    }
    sweeps! {
        line_width_km_s(w = 1.0, l = 5500.0) => line_width_km_s(w, l);
        line_width_intrinsic(o = 3.0, i = 1.0) => line_width_intrinsic(o, i);
        k_correction_power_law(z = 0.5, a = 0.7) => k_correction_power_law(z, a);
        log10_nu_l_nu(f = 1.0, l = 5500.0, d = 1.0e6) => log10_nu_l_nu(f, l, d);
    }
}

#[test]
fn empty_and_wrong_length_lists() {
    assert!(langley_fit::<f64>(&[], &[]).is_err());
    assert!(langley_fit(&[1.0], &[1.0]).is_err());
    assert!(langley_fit(&[1.0, 2.0], &[1.0]).is_err());
    assert!(langley_fit(&[1.0, 2.0, 3.0], &[1.0, 2.0]).is_err());
    assert!(magnitude_total::<f64>(&[]).is_err());
    assert!(ozone_cross_section_interpolated::<f64>(&[], &[], 500.0).is_err());
    assert!(ozone_cross_section_interpolated(&[500.0, 600.0], &[1.0e-21], 550.0).is_err());
    assert!(ozone_cross_section_interpolated(&[500.0], &[1.0e-21, 2.0e-21], 550.0).is_err());
    assert!(ozone_optical_depth_from_table::<f64>(&[], &[], 500.0, 300.0).is_err());
    assert!(ozone_optical_depth_from_table(&[500.0, 600.0], &[1.0e-21], 550.0, 300.0).is_err());
}

// not here: dust_extinction_ratio_calzetti: a second curve of dust_extinction_ratio, tested above.
// not here: apply_env_text: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: apply_env_var: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: apply_yaml: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: error_kind: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: error_kind_name: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: fingerprint: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: fraction: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: from_yaml: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: get: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: get_named: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: info: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: r_v: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: r_v_std_dev: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: set_fraction: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: set_named: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_align: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_apply_env_text: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_apply_env_var: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_apply_yaml: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_default: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_fingerprint: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_get: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_get_named: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_info: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_key_count: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_set: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_set_named: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_size: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_validate: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: settings_write_yaml: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: validate: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: version: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
// not here: yaml: settings, text or error-code helper with no number argument to sweep; tested in tests/settings.rs
