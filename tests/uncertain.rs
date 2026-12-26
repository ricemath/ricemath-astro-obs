//! Tests of the uncertain calls (`_u`, `_u_f32`, `_propagate`) of airmass, chapman, extinction,
//! fluxdensity, magnitude, ozone, platescale and refraction: the replay of `tests/data/uncertain_reference.tsv` (mpmath, 50 digits), the value
//! bits, exact inputs, `near_limit`, the correlation matrix checks and a fixed-seed Monte Carlo run.

use std::fs;

use ricemath_astro_obs::airmass::*;
use ricemath_astro_obs::chapman::*;
use ricemath_astro_obs::extinction::*;
use ricemath_astro_obs::fluxdensity::*;
use ricemath_astro_obs::magnitude::*;
use ricemath_astro_obs::ozone::*;
use ricemath_astro_obs::platescale::*;
use ricemath_astro_obs::refraction::*;
use ricemath_astro_obs::seeing::*;
use ricemath_astro_obs::snr::*;
use ricemath_astro_obs::uncertain::{Measured, Propagated, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn gradient(name: &str, v: &[f64]) -> Vec<f64> {
    macro_rules! g {
        ($f:ident, $n:literal) => {{
            let a: [f64; $n] = v.try_into().unwrap();
            $f(a, [0.0; $n], None).unwrap().gradient.to_vec()
        }};
    }
    match name {
        "airmass_plane_parallel" => g!(airmass_plane_parallel_propagate, 1),
        "airmass_spherical" => g!(airmass_spherical_propagate, 2),
        "airmass_exponential" => g!(airmass_exponential_propagate, 2),
        "observed_magnitude" => g!(observed_magnitude_propagate, 3),
        "extra_atmospheric_magnitude" => g!(extra_atmospheric_magnitude_propagate, 3),
        "transmission" => g!(transmission_propagate, 2),
        "extinction_from_optical_depth" => g!(extinction_from_optical_depth_propagate, 1),
        "optical_depth_from_extinction" => g!(optical_depth_from_extinction_propagate, 1),
        "optical_depth_power_law" => g!(optical_depth_power_law_propagate, 4),
        "angstrom_exponent" => g!(angstrom_exponent_propagate, 4),
        "rayleigh_optical_depth" => g!(rayleigh_optical_depth_propagate, 5),
        "ab_magnitude" => g!(ab_magnitude_propagate, 1),
        "flux_density_from_ab" => g!(flux_density_from_ab_propagate, 1),
        "st_magnitude" => g!(st_magnitude_propagate, 1),
        "flux_density_from_st" => g!(flux_density_from_st_propagate, 1),
        "surface_brightness" => g!(surface_brightness_propagate, 2),
        "apparent_magnitude" => g!(apparent_magnitude_propagate, 2),
        "magnitude_error_from_snr" => g!(magnitude_error_from_snr_propagate, 1),
        "ozone_column_from_dobson" => g!(ozone_column_from_dobson_propagate, 1),
        "ozone_optical_depth" => g!(ozone_optical_depth_propagate, 2),
        "ozone_extinction_magnitude" => g!(ozone_extinction_magnitude_propagate, 2),
        "plate_scale" => g!(plate_scale_propagate, 1),
        "angular_size" => g!(angular_size_propagate, 2),
        "size_from_angle" => g!(size_from_angle_propagate, 2),
        "focal_plane_angle" => g!(focal_plane_angle_propagate, 2),
        "focal_plane_offset" => g!(focal_plane_offset_propagate, 2),
        "diffraction_limit" => g!(diffraction_limit_propagate, 2),
        "refraction_from_apparent" => g!(refraction_from_apparent_propagate, 2),
        "refraction_from_true" => g!(refraction_from_true_propagate, 2),
        "differential_refraction" => g!(differential_refraction_propagate, 3),
        "refraction_tan_series" => g!(refraction_tan_series_propagate, 3),
        "refraction_shell_from_apparent" => g!(refraction_shell_from_apparent_propagate, 3),
        "refraction_shell_from_true" => g!(refraction_shell_from_true_propagate, 3),
        "dawes_limit" => g!(dawes_limit_propagate, 1),
        "seeing_fwhm_fried" => g!(seeing_fwhm_fried_propagate, 2),
        "seeing_fwhm_power" => g!(seeing_fwhm_power_propagate, 3),
        "signal_to_noise" => g!(signal_to_noise_propagate, 6),
        "exposure_time" => g!(exposure_time_propagate, 6),
        "limiting_source_rate" => g!(limiting_source_rate_propagate, 6),
        "signal_to_noise_ccd" => g!(signal_to_noise_ccd_propagate, 8),
        "exposure_time_ccd" => g!(exposure_time_ccd_propagate, 8),
        "limiting_source_rate_ccd" => g!(limiting_source_rate_ccd_propagate, 8),
        _ => panic!("unknown function {name}"),
    }
}

#[test]
fn reference_replay() {
    let text = fs::read_to_string("tests/data/uncertain_reference.tsv").unwrap();
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        let n: usize = c[1].parse().unwrap();
        let v: Vec<f64> = c[2..2 + n].iter().map(|x| x.parse().unwrap()).collect();
        let want: Vec<f64> = c[10..10 + n].iter().map(|x| x.parse().unwrap()).collect();
        let got = gradient(c[0], &v);
        // Relative 1e-9 (the quadrature of airmass_exponential is the weakest); a derivative that
        // is 0 in the reference may carry a rounding error of 1e-14 of the largest one of its row.
        let tiny = want.iter().fold(0.0_f64, |a, b| a.max(b.abs())) * 1e-14 + 1e-30;
        for i in 0..n {
            assert!(
                (got[i] - want[i]).abs() <= 1e-9 * want[i].abs() + tiny,
                "{} {v:?} g[{i}]: {} vs {}",
                c[0],
                got[i],
                want[i]
            );
        }
        rows += 1;
    }
    assert!(rows >= 67, "{rows} rows");
}

