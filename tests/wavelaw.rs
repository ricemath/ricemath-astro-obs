//! Wavelength extinction laws: fixture replay (routes O and X) and scaling properties (route P).

use core::str::FromStr;

use ricemath_astro_obs::extinction::{
    angstrom_exponent, optical_depth_power_law, rayleigh_optical_depth,
};
use ricemath_astro_obs::{Error, Float};

const F64_DATA: &str = include_str!("data/wavelaw.tsv");
const F32_DATA: &str = include_str!("data/wavelaw_f32.tsv");

type Counts = (usize, usize, usize);

/// Replays every row of `function` in `data`; returns (rows, error rows, X rows).
fn replay<T, F>(data: &str, function: &str, f: F) -> Counts
where
    T: Float + FromStr,
    F: Fn(&[T]) -> Result<T, Error>,
{
    let mut lines = data.lines().filter(|l| !l.starts_with('#'));
    let names: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let col = |n: &str| names.iter().position(|c| *c == n).unwrap();
    let (cf, ce, co, cs, ck, cx) = (
        col("function"),
        col("error"),
        col("o"),
        col("scale"),
        col("k"),
        col("x"),
    );
    let first = col("a1");
    let mut counts = (0, 0, 0);
    for line in lines {
        let r: Vec<&str> = line.split('\t').collect();
        assert_eq!(r.len(), names.len(), "bad row {line:?}");
        if r[cf] != function {
            continue;
        }
        counts.0 += 1;
        let args: Vec<T> = r[first..first + 8]
            .iter()
            .filter(|s| **s != "-")
            .map(|s| s.parse::<T>().ok().unwrap())
            .collect();
        let got = f(&args);
        if r[ce] != "-" {
            counts.1 += 1;
            match r[ce].strip_prefix("InvalidInput:") {
                Some(want) => assert!(
                    matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                    "{line}: expected {}, got {got:?}",
                    r[ce]
                ),
                None => assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}"),
            }
            continue;
        }
        let y = got.unwrap_or_else(|e| panic!("{line}: {e:?}")).to_f64();
        let o: f64 = r[co].parse().unwrap();
        let unit = T::EPSILON.to_f64() * r[cs].parse::<f64>().unwrap();
        let bound = r[ck].parse::<f64>().unwrap() * unit;
        assert!((y - o).abs() <= bound, "{line}: route O: got {y:e}");
        if r[cx] != "-" {
            counts.2 += 1;
            let x: f64 = r[cx].parse().unwrap();
            assert!(
                (y - x).abs() <= bound + (x - o).abs(),
                "{line}: route X: got {y:e}"
            );
        }
    }
    counts
}

fn replay_all<T: Float + FromStr>(data: &str) -> [Counts; 3] {
    [
        replay::<T, _>(data, "optical_depth_power_law", |a| {
            optical_depth_power_law(a[0], a[1], a[2], a[3])
        }),
        replay::<T, _>(data, "angstrom_exponent", |a| {
            angstrom_exponent(a[0], a[1], a[2], a[3])
        }),
        replay::<T, _>(data, "rayleigh_optical_depth", |a| {
            rayleigh_optical_depth(a[0], a[1], a[2], a[3], a[4])
        }),
    ]
}

fn has_rows_and_errors(counts: [Counts; 3]) {
    for (rows, errors, _) in counts {
        assert!(rows >= 8 && errors >= 3 && errors < rows, "{counts:?}");
    }
}

#[test]
fn replay_f64() {
    has_rows_and_errors(replay_all::<f64>(F64_DATA));
}

#[test]
fn replay_f32() {
    has_rows_and_errors(replay_all::<f32>(F32_DATA));
}

fn c<T: Float>(n: u16, d: u16) -> T {
    T::from(n) / T::from(d)
}

fn properties<T: Float>() {
    let eps = T::EPSILON;
    // lambda = lambda_ref gives tau_ref exactly.
    for tau in [T::ZERO, c(1, 10), T::ONE] {
        for alpha in [T::ZERO, c(13, 10), T::from(4), -c::<T>(1, 2)] {
            let got = optical_depth_power_law(tau, c(11, 20), c(11, 20), alpha).unwrap();
            assert_eq!(got.to_f64().to_bits(), tau.to_f64().to_bits());
        }
    }
    // angstrom_exponent recovers alpha from two power-law values 10% apart.
    let (l1, l2) = (c::<T>(11, 20), c::<T>(121, 200));
    let span = (l2 / l1).ln().abs();
    for alpha in [T::ZERO, c(13, 10), T::from(4), -c::<T>(1, 2)] {
        let t1 = optical_depth_power_law(c(3, 10), l1, c(1, 2), alpha).unwrap();
        let t2 = optical_depth_power_law(c(3, 10), l2, c(1, 2), alpha).unwrap();
        let got = angstrom_exponent(t1, l1, t2, l2).unwrap();
        let bound = T::from(64) * eps * (alpha.abs() + T::ONE) / span;
        assert!((got - alpha).abs() <= bound, "alpha {alpha:?}");
    }
    // rayleigh at p = p_ref is the power law with exponent 4; twice p is twice the depth.
    for l in [c::<T>(3, 10), c(11, 20), T::TWO, c(11, 5)] {
        let p = c::<T>(1013, 10);
        let ray = rayleigh_optical_depth(c(1, 10), l, c(11, 20), p, p).unwrap();
        let law = optical_depth_power_law(c(1, 10), l, c(11, 20), T::from(4)).unwrap();
        assert!((ray - law).abs() <= T::from(32) * eps * law.abs());
        let twice = rayleigh_optical_depth(c(1, 10), l, c(11, 20), T::TWO * p, p).unwrap();
        assert_eq!(twice.to_f64().to_bits(), (T::TWO * ray).to_f64().to_bits());
    }
}

#[test]
fn properties_f64() {
    properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
}
