//! Boundary tests for refraction, horizon and plate-scale code: exact limits, signed zero and
//! the index-above-2 branch. Each test fails when the named comparison or operator is changed.

use core::f64::consts::{FRAC_PI_2, PI};
use ricemath_astro_obs::{
    Error, Float, diffraction_limit, hour_angle_at_zenith_distance, parallactic_angle,
    refraction_from_apparent, refraction_from_true,
};

/// The float near `target` (up to 4 steps away) for which `check` holds, if any.
fn nearby(target: f64, check: impl Fn(f64) -> bool) -> Option<f64> {
    let base = target.to_bits();
    (0..9_u64)
        .map(|k| f64::from_bits(base - 4 + k))
        .find(|&candidate| check(candidate))
}

#[test]
fn parallactic_angle_at_zenith_has_no_value() {
    // x and y are both zero: the angle has no direction.
    let result = parallactic_angle(0.0_f64, 0.5, 0.5);
    assert!(matches!(result, Err(Error::NoValue { .. })));
}

#[test]
fn hour_angle_unreachable_zenith_distance_has_no_value() {
    // hav h below 0.
    assert!(matches!(
        hour_angle_at_zenith_distance(0.1_f64, 0.0, 0.5),
        Err(Error::NoValue { .. })
    ));
    // hav h above 1.
    assert!(matches!(
        hour_angle_at_zenith_distance(PI, 0.0, 0.5),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn hour_angle_with_hav_exactly_one_is_pi() {
    // zenith = pi, latitude = declination = 0: hav h is exactly 1.
    let h = hour_angle_at_zenith_distance(PI, 0.0_f64, 0.0).unwrap();
    assert_eq!(h.to_bits(), PI.to_bits());
}

#[test]
fn diffraction_limit_above_one_has_no_value() {
    assert!(matches!(
        diffraction_limit(1.0_f64, 1.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn diffraction_limit_with_sine_exactly_one_is_half_pi() {
    let airy = <f64 as Float>::AIRY_FIRST_ZERO;
    let ratio = nearby(1.0 / airy, |r| (airy * r).to_bits() == 1.0_f64.to_bits())
        .expect("a ratio with sine exactly 1 exists");
    let angle = diffraction_limit(ratio, 1.0_f64).unwrap();
    assert!((angle - FRAC_PI_2).abs() < 1e-7);
}

#[test]
fn refraction_from_apparent_negative_zero_is_positive_zero() {
    let r = refraction_from_apparent(-0.0_f64, 1.000_293).unwrap();
    assert_eq!(r.to_bits(), 0.0_f64.to_bits());
    let r = refraction_from_apparent(0.0_f64, 1.000_293).unwrap();
    assert_eq!(r.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn refraction_from_apparent_no_ray_above_one() {
    // index * sin(z) = 2 here.
    assert!(matches!(
        refraction_from_apparent(FRAC_PI_2, 2.0_f64),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn refraction_from_apparent_index_times_sine_exactly_one() {
    let z = 1.0_f64;
    let s = z.sin();
    let index = nearby(1.0 / s, |n| (n * s).to_bits() == 1.0_f64.to_bits())
        .expect("an index with n sin z exactly 1 exists");
    let r = refraction_from_apparent(z, index).unwrap();
    // The true zenith distance is pi/2 (grazing ray).
    assert!((r - (FRAC_PI_2 - z)).abs() < 1e-7);
}

#[test]
fn refraction_from_true_large_index_inverts_apparent() {
    for &(za, n) in &[(0.3_f64, 2.5_f64), (0.3, 3.0), (0.2, 2.0), (0.09, 10.0)] {
        let r = refraction_from_apparent(za, n).unwrap();
        let back = refraction_from_true(za + r, n).unwrap();
        assert!((back - r).abs() < 1e-12, "n = {n}: {back} vs {r}");
    }
}

#[test]
fn refraction_from_true_index_two_matches_apparent() {
    // Index exactly 2: the two branches are equal mathematically; the bits must match the
    // inverse of the apparent-zenith function to a few ulps.
    let za = 0.5_f64;
    let r = refraction_from_apparent(za, 2.0).unwrap();
    let back = refraction_from_true(za + r, 2.0).unwrap();
    assert!((back - r).abs() < 4.0 * f64::EPSILON * r.abs());
}

#[test]
fn refraction_from_true_index_two_uses_the_large_index_form() {
    // Where the two forms differ in the last bit, index 2 must give the large-index form
    // (`n * sqrt((1 - v)(1 + v))`); below 2 the other form,
    // n^2 - sin^2 z = (n - 1)(n + 1) + cos^2 z, is used.
    let n = 2.0_f64;
    let mut differing = 0_u32;
    for k in 1..200_u32 {
        let z = f64::from(k) * 0.0078;
        let v = libm::sin(z) / n;
        let c = libm::cos(z);
        let numer = v * (n - 1.0) * (n + 1.0);
        let below = libm::asin(numer / (libm::sqrt((n - 1.0) * (n + 1.0) + c * c) + c));
        let above = libm::asin(numer / (n * libm::sqrt((1.0 - v) * (1.0 + v)) + c));
        if below.to_bits() != above.to_bits() {
            differing += 1;
            let got = refraction_from_true(z, n).unwrap();
            assert_eq!(got.to_bits(), above.to_bits(), "z = {z:?}");
        }
    }
    assert!(differing > 0);
}
