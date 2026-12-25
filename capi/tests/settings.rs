//! C ABI of the settings block: the config cases of `tests/settings.rs` through the C calls.
use core::ffi::c_char;
use core::ptr::{null, null_mut};

use ricemath_astro_obs::config::ConfigErrorKind;
use ricemath_astro_obs::settings::Settings;
use ricemath_astro_obs::{dust, fluxdensity, seeing, spectrum};
use ricemath_astro_obs_capi as c;

fn detail() -> c::RmAstroobsErrorDetail {
    c::RmAstroobsErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

fn z(s: &str) -> Vec<c_char> {
    s.bytes()
        .map(|b| c_char::from_ne_bytes([b]))
        .chain([0])
        .collect()
}

/// A block of the caller: the size and the alignment come from the library.
struct Block(Vec<u64>);

impl Block {
    fn new() -> Self {
        assert!(c::settings::rm_astroobs_settings_align() <= 8);
        let n = c::settings::rm_astroobs_settings_size().div_ceil(8);
        let mut b = Self(vec![0; n]);
        // SAFETY: the block has the size and the alignment that the library names.
        let code = unsafe { c::settings::rm_astroobs_settings_default(b.ptr(), null_mut()) };
        assert_eq!(code, 0);
        b
    }
    fn ptr(&mut self) -> *mut u8 {
        self.0.as_mut_ptr().cast()
    }
    fn cptr(&self) -> *const u8 {
        self.0.as_ptr().cast()
    }
    fn yaml(&self) -> String {
        let mut buf = vec![c_char::default(); 4096];
        let mut n = 0usize;
        // SAFETY: valid block, buffer and output.
        let code = unsafe {
            c::settings::rm_astroobs_settings_write_yaml(
                self.cptr(),
                buf.as_mut_ptr(),
                buf.len(),
                &raw mut n,
                null_mut(),
            )
        };
        assert_eq!(code, 0);
        let bytes: Vec<u8> = buf.iter().take(n).map(|b| b.to_ne_bytes()[0]).collect();
        String::from_utf8(bytes).unwrap()
    }
    fn fingerprint(&self) -> u64 {
        let mut f = 0u64;
        // SAFETY: valid block and output.
        let code = unsafe {
            c::settings::rm_astroobs_settings_fingerprint(self.cptr(), &raw mut f, null_mut())
        };
        assert_eq!(code, 0);
        f
    }
    fn apply_yaml(&mut self, text: &str, d: &mut c::RmAstroobsErrorDetail) -> (i32, usize) {
        let t = z(text);
        let mut n = 0usize;
        // SAFETY: valid block, text, output and detail.
        let code = unsafe {
            c::settings::rm_astroobs_settings_apply_yaml(self.ptr(), t.as_ptr(), &raw mut n, d)
        };
        (code, n)
    }
}

const GOOD: [&str; 5] = [
    "---\n# ricemath.yml\nastroobs:\n  dust_curve: calzetti00\n  dust_curve.r_v: 4.05\n  dust_curve.r_v_sd: 0.80\n  stellar_to_nebular: 0.44\n  stellar_to_nebular_sd: 0.03\n  velocity_convention: radio\n  air_index:\n    set: ciddor1996\n  ab_zero_point: 48.60\ncosmo:\n  parameters: planck2018_ttteee_lowe_lensing\n",
    "astroobs:\r\n  dawes_coefficient: '1.2e2'\r\n  velocity_convention: \"relativistic\"\r\n",
    "",
    "astroobs:\n  air_index: edlen1953\n  seeing_fried_factor: 0.9\n",
    "astroobs:\n  rayleigh_exponent: 4.08\n  st_zero_point: 21.2\n",
];

const BAD: [(&str, ConfigErrorKind, u32); 7] = [
    (
        "astroobs:\n  no_such_key: 1\n",
        ConfigErrorKind::UnknownKey,
        2,
    ),
    (
        "astroobs:\n  ab_zero_point: abc\n",
        ConfigErrorKind::BadNumber,
        2,
    ),
    (
        "astroobs:\n  ab_zero_point: 70\n",
        ConfigErrorKind::OutOfRange,
        2,
    ),
    (
        "astroobs:\n  dust_curve: nothing\n",
        ConfigErrorKind::UnknownSet,
        2,
    ),
    (
        "astroobs:\n  ab_zero_point: 48.6\n  ab_zero_point: 48.7\n",
        ConfigErrorKind::DuplicateKey,
        3,
    ),
    (
        "astroobs:\n  dawes_coefficient: 100\n  rayleigh_exponent: x\n",
        ConfigErrorKind::BadNumber,
        3,
    ),
    (
        "astroobs:\nastroobs:\n",
        ConfigErrorKind::DuplicateSection,
        2,
    ),
];

#[test]
fn accepted_yaml_gives_the_settings_and_text_of_the_core() {
    for text in GOOD {
        let mut want = Settings::DEFAULT;
        let n = want.apply_yaml(text).unwrap();
        let mut b = Block::new();
        let mut d = detail();
        assert_eq!(b.apply_yaml(text, &mut d), (0, n), "{text:?}");
        assert_eq!(b.yaml(), want.yaml().to_string());
        assert_eq!(b.fingerprint(), want.fingerprint());
        // SAFETY: valid block and detail.
        assert_eq!(
            unsafe { c::settings::rm_astroobs_settings_validate(b.cptr(), &raw mut d) },
            0
        );
    }
}

#[test]
fn refused_yaml_gives_kind_line_range_and_changes_nothing() {
    for (text, kind, line) in BAD {
        let mut core = Settings::DEFAULT;
        let want = core.apply_yaml(text).unwrap_err();
        assert_eq!((want.kind, want.line), (kind, line), "{text:?}");
        let mut b = Block::new();
        let before = b.yaml();
        let mut d = detail();
        let (code, _) = b.apply_yaml(text, &mut d);
        // The text is argument 1 (0-based): code is kind 1 + 256 * 2.
        assert_eq!(code, 1 + 256 * 2, "{text:?}");
        assert_eq!(d.code, code);
        assert_eq!(d.index, u64::from(want.line));
        assert_eq!(d.expected, u64::from(want.start));
        assert_eq!(d.found, u64::from(want.end));
        assert_eq!(d.set & 7, 7);
        assert_eq!(b.yaml(), before, "an error changes nothing");
    }
}

#[test]
fn env_text_and_env_var_equal_the_core() {
    let text = "# a comment\nRICEMATH_ASTROOBS_AB_ZERO_POINT=48.5\nRICEMATH_ASTROOBS_VELOCITY_CONVENTION=radio\nOTHER=1\n";
    let mut want = Settings::DEFAULT;
    let n = want.apply_env_text(text).unwrap();
    let mut b = Block::new();
    let t = z(text);
    let mut got = 0usize;
    // SAFETY: valid block, text, output and detail.
    let code = unsafe {
        c::settings::rm_astroobs_settings_apply_env_text(
            b.ptr(),
            t.as_ptr(),
            &raw mut got,
            null_mut(),
        )
    };
    assert_eq!((code, got), (0, n));
    assert_eq!(b.yaml(), want.yaml().to_string());

    let (name, value, other) = (
        z("RICEMATH_ASTROOBS_DAWES_COEFFICIENT"),
        z("117"),
        z("HOME"),
    );
    let mut hit = -1i32;
    // SAFETY: valid block, texts, output and detail.
    let code = unsafe {
        c::settings::rm_astroobs_settings_apply_env_var(
            b.ptr(),
            name.as_ptr(),
            value.as_ptr(),
            &raw mut hit,
            null_mut(),
        )
    };
    assert_eq!((code, hit), (0, 1));
    want.apply_env_var("RICEMATH_ASTROOBS_DAWES_COEFFICIENT", "117")
        .unwrap();
    assert_eq!(b.yaml(), want.yaml().to_string());
    // SAFETY: as above.
    let code = unsafe {
        c::settings::rm_astroobs_settings_apply_env_var(
            b.ptr(),
            other.as_ptr(),
            value.as_ptr(),
            &raw mut hit,
            null_mut(),
        )
    };
    assert_eq!((code, hit), (0, 0));
    assert_eq!(b.yaml(), want.yaml().to_string());
}

#[test]
fn get_set_named_and_info() {
    let mut b = Block::new();
    let (k, sd) = (z("stellar_to_nebular"), z("stellar_to_nebular_sd"));
    let mut v = 0.0;
    // SAFETY: valid block, key, output and detail.
    unsafe {
        assert_eq!(
            c::settings::rm_astroobs_settings_set(b.ptr(), k.as_ptr(), 0.5, null_mut()),
            0
        );
        assert_eq!(
            c::settings::rm_astroobs_settings_set(b.ptr(), sd.as_ptr(), 0.125, null_mut()),
            0
        );
        assert_eq!(
            c::settings::rm_astroobs_settings_get(b.cptr(), k.as_ptr(), &raw mut v, null_mut()),
            0
        );
        assert_eq!(v.to_bits(), 0.5f64.to_bits());
        assert_eq!(
            c::settings::rm_astroobs_settings_get(b.cptr(), sd.as_ptr(), &raw mut v, null_mut()),
            0
        );
        assert_eq!(v.to_bits(), 0.125f64.to_bits());
    }
    let (dk, name) = (z("dust_curve"), z("smc_bar_g03"));
    let mut buf = [c_char::default(); 64];
    let mut n = 0usize;
    let mut d = detail();
    // SAFETY: valid block, texts, buffers and detail.
    unsafe {
        assert_eq!(
            c::settings::rm_astroobs_settings_set_named(
                b.ptr(),
                dk.as_ptr(),
                name.as_ptr(),
                &raw mut d
            ),
            0
        );
        assert_eq!(
            c::settings::rm_astroobs_settings_get_named(
                b.cptr(),
                dk.as_ptr(),
                buf.as_mut_ptr(),
                64,
                &raw mut n,
                null_mut()
            ),
            0
        );
        assert_eq!(n, 11);
        // A buffer that is too small: the code points at `capacity` (position 3) and `expected` is 12.
        let code = c::settings::rm_astroobs_settings_get_named(
            b.cptr(),
            dk.as_ptr(),
            buf.as_mut_ptr(),
            4,
            &raw mut n,
            &raw mut d,
        );
        assert_eq!(code, 1 + 256 * 4);
        assert_eq!((d.expected, d.found), (12, 4));
        let bad = z("nothing");
        let code = c::settings::rm_astroobs_settings_set_named(
            b.ptr(),
            dk.as_ptr(),
            bad.as_ptr(),
            &raw mut d,
        );
        assert_eq!(code, 1 + 256 * 3);
        let code =
            c::settings::rm_astroobs_settings_get(b.cptr(), bad.as_ptr(), &raw mut v, &raw mut d);
        assert_eq!(code, 1 + 256 * 2);
    }
    // Info of every key equals the core table.
    let count = c::settings::rm_astroobs_settings_key_count();
    assert_eq!(count, Settings::info().len());
    for (i, k) in Settings::info().iter().enumerate() {
        let mut info = c::settings::RmAstroobsKeyInfo {
            kind: 9,
            default_value: 0.0,
            min: 0.0,
            max: 0.0,
            key: [0; 32],
            default_name: [0; 32],
            unit: [0; 128],
            citation: [0; 128],
            locator: [0; 128],
            text: [0; 128],
        };
        // SAFETY: valid output.
        assert_eq!(
            unsafe { c::settings::rm_astroobs_settings_info(i, &raw mut info, null_mut()) },
            0
        );
        let key: Vec<u8> = info
            .key
            .iter()
            .map(|b| b.to_ne_bytes()[0])
            .take_while(|b| *b != 0)
            .collect();
        assert_eq!(key, k.key.as_bytes());
        assert_eq!(info.default_value.to_bits(), k.default.to_bits());
    }
    // SAFETY: valid output.
    let code = unsafe { c::settings::rm_astroobs_settings_info(count, null_mut(), &raw mut d) };
    assert_eq!(code, 1 + 256); // the index is argument 0 and is checked first
}

#[test]
fn null_and_misaligned_blocks_are_refused() {
    let mut d = detail();
    // SAFETY: a null block is allowed and refused.
    let code = unsafe { c::settings::rm_astroobs_settings_validate(null(), &raw mut d) };
    assert_eq!(code, 3 + 256);
    let mut raw = [0u64; 64];
    // SAFETY: valid memory; the block is misaligned on purpose and refused before any read.
    let code = unsafe {
        c::settings::rm_astroobs_settings_validate(raw.as_mut_ptr().cast::<u8>().add(1), &raw mut d)
    };
    assert_eq!(code, 1 + 256);
}

#[test]
fn with_functions_equal_the_core_for_default_and_changed_settings() {
    let mut b = Block::new();
    let mut own = Settings::DEFAULT;
    for step in 0..2 {
        if step == 1 {
            let t = "astroobs:\n  dust_curve: calzetti00\n  dust_curve.r_v: 4.05\n  air_index: edlen1953\n  velocity_convention: radio\n  ab_zero_point: 48.5\n  dawes_coefficient: 117\n  seeing_fried_factor: 0.9\n";
            own.apply_yaml(t).unwrap();
            assert_eq!(b.apply_yaml(t, &mut detail()).0, 0);
        }
        let mut o = 0.0_f64;
        let check = |code: i32, want: Result<f64, ricemath_astro_obs::Error>, o: f64| {
            assert_eq!(code, 0);
            assert_eq!(o.to_bits(), want.unwrap().to_bits());
        };
        // SAFETY: valid block and output in each call below.
        unsafe {
            let p = b.cptr();
            let code = c::settings::rm_astroobs_dust_extinction_ratio_with(
                p,
                0.55,
                &raw mut o,
                null_mut(),
            );
            check(code, dust::dust_extinction_ratio_with(&own, 0.55), o);
            let code = c::settings::rm_astroobs_dust_extinction_magnitude_with(
                p,
                0.55,
                0.3,
                &raw mut o,
                null_mut(),
            );
            check(
                code,
                dust::dust_extinction_magnitude_with(&own, 0.55, 0.3),
                o,
            );
            let code = c::settings::rm_astroobs_air_wavelength_from_vacuum_with(
                p,
                5500.0,
                &raw mut o,
                null_mut(),
            );
            check(
                code,
                spectrum::air_wavelength_from_vacuum_with(&own, 5500.0),
                o,
            );
            let code = c::settings::rm_astroobs_velocity_from_redshift_with(
                p,
                0.01,
                &raw mut o,
                null_mut(),
            );
            check(code, spectrum::velocity_from_redshift_with(&own, 0.01), o);
            let code = c::settings::rm_astroobs_ab_magnitude_with(p, 1e-26, &raw mut o, null_mut());
            check(code, fluxdensity::ab_magnitude_with(&own, 1e-26), o);
            let code = c::settings::rm_astroobs_dawes_limit_with(p, 100.0, &raw mut o, null_mut());
            check(code, seeing::dawes_limit_with(&own, 100.0), o);
            let code = c::settings::rm_astroobs_seeing_fwhm_fried_with(
                p,
                5.0e-7,
                0.1,
                &raw mut o,
                null_mut(),
            );
            check(code, seeing::seeing_fwhm_fried_with(&own, 5.0e-7, 0.1), o);
            let code =
                c::settings::rm_astroobs_stellar_colour_excess_with(p, 0.3, &raw mut o, null_mut());
            check(code, dust::stellar_colour_excess_with(&own, 0.3), o);
            // An invalid input keeps its position: `wavelength_um` is argument 1.
            let mut d = detail();
            let code = c::settings::rm_astroobs_dust_extinction_ratio_with(
                p, -1.0, &raw mut o, &raw mut d,
            );
            assert_eq!(code, 1 + 256 * 2);
        }
    }
}