#[test]
fn value_bits_and_exact_inputs() {
    let y = transmission_u(m(0.2, 0.0), m(1.5, 0.0)).unwrap();
    assert_eq!(
        y.value.to_bits(),
        transmission(0.2_f64, 1.5).unwrap().to_bits()
    );
    assert_eq!(y.std_dev, 0.0);
    let y = airmass_spherical_u(m(0.5, 0.01), m(758.0, 1.0)).unwrap();
    assert_eq!(
        y.value.to_bits(),
        airmass_spherical(0.5_f64, 758.0).unwrap().to_bits()
    );
    assert!(y.std_dev > 0.0 && y.warning.is_none());
    let y = airmass_exponential_u(m(0.5, 0.0), m(758.0, 0.0)).unwrap();
    assert_eq!(
        y.value.to_bits(),
        airmass_exponential(0.5_f64, 758.0).unwrap().to_bits()
    );
    assert_eq!(y.std_dev, 0.0);
    let y = ab_magnitude_u_f32(Measured::new(3631.0_f32, 1.0).unwrap()).unwrap();
    assert_eq!(
        y.value.to_bits(),
        ab_magnitude(3631.0_f32).unwrap().to_bits()
    );
    let y = observed_magnitude_u_f32(
        Measured::exact(10.0_f32),
        Measured::exact(0.2),
        Measured::exact(1.5),
    )
    .unwrap();
    assert_eq!(y.std_dev, 0.0);
}

#[test]
fn near_limit_names_the_input() {
    let y = airmass_plane_parallel_u(m(1.5, 0.05)).unwrap();
    let w = y.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "zenith"));
    assert_eq!(w.to_string(), "near_limit: zenith");
    let y = transmission_u(m(0.2, 0.0), m(0.1, 0.06)).unwrap();
    assert_eq!(y.warning.unwrap().input, "airmass");
    let y = airmass_exponential_u(m(0.001, 0.01), m(758.0, 1.0)).unwrap();
    assert_eq!(y.warning.unwrap().input, "zenith");
    let y = ab_magnitude_u(m(1.0, 0.6)).unwrap();
    assert_eq!(y.warning.unwrap().input, "flux_density");
    assert!(
        y.to_string()
            .contains("(warning: near_limit: flux_density)")
    );
    // A value outside the range is an error, as in the plain call.
    assert!(airmass_plane_parallel_u(m(1.6, 0.0)).is_err());
}

#[test]
fn bad_std_dev_and_correlation() {
    assert_eq!(
        Measured::new(1.0_f64, f64::NAN).map_err(UncertainError::from),
        Err(UncertainError::BadStdDev { input: "" })
    );
    let bad = transmission_propagate([0.2, 1.5], [0.0, f64::NAN], None);
    assert_eq!(bad, Err(UncertainError::BadStdDev { input: "airmass" }));
    let v = [0.2, 1.5];
    let s = [0.1, 0.1];
    for r in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 1.5], [1.5, 1.0]],
    ] {
        let e = transmission_propagate(v, s, Some(&r)).unwrap_err();
        assert!(matches!(e, UncertainError::BadCorrelation { .. }), "{e}");
    }
    let r3 = [[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]];
    let e = observed_magnitude_propagate([1.0, 0.2, 1.5], [0.1; 3], Some(&r3)).unwrap_err();
    assert!(matches!(e, UncertainError::BadCorrelation { .. }));
    // A singular but valid matrix (full correlation) is accepted.
    assert!(transmission_propagate(v, s, Some(&[[1.0, 1.0], [1.0, 1.0]])).is_ok());
}

struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let m = self.0 >> 11;
        let hi = f64::from(u32::try_from(m >> 32).unwrap_or(0));
        let lo = f64::from(u32::try_from(m & 0xFFFF_FFFF).unwrap_or(0));
        (hi * 4_294_967_296.0 + lo + 0.5) / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// Fixed-seed Monte Carlo through the plain function. With `rho != 0`, inputs 1 and 2 are correlated.
