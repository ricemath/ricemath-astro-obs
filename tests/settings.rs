//! Tests of the `settings` and `config` modules and of the `_with` functions.
//!
//! The grammar is in `docs/pages/settings.md`. Each test runs in well under one second.

use ricemath_astro_obs::config::{ConfigError, ConfigErrorKind};
use ricemath_astro_obs::dust::*;
use ricemath_astro_obs::extinction::{rayleigh_optical_depth, rayleigh_optical_depth_with};
use ricemath_astro_obs::fluxdensity::*;
use ricemath_astro_obs::seeing::*;
use ricemath_astro_obs::settings::{KeyKind, Settings};
use ricemath_astro_obs::spectrum::*;
use ricemath_astro_obs::uncertain::Measured;

fn text_of<'a>(t: &'a str, e: &ConfigError) -> &'a str {
    let a = usize::try_from(e.start).unwrap();
    let b = usize::try_from(e.end).unwrap();
    t.get(a..b).unwrap()
}

/// Applies the text, expects the error, and checks that the settings did not change.
fn refused(text: &str, kind: ConfigErrorKind, line: u32, snippet: &str) {
    let mut s = Settings::DEFAULT;
    let e = s.apply_yaml(text).unwrap_err();
    assert_eq!(e.kind, kind, "{text:?}");
    assert_eq!(e.line, line, "{text:?}");
    assert_eq!(text_of(text, &e), snippet, "{text:?}");
    assert_eq!(s, Settings::DEFAULT, "an error changes nothing");
    assert_eq!(Settings::from_yaml(text).unwrap_err(), e);
}

fn bits(r: Result<f64, ricemath_astro_obs::Error>) -> u64 {
    r.unwrap().to_bits()
}

#[test]
fn default_gives_the_bits_of_the_plain_functions() {
    let s = Settings::DEFAULT;
    for wl in [0.2, 0.3, 0.55, 0.8, 1.5] {
        let c = DustCurve::from(CCM89_ODONNELL94);
        let r_v = CCM89_ODONNELL94.r_v;
        assert_eq!(
            bits(dust_extinction_ratio_with(&s, wl)),
            bits(dust_extinction_ratio(&c, wl, r_v))
        );
        assert_eq!(
            bits(dust_extinction_coefficient_with(&s, wl)),
            bits(dust_extinction_coefficient(&c, wl, r_v))
        );
        assert_eq!(
            bits(dust_extinction_magnitude_with(&s, wl, 0.37)),
            bits(dust_extinction_magnitude(&c, wl, r_v, 0.37))
        );
    }
    for e in [-0.3, 0.0, 0.1, 1.7] {
        assert_eq!(
            bits(stellar_colour_excess_with(&s, e)),
            bits(stellar_colour_excess(e, STELLAR_TO_NEBULAR_CALZETTI00))
        );
    }
}

#[test]
fn default_gives_the_bits_of_the_spectrum_functions() {
    let s = Settings::DEFAULT;
    for wl in [2500.0, 5000.0, 6563.0, 12000.0] {
        let set = &AIR_CIDDOR_1996;
        assert_eq!(
            bits(air_refractivity_with(&s, wl)),
            bits(air_refractivity(set, wl))
        );
        assert_eq!(
            bits(air_wavelength_from_vacuum_with(&s, wl)),
            bits(air_wavelength_from_vacuum(set, wl))
        );
        assert_eq!(
            bits(vacuum_wavelength_from_air_with(&s, wl)),
            bits(vacuum_wavelength_from_air(set, wl))
        );
    }
    let o = VelocityConvention::Optical;
    for z in [-0.5, 0.0, 0.01, 0.3, 3.0] {
        assert_eq!(
            bits(velocity_from_redshift_with(&s, z)),
            bits(velocity_from_redshift(o, z))
        );
    }
    for v in [-1.0e5, 0.0, 123.4, 2.0e5] {
        assert_eq!(
            bits(redshift_from_velocity_with(&s, v)),
            bits(redshift_from_velocity(o, v))
        );
    }
    assert_eq!(
        bits(velocity_from_wavelength_with(&s, 6570.0, 6562.8)),
        bits(velocity_from_wavelength(o, 6570.0, 6562.8))
    );
}

