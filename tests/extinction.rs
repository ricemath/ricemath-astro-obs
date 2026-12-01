//! Extinction fixture replay (routes O and X) and inverse and line-fit properties (route P).

mod common;

use core::str::FromStr;

use ricemath_astro_obs::extinction::{
    extinction_from_optical_depth, extra_atmospheric_magnitude, langley_fit, observed_magnitude,
    optical_depth_from_extinction, transmission,
};
use ricemath_astro_obs::{Error, Float, LineFit};

fn pick<T: Float>(line: &LineFit<T>, field: &str) -> Result<T, Error> {
    match field {
        "slope" => Ok(line.slope),
        "intercept" => Ok(line.intercept),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn replay<T: Float + FromStr>(counts: [(usize, usize); 6]) {
    let reports = [
        common::replay::<T, _>("observed_magnitude", |_, _, a| {
            observed_magnitude(a[0], a[1], a[2])
        })
        .unwrap(),
        common::replay::<T, _>("extra_atmospheric_magnitude", |_, _, a| {
            extra_atmospheric_magnitude(a[0], a[1], a[2])
        })
        .unwrap(),
        common::replay::<T, _>("transmission", |_, _, a| transmission(a[0], a[1])).unwrap(),
        common::replay::<T, _>("extinction_from_optical_depth", |_, _, a| {
            extinction_from_optical_depth(a[0])
        })
        .unwrap(),
        common::replay::<T, _>("optical_depth_from_extinction", |_, _, a| {
            optical_depth_from_extinction(a[0])
        })
        .unwrap(),
        common::replay::<T, _>("langley_fit", |_, field, a| {
            let n = a.len() / 2;
            langley_fit(&a[..n], &a[n..]).and_then(|line| pick(&line, field))
        })
        .unwrap(),
    ];
    assert_eq!(reports.map(|r| (r.rows, r.error_rows)), counts);
}

#[test]
fn replay_f64() {
    replay::<f64>([(73, 9), (74, 9), (30, 6), (10, 3), (10, 3), (16, 4)]);
}

#[test]
fn replay_f32() {
    replay::<f32>([(73, 9), (74, 9), (29, 6), (10, 3), (10, 3), (16, 4)]);
}

fn inverse_properties<T: Float>() {
    for m in [-T::ONE, T::from(25) * T::HALF] {
        for k in [T::ONE / T::from(10), T::from(3) / T::from(10)] {
            for x in [T::ONE, T::from(27) / T::from(10)] {
                let observed = observed_magnitude(m, k, x).unwrap();
                let restored = extra_atmospheric_magnitude(observed, k, x).unwrap();
                let bound = T::from(4) * T::EPSILON * m.abs().max(k * x);
                assert!((restored - m).abs() <= bound);
            }
        }
    }
    for tau in [T::ZERO, T::ONE / T::from(10), T::ONE, T::TWO] {
        let k = extinction_from_optical_depth(tau).unwrap();
        let restored = optical_depth_from_extinction(k).unwrap();
        assert!((restored - tau).abs() <= T::from(4) * T::EPSILON);
        for x in [T::ZERO, T::ONE, T::from(27) / T::from(10)] {
            let got = transmission(tau, x).unwrap().to_f64();
            let want = libm::pow(10.0, -0.4 * k.to_f64() * x.to_f64());
            assert!((got - want).abs() <= 8.0 * T::EPSILON.to_f64());
        }
    }
}

fn line_properties<T: Float>() {
    let x = [
        T::ONE,
        T::TWO,
        T::from(3),
        T::from(4),
        T::from(5),
        T::from(6),
    ];
    let slope = T::ONE / T::from(5);
    let intercept = T::from(12);
    let y = x.map(|v| intercept + slope * v);
    let mut reverse_x = x;
    let mut reverse_y = y;
    reverse_x.reverse();
    reverse_y.reverse();
    for (airmass, magnitude) in [(&x, &y), (&reverse_x, &reverse_y)] {
        let line = langley_fit(airmass, magnitude).unwrap();
        assert!((line.slope - slope).abs() <= T::from(64) * T::EPSILON);
        assert!((line.intercept - intercept).abs() <= T::from(64) * T::EPSILON);
    }
}

fn fit_errors<T: Float>() {
    let x = [T::ONE, T::TWO, T::from(3)];
    let y = [T::ZERO; 6];
    assert!(matches!(
        langley_fit(&x[..3], &y[..2]),
        Err(Error::InvalidInput {
            name: "magnitude",
            ..
        })
    ));
    assert!(matches!(
        langley_fit(&x[..1], &y[..1]),
        Err(Error::InvalidInput {
            name: "airmass",
            ..
        })
    ));
    assert!(matches!(
        langley_fit(&[], &[T::ONE]),
        Err(Error::InvalidInput {
            name: "magnitude",
            ..
        })
    ));
    assert!(matches!(
        langley_fit::<T>(&[], &[]),
        Err(Error::InvalidInput {
            name: "airmass",
            ..
        })
    ));
    assert!(matches!(
        langley_fit(&[T::ONE; 3], &y[..3]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        langley_fit(&[T::ONE / T::from(10); 6], &y),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        langley_fit(&[T::ONE, T::NAN], &[T::NAN, T::ONE]),
        Err(Error::InvalidInput {
            name: "airmass",
            ..
        })
    ));
    assert!(matches!(
        langley_fit(&x[..2], &[T::NAN, T::ONE]),
        Err(Error::InvalidInput {
            name: "magnitude",
            ..
        })
    ));
    // Airmass values in a fit may be negative; only scalar airmass is constrained.
    let negative = langley_fit(&[-T::ONE, T::ONE], &[T::ONE, T::from(3)]).unwrap();
    assert!((negative.slope - T::ONE).abs() <= T::EPSILON);
    assert!((negative.intercept - T::TWO).abs() <= T::EPSILON);
}

#[test]
fn route_p_f64() {
    inverse_properties::<f64>();
    line_properties::<f64>();
    fit_errors::<f64>();
}

#[test]
fn route_p_f32() {
    inverse_properties::<f32>();
    line_properties::<f32>();
    fit_errors::<f32>();
}

#[test]
fn boundary_and_result_checks() {
    assert_eq!(transmission(f64::MAX, f64::MAX), Ok(0.0));
    assert_eq!(transmission(0.0_f32, f32::MAX), Ok(1.0));
    assert_eq!(observed_magnitude(12.0_f64, -0.5, 2.0), Ok(11.0));
    assert!(matches!(
        observed_magnitude(f64::NAN, f64::NAN, -1.0),
        Err(Error::InvalidInput {
            name: "magnitude",
            ..
        })
    ));
    assert!(matches!(
        extra_atmospheric_magnitude(0.0_f64, f64::NAN, -1.0),
        Err(Error::InvalidInput {
            name: "coefficient",
            ..
        })
    ));
    assert!(matches!(
        observed_magnitude(f64::MAX, f64::MAX, 2.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        extra_atmospheric_magnitude(-f64::MAX, f64::MAX, 2.0),
        Err(Error::NoValue { .. })
    ));
    let tau = -0.5_f64;
    let k = extinction_from_optical_depth(tau).unwrap();
    assert!((optical_depth_from_extinction(k).unwrap() - tau).abs() <= 4.0 * f64::EPSILON);
    assert!(matches!(
        pick(
            &LineFit {
                slope: 0.0,
                intercept: 0.0
            },
            "other"
        ),
        Err(Error::NoValue { reason: "field" })
    ));
}
