//! Horizon rate oracle replay and geometry properties.

use ricemath_astro_obs::horizon::{
    parallactic_angle, parallactic_angle_rate, zenith_distance, zenith_distance_rate,
};

#[test]
fn meridian_and_symmetries() {
    for latitude in [-1.0_f64, 0.0, 0.7, 1.4] {
        for declination in [-0.8_f64, 0.2, 1.2] {
            assert_eq!(zenith_distance_rate(0.0, declination, latitude).unwrap().to_bits(), 0.0_f64.to_bits());
            for h in [1e-6, 0.2, 1.0, 2.8] {
                let z = zenith_distance_rate(h, declination, latitude).unwrap();
                let q = parallactic_angle_rate(h, declination, latitude).unwrap();
                assert_eq!(zenith_distance_rate(-h, declination, latitude).unwrap().to_bits(), (-z).to_bits());
                assert_eq!(parallactic_angle_rate(-h, declination, latitude).unwrap().to_bits(), q.to_bits());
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
                    (zenith_distance_rate(h, dec, lat), zenith_distance(h + step, dec, lat), zenith_distance(h - step, dec, lat)),
                    (parallactic_angle_rate(h, dec, lat), parallactic_angle(h + step, dec, lat), parallactic_angle(h - step, dec, lat)),
                ] {
                    let rate = rate.unwrap();
                    let diff = (plus.unwrap() - minus.unwrap()) / (2.0 * step);
                    assert!((rate - diff).abs() <= 1e-6 * rate.abs(), "{h} {dec} {lat}: {rate} {diff}");
                }
            }
        }
    }
}
