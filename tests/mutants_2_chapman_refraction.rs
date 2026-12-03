//! Regression tests for exact shell-refraction boundaries and unreachable sky positions.

use ricemath_astro_obs::refraction::{refraction_shell_from_apparent, refraction_shell_from_true};
use ricemath_astro_obs::{Error, hour_angle_at_zenith_distance};

#[test]
fn unreachable_hour_angle_preserves_the_geometric_error_reason() {
    // Given distances outside both ends of the reachable interval, when inverted,
    // then the geometric error remains distinguishable from a nonfinite calculation.
    for z in [0.1_f64, core::f64::consts::PI] {
        assert_eq!(
            hour_angle_at_zenith_distance(z, 0.0, 0.5),
            Err(Error::NoValue {
                reason: "the object never reaches this zenith distance, or is always beyond it",
            })
        );
    }
}

#[test]
fn shell_apparent_negative_zero_returns_positive_zero() {
    // Given a ray at signed-zero zenith, when refracted, then the exact result is +0.
    let r = refraction_shell_from_apparent(-0.0_f64, 2.0, 1.0).unwrap();
    assert_eq!(r.to_bits(), 0.0_f64.to_bits());
    let r = refraction_shell_from_apparent(-0.0_f32, 2.0, 1.0).unwrap();
    assert_eq!(r.to_bits(), 0.0_f32.to_bits());
}

#[test]
fn shell_grazing_outgoing_ray_is_allowed() {
    // Given R/H = 1 and n = 2, the top outgoing sine at pi/2 is exactly 1.
    // When refraction is evaluated, then asin(1) - asin(1/2) = pi/3.
    let r = refraction_shell_from_apparent(core::f64::consts::FRAC_PI_2, 2.0, 1.0).unwrap();
    assert!((r - core::f64::consts::PI / 3.0).abs() <= 4.0 * f64::EPSILON);
    let r = refraction_shell_from_apparent(core::f32::consts::FRAC_PI_2, 2.0, 1.0).unwrap();
    assert!((r - core::f32::consts::PI / 3.0).abs() <= 4.0 * f32::EPSILON);
}

#[test]
fn shell_true_identity_and_signed_zero_are_exact() {
    // Given vacuum or a zenith ray, when inverted, then refraction is exactly +0.
    for (z, n) in [(0.5_f64, 1.0), (-0.0, 2.0)] {
        let r = refraction_shell_from_true(z, n, 1.0).unwrap();
        assert_eq!(r.to_bits(), 0.0_f64.to_bits());
    }
    for (z, n) in [(0.5_f32, 1.0), (-0.0, 2.0)] {
        let r = refraction_shell_from_true(z, n, 1.0).unwrap();
        assert_eq!(r.to_bits(), 0.0_f32.to_bits());
    }
}

#[test]
fn chapman_selected_fixture_is_correctly_rounded() {
    // Given the generated moderate-angle reference, when evaluated, then rounding agrees
    // with the independent oracle; no implementation formula is repeated here.
    let row: Vec<_> = include_str!("fixtures/values.tsv")
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|row| {
            row.first() == Some(&"airmass_exponential") && row[2] == "1.3" && row[3] == "758.0"
        })
        .expect("the selected generated reference exists");
    let z: f64 = row[2].parse().unwrap();
    let r: f64 = row[3].parse().unwrap();
    let oracle: f64 = row[11].parse().unwrap();
    let got = ricemath_astro_obs::airmass_exponential(z, r).unwrap();
    assert_eq!(got.to_bits(), oracle.to_bits());
}

#[test]
fn shell_true_bisection_stops_when_midpoint_rounds_to_upper_bound() {
    // Given a tiny normal interval, when its last midpoint rounds to the upper bound,
    // then the documented bisection stops and retains the previous lower bound.
    let z = 4.0 * f64::MIN_POSITIVE;
    let r = refraction_shell_from_true(z, f64::from_bits(1.0_f64.to_bits() + 1), 1.0).unwrap();
    assert_eq!(r.to_bits(), 2);
    let z = 4.0 * f32::MIN_POSITIVE;
    let r = refraction_shell_from_true(z, f32::from_bits(1.0_f32.to_bits() + 1), 1.0).unwrap();
    assert_eq!(r.to_bits(), 2);
}
