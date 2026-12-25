//! Tests of the fraction form of the config text (`p/q`) and of the exact-number check.
//!
//! The numeric key is `stellar_to_nebular` (range above 0, standard deviation `_sd`). The expected
//! bits come from integer division in the test, never from typed decimal text.

use ricemath_astro_obs::config::{ConfigError, ConfigErrorKind};
use ricemath_astro_obs::settings::{Settings, fraction};

const THIRD: f64 = 1.0 / 3.0;

fn yml(value: &str) -> String {
    format!("astroobs:\n  stellar_to_nebular: {value}\n")
}

fn env(value: &str) -> String {
    format!("RICEMATH_ASTROOBS_STELLAR_TO_NEBULAR={value}\n")
}

fn refused_both(value: &str, kind: ConfigErrorKind) {
    let t = yml(value);
    let mut s = Settings::DEFAULT;
    let e: ConfigError = s.apply_yaml(&t).unwrap_err();
    assert_eq!(e.kind, kind, "{value:?}");
    assert_eq!(e.line, 2, "{value:?}");
    let a = usize::try_from(e.start).unwrap();
    let b = usize::try_from(e.end).unwrap();
    assert_eq!(
        t.get(a..b).unwrap().trim(),
        value.trim_matches(['"', '\'']).trim(),
        "{value:?}"
    );
    assert_eq!(s, Settings::DEFAULT);
    let t = env(value);
    let e = s.apply_env_text(&t).unwrap_err();
    assert_eq!(e.kind, kind, "{value:?}");
    assert_eq!(e.line, 1, "{value:?}");
    assert!(e.end > e.start);
    assert_eq!(s, Settings::DEFAULT);
}

fn value_of(s: &Settings) -> f64 {
    s.get("stellar_to_nebular").unwrap()
}

#[test]
fn fraction_function() {
    assert_eq!(fraction(1, 3).unwrap().to_bits(), THIRD.to_bits());
    assert_eq!(fraction(-1, 3).unwrap().to_bits(), (-THIRD).to_bits());
    assert_eq!(fraction(6, 2), Some(3.0));
    assert_eq!(fraction(0, 5), Some(0.0));
    assert_eq!(fraction(1, 0), None);
    assert_eq!(fraction(1, -3), None);
    assert_eq!(fraction(i64::MIN, 1), None);
    assert_eq!(fraction(1, i64::MIN), None);
    let big = 1_i64 << 53;
    assert_eq!(fraction(big, 1), Some(9_007_199_254_740_992.0));
    assert_eq!(fraction(big + 1, 1), None);
    assert_eq!(fraction(1, big + 1), None);
    assert_eq!(fraction(-big, big), Some(-1.0));
    let n = 743_i64;
    let d = 336_i64;
    assert_eq!(
        fraction(n, d).unwrap().to_bits(),
        (743.0_f64 / 336.0).to_bits()
    );
    for k in 1..2000_i64 {
        let want = f64::from(i32::try_from(k).unwrap()) / 7.0;
        assert_eq!(fraction(k, 7).unwrap().to_bits(), want.to_bits());
    }
}

#[test]
fn good_fractions_in_both_forms() {
    for (text, want) in [
        ("1/3", THIRD),
        ("6/2", 3.0),
        ("+1/3", THIRD),
        ("-1/4", -0.25),
    ] {
        for quote in ["", "\"", "'"] {
            let v = format!("{quote}{text}{quote}");
            let mut s = Settings::DEFAULT;
            if want > 0.0 {
                assert_eq!(s.apply_yaml(&yml(&v)), Ok(1), "{v}");
                assert_eq!(value_of(&s).to_bits(), want.to_bits(), "{v}");
                let mut t = Settings::DEFAULT;
                assert_eq!(t.apply_env_text(&env(&v)), Ok(1), "{v}");
                assert_eq!(s, t);
            }
        }
    }
    let mut s = Settings::DEFAULT;
    s.apply_yaml("astroobs:\n  stellar_to_nebular: 1/3\n  stellar_to_nebular_sd: 1/8\n")
        .unwrap();
    assert_eq!(s.get("stellar_to_nebular_sd").unwrap(), 0.125);
    let mut t = Settings::DEFAULT;
    t.apply_env_text(
        "RICEMATH_ASTROOBS_STELLAR_TO_NEBULAR=1/3\nRICEMATH_ASTROOBS_STELLAR_TO_NEBULAR_SD=1/8\n",
    )
    .unwrap();
    assert_eq!(s, t);
    // A value without its `_sd` line keeps the exact fraction and the standard deviation 0.
    let mut u = Settings::DEFAULT;
    u.apply_yaml(&yml("1/3")).unwrap();
    assert_eq!(u.get("stellar_to_nebular_sd").unwrap(), 0.0);
}