#[test]
fn default_gives_the_bits_of_the_photometry_seeing_and_extinction_functions() {
    let s = Settings::DEFAULT;
    for f in [1e-3, 0.7, 3631.0, 1e9] {
        assert_eq!(bits(ab_magnitude_with(&s, f)), bits(ab_magnitude(f)));
        assert_eq!(bits(st_magnitude_with(&s, f)), bits(st_magnitude(f)));
    }
    for m in [-5.0, 0.0, 8.9, 21.1, 30.5] {
        assert_eq!(
            bits(flux_density_from_ab_with(&s, m)),
            bits(flux_density_from_ab(m))
        );
        assert_eq!(
            bits(flux_density_from_st_with(&s, m)),
            bits(flux_density_from_st(m))
        );
    }
    for (a, b) in [(5.0e-7, 0.1), (2.2e-6, 0.37), (1.0, 3.0)] {
        assert_eq!(
            bits(seeing_fwhm_fried_with(&s, a, b)),
            bits(seeing_fwhm_fried(a, b))
        );
        assert_eq!(
            bits(seeing_fwhm_power_with(&s, 1.1, a, b)),
            bits(seeing_fwhm_power(1.1, a, b))
        );
    }
    for d in [1.0, 60.0, 114.3, 8200.0] {
        assert_eq!(bits(dawes_limit_with(&s, d)), bits(dawes_limit(d)));
    }
    for (w, p) in [(450.0, 900.0), (700.0, 1013.0)] {
        assert_eq!(
            bits(rayleigh_optical_depth_with(&s, 0.1, w, 550.0, p, 1013.0)),
            bits(rayleigh_optical_depth(0.1, w, 550.0, p, 1013.0))
        );
    }
}

#[test]
fn named_sets_give_the_bits_of_their_consts() {
    let mut s = Settings::DEFAULT;
    for (name, c) in [
        ("ccm89", DustCurve::from(CCM89)),
        ("ccm89_odonnell94", CCM89_ODONNELL94.into()),
        ("calzetti00", CALZETTI00.into()),
        ("smc_bar_g03", SMC_BAR_G03.into()),
    ] {
        s.set_named("dust_curve", name).unwrap();
        assert_eq!(s.dust_curve, c);
        assert_eq!(s.get_named("dust_curve").unwrap(), name);
        let r_v = s.r_v();
        assert_eq!(
            bits(dust_extinction_ratio_with(&s, 0.2)),
            bits(dust_extinction_ratio(&c, 0.2, r_v))
        );
    }
    assert_eq!(s.r_v().to_bits(), SMC_BAR_G03.r_v.to_bits());
    assert_eq!(s.r_v_std_dev().to_bits(), SMC_BAR_G03.r_v_std_dev.to_bits());
    for set in [
        AIR_CIDDOR_1996,
        AIR_PECK_REEDER,
        AIR_EDLEN_1953,
        AIR_IUGG_1999,
    ] {
        s.set_named("air_index", set.key).unwrap();
        assert_eq!(s.air_index, set);
        assert_eq!(
            bits(air_wavelength_from_vacuum_with(&s, 5000.0)),
            bits(air_wavelength_from_vacuum(&set, 5000.0))
        );
    }
    for (name, c) in [
        ("radio", VelocityConvention::Radio),
        ("optical", VelocityConvention::Optical),
        ("relativistic", VelocityConvention::Relativistic),
    ] {
        s.set_named("velocity_convention", name).unwrap();
        assert_eq!(s.velocity_convention, c);
        assert_eq!(
            bits(velocity_from_redshift_with(&s, 0.3)),
            bits(velocity_from_redshift(c, 0.3))
        );
    }
    let e = s.set_named("dust_curve", "nope").unwrap_err();
    assert_eq!((e.kind, e.line), (ConfigErrorKind::UnknownSet, 0));
    let e = s.set_named("ab_zero_point", "x").unwrap_err();
    assert_eq!(e.kind, ConfigErrorKind::UnknownKey);
}

