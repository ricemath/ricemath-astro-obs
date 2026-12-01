//! Magnitude fixture replays (routes O and X) and independent properties (route P).

mod common;

use ricemath_astro_obs::magnitude::{
    absolute_magnitude, count_rate, distance_from_modulus, distance_modulus,
    flux_ratio_from_magnitude, magnitude_from_flux_ratio, magnitude_per_pixel, magnitude_sum,
};
use ricemath_astro_obs::{Error, Float};

fn replay<T: Float + core::str::FromStr>(counts: [(usize, usize); 8]) {
    let reports = [
        common::replay::<T, _>("magnitude_from_flux_ratio", |_, _, a| {
            magnitude_from_flux_ratio(a[0])
        }),
        common::replay::<T, _>("flux_ratio_from_magnitude", |_, _, a| {
            flux_ratio_from_magnitude(a[0])
        }),
        common::replay::<T, _>("magnitude_sum", |_, _, a| magnitude_sum(a[0], a[1])),
        common::replay::<T, _>("distance_modulus", |_, _, a| distance_modulus(a[0])),
        common::replay::<T, _>("distance_from_modulus", |_, _, a| {
            distance_from_modulus(a[0])
        }),
        common::replay::<T, _>("absolute_magnitude", |_, _, a| {
            absolute_magnitude(a[0], a[1])
        }),
        common::replay::<T, _>("magnitude_per_pixel", |_, _, a| {
            magnitude_per_pixel(a[0], a[1])
        }),
        common::replay::<T, _>("count_rate", |_, _, a| count_rate(a[0], a[1])),
    ];
    for (report, expected) in reports.into_iter().zip(counts) {
        let r = report.unwrap();
        assert_eq!((r.rows, r.error_rows), expected);
    }
}

#[test]
fn replay_f64() {
    replay::<f64>([
        (14, 4),
        (16, 4),
        (17, 6),
        (13, 4),
        (13, 4),
        (13, 7),
        (12, 7),
        (13, 6),
    ]);
}

#[test]
fn replay_f32() {
    replay::<f32>([
        (14, 5),
        (14, 5),
        (17, 6),
        (13, 4),
        (13, 5),
        (13, 7),
        (12, 7),
        (13, 7),
    ]);
}

fn properties<T: Float>() {
    let million = T::from(1000) * T::from(1000);
    for x in [T::ONE / million, T::HALF, T::TWO, million] {
        let ratio = flux_ratio_from_magnitude(magnitude_from_flux_ratio(x).unwrap()).unwrap();
        assert!((ratio - x).abs() <= T::from(16) * T::EPSILON * x);
        let distance = distance_from_modulus(distance_modulus(x).unwrap()).unwrap();
        assert!((distance - x).abs() <= T::from(16) * T::EPSILON * x, "distance x={x} got={distance}, error/eps={}", ((distance - x).abs() / (T::EPSILON * x)));
    }
    for m in [-T::from(5), T::ZERO, T::from(12)] {
        let want = m - T::from(5) * T::HALF * T::TWO.log10();
        let sum = magnitude_sum(m, m).unwrap();
        assert!((sum - want).abs() <= T::from(8) * T::EPSILON * m.abs().max(T::ONE));
        let absolute = absolute_magnitude(m, T::from(10)).unwrap();
        assert!((absolute - m).abs() <= T::from(4) * T::EPSILON * m.abs().max(T::ONE));
        for n in [m - T::ONE, m, m + T::ONE] {
            let forward = magnitude_sum(m, n).unwrap();
            let reverse = magnitude_sum(n, m).unwrap();
            assert_eq!(forward.to_f64().to_bits(), reverse.to_f64().to_bits());
            assert!(forward < m && forward < n);
        }
    }
}

#[test]
fn properties_f64() {
    properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
}

#[test]
fn errors_and_validation_order() {
    assert!(matches!(
        flux_ratio_from_magnitude(-800.0_f64),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        magnitude_from_flux_ratio(0.0_f64),
        Err(Error::InvalidInput { name: "ratio", .. })
    ));
    assert!(matches!(
        absolute_magnitude(f64::NAN, -1.0),
        Err(Error::InvalidInput {
            name: "magnitude",
            ..
        })
    ));
    assert!(matches!(
        magnitude_sum(f64::NAN, f64::INFINITY),
        Err(Error::InvalidInput {
            name: "magnitude_1",
            ..
        })
    ));
    assert!(matches!(
        magnitude_per_pixel(f64::NAN, -1.0),
        Err(Error::InvalidInput {
            name: "surface_brightness",
            ..
        })
    ));
    assert!(matches!(
        count_rate(f64::NAN, f64::INFINITY),
        Err(Error::InvalidInput {
            name: "magnitude",
            ..
        })
    ));
}