#[test]
fn bad_fractions_give_bad_number() {
    for v in [
        "1/0",
        "1/-3",
        "1.5/2",
        "1/2/3",
        "1 / 3",
        "9007199254740993/1",
        "1/",
        "/3",
        "1e0/3",
    ] {
        refused_both(v, ConfigErrorKind::BadNumber);
    }
    let mut s = Settings::DEFAULT;
    let t = "astroobs:\n  stellar_to_nebular_sd: 1/x\n";
    assert_eq!(
        s.apply_yaml(t).unwrap_err().kind,
        ConfigErrorKind::BadNumber
    );
    assert_eq!(s, Settings::DEFAULT);
}

#[test]
fn fraction_out_of_range() {
    let mut s = Settings::DEFAULT;
    let e = s.apply_yaml(&yml("-1/3")).unwrap_err();
    assert_eq!(e.kind, ConfigErrorKind::OutOfRange);
    let e = s
        .apply_yaml("astroobs:\n  seeing_fried_factor: 3/1\n")
        .unwrap_err();
    assert_eq!(e.kind, ConfigErrorKind::OutOfRange);
    assert_eq!(s, Settings::DEFAULT);
    let e = s
        .apply_env_text("RICEMATH_ASTROOBS_SEEING_FRIED_FACTOR=3/1\n")
        .unwrap_err();
    assert_eq!(e.kind, ConfigErrorKind::OutOfRange);
}

#[test]
fn set_fraction_good_refused_unknown() {
    let mut s = Settings::DEFAULT;
    s.set_fraction("stellar_to_nebular", 1, 3).unwrap();
    assert_eq!(value_of(&s).to_bits(), THIRD.to_bits());
    assert_eq!(s.get("stellar_to_nebular_sd").unwrap(), 0.0);
    let before = s;
    for (n, d) in [(1, 0), (1, -3), (i64::MIN, 1), (1, (1_i64 << 53) + 1)] {
        let e = s.set_fraction("stellar_to_nebular", n, d).unwrap_err();
        assert_eq!(e.kind, ConfigErrorKind::BadNumber);
    }
    assert_eq!(s, before);
    let e = s.set_fraction("no_such_key", 1, 3).unwrap_err();
    assert_eq!(e.kind, ConfigErrorKind::UnknownKey);
    let e = s.set_fraction("stellar_to_nebular", -1, 3).unwrap_err();
    assert_eq!(e.kind, ConfigErrorKind::OutOfRange);
}

#[test]
fn written_text_uses_fractions_and_round_trips() {
    let mut s = Settings::DEFAULT;
    s.set_fraction("stellar_to_nebular", 1, 3).unwrap();
    s.set_fraction("dust_curve.r_v", 743, 336).unwrap();
    s.set("ab_zero_point", 48.1).unwrap();
    let text = s.yaml().to_string();
    assert!(text.contains("  stellar_to_nebular: 1/3 "), "{text}");
    assert!(text.contains("    r_v: 743/336 "), "{text}");
    assert!(text.contains("  ab_zero_point: 48.1 "), "{text}");
    let back = Settings::from_yaml(&text).unwrap();
    assert_eq!(back, s);
    assert_eq!(
        back.get("dust_curve.r_v").unwrap().to_bits(),
        (743.0_f64 / 336.0).to_bits()
    );
    assert_eq!(back.stellar_to_nebular.value().to_bits(), THIRD.to_bits());
    // A value with a standard deviation is written as decimal text.
    s.set("stellar_to_nebular_sd", 0.125).unwrap();
    let text = s.yaml().to_string();
    assert!(!text.contains("1/3"), "{text}");
    assert_eq!(Settings::from_yaml(&text).unwrap(), s);
    // The defaults have no fraction.
    assert!(!Settings::DEFAULT.yaml().to_string().contains('/'));
}
