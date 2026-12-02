//! Independent replay and properties of the extended CCD equation.

use core::str::FromStr;
use ricemath_astro_obs::snr::{
    exposure_time, exposure_time_ccd, limiting_source_rate, limiting_source_rate_ccd,
    signal_to_noise, signal_to_noise_ccd,
};
use ricemath_astro_obs::{Error, Float};

fn call<T: Float>(name: &str, a: [T; 8]) -> Result<T, Error> {
    let [a, b, c, d, e, f, g, h] = a;
    match name {
        "signal_to_noise_ccd" => signal_to_noise_ccd(a, b, c, d, e, f, g, h),
        "exposure_time_ccd" => exposure_time_ccd(a, b, c, d, e, f, g, h),
        "limiting_source_rate_ccd" => limiting_source_rate_ccd(a, b, c, d, e, f, g, h),
        _ => Err(Error::NoValue {
            reason: "unknown fixture function",
        }),
    }
}

fn replay<T: Float + FromStr>(text: &str)
where
    T::Err: core::fmt::Debug,
{
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\ta8\terror\to\tscale\tk\tx")
    );
    let mut counts = [0; 3];
    for line in lines {
        let cells: Vec<_> = line.split('\t').collect();
        let [name, variant, a, b, c, d, e, f, g, h, error, o, scale, k, x] = cells.as_slice()
        else {
            assert_eq!(cells.len(), 15, "malformed fixture row: {line}");
            return;
        };
        assert_eq!(*variant, "-");
        let args = [a, b, c, d, e, f, g, h].map(|s| s.parse::<T>().unwrap());
        let got = call(name, args);
        let count = match *name {
            "signal_to_noise_ccd" => counts.get_mut(0),
            "exposure_time_ccd" => counts.get_mut(1),
            "limiting_source_rate_ccd" => counts.get_mut(2),
            _ => None,
        }
        .unwrap();
        *count += 1;
        if *error != "-" {
            if let Some(want) = error.strip_prefix("InvalidInput:") {
                assert!(
                    matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                    "{line}: {got:?}"
                );
            } else {
                assert_eq!(*error, "NoValue");
                assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}");
            }
            continue;
        }
        let y = got.unwrap().to_f64();
        let o = o.parse::<f64>().unwrap();
        let bound = k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale.parse::<f64>().unwrap();
        assert!((y - o).abs() <= bound, "route O: {line}: {y}");
        if *x != "-" {
            let x = x.parse::<f64>().unwrap();
            assert!(
                (y - x).abs() <= bound + (x - o).abs(),
                "route X: {line}: {y}"
            );
        }
    }
    assert!(counts.into_iter().all(|n| n >= 11));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/ccdeq.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/ccdeq_f32.tsv"));
}

fn properties<T: Float>() {
    let (s, b, d, r, n, t) = (
        T::from(100),
        T::from(20),
        T::ONE / T::from(100),
        T::from(5),
        T::from(25),
        T::from(300),
    );
    for (actual, expected) in [
        (
            signal_to_noise_ccd(s, b, d, r, T::ZERO, n, T::MAX, t).unwrap(),
            signal_to_noise(s, b, d, r, n, t).unwrap(),
        ),
        (
            exposure_time_ccd(T::from(10), s, b, d, r, T::ZERO, n, T::MAX).unwrap(),
            exposure_time(T::from(10), s, b, d, r, n).unwrap(),
        ),
        (
            limiting_source_rate_ccd(T::from(10), t, b, d, r, T::ZERO, n, T::MAX).unwrap(),
            limiting_source_rate(T::from(10), t, b, d, r, n).unwrap(),
        ),
    ] {
        assert_eq!(actual.to_f64().to_bits(), expected.to_f64().to_bits());
    }
    for g in [T::ZERO, T::from(3)] {
        for sky in [n, n * T::from(1000), T::MAX] {
            let ratio = signal_to_noise_ccd(s, b, d, r, g, n, sky, t).unwrap();
            for (actual, expected) in [
                (exposure_time_ccd(ratio, s, b, d, r, g, n, sky).unwrap(), t),
                (
                    limiting_source_rate_ccd(ratio, t, b, d, r, g, n, sky).unwrap(),
                    s,
                ),
            ] {
                assert!((actual - expected).abs() <= T::from(64) * T::EPSILON * expected.abs());
            }
        }
    }
    assert!(
        signal_to_noise_ccd(s, b, d, r, T::ONE, n, n, t).unwrap()
            < signal_to_noise_ccd(s, b, d, r, T::ONE, n, n * T::TWO, t).unwrap()
    );
    assert!(
        signal_to_noise_ccd(s, b, d, r, T::ONE, n, n, t).unwrap()
            < signal_to_noise_ccd(s, b, d, r, T::ZERO, n, n, t).unwrap()
    );
    assert!(matches!(
        signal_to_noise_ccd(s, b, d, r, -T::ONE, n, T::NAN, T::ZERO),
        Err(Error::InvalidInput {
            name: "digitization_noise",
            ..
        })
    ));
    assert!(matches!(
        signal_to_noise_ccd(s, b, d, r, T::ZERO, T::MAX, T::ONE, T::ZERO),
        Err(Error::InvalidInput {
            name: "exposure",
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
