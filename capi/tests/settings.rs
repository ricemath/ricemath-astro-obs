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

type D = c::RmAstroobsErrorDetail;
type With1 = unsafe extern "C" fn(*const u8, f64, *mut f64, *mut D) -> i32;
type With2 = unsafe extern "C" fn(*const u8, f64, f64, *mut f64, *mut D) -> i32;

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
        String::from_utf8_lossy(&bytes).into_owned()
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
    fn validate(&self, d: &mut D) -> i32 {
        // SAFETY: valid block and detail.
        unsafe { c::settings::rm_astroobs_settings_validate(self.cptr(), d) }
    }
    fn apply_yaml(&mut self, text: &str, d: &mut D) -> (i32, usize) {
        let t = z(text);
        let mut n = 0usize;
        // SAFETY: valid block, text, output and detail.
        let code = unsafe {
            c::settings::rm_astroobs_settings_apply_yaml(self.ptr(), t.as_ptr(), &raw mut n, d)
        };
        (code, n)
    }
    fn apply_env_text(&mut self, text: &str) -> (i32, usize) {
        let t = z(text);
        let mut n = 0usize;
        // SAFETY: valid block, text and output.
        let code = unsafe {
            c::settings::rm_astroobs_settings_apply_env_text(
                self.ptr(),
                t.as_ptr(),
                &raw mut n,
                null_mut(),
            )
        };
        (code, n)
    }
    fn apply_env_var(&mut self, name: &str, value: &str) -> (i32, i32) {
        let (n, v) = (z(name), z(value));
        let mut hit = -1i32;
        // SAFETY: valid block, texts and output.
        let code = unsafe {
            c::settings::rm_astroobs_settings_apply_env_var(
                self.ptr(),
                n.as_ptr(),
                v.as_ptr(),
                &raw mut hit,
                null_mut(),
            )
        };
        (code, hit)
    }
    fn set(&mut self, key: &str, value: f64, d: &mut D) -> i32 {
        let k = z(key);
        // SAFETY: valid block, key and detail.
        unsafe { c::settings::rm_astroobs_settings_set(self.ptr(), k.as_ptr(), value, d) }
    }
    fn get(&self, key: &str, d: &mut D) -> (i32, f64) {
        let k = z(key);
        let mut v = 0.0;
        // SAFETY: valid block, key, output and detail.
        let code = unsafe {
            c::settings::rm_astroobs_settings_get(self.cptr(), k.as_ptr(), &raw mut v, d)
        };
        (code, v)
    }
    fn set_named(&mut self, key: &str, name: &str, d: &mut D) -> i32 {
        let (k, n) = (z(key), z(name));
        // SAFETY: valid block, texts and detail.
        unsafe {
            c::settings::rm_astroobs_settings_set_named(self.ptr(), k.as_ptr(), n.as_ptr(), d)
        }
    }
    fn get_named(&self, key: &str, cap: usize, d: &mut D) -> (i32, usize) {
        let k = z(key);
        let mut buf = vec![c_char::default(); 64];
        let mut n = 0usize;
        // SAFETY: valid block, key, buffer (64 bytes, cap is at most 64), output and detail.
        let code = unsafe {
            c::settings::rm_astroobs_settings_get_named(
                self.cptr(),
                k.as_ptr(),
                buf.as_mut_ptr(),
                cap.min(64),
                &raw mut n,
                d,
            )
        };
        (code, n)
    }
    fn w1(&self, f: With1, x: f64, d: &mut D) -> (i32, f64) {
        let mut o = 0.0;
        // SAFETY: valid block, output and detail.
        let code = unsafe { f(self.cptr(), x, &raw mut o, d) };
        (code, o)
    }
    fn w2(&self, f: With2, x: f64, y: f64, d: &mut D) -> (i32, f64) {
        let mut o = 0.0;
        // SAFETY: valid block, output and detail.
        let code = unsafe { f(self.cptr(), x, y, &raw mut o, d) };
        (code, o)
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

fn same(b: &Block, want: Result<f64, ricemath_astro_obs::Error>, got: (i32, f64)) {
    assert_eq!(got.0, 0);
    assert_eq!(got.1.to_bits(), want.unwrap_or(f64::NAN).to_bits());
    let _ = b;
}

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
        assert_eq!(b.validate(&mut d), 0);
    }
}

