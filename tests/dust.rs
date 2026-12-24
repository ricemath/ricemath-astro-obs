//! Property tests of the `dust` module (identities that need no typed reference value).

use ricemath_astro_obs::Error;
use ricemath_astro_obs::dust::*;

fn ccm() -> DustCurve {
    CCM89.into()
}

#[test]
fn both_ccm_curves_give_one_at_x_1_82() {
    for r_v in [2.5, 3.1, 5.0] {
        for c in [CCM89, CCM89_ODONNELL94] {
            let r = dust_extinction_ratio(&c.into(), 1.0 / 1.82, r_v).unwrap();
            assert!((r - 1.0).abs() < 1e-12, "{r}");
        }
    }
}

#[test]
fn ccm_consts_agree_outside_the_optical_part() {
    for x in [0.5, 0.9, 3.5, 5.0, 6.5, 7.9, 8.5, 9.9] {
        let a = dust_extinction_ratio(&CCM89.into(), 1.0 / x, 3.1).unwrap();
        let b = dust_extinction_ratio(&CCM89_ODONNELL94.into(), 1.0 / x, 3.1).unwrap();
        assert_eq!(a.to_bits(), b.to_bits(), "x = {x}");
    }
}

#[test]
fn calzetti_coefficient_at_5500_angstrom_is_near_its_r_v() {
    let k = dust_extinction_coefficient(&CALZETTI00.into(), 0.55, CALZETTI00.r_v).unwrap();
    assert!((k - CALZETTI00.r_v).abs() < 0.01, "{k}");
}

#[test]
fn ccm_ratio_increases_with_x_from_0_3_to_3_3() {
    let mut last = f64::NEG_INFINITY;
    for i in 0..=300 {
        let x = 0.3 + 0.01 * f64::from(i);
        let r = dust_extinction_ratio(&ccm(), 1.0 / x, 3.1).unwrap();
        assert!(r > last, "x = {x}");
        last = r;
    }
}

#[test]
fn reddened_then_corrected_flux_comes_back() {
    let curve = ccm();
    let a = dust_extinction_magnitude(&curve, 0.5, 3.1, 0.3).unwrap();
    // Reddening: the flux is dimmed by 10^(-0.4 A), that is, corrected with -A.
    let dimmed = flux_corrected_for_extinction(7.0, -a).unwrap();
    let back = flux_corrected_for_extinction(dimmed, a).unwrap();
    assert!((back - 7.0).abs() < 1e-12 * 7.0);
    // A negative flux is allowed.
    assert!(flux_corrected_for_extinction(-1.0, 0.5).unwrap() < 0.0);
}

#[test]
fn line_ratio_returns_the_colour_excess() {
    let curve = ccm();
    let (ka, kb) = (
        dust_extinction_coefficient(&curve, 0.6563, 3.1).unwrap(),
        dust_extinction_coefficient(&curve, 0.4861, 3.1).unwrap(),
    );
    for ebv in [-0.1, 0.0, 0.25, 0.8] {
        let intrinsic = 2.86;
        let observed = intrinsic * libm::pow(10.0, -0.4 * ebv * (ka - kb));
        let got = colour_excess_from_line_ratio(observed, intrinsic, ka, kb).unwrap();
        assert!((got - ebv).abs() < 1e-12, "{got} vs {ebv}");
    }
}

#[test]
fn stellar_excess_is_the_product() {
    let e = stellar_colour_excess(0.5, STELLAR_TO_NEBULAR_CALZETTI00).unwrap();
    assert_eq!(e.to_bits(), (0.5 * STELLAR_TO_NEBULAR_CALZETTI00).to_bits());
    assert_eq!(
        STELLAR_TO_NEBULAR_CALZETTI00_STD_DEV.to_bits(),
        0.03_f64.to_bits()
    );
}

fn bad_name(e: Error) -> &'static str {
    match e {
        Error::InvalidInput { name, .. } => name,
        Error::NoValue { .. } => "no-value",
        _ => "other",
    }
}

#[test]
fn invalid_inputs_are_errors() {
    let c = ccm();
    let cal: DustCurve = CALZETTI00.into();
    assert_eq!(
        bad_name(dust_extinction_ratio(&c, 0.0, 3.1).unwrap_err()),
        "wavelength_um"
    );
    assert_eq!(
        bad_name(dust_extinction_ratio(&c, 0.5, 0.0).unwrap_err()),
        "r_v"
    );
    // Outside the range of the curve (x below 0.3, x above 10; lambda below 0.12 or above 2.2).
    assert!(dust_extinction_ratio(&c, 4.0, 3.1).is_err());
    assert!(dust_extinction_ratio(&c, 0.09, 3.1).is_err());
    assert!(dust_extinction_ratio(&cal, 0.1, 4.05).is_err());
    assert!(dust_extinction_ratio(&cal, 2.5, 4.05).is_err());
    assert_eq!(
        bad_name(dust_extinction_magnitude(&c, 0.5, 3.1, f64::NAN).unwrap_err()),
        "colour_excess"
    );
    assert_eq!(
        bad_name(flux_corrected_for_extinction(f64::NAN, 0.0).unwrap_err()),
        "flux"
    );
    assert_eq!(
        bad_name(flux_corrected_for_extinction(1.0, f64::INFINITY).unwrap_err()),
        "extinction_magnitude"
    );
    assert_eq!(
        bad_name(colour_excess_from_line_ratio(0.0, 2.86, 1.0, 2.0).unwrap_err()),
        "observed_ratio"
    );
    assert_eq!(
        bad_name(colour_excess_from_line_ratio(3.0, -1.0, 1.0, 2.0).unwrap_err()),
        "intrinsic_ratio"
    );
    assert_eq!(
        bad_name(colour_excess_from_line_ratio(3.0, 2.86, 1.0, 1.0).unwrap_err()),
        "no-value"
    );
    assert_eq!(
        bad_name(stellar_colour_excess(0.1, 0.0).unwrap_err()),
        "stellar_to_nebular"
    );
    assert_eq!(
        bad_name(stellar_colour_excess(f64::NAN, 0.44).unwrap_err()),
        "nebular_colour_excess"
    );
}

#[test]
fn uv_curve_follows_its_own_form_and_limits() {
    let c = DustCurve::from(SMC_BAR_G03);
    // Identity: at x = 4.0 (below 5.9) F = 0, so E/E(B-V) = c1 + c2 x + c3 D, from the record fields.
    let u = SMC_BAR_G03;
    let x: f64 = 4.0;
    let d = x * x / ((x * x - u.x0 * u.x0).powi(2) + x * x * u.gamma * u.gamma);
    let want = 1.0 + (u.c1 + u.c2 * x + u.c3 * d) / u.r_v;
    let got = dust_extinction_ratio(&c, 1.0 / x, u.r_v).unwrap();
    assert!((got - want).abs() < 1e-12);
    // The coefficient is r_v times the ratio.
    let k = dust_extinction_coefficient(&c, 1.0 / x, u.r_v).unwrap();
    assert!((k - u.r_v * got).abs() < 1e-12);
    // Limits: below 3.3 and at or above 8.4 per micron are errors; 3.3 is allowed.
    assert!(dust_extinction_ratio(&c, 1.0 / 3.2, u.r_v).is_err());
    assert!(dust_extinction_ratio(&c, 1.0 / 8.4, u.r_v).is_err());
    assert!(dust_extinction_ratio(&c, 1.0 / 3.3, u.r_v).is_ok());
    assert!(dust_extinction_ratio(&c, 1.0 / x, 0.0).is_err());
}
