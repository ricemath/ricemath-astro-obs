//! Tests of the zenith distance, the parallactic angle and the hour angle at a zenith
//! distance: the replay of every fixture row with the routes O and X, and properties (route P).

mod common;

use ricemath_astro_obs::Error;
use ricemath_astro_obs::horizon::{
    hour_angle_at_zenith_distance, parallactic_angle, zenith_distance,
};

/// `(rows, error rows)` of `zenith_distance`, `parallactic_angle` and
/// `hour_angle_at_zenith_distance`.
const COUNTS_F64: [(usize, usize); 3] = [(177, 9), (157, 9), (210, 142)];
const COUNTS_F32: [(usize, usize); 3] = [(177, 9), (157, 9), (210, 142)];

#[test]
fn replay_f64() {
    let zenith = common::replay::<f64, _>("zenith_distance", |_, _, a| {
        zenith_distance(a[0], a[1], a[2])
    })
    .unwrap();
    let parallactic = common::replay::<f64, _>("parallactic_angle", |_, _, a| {
        parallactic_angle(a[0], a[1], a[2])
    })
    .unwrap();
    let hour = common::replay::<f64, _>("hour_angle_at_zenith_distance", |_, _, a| {
        hour_angle_at_zenith_distance(a[0], a[1], a[2])
    })
    .unwrap();
    assert_eq!(
        [
            (zenith.rows, zenith.error_rows),
            (parallactic.rows, parallactic.error_rows),
            (hour.rows, hour.error_rows),
        ],
        COUNTS_F64
    );
}

#[test]
fn replay_f32() {
    let zenith = common::replay::<f32, _>("zenith_distance", |_, _, a| {
        zenith_distance(a[0], a[1], a[2])
    })
    .unwrap();
    let parallactic = common::replay::<f32, _>("parallactic_angle", |_, _, a| {
        parallactic_angle(a[0], a[1], a[2])
    })
    .unwrap();
    let hour = common::replay::<f32, _>("hour_angle_at_zenith_distance", |_, _, a| {
        hour_angle_at_zenith_distance(a[0], a[1], a[2])
    })
    .unwrap();
    assert_eq!(
        [
            (zenith.rows, zenith.error_rows),
            (parallactic.rows, parallactic.error_rows),
            (hour.rows, hour.error_rows),
        ],
        COUNTS_F32
    );
}

/// Route P: the hour angle at a zenith distance inverts `zenith_distance`.
#[test]
fn inverse_hour_angle_returns_the_zenith_distance() {
    let dec = 0.5_f64;
    let lat = 0.6981_f64;
    for zenith in [0.3_f64, 0.9, 1.2] {
        let hour = hour_angle_at_zenith_distance(zenith, dec, lat).unwrap();
        let back = zenith_distance(hour, dec, lat).unwrap();
        assert!(
            (back - zenith).abs() <= 1e-12,
            "z={zenith}: h={hour} back={back}"
        );
    }
}

/// Route P: the zenith distance is even in the hour angle and the parallactic angle is odd
/// (bit for bit). At the meridian the zenith distance is `|latitude - declination|` and the
/// parallactic angle is 0 or pi.
#[test]
fn symmetry_and_the_meridian() {
    let dec = 0.5_f64;
    let lat = 0.6981_f64;
    for hour in [0.3_f64, 1.2, 3.0] {
        let west = zenith_distance(hour, dec, lat).unwrap();
        let east = zenith_distance(-hour, dec, lat).unwrap();
        assert_eq!(west.to_bits(), east.to_bits(), "h={hour}");
        let west_q = parallactic_angle(hour, dec, lat).unwrap();
        let east_q = parallactic_angle(-hour, dec, lat).unwrap();
        assert_eq!(east_q.to_bits(), (-west_q).to_bits(), "h={hour}");
    }
    // `lat > dec` gives a parallactic angle of 0; `lat < dec` gives pi.
    for (dec, lat) in [
        (0.5_f64, 0.6981_f64),
        (0.5, -0.5),
        (0.0, 0.6981),
        (0.5, 0.0),
    ] {
        let zenith = zenith_distance(0.0, dec, lat).unwrap();
        let want = (lat - dec).abs();
        assert!(
            (zenith - want).abs() <= 4.0 * f64::EPSILON,
            "dec={dec} lat={lat}: {zenith} {want}"
        );
        let angle = parallactic_angle(0.0, dec, lat).unwrap();
        let bits = angle.to_bits();
        assert!(
            bits == 0.0_f64.to_bits() || bits == core::f64::consts::PI.to_bits(),
            "dec={dec} lat={lat}: {angle}"
        );
    }
}

/// Route P: `f32` agrees with `f64` on a 3 by 3 by 3 grid away from the zenith.
#[test]
fn f32_agrees_with_f64_away_from_the_zenith() {
    let bound = 16.0 * f64::from(f32::EPSILON);
    let hours = [0.3_f32, 1.2, 3.0];
    let declinations = [-0.3_f32, 0.5, 1.2];
    let latitudes = [-0.5_f32, 0.0, 0.6981];
    for hour in hours {
        for dec in declinations {
            for lat in latitudes {
                let narrow = f64::from(zenith_distance(hour, dec, lat).unwrap());
                let wide =
                    zenith_distance(f64::from(hour), f64::from(dec), f64::from(lat)).unwrap();
                assert!(
                    (narrow - wide).abs() <= bound,
                    "z h={hour} dec={dec} lat={lat}"
                );
                let narrow = f64::from(parallactic_angle(hour, dec, lat).unwrap());
                let wide =
                    parallactic_angle(f64::from(hour), f64::from(dec), f64::from(lat)).unwrap();
                assert!(
                    (narrow - wide).abs() <= bound,
                    "q h={hour} dec={dec} lat={lat}: {narrow} {wide}"
                );
            }
        }
    }
    let zeniths = [1.0_f32, 1.3, 1.5];
    let declinations = [-0.3_f32, 0.0, 0.5];
    for zenith in zeniths {
        for dec in declinations {
            for lat in latitudes {
                let narrow = f64::from(hour_angle_at_zenith_distance(zenith, dec, lat).unwrap());
                let wide = hour_angle_at_zenith_distance(
                    f64::from(zenith),
                    f64::from(dec),
                    f64::from(lat),
                )
                .unwrap();
                assert!(
                    (narrow - wide).abs() <= bound,
                    "h z={zenith} dec={dec} lat={lat}: {narrow} {wide}"
                );
            }
        }
    }
}

/// Route P: an object that never reaches the zenith distance has no hour angle, and a
/// latitude outside `[-pi/2, pi/2]` names `"latitude"`.
#[test]
fn unreachable_zenith_distance_and_a_bad_latitude() {
    assert!(matches!(
        hour_angle_at_zenith_distance(0.1_f64, -1.2, 0.6981),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        zenith_distance(0.3_f64, 0.5, 1.6),
        Err(Error::InvalidInput {
            name: "latitude",
            ..
        })
    ));
    assert!(matches!(
        parallactic_angle(0.3_f64, 0.5, 1.6),
        Err(Error::InvalidInput {
            name: "latitude",
            ..
        })
    ));
    assert!(matches!(
        hour_angle_at_zenith_distance(1.0_f64, 0.5, 1.6),
        Err(Error::InvalidInput {
            name: "latitude",
            ..
        })
    ));
}
