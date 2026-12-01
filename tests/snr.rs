//! Fixture replay and independent properties of the CCD signal-to-noise equation.

mod common;

use core::str::FromStr;

use ricemath_astro_obs::snr::{exposure_time, limiting_source_rate, signal_to_noise};
use ricemath_astro_obs::{Error, Float};

fn replay<T: Float + FromStr>() {
    let r = common::replay::<T, _>("signal_to_noise", |_, _, a| {
        signal_to_noise(a[0], a[1], a[2], a[3], a[4], a[5])
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (28, 21));
    let r = common::replay::<T, _>("exposure_time", |_, _, a| {
        exposure_time(a[0], a[1], a[2], a[3], a[4], a[5])
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (28, 21));
    let r = common::replay::<T, _>("limiting_source_rate", |_, _, a| {
        limiting_source_rate(a[0], a[1], a[2], a[3], a[4], a[5])
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (26, 21));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

fn properties<T: Float>() {
    let source = T::from(100);
    let sky = T::from(20);
    let dark = T::ONE / T::from(100);
    let read = T::from(5);
    let pixels = T::from(25);
    let exposure = T::from(300);
    for wanted in [T::from(3), T::from(10), T::from(100)] {
        let time = exposure_time(wanted, source, sky, dark, read, pixels).unwrap();
        let got = signal_to_noise(source, sky, dark, read, pixels, time).unwrap();
        assert!((got - wanted).abs() <= T::from(32) * T::EPSILON * wanted);
        let rate = limiting_source_rate(wanted, exposure, sky, dark, read, pixels).unwrap();
        let got = signal_to_noise(rate, sky, dark, read, pixels, exposure).unwrap();
        assert!((got - wanted).abs() <= T::from(32) * T::EPSILON * wanted);
    }

    let ratio = signal_to_noise(source, T::ZERO, T::ZERO, T::ZERO, pixels, exposure).unwrap();
    let expected = (source * exposure).sqrt();
    assert!((ratio - expected).abs() <= T::from(4) * T::EPSILON * expected);
    let doubled =
        signal_to_noise(source, T::ZERO, T::ZERO, T::ZERO, pixels, T::TWO * exposure).unwrap();
    assert!((doubled - T::TWO.sqrt() * ratio).abs() <= T::from(4) * T::EPSILON * doubled);

    let ratio = signal_to_noise(source, sky, dark, read, pixels, exposure).unwrap();
    let longer = signal_to_noise(source, sky, dark, read, pixels, T::TWO * exposure).unwrap();
    let noisier = signal_to_noise(source, sky, dark, T::TWO * read, pixels, exposure).unwrap();
    assert!(longer > ratio);
    assert!(noisier < ratio);
    assert!(matches!(
        signal_to_noise(T::ZERO, T::ZERO, T::ZERO, T::ZERO, T::from(4), T::from(10)),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        exposure_time(T::from(10), T::ZERO, sky, dark, read, pixels),
        Err(Error::InvalidInput {
            name: "source_rate",
            ..
        })
    ));
}

#[test]
fn properties_f64() {
    properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
}
