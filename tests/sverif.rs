//! Additional SVERIF replay and acceptance checks.
mod common;
use core::str::FromStr;
use ricemath_astro_obs::{self as obs, Error, Float};
macro_rules! dispatch {
    ($name:expr, $a:expr; $($module:ident { $($fun:ident($($i:literal),*)),* })*) => {
        match $name {
            $( $(stringify!($fun) => obs::$module::$fun($($a[$i]),*),)* )*
            _ => panic!("unknown function {}", $name),
        }
    };
}
fn call<T: Float>(name: &str, part: &str, a: &[T]) -> Result<T, Error> {
    if name == "langley_fit" {
        return obs::langley_fit(&a[..a.len() / 2], &a[a.len() / 2..]).map(|v| {
            if part == "slope" {
                v.slope
            } else {
                v.intercept
            }
        });
    }
    if name == "magnitude_total" {
        return obs::magnitude::magnitude_total(a);
    }
    dispatch!(name, a;
        extinction { observed_magnitude(0,1,2), extra_atmospheric_magnitude(0,1,2), transmission(0,1), extinction_from_optical_depth(0), optical_depth_from_extinction(0), optical_depth_power_law(0,1,2,3), angstrom_exponent(0,1,2,3), rayleigh_optical_depth(0,1,2,3,4) }
        magnitude { magnitude_from_flux_ratio(0), flux_ratio_from_magnitude(0), magnitude_sum(0,1), distance_modulus(0), distance_from_modulus(0), absolute_magnitude(0,1), magnitude_per_pixel(0,1), count_rate(0,1), surface_brightness(0,1), apparent_magnitude(0,1), magnitude_error_from_snr(0) }
        refraction { refraction_from_apparent(0,1), refraction_from_true(0,1), differential_refraction(0,1,2), refraction_tan_series(0,1,2), refraction_shell_from_apparent(0,1,2), refraction_shell_from_true(0,1,2) }
        platescale { plate_scale(0), angular_size(0,1), size_from_angle(0,1), focal_plane_angle(0,1), focal_plane_offset(0,1), diffraction_limit(0,1) }
        fluxdensity { ab_magnitude(0), flux_density_from_ab(0), st_magnitude(0), flux_density_from_st(0), flux_nu_from_lambda(0,1), flux_lambda_from_nu(0,1) }
        horizon { zenith_distance(0,1,2), parallactic_angle(0,1,2), hour_angle_at_zenith_distance(0,1,2), zenith_distance_rate(0,1,2), parallactic_angle_rate(0,1,2) }
        airmass { airmass_plane_parallel(0), airmass_spherical(0,1) }
        chapman { airmass_exponential(0,1) }
        snr { signal_to_noise(0,1,2,3,4,5), exposure_time(0,1,2,3,4,5), limiting_source_rate(0,1,2,3,4,5), signal_to_noise_ccd(0,1,2,3,4,5,6,7), exposure_time_ccd(0,1,2,3,4,5,6,7), limiting_source_rate_ccd(0,1,2,3,4,5,6,7) }
    )
}
fn fresh<T: Float + FromStr>() {
    let mut count = 0;
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(2)
    {
        let c: Vec<_> = line.split('\t').collect();
        if c[10] == "f64" && T::MANTISSA_DIGITS != 53 {
            continue;
        }
        let a: Vec<T> = c[2..10]
            .iter()
            .filter(|v| **v != "-")
            .map(|v| v.parse().ok().unwrap())
            .collect();
        let got = call(c[0], c[1], &a)
            .unwrap_or_else(|e| panic!("{line}: {e}"))
            .to_f64();
        let [o, scale, k] = [c[11], c[12], c[13]].map(|v| v.parse::<f64>().unwrap());
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(
            (got - o).abs() <= bound,
            "{line}: actual={got:e}, bound={bound:e}"
        );
        if c[14] != "-" {
            let x: f64 = c[14].parse().unwrap();
            assert!((got - x).abs() <= bound + (x - o).abs(), "route X: {line}");
        }
        count += 1;
    }
    assert!(count >= 159, "insufficient fresh coverage: {count}");
}
#[test]
fn fresh_f64() {
    fresh::<f64>();
}
#[test]
fn fresh_f32() {
    fresh::<f32>();
}
#[test]
fn fixture_helper_checks_both_lanes() {
    assert!(
        common::replay::<f64, _>("airmass_spherical", |_, _, a| call(
            "airmass_spherical",
            "-",
            a
        ))
        .unwrap()
        .rows
            > 0
    );
    assert!(
        common::replay::<f32, _>("airmass_spherical", |_, _, a| call(
            "airmass_spherical",
            "-",
            a
        ))
        .unwrap()
        .rows
            > 0
    );
}
#[test]
fn adjacent_horizon_and_error_order() {
    let edge = core::f64::consts::FRAC_PI_2;
    assert!(obs::airmass_plane_parallel(f64::from_bits(edge.to_bits() - 1)).is_ok());
    assert!(matches!(
        obs::airmass_plane_parallel(edge),
        Err(Error::InvalidInput { name: "zenith", .. })
    ));
    assert!(matches!(
        obs::airmass_spherical(f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "zenith", .. })
    ));
    assert!(matches!(
        obs::distance_from_modulus(f64::MAX),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn fresh_inputs_are_absent_from_existing_tables() {
    let mut old = std::collections::BTreeSet::new();
    for dir in ["fixtures", "data"] {
        for entry in
            std::fs::read_dir(format!("{}/tests/{dir}", env!("CARGO_MANIFEST_DIR"))).unwrap()
        {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|v| v != "tsv") {
                continue;
            }
            for line in std::fs::read_to_string(path)
                .unwrap()
                .lines()
                .filter(|l| !l.starts_with('#'))
                .skip(1)
            {
                old.insert(input_key(line));
            }
        }
    }
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(2)
    {
        assert!(!old.contains(&input_key(line)), "duplicate {line}");
    }
}
#[test]
fn fresh_points_cover_every_function_and_langley_component() {
    let mut seen = std::collections::BTreeMap::<(String, String), usize>::new();
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(2)
    {
        let c: Vec<_> = line.split('\t').collect();
        *seen.entry((c[0].to_owned(), c[1].to_owned())).or_default() += 1;
    }
    let functions: std::collections::BTreeSet<_> = seen.keys().map(|k| k.0.as_str()).collect();
    assert_eq!(functions.len(), 53, "{functions:?}");
    for part in ["slope", "intercept"] {
        assert!(seen.contains_key(&("langley_fit".to_owned(), part.to_owned())));
    }
    assert!(seen.values().all(|n| *n >= 4), "thin coverage: {seen:?}");
}
#[test]
fn crosswalk_names_every_function_type_and_route() {
    type Key = (String, String, String);
    let mut rows = std::collections::BTreeMap::<Key, usize>::new();
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .skip(2)
    {
        let c: Vec<_> = line.split('\t').collect();
        for ty in ["f64", "f32"] {
            if ty == "f64" || c[10] == "both" {
                let key = (c[0].to_owned(), c[1].to_owned(), ty.to_owned());
                *rows.entry(key).or_default() += 1;
            }
        }
    }
    let mut table = std::collections::BTreeMap::<Key, usize>::new();
    for line in include_str!("../docs/sverif/report.md").lines() {
        let c: Vec<_> = line.split('|').map(str::trim).collect();
        if c.len() != 9 || !matches!(c[3], "f64" | "f32") {
            continue;
        }
        for route in &c[5..8] {
            assert!(
                route.starts_with("formulas.")
                    || route.starts_with("gen_")
                    || route.starts_with("absent"),
                "route or reason missing: {line}"
            );
        }
        assert!(!c[5].starts_with("absent"), "route O missing: {line}");
        let key = (c[1].to_owned(), c[2].to_owned(), c[3].to_owned());
        let n = c[4].parse().unwrap();
        assert!(
            table.insert(key, n).is_none(),
            "duplicate crosswalk line: {line}"
        );
    }
    assert_eq!(table, rows);
    assert_eq!(table.len(), 2 * 54);
}
fn input_key(line: &str) -> (String, Vec<u32>) {
    let c: Vec<_> = line.split('\t').collect();
    (
        c[0].to_owned(),
        c[2..10]
            .iter()
            .filter(|v| **v != "-")
            .map(|v| v.parse::<f32>().unwrap().to_bits())
            .collect(),
    )
}

fn invalid_name<T: core::fmt::Debug>(r: Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn error_kind_and_first_argument_name() {
    assert_eq!(
        invalid_name(obs::transmission(-1.0_f64, 1.0)),
        "optical_depth"
    );
    assert_eq!(
        invalid_name(obs::transmission(f64::NAN, -1.0)),
        "optical_depth"
    );
    assert_eq!(invalid_name(obs::transmission(1.0_f64, -1.0)), "airmass");
    assert_eq!(
        invalid_name(obs::transmission(1.0_f32, f32::NAN)),
        "airmass"
    );
    assert_eq!(invalid_name(obs::plate_scale(0.0_f64)), "focal_length");
    assert_eq!(invalid_name(obs::plate_scale(-1.0_f32)), "focal_length");
    assert_eq!(
        invalid_name(obs::magnitude_from_flux_ratio(0.0_f64)),
        "ratio"
    );
    assert_eq!(
        invalid_name(obs::extinction_from_optical_depth(f64::INFINITY)),
        "optical_depth"
    );
    assert_eq!(
        invalid_name(obs::langley_fit(&[1.0_f64, 2.0], &[1.0])),
        "magnitude"
    );
    assert_eq!(
        invalid_name(obs::langley_fit(&[1.0_f64], &[1.0])),
        "airmass"
    );
    assert_eq!(
        invalid_name(obs::langley_fit(&[1.0_f64, f64::NAN], &[1.0, 2.0])),
        "airmass"
    );
    assert_eq!(
        invalid_name(obs::langley_fit(&[1.0_f64, 2.0], &[1.0, f64::NAN])),
        "magnitude"
    );
    assert!(matches!(
        obs::langley_fit(&[2.0_f64, 2.0], &[1.0, 2.0]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn boundary_neighbors() {
    let down = |x: f64| f64::from_bits(x.to_bits() - 1);
    let up = |x: f64| f64::from_bits(x.to_bits() + 1);
    // transmission: optical depth and airmass accept 0, reject the negative neighbor.
    assert_eq!(obs::transmission(0.0_f64, 0.0), Ok(1.0));
    assert_eq!(
        invalid_name(obs::transmission(-f64::MIN_POSITIVE, 1.0)),
        "optical_depth"
    );
    assert_eq!(
        invalid_name(obs::transmission(1.0, -f64::MIN_POSITIVE)),
        "airmass"
    );
    // flux ratio: smallest positive accepted, zero rejected.
    assert!(obs::magnitude_from_flux_ratio(f64::MIN_POSITIVE).is_ok());
    assert_eq!(
        invalid_name(obs::magnitude_from_flux_ratio(0.0_f64)),
        "ratio"
    );
    // horizon: just below pi/2 accepted, pi/2 and the next float rejected.
    let edge = core::f64::consts::FRAC_PI_2;
    assert!(obs::airmass_plane_parallel(down(edge)).is_ok());
    assert_eq!(invalid_name(obs::airmass_plane_parallel(edge)), "zenith");
    assert_eq!(
        invalid_name(obs::airmass_plane_parallel(up(edge))),
        "zenith"
    );
    assert!(obs::airmass_plane_parallel(0.0_f64).is_ok());
    assert_eq!(
        invalid_name(obs::airmass_plane_parallel(-f64::MIN_POSITIVE)),
        "zenith"
    );
}

/// Lane conversion helper: exact literal in, lane value out; avoids trivial casts.
trait Lane: Float {
    fn k(v: f64) -> Self;
    fn f(self) -> f64 {
        self.to_f64()
    }
}
impl Lane for f64 {
    fn k(v: f64) -> f64 {
        v
    }
}
impl Lane for f32 {
    fn k(v: f64) -> f32 {
        // Decimal text of the f64 value, rounded to nearest f32; no cast needed.
        format!("{v:e}").parse().unwrap()
    }
}
macro_rules! lane_tests {
    ($($t:ident),*) => {$(
        mod $t {
            use super::*;
            fn invalid_first<V: core::fmt::Debug>(r: Result<V, Error>) -> &'static str {
                invalid_name(r)
            }
            #[test]
            fn special_values_and_neighbors() {
                let down = |x: $t| <$t>::from_bits(x.to_bits() - 1);
                let up = |x: $t| <$t>::from_bits(x.to_bits() + 1);
                // transmission: both inputs, each special class; the first bad argument is named first.
                for bad in [-1.0, -<$t>::MIN_POSITIVE, <$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY] {
                    assert_eq!(invalid_first(obs::transmission(bad, 1.0)), "optical_depth");
                    assert_eq!(invalid_first(obs::transmission(bad, bad)), "optical_depth");
                    assert_eq!(invalid_first(obs::transmission(1.0, bad)), "airmass");
                }
                assert_eq!(obs::transmission(<$t as Lane>::k(0.0), 0.0), Ok(1.0));
                assert_eq!(obs::transmission(-<$t as Lane>::k(0.0), 3.0), Ok(1.0));
                assert_eq!(obs::transmission(<$t as Lane>::k(2.0), 0.0), Ok(1.0));
                assert!(obs::transmission(<$t>::MIN_POSITIVE, 1.0).is_ok());
                assert!(obs::transmission(up(0.0), 1.0).is_ok());
                // flux ratio: zero, negative, NaN, infinity rejected; smallest positive and neighbors of 1 accepted.
                for bad in [0.0, -0.0, -1.0, <$t>::NAN, <$t>::NEG_INFINITY, -<$t>::MIN_POSITIVE] {
                    assert_eq!(invalid_first(obs::magnitude_from_flux_ratio(bad)), "ratio");
                }
                assert!(obs::magnitude_from_flux_ratio(<$t>::MIN_POSITIVE).is_ok());
                assert!(obs::magnitude_from_flux_ratio(up(0.0)).is_ok());
                assert_eq!(obs::magnitude_from_flux_ratio(<$t as Lane>::k(1.0)), Ok(0.0));
                assert!(obs::magnitude_from_flux_ratio(down(1.0)).unwrap() > 0.0);
                assert!(obs::magnitude_from_flux_ratio(up(1.0)).unwrap() < 0.0);
                // conversions: either sign accepted, non-finite rejected with the argument name.
                for bad in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY] {
                    assert_eq!(invalid_first(obs::extinction_from_optical_depth(bad)), "optical_depth");
                    assert_eq!(invalid_first(obs::optical_depth_from_extinction(bad)), "coefficient");
                    assert_eq!(invalid_first(obs::flux_ratio_from_magnitude(bad)), "magnitude_difference");
                }
                assert_eq!(obs::extinction_from_optical_depth(<$t as Lane>::k(0.0)), Ok(0.0));
                assert!(obs::extinction_from_optical_depth(-<$t as Lane>::k(1.0)).unwrap() < 0.0);
                assert!(obs::optical_depth_from_extinction(-<$t as Lane>::k(1.0)).unwrap() < 0.0);
                assert_eq!(obs::flux_ratio_from_magnitude(<$t as Lane>::k(0.0)), Ok(1.0));
                // horizon: adjacent values around pi/2 and zero.
                let edge = <$t as Lane>::k(core::f64::consts::FRAC_PI_2);
                assert!(obs::airmass_plane_parallel(down(edge)).is_ok());
                assert_eq!(invalid_first(obs::airmass_plane_parallel(edge)), "zenith");
                assert_eq!(invalid_first(obs::airmass_plane_parallel(up(edge))), "zenith");
                assert_eq!(invalid_first(obs::airmass_plane_parallel(<$t>::NAN)), "zenith");
                assert_eq!(invalid_first(obs::airmass_plane_parallel(-<$t>::MIN_POSITIVE)), "zenith");
                assert!(obs::airmass_plane_parallel(<$t as Lane>::k(0.0)).is_ok());
                // plate scale: zero, negative and non-finite focal length.
                for bad in [0.0, -<$t>::MIN_POSITIVE, <$t>::NAN, <$t>::NEG_INFINITY] {
                    assert_eq!(invalid_first(obs::plate_scale(bad)), "focal_length");
                }
            }
            #[test]
            fn transmission_monotone_and_bounded() {
                let grid: [$t; 7] = [0.0, 1e-6, 0.01, 0.3, 1.0, 2.5, 20.0];
                let tol = 8.0 * <$t>::EPSILON;
                for &tau in &grid {
                    for &x in &grid {
                        let t = obs::transmission(tau, x).unwrap();
                        assert!((0.0..=1.0).contains(&t), "range {tau} {x}");
                        // independent relation: magnitude change 2.5 log10(e) tau X equals -2.5 log10(T).
                        let exact = (-tau.f() * x.f()).exp();
                        assert!((t.f() - exact).abs() <= tol.f() * exact.max(1e-30) + 1e-30 + <$t>::MIN_POSITIVE.f());
                        for &d in &grid {
                            // nonincreasing in each variable
                            assert!(obs::transmission(tau + d, x).unwrap() <= t, "tau {tau} {x} {d}");
                            assert!(obs::transmission(tau, x + d).unwrap() <= t, "airmass {tau} {x} {d}");
                        }
                    }
                }
                // deliberate incorrect results fail the checks used above.
                let t = obs::transmission(<$t as Lane>::k(1.0), 1.0).unwrap();
                // a reversed (increasing) ordering predicate must fail on the real results.
                assert!(t >= obs::transmission(<$t as Lane>::k(1.0), 2.0).unwrap());
                assert!(t < obs::transmission(<$t as Lane>::k(1.0), 0.5).unwrap());
                assert!(((t * <$t as Lane>::k(1.01)).f() - (-1.0f64).exp()).abs() > tol.f());
            }
            #[test]
            fn noisy_regression_normal_equations() {
                // Deterministic noisy data (fixed small perturbations; not oracle fixtures).
                let xs: Vec<$t> = (0..12).map(|i| <$t as Lane>::k(1.0 + 0.37 * f64::from(i) + 0.05 * f64::from(i * 7 % 5))).collect();
                let noise: [$t; 12] = [0.013, -0.021, 0.008, 0.034, -0.017, 0.002, -0.029, 0.021, -0.006, 0.015, -0.011, -0.009];
                let ys: Vec<$t> = xs.iter().zip(noise).map(|(x, n)| 0.21 * x + 14.5 + n).collect();
                let check = |xs: &[$t], ys: &[$t]| {
                    let f = obs::langley_fit(xs, ys).unwrap();
                    let r: Vec<f64> = xs.iter().zip(ys).map(|(&x, &y)| y.f() - (f.intercept.f() + f.slope.f() * x.f())).collect();
                    let s0: f64 = r.iter().sum();
                    let s1: f64 = r.iter().zip(xs).map(|(r, &x)| r * x.f()).sum();
                    let scale: f64 = ys.iter().map(|y| y.f().abs()).sum::<f64>() * xs.iter().map(|x| x.f().abs()).fold(1.0, f64::max);
                    let bound = 64.0 * <$t>::EPSILON.f() * scale;
                    (s0.abs(), s1.abs(), bound, f)
                };
                let (s0, s1, bound, f) = check(&xs, &ys);
                assert!(s0 <= bound && s1 <= bound, "normal equations {s0:e} {s1:e} {bound:e}");
                // the checker rejects a deliberately wrong fit: perturbed slope breaks sum(r x) = 0.
                let wrong: Vec<f64> = xs.iter().zip(&ys).map(|(&x, &y)| y.f() - (f.intercept.f() + (f.slope.f() + 0.01) * x.f())).collect();
                let w1: f64 = wrong.iter().zip(&xs).map(|(r, &x)| r * x.f()).sum();
                assert!(w1.abs() > bound, "wrong fit not detected");
                // permutation invariance within the same bound.
                let mut idx: Vec<usize> = (0..12).collect();
                idx.reverse();
                idx.swap(2, 9);
                idx.swap(0, 5);
                let px: Vec<$t> = idx.iter().map(|&i| xs[i]).collect();
                let py: Vec<$t> = idx.iter().map(|&i| ys[i]).collect();
                let (p0, p1, pb, pf) = check(&px, &py);
                assert!(p0 <= pb && p1 <= pb);
                let tol = 64.0 * <$t>::EPSILON.f() * 100.0;
                assert!((pf.slope.f() - f.slope.f()).abs() <= tol, "slope permutation");
                assert!((pf.intercept.f() - f.intercept.f()).abs() <= tol * 10.0, "intercept permutation");
            }
        }
    )*};
}
lane_tests!(f64, f32);

#[test]
fn transmission_and_regression_properties() {
    // Independent identities: T(a+b, X) = T(a, X) T(b, X); T(tau, X) = exp(-tau X).
    for &(a, b, x) in &[
        (0.1_f64, 0.25, 1.0),
        (0.5, 0.5, 2.5),
        (0.0, 0.3, 4.0),
        (1.2, 0.01, 1.5),
    ] {
        let t = obs::transmission(a + b, x).unwrap();
        let p = obs::transmission(a, x).unwrap() * obs::transmission(b, x).unwrap();
        assert!(
            (t - p).abs() <= 8.0 * f64::EPSILON * t,
            "product {a} {b} {x}"
        );
        assert!((t - (-(a + b) * x).exp()).abs() <= 8.0 * f64::EPSILON * t);
        assert!(t <= obs::transmission(a, x).unwrap());
    }
    // Regression: an exact line is recovered; shifting y moves only the intercept;
    // scaling y scales both; swapping point order changes nothing material.
    let xs = [1.0_f64, 1.5, 2.0, 3.0, 4.5];
    let line = |m: f64, c: f64| -> Vec<f64> { xs.iter().map(|x| m * x + c).collect() };
    let base = obs::langley_fit(&xs, &line(0.25, 12.0)).unwrap();
    assert!((base.slope - 0.25).abs() < 1e-13 && (base.intercept - 12.0).abs() < 1e-12);
    let shifted = obs::langley_fit(&xs, &line(0.25, 15.0)).unwrap();
    assert!((shifted.slope - base.slope).abs() < 1e-13);
    assert!((shifted.intercept - base.intercept - 3.0).abs() < 1e-12);
    let scaled = obs::langley_fit(&xs, &line(0.75, 36.0)).unwrap();
    assert!((scaled.slope - 3.0 * base.slope).abs() < 1e-12);
    let rx: Vec<f64> = xs.iter().rev().copied().collect();
    let ry: Vec<f64> = line(0.25, 12.0).into_iter().rev().collect();
    let rev = obs::langley_fit(&rx, &ry).unwrap();
    assert!((rev.slope - base.slope).abs() < 1e-13);
}