#[test]
fn changed_settings_change_results_the_same_way_by_attribute_yaml_and_env() {
    let base = Settings::DEFAULT;
    let mut attr = Settings::DEFAULT;
    attr.ab_zero_point = 48.5;
    attr.set_named("velocity_convention", "radio").unwrap();
    attr.set_named("dust_curve", "calzetti00").unwrap();
    attr.set("dust_curve.r_v", 3.5).unwrap();
    attr.set("dust_curve.r_v_sd", 0.25).unwrap();
    attr.set("rayleigh_exponent", 3.5).unwrap();

    let mut yml = Settings::DEFAULT;
    let n = yml
        .apply_yaml(
            "astroobs:\n  ab_zero_point: 48.5\n  velocity_convention: radio\n  dust_curve:\n    set: calzetti00\n    r_v: 3.5\n    r_v_sd: 0.25\n  rayleigh_exponent: 3.5\n",
        )
        .unwrap();
    assert_eq!(n, 6);

    let mut env = Settings::DEFAULT;
    let n = env
        .apply_env_text(
            "# comment\nOTHER=1\nexport RICEMATH_ASTROOBS_AB_ZERO_POINT = 48.5 \nRICEMATH_ASTROOBS_VELOCITY_CONVENTION='radio'\nRICEMATH_ASTROOBS_DUST_CURVE=calzetti00\nRICEMATH_ASTROOBS_DUST_CURVE__R_V=3.5\r\nRICEMATH_ASTROOBS_DUST_CURVE__R_V_SD=\"0.25\"\n\nRICEMATH_ASTROOBS_RAYLEIGH_EXPONENT=3.5\n",
        )
        .unwrap();
    assert_eq!(n, 6);
    assert_eq!(attr, yml);
    assert_eq!(attr, env);

    let f = |s: &Settings| {
        [
            ab_magnitude_with(s, 2.0).unwrap().to_bits(),
            velocity_from_redshift_with(s, 0.2).unwrap().to_bits(),
            dust_extinction_magnitude_with(s, 0.5, 0.2)
                .unwrap()
                .to_bits(),
            rayleigh_optical_depth_with(s, 0.1, 450.0, 550.0, 900.0, 1013.0)
                .unwrap()
                .to_bits(),
        ]
    };
    assert_eq!(f(&attr), f(&yml));
    assert_eq!(f(&attr), f(&env));
    for (a, b) in f(&attr).iter().zip(f(&base)) {
        assert_ne!(*a, b, "each function changes with its setting");
    }
}

#[test]
fn env_variable_one_by_one() {
    let mut s = Settings::DEFAULT;
    assert_eq!(s.apply_env_var("PATH", "/bin"), Ok(false));
    assert_eq!(
        s.apply_env_var("RICEMATH_ASTROOBS_ST_ZERO_POINT", "21.0"),
        Ok(true)
    );
    assert_eq!(s.st_zero_point, 21.0);
    let e = s
        .apply_env_var("RICEMATH_ASTROOBS_NO_KEY", "1")
        .unwrap_err();
    assert_eq!((e.kind, e.line), (ConfigErrorKind::UnknownKey, 0));
    let e = s
        .apply_env_var("RICEMATH_ASTROOBS_ST_ZERO_POINT", "99")
        .unwrap_err();
    assert_eq!(e.kind, ConfigErrorKind::OutOfRange);
    assert_eq!(s.st_zero_point, 21.0);
    let e = s
        .apply_env_var("RICEMATH_ASTROOBS_DUST_CURVE", "zz")
        .unwrap_err();
    assert_eq!(e.kind, ConfigErrorKind::UnknownSet);
    // An env text with an unknown key of this library is an error with its line and range.
    let t = "A=1\nRICEMATH_ASTROOBS_BAD=1\n";
    let e = s.apply_env_text(t).unwrap_err();
    assert_eq!(
        (e.kind, e.line, text_of(t, &e)),
        (ConfigErrorKind::UnknownKey, 2, "BAD")
    );
    let t = "RICEMATH_ASTROOBS_AB_ZERO_POINT=48.5\nRICEMATH_ASTROOBS_AB_ZERO_POINT=48.6\n";
    let e = s.apply_env_text(t).unwrap_err();
    assert_eq!((e.kind, e.line), (ConfigErrorKind::DuplicateKey, 2));
    let t = "RICEMATH_ASTROOBS_AB_ZERO_POINT=x y\n";
    let e = s.apply_env_text(t).unwrap_err();
    assert_eq!(
        (e.kind, text_of(t, &e)),
        (ConfigErrorKind::BadNumber, "x y")
    );
    assert_eq!(s.ab_zero_point, 48.60);
}

