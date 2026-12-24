//! C ABI of the dust and spectrum exports: agreement with the Rust functions and one invalid input each.
use ricemath_astro_obs::dust::{self, CALZETTI00, CCM89};
use ricemath_astro_obs::spectrum::{self, AIR_CIDDOR_1996, VelocityConvention};
use ricemath_astro_obs_capi as c;

#[test]
fn dust_exports_equal_core() {
    let mut out = 0.0_f64;
    // SAFETY: `out` is a valid local and detail may be null.
    let code = unsafe {
        c::rm_astroobs_dust_extinction_ratio(0, 0.55, 3.1, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(code, 0);
    assert_eq!(
        out.to_bits(),
        dust::dust_extinction_ratio(&CCM89.into(), 0.55, 3.1)
            .unwrap()
            .to_bits()
    );
    // SAFETY: as above.
    let code = unsafe {
        c::rm_astroobs_dust_extinction_magnitude(
            2,
            0.55,
            4.05,
            0.3,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        out.to_bits(),
        dust::dust_extinction_magnitude(&CALZETTI00.into(), 0.55, 4.05, 0.3)
            .unwrap()
            .to_bits()
    );
}

#[test]
fn invalid_selector_and_value_give_codes() {
    let mut out = 0.0_f64;
    let mut d = c::RmAstroobsErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: valid locals.
    let code =
        unsafe { c::rm_astroobs_dust_extinction_ratio(9, 0.55, 3.1, &raw mut out, &raw mut d) };
    assert_eq!(code, 1 + 256);
    assert_eq!(d.code, code);
    // SAFETY: valid locals.
    let code = unsafe { c::rm_astroobs_air_refractivity(0, 10.0, &raw mut out, &raw mut d) };
    assert_eq!(code, 1 + 256 * 2);
    // SAFETY: valid locals.
    let code = unsafe {
        c::rm_astroobs_k_correction_power_law(f64::NAN, 1.0, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(code, 1 + 256);
}

#[test]
fn spectrum_exports_equal_core() {
    let mut out = 0.0_f64;
    // SAFETY: valid local.
    let code = unsafe {
        c::rm_astroobs_air_wavelength_from_vacuum(0, 5000.0, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(code, 0);
    assert_eq!(
        out.to_bits(),
        spectrum::air_wavelength_from_vacuum(&AIR_CIDDOR_1996, 5000.0)
            .unwrap()
            .to_bits()
    );
    // SAFETY: valid local.
    let code = unsafe {
        c::rm_astroobs_velocity_from_wavelength(
            1,
            6600.0,
            6562.8,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    let v =
        spectrum::velocity_from_wavelength(VelocityConvention::Optical, 6600.0, 6562.8).unwrap();
    assert_eq!(out.to_bits(), v.to_bits());
}