fn monte_carlo(f: impl Fn(&[f64]) -> f64, v: &[f64], s: &[f64], rho: f64) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n: i32 = 200_000;
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..n {
        let z: Vec<f64> = v.iter().map(|_| rng.normal()).collect();
        let mut d: Vec<f64> = z.iter().zip(s).map(|(a, b)| a * b).collect();
        if rho != 0.0 {
            d[2] = s[2] * (rho * z[1] + (1.0 - rho * rho).sqrt() * z[2]);
        }
        let x: Vec<f64> = v.iter().zip(&d).map(|(a, b)| a + b).collect();
        let y = f(&x);
        sum += y;
        sq += y * y;
    }
    let mean = sum / f64::from(n);
    (sq / f64::from(n) - mean * mean).sqrt()
}

fn check(name: &str, u: f64, mc: f64) {
    assert!(u >= 0.99 * mc, "{name}: {u} < 0.99 * {mc}");
    assert!(u <= 1.03 * mc, "{name}: {u} far above {mc}");
}

#[test]
fn monte_carlo_agrees() {
    let (v, s) = ([0.2, 1.5], [0.01, 0.05]);
    let u = transmission_u(m(v[0], s[0]), m(v[1], s[1]))
        .unwrap()
        .std_dev;
    check(
        "transmission",
        u,
        monte_carlo(|x| transmission(x[0], x[1]).unwrap(), &v, &s, 0.0),
    );

    let (v, s) = ([0.5, 758.0], [0.01, 5.0]);
    let u = airmass_spherical_u(m(v[0], s[0]), m(v[1], s[1]))
        .unwrap()
        .std_dev;
    check(
        "airmass_spherical",
        u,
        monte_carlo(|x| airmass_spherical(x[0], x[1]).unwrap(), &v, &s, 0.0),
    );

    let (v, s) = ([0.3, 450.0, 0.2, 550.0], [0.001, 1.0, 0.001, 1.0]);
    let u = angstrom_exponent_u(m(v[0], s[0]), m(v[1], s[1]), m(v[2], s[2]), m(v[3], s[3]))
        .unwrap()
        .std_dev;
    check(
        "angstrom_exponent",
        u,
        monte_carlo(
            |x| angstrom_exponent(x[0], x[1], x[2], x[3]).unwrap(),
            &v,
            &s,
            0.0,
        ),
    );

    let (v, s) = ([0.2, 450.0, 550.0, 1.3], [0.01, 5.0, 5.0, 0.1]);
    let u = optical_depth_power_law_u(m(v[0], s[0]), m(v[1], s[1]), m(v[2], s[2]), m(v[3], s[3]))
        .unwrap()
        .std_dev;
    check(
        "optical_depth_power_law",
        u,
        monte_carlo(
            |x| optical_depth_power_law(x[0], x[1], x[2], x[3]).unwrap(),
            &v,
            &s,
            0.0,
        ),
    );

    // Correlated inputs: coefficient and airmass with r = 0.8.
    let (v, s) = ([10.0, 0.2, 1.5], [0.02, 0.03, 0.2]);
    let r = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.8], [0.0, 0.8, 1.0]];
    let u = observed_magnitude_propagate(v, s, Some(&r))
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(
        |x| observed_magnitude(x[0], x[1], x[2]).unwrap(),
        &v,
        &s,
        0.8,
    );
    check("observed_magnitude (correlated)", u, mc);
    let independent = observed_magnitude_propagate(v, s, None)
        .unwrap()
        .output
        .std_dev;
    assert!(u > independent);
}

#[test]
fn part3_value_bits_and_exact_inputs() {
    let e = |x: f64| Measured::exact(x);
    macro_rules! bits {
        ($u:expr, $plain:expr) => {{
            let y = $u.unwrap();
            assert_eq!(y.value.to_bits(), $plain.unwrap().to_bits());
            assert_eq!(y.std_dev, 0.0);
        }};
    }
    bits!(
        surface_brightness_u(e(21.0), e(0.25)),
        surface_brightness(21.0_f64, 0.25)
    );
    bits!(
        apparent_magnitude_u(e(5.0), e(100.0)),
        apparent_magnitude(5.0_f64, 100.0)
    );
    bits!(
        magnitude_error_from_snr_u(e(100.0)),
        magnitude_error_from_snr(100.0_f64)
    );
    bits!(
        ozone_column_from_dobson_u(e(300.0)),
        ozone_column_from_dobson(300.0_f64)
    );
    bits!(
        ozone_optical_depth_u(e(1e-21), e(300.0)),
        ozone_optical_depth(1e-21_f64, 300.0)
    );
    bits!(
        ozone_extinction_magnitude_u(e(0.02), e(1.5)),
        ozone_extinction_magnitude(0.02_f64, 1.5)
    );
    part3_bits_c();
}

