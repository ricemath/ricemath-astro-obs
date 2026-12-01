//! Tests of the AB and ST magnitude systems and of the conversion between `f_nu` and
//! `f_lambda`: the replay of every fixture row with the routes O and X, and properties
//! (route P).

mod common;

use ricemath_astro_obs::Error;
use ricemath_astro_obs::fluxdensity::{
    ab_magnitude, flux_density_from_ab, flux_density_from_st, flux_lambda_from_nu,
    flux_nu_from_lambda, st_magnitude,
};

/// `(rows, error rows)` of the six functions, in signature order, for `f64` and for `f32`.
const COUNTS: [(usize, usize); 6] = [(10, 4), (10, 3), (8, 4), (8, 3), (19, 7), (23, 7)];

#[test]
fn replay_f64() {
    let ab = common::replay::<f64, _>("ab_magnitude", |_, _, a| ab_magnitude(a[0])).unwrap();
    let from_ab =
        common::replay::<f64, _>("flux_density_from_ab", |_, _, a| flux_density_from_ab(a[0]))
            .unwrap();
    let st = common::replay::<f64, _>("st_magnitude", |_, _, a| st_magnitude(a[0])).unwrap();
    let from_st =
        common::replay::<f64, _>("flux_density_from_st", |_, _, a| flux_density_from_st(a[0]))
            .unwrap();
    let nu = common::replay::<f64, _>("flux_nu_from_lambda", |_, _, a| {
        flux_nu_from_lambda(a[0], a[1])
    })
    .unwrap();
    let lam = common::replay::<f64, _>("flux_lambda_from_nu", |_, _, a| {
        flux_lambda_from_nu(a[0], a[1])
    })
    .unwrap();
    assert_eq!(
        [
            (ab.rows, ab.error_rows),
            (from_ab.rows, from_ab.error_rows),
            (st.rows, st.error_rows),
            (from_st.rows, from_st.error_rows),
            (nu.rows, nu.error_rows),
            (lam.rows, lam.error_rows),
        ],
        COUNTS
    );
}

#[test]
fn replay_f32() {
    let ab = common::replay::<f32, _>("ab_magnitude", |_, _, a| ab_magnitude(a[0])).unwrap();
    let from_ab =
        common::replay::<f32, _>("flux_density_from_ab", |_, _, a| flux_density_from_ab(a[0]))
            .unwrap();
    let st = common::replay::<f32, _>("st_magnitude", |_, _, a| st_magnitude(a[0])).unwrap();
    let from_st =
        common::replay::<f32, _>("flux_density_from_st", |_, _, a| flux_density_from_st(a[0]))
            .unwrap();
    let nu = common::replay::<f32, _>("flux_nu_from_lambda", |_, _, a| {
        flux_nu_from_lambda(a[0], a[1])
    })
    .unwrap();
    let lam = common::replay::<f32, _>("flux_lambda_from_nu", |_, _, a| {
        flux_lambda_from_nu(a[0], a[1])
    })
    .unwrap();
    assert_eq!(
        [
            (ab.rows, ab.error_rows),
            (from_ab.rows, from_ab.error_rows),
            (st.rows, st.error_rows),
            (from_st.rows, from_st.error_rows),
            (nu.rows, nu.error_rows),
            (lam.rows, lam.error_rows),
        ],
        COUNTS
    );
}

/// Route P: each pair is inverse on the fluxes named for this row.
#[test]
fn pairs_are_inverse() {
    for f in [1e-6_f64, 1.0, 3631.0] {
        let back = flux_density_from_ab(ab_magnitude(f).unwrap()).unwrap();
        assert!(
            (back - f).abs() <= 32.0 * f64::EPSILON * f,
            "ab f={f}: {back}"
        );
    }
    for f in [1e-17_f64, 3.6e-9] {
        let back = flux_density_from_st(st_magnitude(f).unwrap()).unwrap();
        assert!(
            (back - f).abs() <= 32.0 * f64::EPSILON * f,
            "st f={f}: {back}"
        );
    }
    for f in [-2e-16_f64, -0.5, 0.0, 1e-6, 1.0, 3631.0] {
        for l in [1.0_f64, 912.0, 5_500.0, 22_000.0, 1e8] {
            let nu = flux_nu_from_lambda(f, l).unwrap();
            let back = flux_lambda_from_nu(nu, l).unwrap();
            assert!(
                (back - f).abs() <= 8.0 * f64::EPSILON * f.abs(),
                "f={f} l={l}: {back}"
            );
        }
    }
}

/// Route P: 3630.78 Jy is AB magnitude 0 within 1e-5.
#[test]
fn ab_of_3630_78_is_near_zero() {
    let m = ab_magnitude(3630.78_f64).unwrap();
    assert!(m.abs() <= 1e-5, "{m}");
}

/// Route P: a flux ten times larger is 2.5 magnitudes brighter, for AB and for ST.
#[test]
fn ten_times_the_flux_is_2_5_brighter() {
    for f in [1e-6_f64, 1.0, 3631.0] {
        let m = ab_magnitude(f).unwrap();
        let m10 = ab_magnitude(f * 10.0).unwrap();
        assert!(
            (m - m10 - 2.5).abs() <= 16.0 * f64::EPSILON,
            "ab f={f}: {m} {m10}"
        );
    }
    for f in [1e-17_f64, 3.6e-9] {
        let m = st_magnitude(f).unwrap();
        let m10 = st_magnitude(f * 10.0).unwrap();
        assert!(
            (m - m10 - 2.5).abs() <= 16.0 * f64::EPSILON,
            "st f={f}: {m} {m10}"
        );
    }
}

/// Route P: a negative flux density keeps its sign through the conversion.
#[test]
fn negative_flux_density_gives_a_negative_result() {
    let nu = flux_nu_from_lambda(-2e-16_f64, 5_500.0).unwrap();
    assert!(nu < 0.0, "{nu}");
    let lam = flux_lambda_from_nu(-0.5_f64, 5_500.0).unwrap();
    assert!(lam < 0.0, "{lam}");
}

/// Route P: a rejected input is named, and the first argument is checked first.
#[test]
fn input_errors_name_the_argument() {
    assert!(matches!(
        ab_magnitude(0.0_f64),
        Err(Error::InvalidInput {
            name: "flux_density",
            ..
        })
    ));
    assert!(matches!(
        flux_nu_from_lambda(1.0_f64, -1.0),
        Err(Error::InvalidInput {
            name: "wavelength",
            ..
        })
    ));
    assert!(matches!(
        flux_lambda_from_nu(1.0_f64, -1.0),
        Err(Error::InvalidInput {
            name: "wavelength",
            ..
        })
    ));
    assert!(matches!(
        flux_nu_from_lambda(f64::NAN, -1.0),
        Err(Error::InvalidInput {
            name: "flux_density",
            ..
        })
    ));
    assert!(matches!(
        flux_density_from_ab(f64::INFINITY),
        Err(Error::InvalidInput {
            name: "magnitude",
            ..
        })
    ));
    assert!(matches!(
        flux_density_from_st(f64::NEG_INFINITY),
        Err(Error::InvalidInput {
            name: "magnitude",
            ..
        })
    ));
}

/// A magnitude bright enough that `exp` overflows has no finite flux density.
#[test]
fn overflow_has_no_value() {
    assert!(matches!(
        flux_density_from_ab(-800.0_f64),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        flux_density_from_st(-800.0_f64),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        flux_nu_from_lambda(f64::MAX, f64::MAX),
        Err(Error::NoValue { .. })
    ));
}
