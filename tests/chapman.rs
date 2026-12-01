//! Tests of the airmass of an exponential (isothermal) spherical atmosphere: the replay of
//! every fixture row (routes O and X) and the properties of the Chapman integral (route P).

mod common;

use ricemath_astro_obs::airmass::airmass_plane_parallel;
use ricemath_astro_obs::chapman::airmass_exponential;
use ricemath_astro_obs::Error;

/// `(rows, error rows)` of `airmass_exponential` in `values.tsv` and in `values_f32.tsv`.
const COUNTS: (usize, usize) = (46, 7);

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("airmass_exponential", |_, _, a| {
        airmass_exponential(a[0], a[1])
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), COUNTS);
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("airmass_exponential", |_, _, a| {
        airmass_exponential(a[0], a[1])
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), COUNTS);
}

/// Route P: at the zenith the airmass is exactly 1.
#[test]
fn zenith_is_one() {
    for r in [0.01_f64, 758.0, 1e6] {
        assert_eq!(airmass_exponential(0.0, r), Ok(1.0), "r={r}");
    }
}

/// Route P: for `r = 758` the result rises with the zenith distance and lies between 1 and
/// the plane-parallel airmass.
#[test]
fn rises_and_stays_between_one_and_secant() {
    let mut last = 0.0_f64;
    for j in 0..=31 {
        let z = f64::from(j) * 0.05;
        let x = airmass_exponential(z, 758.0).unwrap();
        let p = airmass_plane_parallel(z).unwrap();
        assert!(x > last, "z={z}: {x} not above {last}");
        assert!(x >= 1.0, "z={z}: {x}");
        assert!(x <= p, "z={z}: {x} above sec z = {p}");
        last = x;
    }
}

/// Route P: a large radius ratio tends to `sec z`.
#[test]
fn large_radius_ratio_tends_to_secant() {
    for z in [0.3_f64, 1.0] {
        let x = airmass_exponential(z, 1e8).unwrap();
        let p = airmass_plane_parallel(z).unwrap();
        assert!(
            (x - p).abs() <= 1e-6 * p,
            "z={z}: {x} vs sec z = {p}"
        );
    }
}

/// Route P: at the horizon a large radius ratio is near `sqrt(pi r / 2)`.
#[test]
fn horizon_is_near_the_chapman_asymptote() {
    let z = core::f64::consts::FRAC_PI_2;
    let r = 1e6_f64;
    let x = airmass_exponential(z, r).unwrap();
    let want = (core::f64::consts::PI * r / 2.0).sqrt();
    assert!(
        (x - want).abs() <= 1e-3 * want,
        "got {x}, sqrt(pi r / 2) = {want}"
    );
}

/// Route P: `f32` agrees with `f64` to 16 units of `f32::EPSILON`.
#[test]
fn f32_agrees_with_f64() {
    for z in [0.2_f32, 1.0, 1.5] {
        let narrow = f64::from(airmass_exponential(z, 758.0).unwrap());
        let wide = airmass_exponential(f64::from(z), 758.0).unwrap();
        assert!(
            (narrow - wide).abs() <= 16.0 * f64::from(f32::EPSILON) * wide,
            "z={z}: f32 {narrow} f64 {wide}"
        );
    }
}

/// Route P: a radius ratio of 0 is rejected, and the error names that argument.
#[test]
fn zero_radius_ratio_is_invalid() {
    assert!(matches!(
        airmass_exponential(0.0_f64, 0.0),
        Err(Error::InvalidInput {
            name: "radius_ratio",
            ..
        })
    ));
}