fn part3_bits_c() {
    let e = |x: f64| Measured::exact(x);
    macro_rules! bits {
        ($u:expr, $plain:expr) => {{
            let y = $u.unwrap();
            assert_eq!(y.value.to_bits(), $plain.unwrap().to_bits());
            assert_eq!(y.std_dev, 0.0);
        }};
    }
    bits!(plate_scale_u(e(1000.0)), plate_scale(1000.0_f64));
    bits!(
        angular_size_u(e(10.0), e(1000.0)),
        angular_size(10.0_f64, 1000.0)
    );
    bits!(
        size_from_angle_u(e(0.01), e(1000.0)),
        size_from_angle(0.01_f64, 1000.0)
    );
    bits!(
        focal_plane_angle_u(e(10.0), e(1000.0)),
        focal_plane_angle(10.0_f64, 1000.0)
    );
    bits!(
        focal_plane_offset_u(e(0.01), e(1000.0)),
        focal_plane_offset(0.01_f64, 1000.0)
    );
    bits!(
        diffraction_limit_u(e(5.5e-7), e(0.1)),
        diffraction_limit(5.5e-7_f64, 0.1)
    );
    part3_bits_b();
}

fn part3_bits_b() {
    let e = |x: f64| Measured::exact(x);
    macro_rules! bits {
        ($u:expr, $plain:expr) => {{
            let y = $u.unwrap();
            assert_eq!(y.value.to_bits(), $plain.unwrap().to_bits());
            assert_eq!(y.std_dev, 0.0);
        }};
    }
    bits!(
        refraction_from_apparent_u(e(0.8), e(1.0003)),
        refraction_from_apparent(0.8_f64, 1.0003)
    );
    bits!(
        refraction_from_true_u(e(0.8), e(1.0003)),
        refraction_from_true(0.8_f64, 1.0003)
    );
    bits!(
        differential_refraction_u(e(0.8), e(1.0003), e(1.0004)),
        differential_refraction(0.8_f64, 1.0003, 1.0004)
    );
    let y = plate_scale_u_f32(Measured::new(1000.0_f32, 1.0).unwrap()).unwrap();
    assert_eq!(
        y.value.to_bits(),
        plate_scale(1000.0_f32).unwrap().to_bits()
    );
    assert!(y.std_dev > 0.0);
    // The gradient of an exact input is still the full partial derivative.
    let p = angular_size_propagate([10.0, 1000.0], [0.0, 0.0], None).unwrap();
    assert!(p.gradient[0] > 0.0 && p.gradient[1] < 0.0 && p.output.std_dev == 0.0);
}

#[test]
fn part3_near_limit_and_edges() {
    let w = |y: Result<ricemath_astro_obs::uncertain::Uncertain<f64>, UncertainError>| {
        y.unwrap().warning.map(|w| (w.kind, w.input))
    };
    let nl = WarningKind::NearLimit;
    assert_eq!(
        w(magnitude_error_from_snr_u(m(1.0, 0.6))),
        Some((nl, "snr"))
    );
    assert_eq!(
        w(surface_brightness_u(m(21.0, 0.1), m(0.1, 0.06))),
        Some((nl, "pixel_area"))
    );
    assert_eq!(
        w(apparent_magnitude_u(m(5.0, 0.1), m(1.0, 0.6))),
        Some((nl, "distance_pc"))
    );
    assert_eq!(
        w(ozone_column_from_dobson_u(m(1.0, 0.6))),
        Some((nl, "dobson"))
    );
    assert_eq!(
        w(ozone_optical_depth_u(m(1e-21, 1e-21), m(300.0, 1.0))),
        Some((nl, "cross_section"))
    );
    assert_eq!(
        w(ozone_extinction_magnitude_u(m(0.02, 0.001), m(1.1, 0.06))),
        Some((nl, "airmass"))
    );
    assert_eq!(w(plate_scale_u(m(1.0, 0.6))), Some((nl, "focal_length")));
    assert_eq!(
        w(angular_size_u(m(1.0, 0.6), m(1000.0, 1.0))),
        Some((nl, "size"))
    );
    assert_eq!(
        w(size_from_angle_u(m(3.1, 0.05), m(1000.0, 1.0))),
        Some((nl, "angle"))
    );
    assert_eq!(
        w(focal_plane_angle_u(m(1.0, 1.0), m(1.0, 0.6))),
        Some((nl, "focal_length"))
    );
    assert_eq!(
        w(focal_plane_offset_u(m(1.55, 0.02), m(1000.0, 1.0))),
        Some((nl, "angle"))
    );
    assert_eq!(
        w(diffraction_limit_u(m(5.5e-7, 1e-8), m(0.1, 0.06))),
        Some((nl, "aperture"))
    );
    // The sine of the diffraction angle near 1: the result is normal, with the warning.
    let k = 1.219_669_891_266_504_5;
    let y = diffraction_limit_u(m(0.95 / k, 0.03), m(1.0, 0.0)).unwrap();
    assert_eq!(y.warning.unwrap().input, "wavelength");
    assert!(y.std_dev.is_finite() && y.std_dev > 0.0);
    assert_eq!(
        w(refraction_from_apparent_u(m(1.5, 0.05), m(1.0003, 0.0))),
        Some((nl, "apparent_zenith"))
    );
    assert_eq!(
        w(refraction_from_apparent_u(m(0.8, 0.0), m(1.0003, 0.0001))),
        None
    );
    assert_eq!(
        w(refraction_from_apparent_u(m(0.8, 0.0), m(1.0003, 0.001))),
        Some((nl, "index"))
    );
    assert_eq!(
        w(refraction_from_true_u(m(0.8, 0.0), m(1.001, 0.001))),
        Some((nl, "index"))
    );
    assert_eq!(
        w(differential_refraction_u(
            m(0.8, 0.0),
            m(1.0003, 0.0),
            m(1.001, 0.001)
        )),
        Some((nl, "index_2"))
    );
}

