//! Tests of the six interpolative air mass formulas (Young and Irvine, Hardie, Rozenberg,
//! Kasten and Young, Young, Pickering). Reference values: `tests/data/airmass_formulas.tsv`,
//! written by `tools/oracle/gen_airmass_formulas.py` (mpmath), which shares no code with the crate.

use ricemath_astro_obs::{
    Error, airmass_hardie, airmass_kasten_young, airmass_pickering, airmass_rozenberg,
    airmass_spherical, airmass_young, airmass_young_irvine,
};

const TABLE: &str = include_str!("data/airmass_formulas.tsv");

type Formula = fn(f64) -> Result<f64, Error>;

fn formula(name: &str) -> Formula {
    match name {
        "airmass_young_irvine" => airmass_young_irvine::<f64>,
        "airmass_hardie" => airmass_hardie::<f64>,
        "airmass_rozenberg" => airmass_rozenberg::<f64>,
        "airmass_kasten_young" => airmass_kasten_young::<f64>,
        "airmass_young" => airmass_young::<f64>,
        "airmass_pickering" => airmass_pickering::<f64>,
        other => panic!("unknown formula {other}"),
    }
}

const NAMES: [&str; 6] = [
    "airmass_young_irvine",
    "airmass_hardie",
    "airmass_rozenberg",
    "airmass_kasten_young",
    "airmass_young",
    "airmass_pickering",
];

fn deg(d: f64) -> f64 {
    d * core::f64::consts::PI / 180.0
}

#[test]
fn matches_reference_table() {
    let mut rows = 0;
    for line in TABLE.lines().filter(|l| !l.starts_with('#')) {
        let mut parts = line.split('\t');
        let name = parts.next().expect("name");
        let zd: f64 = parts
            .next()
            .expect("zenith")
            .parse()
            .expect("zenith number");
        let want: f64 = parts.next().expect("value").parse().expect("value number");
        let got = formula(name)(deg(zd)).expect("reference angle is in range");
        assert!(
            (got - want).abs() <= 1e-12 * want.abs().max(1.0),
            "{name} at {zd} deg: got {got}, want {want}"
        );
        rows += 1;
    }
    assert_eq!(rows, 111);
}

#[test]
fn unity_at_zenith_within_fit_error() {
    // The fit error at the zenith, as stated in each function's documentation.
    let tol = [1e-12, 1e-12, 1e-6, 1e-3, 1e-6, 1e-6];
    for (name, t) in NAMES.iter().zip(tol) {
        let x = formula(name)(0.0).expect("zenith 0 is in range");
        assert!((x - 1.0).abs() <= t, "{name} at zenith 0 gives {x}");
    }
}

#[test]
fn rises_with_zenith_over_each_range() {
    for name in NAMES {
        let top = match name {
            "airmass_young_irvine" => 80,
            "airmass_hardie" => 85,
            _ => 90,
        };
        let f = formula(name);
        let mut prev = f(0.0).expect("in range");
        for zd in 1..=top {
            let x = f(deg(f64::from(zd))).expect("in range");
            assert!(x > prev, "{name} does not rise at {zd} deg");
            prev = x;
        }
    }
}

#[test]
fn rozenberg_is_forty_and_kasten_young_near_thirty_eight_at_ninety() {
    let r = airmass_rozenberg(core::f64::consts::FRAC_PI_2).expect("horizon is in range");
    assert!((r - 40.0).abs() <= 1e-9, "Rozenberg at 90 deg: {r}");
    let k = airmass_kasten_young(core::f64::consts::FRAC_PI_2).expect("horizon is in range");
    assert!((k - 37.9).abs() <= 0.1, "Kasten-Young at 90 deg: {k}");
}

#[test]
fn agrees_with_spherical_within_one_percent_at_sixty() {
    let reference = airmass_spherical(deg(60.0), 6371.0 / 8.4).expect("in range");
    for name in NAMES {
        let x = formula(name)(deg(60.0)).expect("in range");
        assert!(
            (x / reference - 1.0).abs() < 0.01,
            "{name} at 60 deg: {x} against spherical {reference}"
        );
    }
}

#[test]
fn single_precision_matches_double_at_sixty() {
    use ricemath_astro_obs::{
        airmass_hardie, airmass_kasten_young, airmass_pickering, airmass_rozenberg, airmass_young,
        airmass_young_irvine,
    };
    let z = core::f32::consts::FRAC_PI_3;
    let pairs: [(f64, f32); 6] = [
        (
            airmass_young_irvine(deg(60.0)).expect("in range"),
            airmass_young_irvine(z).expect("in range"),
        ),
        (
            airmass_hardie(deg(60.0)).expect("in range"),
            airmass_hardie(z).expect("in range"),
        ),
        (
            airmass_rozenberg(deg(60.0)).expect("in range"),
            airmass_rozenberg(z).expect("in range"),
        ),
        (
            airmass_kasten_young(deg(60.0)).expect("in range"),
            airmass_kasten_young(z).expect("in range"),
        ),
        (
            airmass_young(deg(60.0)).expect("in range"),
            airmass_young(z).expect("in range"),
        ),
        (
            airmass_pickering(deg(60.0)).expect("in range"),
            airmass_pickering(z).expect("in range"),
        ),
    ];
    for (d, s) in pairs {
        assert!((d - f64::from(s)).abs() < 1e-5, "f32 {s} against f64 {d}");
    }
}

#[test]
fn limited_inputs_refuse_out_of_range_zenith() {
    let cases: [(&str, Formula, f64); 3] = [
        ("young_irvine", airmass_young_irvine::<f64>, 81.0),
        ("hardie", airmass_hardie::<f64>, 86.0),
        ("rozenberg", airmass_rozenberg::<f64>, 91.0),
    ];
    for (name, f, zd) in cases {
        let e = f(deg(zd)).expect_err(name);
        assert!(
            matches!(e, Error::InvalidInput { name: "zenith", .. }),
            "{name} at {zd} deg: {e:?}"
        );
    }
}

#[test]
fn every_formula_refuses_negative_and_nan_zenith() {
    for name in NAMES {
        let f = formula(name);
        assert!(
            matches!(f(-1e-3), Err(Error::InvalidInput { name: "zenith", .. })),
            "{name}"
        );
        assert!(
            matches!(f(f64::NAN), Err(Error::InvalidInput { name: "zenith", .. })),
            "{name}"
        );
    }
}
