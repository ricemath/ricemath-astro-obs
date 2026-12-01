//! Tests of the airmass of a plane-parallel and of a homogeneous spherical atmosphere (seed):
//! the replay of every fixture row with the routes O and X, and properties (route P).

mod common;

use ricemath_astro_obs::airmass::{airmass_plane_parallel, airmass_spherical};
use ricemath_astro_obs::{Error, Float};

/// `(rows, error rows)` of `airmass_plane_parallel` and `airmass_spherical`.
const COUNTS_F64: [(usize, usize); 2] = [(19, 5), (157, 7)];
const COUNTS_F32: [(usize, usize); 2] = [(19, 6), (157, 22)];

#[test]
fn replay_f64() {
    let p = common::replay::<f64, _>("airmass_plane_parallel", |_, _, a| {
        airmass_plane_parallel(a[0])
    })
    .unwrap();
    let s = common::replay::<f64, _>("airmass_spherical", |_, _, a| airmass_spherical(a[0], a[1]))
        .unwrap();
    assert_eq!([(p.rows, p.error_rows), (s.rows, s.error_rows)], COUNTS_F64);
}

#[test]
fn replay_f32() {
    let p = common::replay::<f32, _>("airmass_plane_parallel", |_, _, a| {
        airmass_plane_parallel(a[0])
    })
    .unwrap();
    let s = common::replay::<f32, _>("airmass_spherical", |_, _, a| airmass_spherical(a[0], a[1]))
        .unwrap();
    assert_eq!([(p.rows, p.error_rows), (s.rows, s.error_rows)], COUNTS_F32);
}

/// Route P: both rise with the zenith distance, the spherical airmass is at most `sec z`, and
/// it comes near `sec z` as the radius ratio rises.
#[test]
fn rising_and_below_the_plane_parallel_airmass() {
    let mut last = (0.0_f64, 0.0_f64);
    for j in 0..157 {
        let z = f64::from(j) * 0.01;
        let p = airmass_plane_parallel(z).unwrap();
        let s = airmass_spherical(z, 758.0).unwrap();
        assert!(p >= last.0 && s >= last.1, "z={z}");
        assert!(s <= p * (1.0 + 4.0 * f64::EPSILON), "z={z}: {s} {p}");
        last = (p, s);
    }
    for z in [0.3_f64, 1.0, 1.5] {
        let p = airmass_plane_parallel(z).unwrap();
        let s = airmass_spherical(z, 1e12).unwrap();
        assert!((s - p).abs() <= 1e-9 * p, "z={z}: {s} {p}");
    }
}

/// Route P: at the horizon the chord is `sqrt(2 r + 1)`, and a shift of the observer does not
/// matter: the result depends on `z` and `r` only. The f32 results agree with f64.
#[test]
fn horizon_and_f32_agrees() {
    for r in [1.0_f64, 4.0, 758.0, 1e6] {
        let x = airmass_spherical(<f64 as Float>::FRAC_PI_2, r).unwrap();
        let want = (2.0 * r + 1.0).sqrt();
        assert!(
            (x - want).abs() <= 1e-15 * r + 4.0 * f64::EPSILON * want,
            "r={r}"
        );
    }
    for z in [0.0_f32, 0.2, 0.9, 1.4, 1.57] {
        for r in [10.0_f32, 758.0] {
            let a = f64::from(airmass_spherical(z, r).unwrap());
            let b = airmass_spherical(f64::from(z), f64::from(r)).unwrap();
            assert!(
                (a - b).abs() <= 8.0 * f64::from(f32::EPSILON) * b,
                "z={z} r={r}"
            );
        }
    }
}

#[test]
fn input_errors_name_the_argument() {
    assert!(matches!(
        airmass_plane_parallel(-0.1_f64),
        Err(Error::InvalidInput { name: "zenith", .. })
    ));
    assert!(matches!(
        airmass_spherical(0.5_f64, -1.0),
        Err(Error::InvalidInput {
            name: "radius_ratio",
            ..
        })
    ));
    assert!(matches!(
        airmass_spherical(f32::NAN, -1.0),
        Err(Error::InvalidInput { name: "zenith", .. })
    ));
}
