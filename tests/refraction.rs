//! Tests of plane-parallel refraction (Snell's law), differential refraction and the `tan z`
//! series: the replay of every fixture row with the routes O and X, and properties (route P).

mod common;

use ricemath_astro_obs::Error;
use ricemath_astro_obs::refraction::{
    differential_refraction, refraction_from_apparent, refraction_from_true, refraction_tan_series,
};

/// `(rows, error rows)` of `refraction_from_apparent`, `refraction_from_true`,
/// `differential_refraction` and `refraction_tan_series`.
const COUNTS_F64: [(usize, usize); 4] = [(72, 28), (76, 6), (159, 9), (155, 11)];
const COUNTS_F32: [(usize, usize); 4] = [(70, 28), (72, 6), (159, 9), (155, 11)];

/// Route P: as the index grows, the apparent zenith tends to zero without squaring the index.
#[test]
fn true_refraction_at_large_index_approaches_true_zenith() {
    let z64 = 0.5_f64;
    let r64 = refraction_from_true(z64, 1e200).unwrap();
    assert!((r64 - z64).abs() <= 4.0 * f64::EPSILON);
    let z32 = 0.5_f32;
    let r32 = refraction_from_true(z32, 1e20).unwrap();
    assert!((r32 - z32).abs() <= 4.0 * f32::EPSILON);
}

#[test]
fn replay_f64() {
    let apparent = common::replay::<f64, _>("refraction_from_apparent", |_, _, a| {
        refraction_from_apparent(a[0], a[1])
    })
    .unwrap();
    let true_z = common::replay::<f64, _>("refraction_from_true", |_, _, a| {
        refraction_from_true(a[0], a[1])
    })
    .unwrap();
    let differential = common::replay::<f64, _>("differential_refraction", |_, _, a| {
        differential_refraction(a[0], a[1], a[2])
    })
    .unwrap();
    let series = common::replay::<f64, _>("refraction_tan_series", |_, _, a| {
        refraction_tan_series(a[0], a[1], a[2])
    })
    .unwrap();
    assert_eq!(
        [
            (apparent.rows, apparent.error_rows),
            (true_z.rows, true_z.error_rows),
            (differential.rows, differential.error_rows),
            (series.rows, series.error_rows),
        ],
        COUNTS_F64
    );
}

#[test]
fn replay_f32() {
    let apparent = common::replay::<f32, _>("refraction_from_apparent", |_, _, a| {
        refraction_from_apparent(a[0], a[1])
    })
    .unwrap();
    let true_z = common::replay::<f32, _>("refraction_from_true", |_, _, a| {
        refraction_from_true(a[0], a[1])
    })
    .unwrap();
    let differential = common::replay::<f32, _>("differential_refraction", |_, _, a| {
        differential_refraction(a[0], a[1], a[2])
    })
    .unwrap();
    let series = common::replay::<f32, _>("refraction_tan_series", |_, _, a| {
        refraction_tan_series(a[0], a[1], a[2])
    })
    .unwrap();
    assert_eq!(
        [
            (apparent.rows, apparent.error_rows),
            (true_z.rows, true_z.error_rows),
            (differential.rows, differential.error_rows),
            (series.rows, series.error_rows),
        ],
        COUNTS_F32
    );
}

/// Route P: `refraction_from_true(z + R, n)` returns the `R` of `refraction_from_apparent`.
#[test]
fn true_zenith_returns_the_apparent_refraction() {
    let n = 1.000_293_f64;
    for z in [0.1_f64, 0.5, 1.0, 1.4] {
        let r = refraction_from_apparent(z, n).unwrap();
        let back = refraction_from_true(z + r, n).unwrap();
        assert!((back - r).abs() <= 1e-15, "z={z}: {r} {back}");
    }
}

/// Route P: both refractions are 0 at the zenith and for an index of 1.
#[test]
fn zenith_and_unit_index_are_exact_zero() {
    for n in [1.0_f64, 1.000_293, 1.5] {
        assert_eq!(refraction_from_apparent(0.0, n), Ok(0.0));
        assert_eq!(refraction_from_true(0.0, n), Ok(0.0));
    }
    for z in [0.0_f64, 0.1, 1.0, 1.5, core::f64::consts::FRAC_PI_2] {
        assert_eq!(refraction_from_apparent(z, 1.0), Ok(0.0));
        assert_eq!(refraction_from_true(z, 1.0), Ok(0.0));
    }
}

/// Route P: `refraction_from_apparent` rises with the zenith distance.
#[test]
fn apparent_refraction_rises_with_zenith() {
    let n = 1.000_293_f64;
    let steps = [
        0.0_f64, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5,
    ];
    let mut previous = refraction_from_apparent(steps[0], n).unwrap();
    assert_eq!(previous, 0.0);
    for z in steps.into_iter().skip(1) {
        let r = refraction_from_apparent(z, n).unwrap();
        assert!(r > previous, "z={z}: {r} <= {previous}");
        previous = r;
    }
}

/// Route P: the differential refraction is the difference of two true-zenith refractions and
/// changes sign when the indices are swapped.
#[test]
fn differential_is_the_difference_and_changes_sign() {
    let n1 = 1.000_293_f64;
    let n2 = 1.000_3_f64;
    for z in [0.0_f64, 0.1, 0.5, 1.0, 1.4, 1.5] {
        let d = differential_refraction(z, n1, n2).unwrap();
        let diff = refraction_from_true(z, n2).unwrap() - refraction_from_true(z, n1).unwrap();
        assert!((d - diff).abs() <= 1e-17, "z={z}: {d} {diff}");
        let swapped = differential_refraction(z, n2, n1).unwrap();
        if z == 0.0 {
            assert_eq!(d, 0.0);
            assert_eq!(swapped, 0.0);
        } else {
            assert!(d > 0.0 && swapped < 0.0, "z={z}: {d} {swapped}");
        }
    }
}

/// Route P: the series is linear in `a` and `b` within 4 eps.
#[test]
fn tan_series_is_linear_in_the_coefficients() {
    let samples = [
        (0.1_f64, 0.000_283, -3.2e-7),
        (0.5, 1.0, -0.5),
        (1.0, -1.0, 0.25),
        (1.2, 0.000_283, 1.0),
        (1.5, 1.0, 0.0),
    ];
    for (z, a, b) in samples {
        let ab = refraction_tan_series(z, a, b).unwrap();
        let only_a = refraction_tan_series(z, a, 0.0).unwrap();
        let only_b = refraction_tan_series(z, 0.0, b).unwrap();
        let err = (only_a + only_b - ab).abs();
        let scale = 1.0_f64 + ab.abs();
        assert!(
            err <= 4.0 * f64::EPSILON * scale,
            "z={z} a={a} b={b}: err={err} ab={ab}"
        );
    }
}

/// Route P: no ray when `n sin z > 1`, and an index below 1 names `"index"`.
#[test]
fn no_ray_and_a_low_index() {
    assert!(matches!(
        refraction_from_apparent(1.5_f64, 1.5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        refraction_from_apparent(1.5_f64, 0.99),
        Err(Error::InvalidInput { name: "index", .. })
    ));
}