#[test]
fn part3_range_errors_and_no_slope() {
    let nl = WarningKind::NearLimit;
    let _ = nl;
    // A nominal value outside the range is an error, as in the plain call.
    assert!(plate_scale_u(m(0.0, 0.0)).is_err());
    assert!(refraction_from_apparent_u(m(1.6, 0.0), m(1.0003, 0.0)).is_err());
    // No slope: the sine of the ray is exactly 1 (n sin z = 1); an exact input gives std_dev 0,
    // an uncertain one makes the output unavailable.
    let z = 0.5_f64;
    let n = 1.0 / z.sin();
    if refraction_from_apparent(z, n).is_ok() && (n * z.sin()).to_bits() == 1.0_f64.to_bits() {
        assert_eq!(
            refraction_from_apparent_u(m(z, 0.0), m(n, 0.0))
                .unwrap()
                .std_dev,
            0.0
        );
        assert!(refraction_from_apparent_u(m(z, 0.01), m(n, 0.0)).is_err());
    }
    assert!(angular_size_propagate([1.0, 1.0], [0.1; 2], Some(&[[1.0, 0.5], [0.4, 1.0]])).is_err());
}

#[test]
fn part3_monte_carlo_agrees() {
    let (v, s) = ([0.8, 1.5, 1.6], [0.01, 0.001, 0.001]);
    let u = differential_refraction_u(m(v[0], s[0]), m(v[1], s[1]), m(v[2], s[2]))
        .unwrap()
        .std_dev;
    check(
        "differential_refraction",
        u,
        monte_carlo(
            |x| differential_refraction(x[0], x[1], x[2]).unwrap(),
            &v,
            &s,
            0.0,
        ),
    );
    let (v, s) = ([0.8, 1.5], [0.01, 0.001]);
    let u = refraction_from_true_u(m(v[0], s[0]), m(v[1], s[1]))
        .unwrap()
        .std_dev;
    check(
        "refraction_from_true",
        u,
        monte_carlo(|x| refraction_from_true(x[0], x[1]).unwrap(), &v, &s, 0.0),
    );
    let v = [0.5, 1.5];
    let u = refraction_from_apparent_u(m(v[0], s[0]), m(v[1], s[1]))
        .unwrap()
        .std_dev;
    check(
        "refraction_from_apparent",
        u,
        monte_carlo(
            |x| refraction_from_apparent(x[0], x[1]).unwrap(),
            &v,
            &s,
            0.0,
        ),
    );
    let (v, s) = ([10.0, 1000.0], [0.1, 5.0]);
    let u = angular_size_u(m(v[0], s[0]), m(v[1], s[1]))
        .unwrap()
        .std_dev;
    check(
        "angular_size",
        u,
        monte_carlo(|x| angular_size(x[0], x[1]).unwrap(), &v, &s, 0.0),
    );
    let (v, s) = ([5.5e-7, 0.1], [1e-8, 0.001]);
    let u = diffraction_limit_u(m(v[0], s[0]), m(v[1], s[1]))
        .unwrap()
        .std_dev;
    check(
        "diffraction_limit",
        u,
        monte_carlo(|x| diffraction_limit(x[0], x[1]).unwrap(), &v, &s, 0.0),
    );
    // Correlated inputs 1 and 2 (the two indices, r = 0.9).
    let (v, s) = ([0.8, 1.5, 1.6], [0.01, 0.002, 0.002]);
    let r = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.9], [0.0, 0.9, 1.0]];
    let u = differential_refraction_propagate(v, s, Some(&r))
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(
        |x| differential_refraction(x[0], x[1], x[2]).unwrap(),
        &v,
        &s,
        0.9,
    );
    check("differential_refraction (correlated)", u, mc);
}

// ---- part 4: refraction (tan series, shell), seeing and snr ----

#[expect(
    clippy::cast_possible_truncation,
    reason = "kept: the f32 form of a test point is the intent and no checked conversion rounds the same way"
)]
fn narrow(x: f64) -> f32 {
    x as f32
}

type Plain<T> = Result<T, ricemath_astro_obs::Error>;
type Out<T> = Result<ricemath_astro_obs::uncertain::Uncertain<T>, UncertainError>;

