//! Tests of the seeing and Dawes-limit functions (`src/seeing.rs`).
//!
//! Reference values: route O, mpmath 1.3.0 at 60 digits, evaluated for this test file from the
//! formulas in `src/seeing.rs` (`116 / D` arcsec, `0.98 lambda / r0`, `ratio^(-1/5)`). The
//! citations are in the module docs; no source text was read (citation read: none).

use ricemath_astro_obs::{Error, dawes_limit, seeing_fwhm_fried, seeing_fwhm_power};

fn close(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol
}

// Route O: 116 / 100 arcsec in radians = 5.62383870087061752564300358735e-6.
#[test]
fn dawes_limit_matches_mpmath_reference() {
    let got = dawes_limit(100.0_f64).unwrap();
    assert!(close(got, 5.623_838_700_870_617_5e-6, 1e-18));
}

// Route O: 116 / 50 arcsec in radians = 1.12476774017412350512860071747e-5.
#[test]
fn dawes_limit_at_50_mm_matches_mpmath_reference() {
    let got = dawes_limit(50.0_f64).unwrap();
    assert!(close(got, 1.124_767_740_174_123_5e-5, 1e-17));
}

// Route O: 116 / 200 arcsec in radians = 2.81191935043530876282150179e-6.
#[test]
fn dawes_limit_at_200_mm_matches_mpmath_reference() {
    let got = dawes_limit(200.0_f64).unwrap();
    assert!(close(got, 2.811_919_350_435_308_8e-6, 1e-18));
}

// Route O: 116 / 25.4 arcsec (one inch) in radians = 2.2141097247522117e-5. The Dawes value in
// inches is 4.56 / D, which agrees within the rounding of the constant.
#[test]
fn dawes_limit_one_inch_agrees_with_inch_form() {
    let got = dawes_limit(25.4_f64).unwrap();
    let inch_form = 4.56_f64 / 1.0 * (core::f64::consts::PI / (180.0 * 3600.0));
    assert!(close(got, 2.214_109_724_752_211_7e-5, 1e-16));
    assert!(close(got, inch_form, 1e-7));
}

// Route P: the limit scales inversely with the aperture.
#[test]
fn dawes_limit_halves_when_aperture_doubles() {
    let small = dawes_limit(100.0_f64).unwrap();
    let large = dawes_limit(200.0_f64).unwrap();
    assert!(close(large * 2.0, small, 1e-18));
}

#[test]
fn dawes_limit_f32_matches_f64() {
    let got = f64::from(dawes_limit(100.0_f32).unwrap());
    assert!(close(got, 5.623_838_700_870_617_5e-6, 1e-12));
}

#[test]
fn dawes_limit_rejects_bad_aperture() {
    assert!(dawes_limit(0.0_f64).is_err());
    assert!(dawes_limit(-100.0_f64).is_err());
    assert!(dawes_limit(f64::NAN).is_err());
    assert!(dawes_limit(f64::INFINITY).is_err());
}

// Route O: 0.98 * 5.5e-7 / 0.1 = 5.39e-6 radians.
#[test]
fn seeing_fwhm_fried_matches_mpmath_reference() {
    let got = seeing_fwhm_fried(5.5e-7_f64, 0.1).unwrap();
    assert!(close(got, 5.39e-6, 1e-18));
}

// Route O: 0.98 * 1e-6 / 0.15 = 6.533333333333333e-6 radians.
#[test]
fn seeing_fwhm_fried_second_reference() {
    let got = seeing_fwhm_fried(1.0e-6_f64, 0.15).unwrap();
    assert!(close(got, 6.533_333_333_333_333e-6, 1e-18));
}

// Route P: the seeing is linear in the wavelength at fixed r0.
#[test]
fn seeing_fwhm_fried_is_linear_in_wavelength() {
    let a = seeing_fwhm_fried(5.0e-7_f64, 0.2).unwrap();
    let b = seeing_fwhm_fried(1.0e-6_f64, 0.2).unwrap();
    assert!(close(b, 2.0 * a, 1e-18));
}

#[test]
fn seeing_fwhm_fried_f32_matches_f64() {
    let got = f64::from(seeing_fwhm_fried(5.5e-7_f32, 0.1_f32).unwrap());
    assert!(close(got, 5.39e-6, 1e-12));
}

#[test]
fn seeing_fwhm_fried_rejects_bad_inputs() {
    assert!(seeing_fwhm_fried(0.0_f64, 0.1).is_err());
    assert!(seeing_fwhm_fried(5.5e-7_f64, -0.1).is_err());
    assert!(seeing_fwhm_fried(f64::NAN, 0.1).is_err());
}

// Route O: 1 * (1000 / 500)^(-1/5) = 2^(-1/5) = 0.8705505632961241.
#[test]
fn seeing_fwhm_power_matches_mpmath_reference() {
    let got = seeing_fwhm_power(1.0_f64, 1000.0, 500.0).unwrap();
    assert!(close(got, 0.870_550_563_296_124_1, 1e-15));
}

// Route O: 1 * (500 / 1000)^(-1/5) = 2^(1/5) = 1.148698354997035.
#[test]
fn seeing_fwhm_power_shorter_wavelength_matches_mpmath_reference() {
    let got = seeing_fwhm_power(1.0_f64, 500.0, 1000.0).unwrap();
    assert!(close(got, 1.148_698_354_997_035, 1e-14));
}

// Route P: scaling to a wavelength and back returns the reference seeing.
#[test]
fn seeing_fwhm_power_round_trip() {
    let there = seeing_fwhm_power(2.0_f64, 800.0, 500.0).unwrap();
    let back = seeing_fwhm_power(there, 500.0, 800.0).unwrap();
    assert!(close(back, 2.0, 1e-14));
}

#[test]
fn seeing_fwhm_power_f32_matches_f64() {
    let got = f64::from(seeing_fwhm_power(1.0_f32, 1000.0, 500.0).unwrap());
    assert!(close(got, 0.870_550_563_296_124_1, 1e-6));
}

#[test]
fn seeing_fwhm_power_rejects_bad_inputs() {
    assert!(matches!(
        seeing_fwhm_power(0.0_f64, 1000.0, 500.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(seeing_fwhm_power(1.0_f64, -1.0, 500.0).is_err());
    assert!(seeing_fwhm_power(1.0_f64, 1000.0, f64::INFINITY).is_err());
}
