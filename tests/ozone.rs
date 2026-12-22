//! Ozone functions: replay of the reference values (routes O and X) and properties (route P).

use core::str::FromStr;

use ricemath_astro_obs::ozone::{
    ozone_column_from_dobson, ozone_cross_section_interpolated, ozone_extinction_magnitude,
    ozone_optical_depth, ozone_optical_depth_from_table,
};
use ricemath_astro_obs::{Error, Float};

const F64_DATA: &str = include_str!("data/ozone.tsv");
const F32_DATA: &str = include_str!("data/ozone_f32.tsv");
const FUNCTIONS: [&str; 5] = [
    "ozone_column_from_dobson",
    "ozone_optical_depth",
    "ozone_cross_section_interpolated",
    "ozone_optical_depth_from_table",
    "ozone_extinction_magnitude",
];

/// One argument: a number or a comma separated list of numbers.
fn list<T: FromStr>(s: &str) -> Vec<T> {
    s.split(',').map(|v| v.parse().ok().unwrap()).collect()
}

fn call<T: Float + FromStr>(function: &str, a: &[&str]) -> Result<T, Error> {
    let one = |i: usize| -> T { a[i].parse().ok().unwrap() };
    match function {
        "ozone_column_from_dobson" => ozone_column_from_dobson(one(0)),
        "ozone_optical_depth" => ozone_optical_depth(one(0), one(1)),
        "ozone_extinction_magnitude" => ozone_extinction_magnitude(one(0), one(1)),
        "ozone_cross_section_interpolated" => {
            ozone_cross_section_interpolated(&list::<T>(a[0]), &list::<T>(a[1]), one(2))
        }
        _ => ozone_optical_depth_from_table(&list::<T>(a[0]), &list::<T>(a[1]), one(2), one(3)),
    }
}

/// Replays every row of `data`; returns (rows, error rows, X rows) for each function.
fn replay<T: Float + FromStr>(data: &str) -> Vec<(usize, usize, usize)> {
    let mut lines = data.lines().filter(|l| !l.starts_with('#'));
    let names: Vec<&str> = lines.next().unwrap().split('\t').collect();
    assert_eq!(names[0], "function");
    let mut counts = vec![(0, 0, 0); FUNCTIONS.len()];
    for line in lines {
        let r: Vec<&str> = line.split('\t').collect();
        assert_eq!(r.len(), names.len(), "bad row {line:?}");
        let n = FUNCTIONS.iter().position(|f| *f == r[0]).unwrap();
        let args: Vec<&str> = r[1..5].iter().copied().filter(|s| *s != "-").collect();
        let got = call::<T>(r[0], &args);
        let slot = counts.get_mut(n).unwrap();
        slot.0 += 1;
        if r[5] != "-" {
            slot.1 += 1;
            match r[5].strip_prefix("InvalidInput:") {
                Some(want) => assert!(
                    matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                    "{line}: expected {}, got {got:?}",
                    r[5]
                ),
                None => assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}"),
            }
            continue;
        }
        let y = got.unwrap_or_else(|e| panic!("{line}: {e:?}")).to_f64();
        let o: f64 = r[6].parse().unwrap();
        let bound = 16.0 * T::EPSILON.to_f64() * r[7].parse::<f64>().unwrap();
        assert!((y - o).abs() <= bound, "{line}: route O: got {y:e}");
        if r[8] != "-" {
            slot.2 += 1;
            let x: f64 = r[8].parse().unwrap();
            assert!(
                (y - x).abs() <= bound + (x - o).abs(),
                "{line}: route X: got {y:e}"
            );
        }
    }
    counts
}

fn has_rows_and_errors(counts: &[(usize, usize, usize)]) {
    for (rows, errors, x_rows) in counts {
        assert!(
            *rows >= 8 && *errors >= 3 && *errors < *rows && *x_rows >= 4,
            "{counts:?}"
        );
    }
}

#[test]
fn replay_f64() {
    has_rows_and_errors(&replay::<f64>(F64_DATA));
}

#[test]
fn replay_f32() {
    has_rows_and_errors(&replay::<f32>(F32_DATA));
}

fn c<T: Float>(n: u16, d: u16) -> T {
    T::from(n) / T::from(d)
}

fn properties<T: Float>() {
    // Column 0 gives 0, in every function that takes a column.
    assert_eq!(ozone_column_from_dobson(T::ZERO).unwrap().to_f64(), 0.0);
    assert_eq!(
        ozone_optical_depth(c(3, 10), T::ZERO).unwrap().to_f64(),
        0.0
    );
    let (w, s) = ([T::from(500), T::from(600)], [c(1, 10), c(3, 10)]);
    let tau0 = ozone_optical_depth_from_table(&w, &s, T::from(550), T::ZERO).unwrap();
    assert_eq!(tau0.to_f64(), 0.0);
    // The depth is linear in the column and in the cross section.
    let one = ozone_optical_depth(T::ONE, T::ONE).unwrap();
    let two = ozone_optical_depth(T::TWO, T::from(3)).unwrap();
    assert!((two - T::from(6) * one).abs() <= T::from(8) * T::EPSILON * two);
    // The depth is the cross section times the column in molecules per cm^2.
    let n = ozone_column_from_dobson(T::from(300)).unwrap();
    let tau = ozone_optical_depth(c(1, 100), T::from(300)).unwrap();
    assert!((tau - c::<T>(1, 100) * n).abs() <= T::from(4) * T::EPSILON * tau);
    // A table query at a node returns the node; the middle of two nodes gives their mean.
    let at = ozone_cross_section_interpolated(&w, &s, T::from(600)).unwrap();
    assert_eq!(at.to_f64(), s[1].to_f64());
    let mid = ozone_cross_section_interpolated(&w, &s, T::from(550)).unwrap();
    assert!((mid - c(1, 5)).abs() <= T::from(4) * T::EPSILON * c::<T>(1, 5));
    // Extinction in magnitudes: tau 1 at airmass 1 is 2.5 log10(e).
    let m = ozone_extinction_magnitude(T::ONE, T::ONE).unwrap();
    assert!((m - T::from(5) * T::HALF * T::LOG10_E).abs() <= T::EPSILON);
    // Each argument with a limit has an invalid row.
    let bad = |e: Result<T, Error>, want: &str| {
        assert!(
            matches!(e, Err(Error::InvalidInput { name, .. }) if name == want),
            "{want}"
        );
    };
    bad(ozone_column_from_dobson(-T::ONE), "dobson");
    bad(ozone_optical_depth(-T::ONE, T::ONE), "cross_section");
    bad(ozone_optical_depth(T::ONE, T::NAN), "dobson");
    bad(ozone_extinction_magnitude(-T::ONE, T::ONE), "optical_depth");
    bad(ozone_extinction_magnitude(T::ONE, c(1, 2)), "airmass");
    bad(
        ozone_cross_section_interpolated(&w, &s, T::from(700)),
        "wavelength",
    );
    bad(
        ozone_cross_section_interpolated(&[T::ONE], &[T::ONE], T::ONE),
        "wavelengths",
    );
    bad(
        ozone_cross_section_interpolated(&[w[1], w[0]], &s, T::from(550)),
        "wavelengths",
    );
    bad(
        ozone_cross_section_interpolated(&w, &s[..1], T::from(550)),
        "cross_sections",
    );
}

#[test]
fn properties_f64() {
    properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
}