#[test]
fn accepted_forms() {
    let example = "---\n# ricemath.yml\nastroobs:\n  dust_curve: calzetti00             # a named curve\n  dust_curve.r_v: 4.05\n  dust_curve.r_v_sd: 0.80\n  stellar_to_nebular: 0.44\n  stellar_to_nebular_sd: 0.03\n  velocity_convention: radio\n  air_index:\n    set: ciddor1996\n  ab_zero_point: 48.60\ncosmo:\n  parameters: planck2018_ttteee_lowe_lensing\n";
    let mut s = Settings::DEFAULT;
    assert_eq!(s.apply_yaml(example), Ok(8));
    assert_eq!(s.velocity_convention, VelocityConvention::Radio);
    assert_eq!(s.dust_curve, DustCurve::from(CALZETTI00));
    // CRLF, quotes, scientific notation, an empty file and a file without the section.
    let mut t = Settings::DEFAULT;
    let n = t
        .apply_yaml("astroobs:\r\n  dawes_coefficient: '1.2e2'\r\n  velocity_convention: \"relativistic\"\r\n")
        .unwrap();
    assert_eq!((n, t.dawes_coefficient), (2, 120.0));
    assert_eq!(Settings::DEFAULT.clone().apply_yaml(""), Ok(0));
    assert_eq!(
        Settings::DEFAULT
            .clone()
            .apply_yaml("cosmo:\n  - a\n  [x]: 1\n\tbad\n"),
        Err(ConfigError {
            kind: ConfigErrorKind::BadSyntax,
            line: 4,
            start: 22,
            end: 23
        })
    );
    assert_eq!(
        Settings::DEFAULT
            .clone()
            .apply_yaml("cosmo:\n  list:\n    - a\n"),
        Ok(0)
    );
    // Rule 5: a number that the text sets has the standard deviation 0; `_sd` alone keeps the value.
    let mut u = Settings::DEFAULT;
    u.apply_yaml("astroobs:\n  stellar_to_nebular: 0.5\n")
        .unwrap();
    assert_eq!(
        (u.stellar_to_nebular.value(), u.stellar_to_nebular.std_dev()),
        (0.5, 0.0)
    );
    let mut u = Settings::DEFAULT;
    u.apply_yaml("astroobs:\n  stellar_to_nebular_sd: 0.1\n")
        .unwrap();
    assert_eq!(
        (u.stellar_to_nebular.value(), u.stellar_to_nebular.std_dev()),
        (0.44, 0.1)
    );
    // Rule 6: a coefficient line applies after the selection, in any order of the lines.
    let mut a = Settings::DEFAULT;
    a.apply_yaml("astroobs:\n  dust_curve.scale: 3\n  dust_curve: calzetti00\n")
        .unwrap();
    let mut b = Settings::DEFAULT;
    b.apply_yaml("astroobs:\n  dust_curve: calzetti00\n  dust_curve.scale: 3\n")
        .unwrap();
    assert_eq!(a, b);
    assert_eq!(a.get("dust_curve.scale"), Ok(3.0));
    assert_eq!(a.get("dust_curve.blue_2"), Ok(CALZETTI00.blue[2]));
    let mut c = Settings::DEFAULT;
    c.set_named("air_index", "iugg1999").unwrap();
    c.set("air_index.a2", 1.5e-6).unwrap();
    assert_eq!(c.get("air_index.a2"), Ok(1.5e-6));
    assert_eq!(
        c.get("air_index.b1").unwrap_err().kind,
        ConfigErrorKind::UnknownKey
    );
}

