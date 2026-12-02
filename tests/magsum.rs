//! Magnitude extension fixtures (O, X) and inverse and sum properties (P).

use core::str::FromStr;
use ricemath_astro_obs::magnitude::{
    absolute_magnitude, apparent_magnitude, magnitude_error_from_snr, magnitude_per_pixel,
    magnitude_sum, magnitude_total, surface_brightness,
};
use ricemath_astro_obs::{Error, Float};

fn evaluate<T: Float>(name: &str, args: &[T]) -> Result<T, Error> {
    match (name, args) {
        ("magnitude_total", a) => magnitude_total(a),
        ("surface_brightness", &[m, area]) => surface_brightness(m, area),
        ("apparent_magnitude", &[m, distance]) => apparent_magnitude(m, distance),
        ("magnitude_error_from_snr", &[snr]) => magnitude_error_from_snr(snr),
        _ => panic!("unknown fixture function or wrong arity"),
    }
}

fn check_values<T: Float>(got: T, cells: [&str; 4], line: &str) -> bool {
    let [o, scale, k, x] = cells;
    let got = got.to_f64();
    let o: f64 = o.parse().unwrap();
    let scale: f64 = scale.parse().unwrap();
    let k: f64 = k.parse().unwrap();
    assert!(got.is_finite() && o.is_finite() && scale >= 0.0);
    let bound = k * T::EPSILON.to_f64() * scale;
    if scale.to_bits() == 0 {
        assert_eq!(got.to_bits(), o.to_bits(), "{line}");
    } else {
        assert!((got - o).abs() <= bound, "{line}: got {got}");
    }
    if x == "-" {
        return false;
    }
    let x: f64 = x.parse().unwrap();
    assert!(
        (got - x).abs() <= bound + (x - o).abs(),
        "{line}: got {got}"
    );
    true
}

fn replay<T: Float + FromStr>(text: &str) {
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    let expected = [
        "function", "variant", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "error", "o",
        "scale", "k", "x",
    ];
    assert_eq!(
        lines.next().unwrap().split('\t').collect::<Vec<_>>(),
        expected
    );
    let mut counts = [(0, 0, 0); 4];
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let [
            name,
            variant,
            a1,
            a2,
            a3,
            a4,
            a5,
            a6,
            a7,
            a8,
            error,
            o,
            scale,
            k,
            x,
        ] = fields.as_slice()
        else {
            panic!("bad row: {line}");
        };
        assert_eq!(*variant, "-");
        let args: Vec<T> = [a1, a2, a3, a4, a5, a6, a7, a8]
            .into_iter()
            .filter(|a| **a != "-")
            .map(|a| a.parse().ok().unwrap())
            .collect();
        let index = [
            "magnitude_total",
            "surface_brightness",
            "apparent_magnitude",
            "magnitude_error_from_snr",
        ]
        .iter()
        .position(|n| n == name)
        .unwrap();
        let count = counts.get_mut(index).unwrap();
        count.0 += 1;
        let got = evaluate(name, &args);
        if let Some(want) = error.strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput {name, ..}) if name == want),
                "{line}: {got:?}"
            );
            count.1 += 1;
            continue;
        }
        if *error == "NoValue" {
            assert!(matches!(got, Err(Error::NoValue { .. })), "{line}");
            count.1 += 1;
            continue;
        }
        assert_eq!(*error, "-");
        if check_values(got.unwrap(), [o, scale, k, x], line) {
            count.2 += 1;
        }
    }
    assert_eq!(counts, [(11, 5, 5), (14, 8, 6), (14, 8, 6), (11, 5, 6)]);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/magsum.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/magsum_f32.tsv"));
}

fn properties<T: Float>() {
    let g = T::from(5) * T::HALF;
    for m in [
        -T::from(300),
        -T::from(5),
        T::ZERO,
        T::from(12),
        T::from(300),
    ] {
        assert_eq!(
            magnitude_total(&[m]).unwrap().to_f64().to_bits(),
            m.to_f64().to_bits()
        );
        for n in [m - T::from(40), m, m + T::from(40)] {
            let got = magnitude_total(&[m, n]).unwrap();
            assert_eq!(
                got.to_f64().to_bits(),
                magnitude_sum(m, n).unwrap().to_f64().to_bits()
            );
        }
        for n in [1_u16, 2, 4, 8] {
            let input = vec![m; usize::from(n)];
            let term = g * T::from(n).log10();
            let got = magnitude_total(&input).unwrap();
            assert!((got - (m - term)).abs() <= T::from(16) * T::EPSILON * (m.abs() + term));
        }
        for area in [T::ONE / T::from(100), T::ONE, T::from(4), T::from(100)] {
            let term = g * area.log10();
            let surface = surface_brightness(m, area).unwrap();
            let pixel = magnitude_per_pixel(m, area).unwrap();
            let bound = T::from(8) * T::EPSILON * (m.abs() + term.abs());
            assert!((magnitude_per_pixel(surface, area).unwrap() - m).abs() <= bound);
            assert!((surface_brightness(pixel, area).unwrap() - m).abs() <= bound);
        }
        for distance in [T::ONE / T::from(10), T::ONE, T::from(10), T::from(1000)] {
            let term = T::from(5) * distance.log10() - T::from(5);
            let apparent = apparent_magnitude(m, distance).unwrap();
            let absolute = absolute_magnitude(m, distance).unwrap();
            let bound = T::from(8) * T::EPSILON * (m.abs() + term.abs());
            assert!((absolute_magnitude(apparent, distance).unwrap() - m).abs() <= bound);
            assert!((apparent_magnitude(absolute, distance).unwrap() - m).abs() <= bound);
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
fn extremes_and_validation_order() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            magnitude_total(&[0.0, bad]),
            Err(Error::InvalidInput {
                name: "magnitudes",
                ..
            })
        ));
        assert!(matches!(
            surface_brightness(bad, 0.0),
            Err(Error::InvalidInput {
                name: "magnitude",
                ..
            })
        ));
        assert!(matches!(
            apparent_magnitude(bad, 0.0),
            Err(Error::InvalidInput {
                name: "absolute",
                ..
            })
        ));
    }
    assert_eq!(
        magnitude_total(&[-f64::MAX, f64::MAX]).unwrap().to_bits(),
        (-f64::MAX).to_bits()
    );
    assert_eq!(
        magnitude_total(&[f64::MAX, -f64::MAX]).unwrap().to_bits(),
        (-f64::MAX).to_bits()
    );
    assert!(matches!(
        magnitude_error_from_snr(f64::from_bits(1)),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        magnitude_error_from_snr(f32::from_bits(1)),
        Err(Error::NoValue { .. })
    ));
    assert!(magnitude_error_from_snr(f64::MAX).unwrap() > 0.0);
    assert!(magnitude_error_from_snr(f32::MAX).unwrap() > 0.0);
}