/// The `_u` and `_u_f32` forms with exact inputs have the bits of the plain results and `std_dev` 0.
fn same(u: Out<f64>, u32: Out<f32>, plain: Plain<f64>, plain32: Plain<f32>) {
    let y = u.unwrap();
    assert_eq!(y.value.to_bits(), plain.unwrap().to_bits());
    assert_eq!(y.std_dev, 0.0);
    let y = u32.unwrap();
    assert_eq!(y.value.to_bits(), plain32.unwrap().to_bits());
    assert_eq!(y.std_dev, 0.0);
}

#[test]
fn part4_value_bits_and_exact_inputs() {
    let e = |x: f64| Measured::exact(x);
    let f = |x: f64| Measured::exact(narrow(x));
    same(
        refraction_tan_series_u(e(0.5), e(2.9e-4), e(-2.6e-7)),
        refraction_tan_series_u_f32(f(0.5), f(2.9e-4), f(-2.6e-7)),
        refraction_tan_series(0.5_f64, 2.9e-4, -2.6e-7),
        refraction_tan_series(0.5_f32, 2.9e-4, -2.6e-7),
    );
    same(
        refraction_shell_from_apparent_u(e(0.8), e(1.000_277), e(800.0)),
        refraction_shell_from_apparent_u_f32(f(0.8), f(1.000_277), f(800.0)),
        refraction_shell_from_apparent(0.8_f64, 1.000_277, 800.0),
        refraction_shell_from_apparent(0.8_f32, 1.000_277, 800.0),
    );
    same(
        refraction_shell_from_true_u(e(0.8), e(1.000_277), e(800.0)),
        refraction_shell_from_true_u_f32(f(0.8), f(1.000_277), f(800.0)),
        refraction_shell_from_true(0.8_f64, 1.000_277, 800.0),
        refraction_shell_from_true(0.8_f32, 1.000_277, 800.0),
    );
    same(
        dawes_limit_u(e(100.0)),
        dawes_limit_u_f32(f(100.0)),
        dawes_limit(100.0_f64),
        dawes_limit(100.0_f32),
    );
    same(
        seeing_fwhm_fried_u(e(5.5e-7), e(0.1)),
        seeing_fwhm_fried_u_f32(f(5.5e-7), f(0.1)),
        seeing_fwhm_fried(5.5e-7_f64, 0.1),
        seeing_fwhm_fried(5.5e-7_f32, 0.1),
    );
    same(
        seeing_fwhm_power_u(e(4.8e-6), e(700.0), e(500.0)),
        seeing_fwhm_power_u_f32(f(4.8e-6), f(700.0), f(500.0)),
        seeing_fwhm_power(4.8e-6_f64, 700.0, 500.0),
        seeing_fwhm_power(4.8e-6_f32, 700.0, 500.0),
    );
    part4_bits_snr();
}

fn part4_bits_snr() {
    let e = |x: f64| Measured::exact(x);
    let f = |x: f64| Measured::exact(narrow(x));
    same(
        signal_to_noise_u(e(100.0), e(5.0), e(0.1), e(10.0), e(25.0), e(60.0)),
        signal_to_noise_u_f32(f(100.0), f(5.0), f(0.1), f(10.0), f(25.0), f(60.0)),
        signal_to_noise(100.0_f64, 5.0, 0.1, 10.0, 25.0, 60.0),
        signal_to_noise(100.0_f32, 5.0, 0.1, 10.0, 25.0, 60.0),
    );
    same(
        exposure_time_u(e(10.0), e(100.0), e(5.0), e(0.1), e(10.0), e(25.0)),
        exposure_time_u_f32(f(10.0), f(100.0), f(5.0), f(0.1), f(10.0), f(25.0)),
        exposure_time(10.0_f64, 100.0, 5.0, 0.1, 10.0, 25.0),
        exposure_time(10.0_f32, 100.0, 5.0, 0.1, 10.0, 25.0),
    );
    same(
        limiting_source_rate_u(e(10.0), e(60.0), e(5.0), e(0.1), e(10.0), e(25.0)),
        limiting_source_rate_u_f32(f(10.0), f(60.0), f(5.0), f(0.1), f(10.0), f(25.0)),
        limiting_source_rate(10.0_f64, 60.0, 5.0, 0.1, 10.0, 25.0),
        limiting_source_rate(10.0_f32, 60.0, 5.0, 0.1, 10.0, 25.0),
    );
    let c8 = [100.0, 5.0, 0.1, 10.0, 0.3, 25.0, 400.0, 60.0];
    let [a, b, c, d, g, h, i, j] = c8;
    same(
        signal_to_noise_ccd_u(e(a), e(b), e(c), e(d), e(g), e(h), e(i), e(j)),
        signal_to_noise_ccd_u_f32(f(a), f(b), f(c), f(d), f(g), f(h), f(i), f(j)),
        signal_to_noise_ccd(a, b, c, d, g, h, i, j),
        signal_to_noise_ccd(
            narrow(a),
            narrow(b),
            narrow(c),
            narrow(d),
            narrow(g),
            narrow(h),
            narrow(i),
            narrow(j),
        ),
    );
    let [a, b, c, d, g, h, i, j] = [10.0, 100.0, 5.0, 0.1, 10.0, 0.3, 25.0, 400.0];
    same(
        exposure_time_ccd_u(e(a), e(b), e(c), e(d), e(g), e(h), e(i), e(j)),
        exposure_time_ccd_u_f32(f(a), f(b), f(c), f(d), f(g), f(h), f(i), f(j)),
        exposure_time_ccd(a, b, c, d, g, h, i, j),
        exposure_time_ccd(
            narrow(a),
            narrow(b),
            narrow(c),
            narrow(d),
            narrow(g),
            narrow(h),
            narrow(i),
            narrow(j),
        ),
    );
    let [a, b, c, d, g, h, i, j] = [10.0, 60.0, 5.0, 0.1, 10.0, 0.3, 25.0, 400.0];
    same(
        limiting_source_rate_ccd_u(e(a), e(b), e(c), e(d), e(g), e(h), e(i), e(j)),
        limiting_source_rate_ccd_u_f32(f(a), f(b), f(c), f(d), f(g), f(h), f(i), f(j)),
        limiting_source_rate_ccd(a, b, c, d, g, h, i, j),
        limiting_source_rate_ccd(
            narrow(a),
            narrow(b),
            narrow(c),
            narrow(d),
            narrow(g),
            narrow(h),
            narrow(i),
            narrow(j),
        ),
    );
}