#[test]
fn refused_forms_with_kind_line_and_range() {
    use ConfigErrorKind as K;
    refused(
        "astroobs:\n  no_such_key: 1\n",
        K::UnknownKey,
        2,
        "no_such_key",
    );
    refused(
        "astroobs:\n  ab_zero_point_sd: 1\n",
        K::UnknownKey,
        2,
        "ab_zero_point_sd",
    );
    refused("astroobs:\n  ab_zero_point: abc\n", K::BadNumber, 2, "abc");
    refused("astroobs:\n  ab_zero_point: inf\n", K::BadNumber, 2, "inf");
    refused("astroobs:\n  ab_zero_point: NaN\n", K::BadNumber, 2, "NaN");
    refused(
        "astroobs:\n  ab_zero_point: 1e999\n",
        K::BadNumber,
        2,
        "1e999",
    );
    refused("astroobs:\n  ab_zero_point: 70\n", K::OutOfRange, 2, "70");
    refused("astroobs:\n  dust_curve.r_v: 0\n", K::OutOfRange, 2, "0");
    refused(
        "astroobs:\n  seeing_fried_factor: 2.5\n",
        K::OutOfRange,
        2,
        "2.5",
    );
    refused(
        "astroobs:\n  stellar_to_nebular: 0.4\n  stellar_to_nebular_sd: -0.1\n",
        K::NegativeStdDev,
        3,
        "-0.1",
    );
    refused("astroobs:\n  dust_curve: foo\n", K::UnknownSet, 2, "foo");
    refused(
        "astroobs:\n  air_index:\n    set: \"foo\"\n",
        K::UnknownSet,
        3,
        "foo",
    );
    refused(
        "astroobs:\n  air_index:\n    set: ciddor1996\n    other:\n      a: 1\n",
        K::TooDeep,
        5,
        "a",
    );
    refused(
        "astroobs:\n  air_index:\n    set: ciddor1996\n      a: 1\n",
        K::TooDeep,
        4,
        "a",
    );
    refused("astroobs:\n\tab_zero_point: 48\n", K::BadSyntax, 2, "\t");
    refused(
        "astroobs:\n  ab_zero_point 48\n",
        K::BadSyntax,
        2,
        "ab_zero_point 48",
    );
    refused("astroobs:\n  ab_zero_point: 4 8\n", K::BadSyntax, 2, "4 8");
    refused(
        "astroobs:\n  air_index:\nother: 1\n",
        K::BadSyntax,
        2,
        "air_index",
    );
}

#[test]
fn refused_forms_outside_the_subset_and_duplicates() {
    use ConfigErrorKind as K;
    refused("astroobs:\n  - a\n", K::NotSupported, 2, "- a");
    refused(
        "astroobs:\n  ab_zero_point: [1, 2]\n",
        K::NotSupported,
        2,
        "[1, 2]",
    );
    refused(
        "astroobs:\n  ab_zero_point: {a: 1}\n",
        K::NotSupported,
        2,
        "{a: 1}",
    );
    refused(
        "astroobs:\n  ab_zero_point: &x 1\n",
        K::NotSupported,
        2,
        "&x 1",
    );
    refused("astroobs:\n  ab_zero_point: *x\n", K::NotSupported, 2, "*x");
    refused(
        "astroobs:\n  ab_zero_point: !t 1\n",
        K::NotSupported,
        2,
        "!t 1",
    );
    refused("astroobs:\n  ab_zero_point: |\n", K::NotSupported, 2, "|");
    refused(
        "astroobs:\n  ab_zero_point: 48\n  ab_zero_point: 49\n",
        K::DuplicateKey,
        3,
        "ab_zero_point",
    );
    refused(
        "astroobs:\n  dust_curve: ccm89\n  dust_curve:\n    set: calzetti00\n",
        K::DuplicateKey,
        4,
        "set",
    );
    refused(
        "astroobs:\n  st_zero_point: 21\nastroobs:\n",
        K::DuplicateSection,
        3,
        "astroobs",
    );
    refused("---\nastroobs:\n---\n", K::BadSyntax, 3, "---");
    refused("astroobs: 5\n", K::BadSyntax, 1, "astroobs: 5");
    refused(
        "  ab_zero_point: 48\n",
        K::BadSyntax,
        1,
        "ab_zero_point: 48",
    );
}

#[test]
fn a_failing_apply_changes_nothing_even_after_valid_lines() {
    let mut s = Settings::DEFAULT;
    s.ab_zero_point = 48.55;
    let before = s;
    let t =
        "astroobs:\n  st_zero_point: 21.2\n  velocity_convention: radio\n  dawes_coefficient: 1\n";
    let e = s.apply_yaml(t).unwrap_err();
    assert_eq!((e.kind, e.line), (ConfigErrorKind::OutOfRange, 4));
    assert_eq!(s, before);
    let e = s
        .apply_env_text("RICEMATH_ASTROOBS_ST_ZERO_POINT=21.2\nRICEMATH_ASTROOBS_X=1\n")
        .unwrap_err();
    assert_eq!(e.kind, ConfigErrorKind::UnknownKey);
    assert_eq!(s, before);
    assert_eq!(format!("{e}"), "line 2: unknown key");
}

