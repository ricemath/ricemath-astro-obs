//! Tests of the uncertain calls (`_u`, `_u_f32`, `_propagate`) of airmass, chapman, extinction and
//! fluxdensity: the replay of `tests/data/uncertain_reference.tsv` (mpmath, 50 digits), the value
//! bits, exact inputs, `near_limit`, the correlation matrix checks and a fixed-seed Monte Carlo run.

use std::fs;

use ricemath_astro_obs::airmass::*;
use ricemath_astro_obs::chapman::*;
use ricemath_astro_obs::extinction::*;
use ricemath_astro_obs::fluxdensity::*;
use ricemath_astro_obs::uncertain::{Measured, UncertainError, WarningKind};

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
        let want: Vec<f64> = c[7..7 + n].iter().map(|x| x.parse().unwrap()).collect();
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
    assert!(rows >= 35, "{rows} rows");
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
        Measured::new(1.0_f64, f64::NAN),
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
    #[expect(
        clippy::cast_precision_loss,
        reason = "53 random bits are the f64 mantissa, so the conversion is exact"
    )]
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 + 0.5) / (1u64 << 53) as f64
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