type Prop<const N: usize> = Result<Propagated<f64, N>, UncertainError>;

/// Each input of `base` with a standard deviation of 0.6 of its value (so value - 2 sd is below 0)
/// gives a `near_limit` warning that names that input; `skip` lists inputs without a limit.
fn near_each<const N: usize>(
    f: impl Fn([f64; N], [f64; N], Option<&[[f64; N]; N]>) -> Prop<N>,
    names: [&str; N],
    base: [f64; N],
    skip: &[usize],
) {
    for i in 0..N {
        if skip.contains(&i) {
            continue;
        }
        let mut s = [0.0; N];
        s[i] = base[i].abs() * 0.6;
        let w = f(base, s, None).unwrap().output.warning.unwrap();
        assert_eq!((w.kind, w.input), (WarningKind::NearLimit, names[i]));
    }
}

#[test]
fn part4_near_limit_names_each_input() {
    near_each(
        refraction_tan_series_propagate,
        ["apparent_zenith", "a", "b"],
        [1.0, 2.9e-4, -2.6e-7],
        &[1, 2],
    );
    let shell = ["apparent_zenith", "index", "radius_ratio"];
    near_each(
        refraction_shell_from_apparent_propagate,
        shell,
        [0.8, 1.000_277, 800.0],
        &[],
    );
    let shell = ["true_zenith", "index", "radius_ratio"];
    near_each(
        refraction_shell_from_true_propagate,
        shell,
        [0.8, 1.000_277, 800.0],
        &[],
    );
    near_each(dawes_limit_propagate, ["aperture"], [100.0], &[]);
    near_each(
        seeing_fwhm_fried_propagate,
        ["wavelength", "r0"],
        [5.5e-7, 0.1],
        &[],
    );
    let power = ["fwhm_ref", "wavelength", "reference_wavelength"];
    near_each(
        seeing_fwhm_power_propagate,
        power,
        [4.8e-6, 700.0, 500.0],
        &[],
    );
}

#[test]
fn part4_near_limit_names_each_input_snr() {
    let n6 = [
        "source_rate",
        "sky_rate",
        "dark_rate",
        "read_noise",
        "pixels",
        "exposure",
    ];
    near_each(
        signal_to_noise_propagate,
        n6,
        [100.0, 5.0, 0.1, 10.0, 25.0, 60.0],
        &[],
    );
    let e6 = [
        "snr",
        "source_rate",
        "sky_rate",
        "dark_rate",
        "read_noise",
        "pixels",
    ];
    near_each(
        exposure_time_propagate,
        e6,
        [10.0, 100.0, 5.0, 0.1, 10.0, 25.0],
        &[],
    );
    let l6 = [
        "snr",
        "exposure",
        "sky_rate",
        "dark_rate",
        "read_noise",
        "pixels",
    ];
    near_each(
        limiting_source_rate_propagate,
        l6,
        [10.0, 60.0, 5.0, 0.1, 10.0, 25.0],
        &[],
    );
}