#[test]
fn written_text_gives_equal_settings_and_the_fingerprint() {
    let d = Settings::DEFAULT;
    let text = d.yaml().to_string();
    assert!(text.starts_with("astroobs:\n"));
    assert!(text.lines().skip(1).all(|l| l.contains("   # ")));
    let back = Settings::from_yaml(&text).unwrap();
    assert_eq!(back, d);
    assert_eq!(back.fingerprint(), d.fingerprint());

    let mut c = Settings::DEFAULT;
    c.set_named("dust_curve", "ccm89").unwrap();
    c.set("dust_curve.opt_a_3", -0.0125).unwrap();
    c.set("dust_curve.r_v", 3.3).unwrap();
    c.set("dust_curve.r_v_sd", 0.2).unwrap();
    c.set_named("air_index", "peck_reeder1972").unwrap();
    c.set("air_index.b1", 0.058).unwrap();
    c.set_named("velocity_convention", "relativistic").unwrap();
    c.set("stellar_to_nebular", 0.5).unwrap();
    c.set("stellar_to_nebular_sd", 0.01).unwrap();
    c.set("dawes_coefficient", 115.5).unwrap();
    c.set("seeing_wavelength_exponent", -0.25).unwrap();
    c.validate().unwrap();
    let t = c.yaml().to_string();
    let back = Settings::from_yaml(&t).unwrap();
    assert_eq!(back, c);
    assert_eq!(back.fingerprint(), c.fingerprint());
    assert_ne!(c.fingerprint(), d.fingerprint());
    let mut c2 = c;
    c2.rayleigh_exponent = 3.9;
    assert_ne!(c2.fingerprint(), c.fingerprint());
    // The other curve forms too.
    for name in ["calzetti00", "smc_bar_g03", "ccm89_odonnell94"] {
        let mut s = Settings::DEFAULT;
        s.set_named("dust_curve", name).unwrap();
        s.set_named("air_index", "iugg1999").unwrap();
        assert_eq!(Settings::from_yaml(&s.yaml().to_string()).unwrap(), s);
    }
}

#[test]
fn table_of_keys_and_validate() {
    let info = Settings::info();
    assert_eq!(info.len(), 11);
    for k in info {
        match k.kind {
            KeyKind::Number => {
                let v = Settings::DEFAULT.get(k.key).unwrap();
                assert_eq!(v.to_bits(), k.default.to_bits(), "{}", k.key);
                assert!(!k.citation.is_empty() && !k.locator.is_empty() && !k.text.is_empty());
            }
            _ => assert_eq!(Settings::DEFAULT.get_named(k.key).unwrap(), k.default_name),
        }
    }
    assert_eq!(Settings::default(), Settings::DEFAULT);
    let mut s = Settings::DEFAULT;
    s.ab_zero_point = 70.0;
    assert_eq!(s.validate().unwrap_err().kind, ConfigErrorKind::OutOfRange);
    let mut s = Settings::DEFAULT;
    s.stellar_to_nebular = Measured::new(-1.0, 0.0).unwrap();
    assert!(s.validate().is_err());
    let mut d = Settings::DEFAULT;
    let e = d.set("ab_zero_point", f64::NAN).unwrap_err();
    assert_eq!(e.kind, ConfigErrorKind::OutOfRange);
}

#[test]
fn forms_with_uncertainty() {
    let s = Settings::DEFAULT;
    let e = Measured::new(0.2, 0.02).unwrap();
    let a = dust_extinction_magnitude_with_u(&s, 0.55, e).unwrap();
    assert_eq!(
        a.value.to_bits(),
        dust_extinction_magnitude_with(&s, 0.55, 0.2)
            .unwrap()
            .to_bits()
    );
    let k = dust_extinction_coefficient_with(&s, 0.55).unwrap();
    assert!(
        (a.std_dev - k * 0.02).abs() < 1e-15,
        "R_V of CCM has no standard deviation"
    );
    let mut c = Settings::DEFAULT;
    c.set_named("dust_curve", "calzetti00").unwrap();
    let b = dust_extinction_magnitude_with_u(&c, 0.55, Measured::exact(0.2)).unwrap();
    assert!(b.std_dev > 0.0, "R_V of Calzetti has a standard deviation");
    let n = stellar_colour_excess_with_u(&s, Measured::new(1.0, 0.1).unwrap()).unwrap();
    assert_eq!(n.value, 0.44);
    let expected = (0.44_f64 * 0.1).hypot(0.03);
    assert!((n.std_dev - expected).abs() < 1e-15);
    assert!(dust_extinction_magnitude_with_u(&s, -1.0, e).is_err());
}
