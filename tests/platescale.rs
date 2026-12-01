//! Plate-scale fixture replays (routes O and X) and inverse and limit properties (route P).

mod common;

use ricemath_astro_obs::platescale::{
    angular_size, diffraction_limit, focal_plane_angle, focal_plane_offset, plate_scale,
    size_from_angle,
};
use ricemath_astro_obs::{Error, Float};

fn replay<T: Float + core::str::FromStr>() {
    let r = common::replay::<T, _>("plate_scale", |_, _, a| plate_scale(a[0])).unwrap();
    assert_eq!((r.rows, r.error_rows), (8, 4));
    let r = common::replay::<T, _>("angular_size", |_, _, a| angular_size(a[0], a[1])).unwrap();
    assert_eq!((r.rows, r.error_rows), (22, 7));
    let r =
        common::replay::<T, _>("size_from_angle", |_, _, a| size_from_angle(a[0], a[1])).unwrap();
    assert_eq!((r.rows, r.error_rows), (21, 7));
    let r = common::replay::<T, _>("focal_plane_angle", |_, _, a| focal_plane_angle(a[0], a[1]))
        .unwrap();
    assert_eq!((r.rows, r.error_rows), (17, 7));
    let r = common::replay::<T, _>("focal_plane_offset", |_, _, a| {
        focal_plane_offset(a[0], a[1])
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (21, 7));
    let r = common::replay::<T, _>("diffraction_limit", |_, _, a| diffraction_limit(a[0], a[1]))
        .unwrap();
    assert_eq!((r.rows, r.error_rows), (20, 10));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

fn inverse_pairs<T: Float>() {
    let focal_length = T::from(2000);
    let tolerance = T::from(16) * T::EPSILON;
    for size in [
        T::ONE / T::from(1000) / T::from(1000),
        T::from(36),
        focal_length,
    ] {
        let angle = angular_size(size, focal_length).unwrap();
        let restored = size_from_angle(angle, focal_length).unwrap();
        assert!((restored - size).abs() <= tolerance * size);
    }
    for offset in [-T::from(50), T::from(10)] {
        let angle = focal_plane_angle(offset, focal_length).unwrap();
        let restored = focal_plane_offset(angle, focal_length).unwrap();
        assert!((restored - offset).abs() <= tolerance * offset.abs());
    }
}

#[test]
fn inverse_pairs_f64() {
    inverse_pairs::<f64>();
}

#[test]
fn inverse_pairs_f32() {
    inverse_pairs::<f32>();
}

#[test]
fn small_angle_and_axis_scale() {
    let size = 1e-6_f64;
    let angle = angular_size(size, 1.0).unwrap();
    assert!((angle - size).abs() <= 1e-12 * size);
    for focal_length in [1.0_f64, 2000.0] {
        assert_eq!(
            plate_scale(focal_length).unwrap().to_bits(),
            (1.0 / focal_length).to_bits()
        );
    }
}

#[test]
fn diffraction_small_angle_and_no_ring() {
    let expected = 1.219_669_891_266_504_5 * 5.5e-7 / 8.2;
    let angle = diffraction_limit(5.5e-7_f64, 8.2).unwrap();
    assert!((angle - expected).abs() <= 1e-12 * expected);
    assert!(matches!(
        diffraction_limit(0.21_f64, 0.1),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn focal_plane_offset_excludes_both_right_angles() {
    for angle in [-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2] {
        assert!(matches!(
            focal_plane_offset(angle, 1.0),
            Err(Error::InvalidInput { name: "angle", .. })
        ));
    }
}

#[test]
fn input_errors_follow_argument_order() {
    assert!(matches!(
        angular_size(-1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "size", .. })
    ));
    assert!(matches!(
        size_from_angle(f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        focal_plane_angle(f64::INFINITY, 0.0),
        Err(Error::InvalidInput { name: "offset", .. })
    ));
    assert!(matches!(
        focal_plane_offset(f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        diffraction_limit(0.0_f64, 0.0),
        Err(Error::InvalidInput {
            name: "wavelength",
            ..
        })
    ));
}