#[test]
fn part4_near_limit_names_each_input_ccd() {
    let n8 = [
        "source_rate",
        "sky_rate",
        "dark_rate",
        "read_noise",
        "digitization_noise",
        "pixels",
        "sky_pixels",
        "exposure",
    ];
    near_each(
        signal_to_noise_ccd_propagate,
        n8,
        [100.0, 5.0, 0.1, 10.0, 0.3, 25.0, 400.0, 60.0],
        &[],
    );
    let e8 = [
        "snr",
        "source_rate",
        "sky_rate",
        "dark_rate",
        "read_noise",
        "digitization_noise",
        "pixels",
        "sky_pixels",
    ];
    near_each(
        exposure_time_ccd_propagate,
        e8,
        [10.0, 100.0, 5.0, 0.1, 10.0, 0.3, 25.0, 400.0],
        &[],
    );
    let l8 = [
        "snr",
        "exposure",
        "sky_rate",
        "dark_rate",
        "read_noise",
        "digitization_noise",
        "pixels",
        "sky_pixels",
    ];
    near_each(
        limiting_source_rate_ccd_propagate,
        l8,
        [10.0, 60.0, 5.0, 0.1, 10.0, 0.3, 25.0, 400.0],
        &[],
    );
}

#[test]
fn part4_shell_edge_and_errors() {
    // u = n rho sin(z) is near 1: the slope is large; the result is normal with near_limit.
    let y = refraction_shell_from_apparent_u(m(1.2, 0.001), m(1.07, 0.01), m(1000.0, 1.0)).unwrap();
    assert_eq!(y.warning.map(|w| w.input), Some("apparent_zenith"));
    // Range errors are the plain errors; a bad standard deviation names the input.
    assert!(matches!(
        dawes_limit_u(m(-1.0, 0.1)),
        Err(UncertainError::Plain(_))
    ));
    let zero = m(0.0, 0.0);
    assert!(matches!(
        signal_to_noise_u(zero, zero, zero, zero, m(1.0, 0.0), m(1.0, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert_eq!(
        seeing_fwhm_fried_propagate([5.5e-7, 0.1], [1e-8, f64::NAN], None).unwrap_err(),
        UncertainError::BadStdDev { input: "r0" }
    );
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        seeing_fwhm_fried_propagate([5.5e-7, 0.1], [1e-8, 1e-3], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

#[test]
fn part4_monte_carlo_agrees() {
    let (v, s) = (
        [100.0, 5.0, 0.1, 10.0, 25.0, 60.0],
        [1.0, 0.05, 0.001, 0.1, 0.25, 0.6],
    );
    let f = |x: &[f64]| signal_to_noise(x[0], x[1], x[2], x[3], x[4], x[5]).unwrap();
    let u = signal_to_noise_propagate(v, s, None)
        .unwrap()
        .output
        .std_dev;
    check("signal_to_noise", u, monte_carlo(f, &v, &s, 0.0));
    // Correlated sky and dark rates (r = 0.9).
    let mut r = [[0.0; 6]; 6];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[1][2] = 0.9;
    r[2][1] = 0.9;
    let v = [100.0, 5.0, 5.0, 10.0, 25.0, 60.0];
    let s2 = [1.0, 0.1, 0.1, 0.1, 0.25, 0.6];
    let u = signal_to_noise_propagate(v, s2, Some(&r))
        .unwrap()
        .output
        .std_dev;
    check(
        "signal_to_noise (correlated)",
        u,
        monte_carlo(f, &v, &s2, 0.9),
    );

    let (v, s) = (
        [10.0, 100.0, 5.0, 0.1, 10.0, 25.0],
        [0.1, 1.0, 0.05, 0.001, 0.1, 0.25],
    );
    let f = |x: &[f64]| exposure_time(x[0], x[1], x[2], x[3], x[4], x[5]).unwrap();
    let u = exposure_time_propagate(v, s, None).unwrap().output.std_dev;
    check("exposure_time", u, monte_carlo(f, &v, &s, 0.0));

    let (v, s) = (
        [10.0, 60.0, 5.0, 0.1, 10.0, 25.0],
        [0.1, 0.6, 0.05, 0.001, 0.1, 0.25],
    );
    let f = |x: &[f64]| limiting_source_rate(x[0], x[1], x[2], x[3], x[4], x[5]).unwrap();
    let u = limiting_source_rate_propagate(v, s, None)
        .unwrap()
        .output
        .std_dev;
    check("limiting_source_rate", u, monte_carlo(f, &v, &s, 0.0));

    let (v, s) = ([4.8e-6, 700.0, 500.0], [1e-7, 7.0, 5.0]);
    let f = |x: &[f64]| seeing_fwhm_power(x[0], x[1], x[2]).unwrap();
    let u = seeing_fwhm_power_propagate(v, s, None)
        .unwrap()
        .output
        .std_dev;
    check("seeing_fwhm_power", u, monte_carlo(f, &v, &s, 0.0));

    let (v, s) = ([0.5, 1.5, 800.0], [0.01, 0.001, 8.0]);
    let f = |x: &[f64]| refraction_shell_from_true(x[0], x[1], x[2]).unwrap();
    let u = refraction_shell_from_true_propagate(v, s, None)
        .unwrap()
        .output
        .std_dev;
    check("refraction_shell_from_true", u, monte_carlo(f, &v, &s, 0.0));
}
