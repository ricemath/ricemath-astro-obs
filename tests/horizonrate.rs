//! Horizon rate oracle replay and geometry properties.

use ricemath_astro_obs::horizon::{
    parallactic_angle, parallactic_angle_rate, zenith_distance, zenith_distance_rate,
};

#[test]
fn meridian_and_symmetries() {
    for latitude in [-1.0_f64, 0.0, 0.7, 1.4] {
        for declination in [-0.8_f64, 0.2, 1.2] {
            assert_eq!(
                zenith_distance_rate(0.0, declination, latitude)
                    .unwrap()
                    .to_bits(),
                0.0_f64.to_bits()
            );
            for h in [1e-6, 0.2, 1.0, 2.8] {
                let z = zenith_distance_rate(h, declination, latitude).unwrap();
                let q = parallactic_angle_rate(h, declination, latitude).unwrap();
                assert_eq!(
                    zenith_distance_rate(-h, declination, latitude)
                        .unwrap()
                        .to_bits(),
                    (-z).to_bits()
                );
                assert_eq!(
                    parallactic_angle_rate(-h, declination, latitude)
                        .unwrap()
                        .to_bits(),
                    q.to_bits()
                );
                assert!(z.abs() <= latitude.cos() + 16.0 * f64::EPSILON);
            }
        }
    }
}

#[test]
fn central_differences() {
    for h in [0.1_f64, 0.6, 1.7, 2.8] {
        for dec in [-0.8_f64, 0.2, 1.2] {
            for lat in [-1.0_f64, 0.0, 0.7, 1.4] {
                let step = 1e-6;
                for (rate, plus, minus) in [
                    (
                        zenith_distance_rate(h, dec, lat),
                        zenith_distance(h + step, dec, lat),
                        zenith_distance(h - step, dec, lat),
                    ),
                    (
                        parallactic_angle_rate(h, dec, lat),
                        parallactic_angle(h + step, dec, lat),
                        parallactic_angle(h - step, dec, lat),
                    ),
                ] {
                    let rate = rate.unwrap();
                    let diff = (plus.unwrap() - minus.unwrap()) / (2.0 * step);
                    assert!(
                        (rate - diff).abs() <= 1e-6 * rate.abs(),
                        "{h} {dec} {lat}: {rate} {diff}"
                    );
                }
            }
        }
    }
}

fn check_value<T: ricemath_astro_obs::Float>(got: T, cells: [&str; 4], line: &str) {
    let [o, scale, k, x] = cells;
    let got = got.to_f64();
    let [o, scale, k] = [o, scale, k].map(|v| v.parse::<f64>().unwrap());
    let bound = k * T::EPSILON.to_f64() * scale;
    assert!(got.is_finite() && scale.is_finite() && scale >= 0.0 && k >= 1.0);
    assert!((got - o).abs() <= bound, "{line}: got {got}, bound {bound}");
    assert_ne!(x, "-", "missing independent derivative: {line}");
    let x: f64 = x.parse().unwrap();
    assert!((o - x).abs() <= 2.0 * f64::EPSILON * scale, "{line}");
    assert!((got - x).abs() <= bound + (x - o).abs(), "{line}");
}

fn replay<T: ricemath_astro_obs::Float + core::str::FromStr>(text: &str) {
    use ricemath_astro_obs::Error;
    let mut counts = [(0, 0, 0); 2];
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        if line.starts_with("function\t") {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        let [
            name,
            variant,
            h,
            dec,
            lat,
            blanks @ ..,
            error,
            o,
            scale,
            k,
            x,
        ] = fields.as_slice()
        else {
            panic!("bad row: {line}")
        };
        assert_eq!(*variant, "-");
        assert_eq!(*blanks, ["-"; 5]);
        let [h, dec, lat] = [h, dec, lat].map(|a| a.parse::<T>().ok().unwrap());
        let (index, got) = match *name {
            "zenith_distance_rate" => (0, zenith_distance_rate(h, dec, lat)),
            "parallactic_angle_rate" => (1, parallactic_angle_rate(h, dec, lat)),
            _ => panic!("unknown function: {line}"),
        };
        let counts = counts.get_mut(index).unwrap();
        if let Some(want) = error.strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: {got:?}"
            );
            counts.1 += 1;
        } else if *error == "NoValue" {
            assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}");
            counts.2 += 1;
        } else {
            assert_eq!(*error, "-");
            check_value(got.unwrap(), [o, scale, k, x], line);
            counts.0 += 1;
        }
    }
    for (values, invalid, no_value) in counts {
        assert!(values >= 29 && invalid >= 14 && no_value >= 2);
    }
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/horizonrate.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/horizonrate_f32.tsv"));
}

#[test]
fn validation_order_and_extremes() {
    use ricemath_astro_obs::Error;
    for rate in [zenith_distance_rate::<f64>, parallactic_angle_rate::<f64>] {
        for (args, want) in [
            ([f64::NAN, f64::INFINITY, f64::NAN], "hour_angle"),
            ([0.0, f64::NAN, f64::INFINITY], "declination"),
            ([0.0, 0.0, f64::NAN], "latitude"),
        ] {
            let [h, dec, lat] = args;
            assert!(
                matches!(rate(h, dec, lat), Err(Error::InvalidInput {name, ..}) if name == want)
            );
        }
        assert!(rate(f64::MAX, 0.2, 0.7).unwrap().is_finite());
        assert!(matches!(rate(0.0, 0.7, 0.7), Err(Error::NoValue { .. })));
        assert!(matches!(
            rate(f64::from_bits(1), 0.0, 0.0),
            Err(Error::NoValue { .. })
        ));
    }
}