#[test]
fn refused_yaml_gives_kind_line_range_and_changes_nothing() {
    for (text, kind, line) in BAD {
        let mut own = Settings::DEFAULT;
        let want = own.apply_yaml(text).unwrap_err();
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
    assert_eq!(b.apply_env_text(text), (0, n));
    assert_eq!(b.yaml(), want.yaml().to_string());
    assert_eq!(
        b.apply_env_var("RICEMATH_ASTROOBS_DAWES_COEFFICIENT", "117"),
        (0, 1)
    );
    want.apply_env_var("RICEMATH_ASTROOBS_DAWES_COEFFICIENT", "117")
        .unwrap();
    assert_eq!(b.yaml(), want.yaml().to_string());
    assert_eq!(b.apply_env_var("HOME", "117"), (0, 0));
    assert_eq!(b.yaml(), want.yaml().to_string());
}

#[test]
fn get_and_set_numbers_with_standard_deviation() {
    let mut b = Block::new();
    let mut d = detail();
    assert_eq!(b.set("stellar_to_nebular", 0.5, &mut d), 0);
    assert_eq!(b.set("stellar_to_nebular_sd", 0.125, &mut d), 0);
    assert_eq!(b.get("stellar_to_nebular", &mut d), (0, 0.5));
    assert_eq!(b.get("stellar_to_nebular_sd", &mut d), (0, 0.125));
    // The key is argument 1 and the value argument 2.
    assert_eq!(b.get("nothing", &mut d).0, 1 + 256 * 2);
    assert_eq!(b.set("nothing", 1.0, &mut d), 1 + 256 * 2);
    assert_eq!(b.set("ab_zero_point", 70.0, &mut d), 1 + 256 * 3);
    assert_eq!(b.set("ab_zero_point", f64::NAN, &mut d), 1 + 256 * 3);
}

#[test]
fn named_sets_and_a_small_buffer() {
    let mut b = Block::new();
    let mut d = detail();
    assert_eq!(b.set_named("dust_curve", "smc_bar_g03", &mut d), 0);
    assert_eq!(b.get_named("dust_curve", 64, &mut d), (0, 11));
    // A buffer that is too small: the code points at `capacity` (position 3), `expected` is 12.
    let (code, _) = b.get_named("dust_curve", 4, &mut d);
    assert_eq!(code, 1 + 256 * 4);
    assert_eq!((d.expected, d.found), (12, 4));
    assert_eq!(b.set_named("dust_curve", "nothing", &mut d), 1 + 256 * 3);
    assert_eq!(b.set_named("nothing", "x", &mut d), 1 + 256 * 2);
}

#[test]
fn info_of_every_key_equals_the_core_table() {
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
        let code = unsafe { c::settings::rm_astroobs_settings_info(i, &raw mut info, null_mut()) };
        assert_eq!(code, 0);
        let key: Vec<u8> = info
            .key
            .iter()
            .map(|b| b.to_ne_bytes()[0])
            .take_while(|b| *b != 0)
            .collect();
        assert_eq!(key, k.key.as_bytes());
        assert_eq!(info.default_value.to_bits(), k.default.to_bits());
    }
    let mut d = detail();
    // SAFETY: valid detail; the index is refused first.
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
    let odd = raw.as_mut_ptr().cast::<u8>().wrapping_add(1);
    // SAFETY: as above.
    let code = unsafe { c::settings::rm_astroobs_settings_validate(odd, &raw mut d) };
    assert_eq!(code, 1 + 256);
}

const CHANGED: &str = "astroobs:\n  dust_curve: calzetti00\n  dust_curve.r_v: 4.05\n  air_index: edlen1953\n  velocity_convention: radio\n  ab_zero_point: 48.5\n  dawes_coefficient: 117\n  seeing_fried_factor: 0.9\n";

#[test]
fn with_functions_equal_the_core_for_default_and_changed_settings() {
    let mut b = Block::new();
    let mut own = Settings::DEFAULT;
    let mut d = detail();
    for step in 0..2 {
        if step == 1 {
            own.apply_yaml(CHANGED).unwrap();
            assert_eq!(b.apply_yaml(CHANGED, &mut d).0, 0);
        }
        let w1 = |f: With1, x: f64| b.w1(f, x, &mut detail());
        same(
            &b,
            dust::dust_extinction_ratio_with(&own, 0.55),
            w1(c::settings::rm_astroobs_dust_extinction_ratio_with, 0.55),
        );
        same(
            &b,
            spectrum::air_wavelength_from_vacuum_with(&own, 5500.0),
            w1(
                c::settings::rm_astroobs_air_wavelength_from_vacuum_with,
                5500.0,
            ),
        );
        same(
            &b,
            spectrum::velocity_from_redshift_with(&own, 0.01),
            w1(c::settings::rm_astroobs_velocity_from_redshift_with, 0.01),
        );
        same(
            &b,
            fluxdensity::ab_magnitude_with(&own, 1e-26),
            w1(c::settings::rm_astroobs_ab_magnitude_with, 1e-26),
        );
        same(
            &b,
            seeing::dawes_limit_with(&own, 100.0),
            w1(c::settings::rm_astroobs_dawes_limit_with, 100.0),
        );
        same(
            &b,
            dust::stellar_colour_excess_with(&own, 0.3),
            w1(c::settings::rm_astroobs_stellar_colour_excess_with, 0.3),
        );
        let w2 = |f: With2, x: f64, y: f64| b.w2(f, x, y, &mut detail());
        same(
            &b,
            dust::dust_extinction_magnitude_with(&own, 0.55, 0.3),
            w2(
                c::settings::rm_astroobs_dust_extinction_magnitude_with,
                0.55,
                0.3,
            ),
        );
        same(
            &b,
            seeing::seeing_fwhm_fried_with(&own, 5.0e-7, 0.1),
            w2(c::settings::rm_astroobs_seeing_fwhm_fried_with, 5.0e-7, 0.1),
        );
        // An invalid input keeps its position: `wavelength_um` is argument 1.
        let bad = b.w1(
            c::settings::rm_astroobs_dust_extinction_ratio_with,
            -1.0,
            &mut d,
        );
        assert_eq!(bad.0, 1 + 256 * 2);
    }
}
