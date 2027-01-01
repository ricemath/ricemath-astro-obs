//! C exports of the settings record.
//!
//! The settings are an opaque block of the caller: it has `rm_astroobs_settings_size()` bytes and the
//! alignment `rm_astroobs_settings_align()`. A block is valid after `rm_astroobs_settings_default`.
//! Texts are UTF-8 with a 0 at the end. A config error gives the kind `INVALID_INPUT` at the C
//! position of the wrong argument; `detail.index` is the line (first line 1; 0 for a single key),
//! `detail.expected` the start byte and `detail.found` the end byte, with their bits in `set`.
//! The library keeps no state between calls.

use core::ffi::{CStr, c_char};
use core::fmt::{self, Write as _};

use ricemath_astro_obs::config::{ConfigError, ConfigErrorKind};
use ricemath_astro_obs::settings::{KeyKind, Settings};
use ricemath_astro_obs::uncertain::Measured;
use ricemath_astro_obs::{Error, dust, extinction, fluxdensity, seeing, spectrum};

use crate::measured::{RmMeasured, RmMeasuredOut, measured_call};
use crate::propagate::{Ptrs, propagate_call};

use super::{
    Fault, RM_ASTROOBS_DETAIL_EXPECTED, RM_ASTROOBS_DETAIL_FOUND, RM_ASTROOBS_DETAIL_INDEX,
    RM_ASTROOBS_INVALID_INPUT, RM_ASTROOBS_NULL_POINTER, RM_ASTROOBS_PANIC, RmAstroobsErrorDetail,
    at, call, copy_text, finish, run,
};

/// The facts about one key of the table of keys. Texts are cut at the size of their field.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmAstroobsKeyInfo {
    /// 0 for a number, 1 for a set.
    pub kind: u32,
    /// The default number (NaN for a set).
    pub default_value: f64,
    /// The smallest value.
    pub min: f64,
    /// The largest value.
    pub max: f64,
    /// The key as it is written in a `.yml` file.
    pub key: [c_char; 32],
    /// The default name of a set; empty for a number.
    pub default_name: [c_char; 32],
    /// The unit; empty for a set.
    pub unit: [c_char; 128],
    /// The citation of the default.
    pub citation: [c_char; 128],
    /// The locator in the citation.
    pub locator: [c_char; 128],
    /// One line of text.
    pub text: [c_char; 128],
}

/// A fault with the position data of a config error.
struct Failure {
    fault: Fault,
    numbers: Option<(u64, u64, u64)>,
}

impl From<Fault> for Failure {
    fn from(fault: Fault) -> Self {
        Self {
            fault,
            numbers: None,
        }
    }
}

fn bad(params: &[&str], field: &'static str, reason: &'static str) -> Failure {
    Fault {
        code: at(RM_ASTROOBS_INVALID_INPUT, field, params),
        field,
        reason,
    }
    .into()
}

fn null(params: &[&str], field: &'static str) -> Failure {
    Fault {
        code: at(RM_ASTROOBS_NULL_POINTER, field, params),
        field,
        reason: "the pointer is null",
    }
    .into()
}

fn config(e: &ConfigError, params: &[&str], field: &'static str) -> Failure {
    let mut f = Failure::from(Fault {
        code: at(RM_ASTROOBS_INVALID_INPUT, field, params),
        field,
        reason: e.kind.text(),
    });
    f.numbers = Some((u64::from(e.line), u64::from(e.start), u64::from(e.end)));
    f
}

/// Writes the detail struct once if `detail` is not null; returns the code.
///
/// # Safety
///
/// `detail` is null, or aligned and valid for one write.
unsafe fn done(result: Result<(), Failure>, detail: *mut RmAstroobsErrorDetail) -> i32 {
    match result {
        Ok(()) => {
            // SAFETY: the caller guarantees `detail` is null or valid for one write.
            unsafe { finish(Ok(()), detail) }
        }
        Err(f) => {
            let mut d = f.fault.detail();
            if let Some((line, start, end)) = f.numbers {
                d.set = RM_ASTROOBS_DETAIL_INDEX
                    | RM_ASTROOBS_DETAIL_EXPECTED
                    | RM_ASTROOBS_DETAIL_FOUND;
                d.index = line;
                d.expected = start;
                d.found = end;
            }
            if !detail.is_null() {
                // SAFETY: `detail` is not null and the caller guarantees it is valid for one write.
                unsafe { detail.write(d) };
            }
            f.fault.code
        }
    }
}

/// Runs `f` and turns a panic into the panic code.
fn guard<T>(f: impl FnOnce() -> Result<T, Failure>) -> Result<T, Failure> {
    match run(|| Ok::<_, Error>(f())) {
        Ok(Ok(r)) => r,
        _ => Err(Fault {
            code: RM_ASTROOBS_PANIC,
            field: "",
            reason: "the library had an internal error",
        }
        .into()),
    }
}

/// The block as a settings pointer, or `None` when it is not aligned.
fn aligned(p: *mut u8) -> Option<*mut Settings> {
    let q = core::ptr::NonNull::new(p)?.cast::<Settings>().as_ptr();
    q.is_aligned().then_some(q)
}

/// Reads a block: not null and aligned.
///
/// # Safety
///
/// A non-null `p` is valid for reads of `size_of::<Settings>()` bytes and holds a `Settings`
/// (made by `rm_astroobs_settings_default`).
unsafe fn read_block(p: *const u8, params: &[&str]) -> Result<Settings, Failure> {
    if p.is_null() {
        return Err(null(params, "settings"));
    }
    let q =
        aligned(p.cast_mut()).ok_or_else(|| bad(params, "settings", "the block is not aligned"))?;
    // SAFETY: not null, aligned and initialised by the caller's earlier `default` call.
    Ok(unsafe { q.read() })
}

/// Read the settings block for generated number forms.
///
/// # Safety
/// `p` is null or points to an initialized, aligned settings block.
pub(crate) unsafe fn number_block(p: *const u8, params: &[&str]) -> Result<Settings, Fault> {
    // SAFETY: the caller supplies the initialized block; read_block checks null and alignment.
    unsafe { read_block(p, params) }.map_err(|failure| failure.fault)
}

/// Writes a block.
///
/// # Safety
///
/// A non-null `p` is valid for writes of `size_of::<Settings>()` bytes.
unsafe fn write_block(p: *mut u8, params: &[&str], s: &Settings) -> Result<(), Failure> {
    if p.is_null() {
        return Err(null(params, "settings"));
    }
    let q = aligned(p).ok_or_else(|| bad(params, "settings", "the block is not aligned"))?;
    // SAFETY: not null, aligned and valid for one write.
    unsafe { q.write(*s) };
    Ok(())
}

/// A text of the caller.
///
/// # Safety
///
/// A non-null `p` points to a text with a 0 at the end.
unsafe fn text<'a>(
    p: *const c_char,
    params: &[&str],
    field: &'static str,
) -> Result<&'a str, Failure> {
    if p.is_null() {
        return Err(null(params, field));
    }
    // SAFETY: not null; the caller guarantees the 0 at the end.
    let c = unsafe { CStr::from_ptr(p) };
    c.to_str()
        .map_err(|_| bad(params, field, "the text is not UTF-8"))
}

/// Writes a number through a pointer that is not null.
///
/// # Safety
///
/// A non-null `out` is valid for one write.
unsafe fn put<T>(out: *mut T, v: T, params: &[&str], field: &'static str) -> Result<(), Failure> {
    if out.is_null() {
        return Err(null(params, field));
    }
    // SAFETY: not null; valid for one write by the caller.
    unsafe { out.write(v) };
    Ok(())
}

/// Copies a text and its 0 into the caller buffer; `out_len` gets the length without the 0.
struct Sink {
    buf: *mut c_char,
    cap: usize,
    total: usize,
}

impl fmt::Write for Sink {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            if self.total.saturating_add(1) < self.cap {
                // SAFETY: `total < cap - 1`; the caller guarantees `buf` is valid for `cap` bytes.
                unsafe {
                    self.buf
                        .wrapping_add(self.total)
                        .write(c_char::from_ne_bytes([b]));
                }
            }
            self.total += 1;
        }
        Ok(())
    }
}

/// Writes `s` to the buffer.
///
/// # Safety
///
/// `buf` is null with `cap == 0`, or valid for `cap` bytes. `out_len` is null or valid for one write.
unsafe fn emit(
    s: &dyn fmt::Display,
    buf: *mut c_char,
    cap: usize,
    out_len: *mut usize,
    params: &[&str],
) -> Result<(), Failure> {
    if buf.is_null() && cap != 0 {
        return Err(null(params, "buffer"));
    }
    if out_len.is_null() {
        return Err(null(params, "out"));
    }
    let mut sink = Sink { buf, cap, total: 0 };
    // The sink never fails.
    let _ = write!(sink, "{s}");
    if sink.total >= cap {
        let mut f = bad(params, "capacity", "the buffer is too small");
        f.numbers = Some((
            0,
            u64::try_from(sink.total)
                .unwrap_or(u64::MAX)
                .saturating_add(1),
            u64::try_from(cap).unwrap_or(u64::MAX),
        ));
        return Err(f);
    }
    // SAFETY: `total < cap`, so the buffer is not null and has room for the 0.
    unsafe { buf.wrapping_add(sink.total).write(0) };
    // SAFETY: not null; valid for one write by the caller.
    unsafe { out_len.write(sink.total) };
    Ok(())
}

/// The size in bytes of the settings block.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_settings_size() -> usize {
    size_of::<Settings>()
}

/// The alignment in bytes of the settings block.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_settings_align() -> usize {
    align_of::<Settings>()
}

/// The number of keys in the table of keys.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_settings_key_count() -> usize {
    Settings::info().len()
}

/// Writes the default settings into the block.
///
/// # Safety
///
/// `settings` is null or valid for `rm_astroobs_settings_size()` bytes with the alignment of
/// `rm_astroobs_settings_align()`. `detail` is null or valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_settings_default(
    settings: *mut u8,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: &[&str] = &["settings"];
    let r = guard(|| {
        // SAFETY: the caller guarantees the block.
        unsafe { write_block(settings, P, &Settings::DEFAULT) }
    });
    // SAFETY: the caller guarantees `detail`.
    unsafe { done(r, detail) }
}

/// Reads a number of a key. A key `name_sd` gives the standard deviation.
///
/// # Safety
///
/// `settings` holds a block made by `default`. `key` has a 0 at the end. `out` and `detail` are null
/// or valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_settings_get(
    settings: *const u8,
    key: *const c_char,
    out: *mut f64,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: &[&str] = &["settings", "key", "out"];
    let r = guard(|| {
        // SAFETY: the caller guarantees the block and the texts.
        let s = unsafe { read_block(settings, P)? };
        // SAFETY: the caller guarantees the block and the texts.
        let k = unsafe { text(key, P, "key")? };
        let v = s.get(k).map_err(|e| config(&e, P, "key"))?;
        // SAFETY: as above.
        unsafe { put(out, v, P, "out") }
    });
    // SAFETY: the caller guarantees `detail`.
    unsafe { done(r, detail) }
}

/// Sets a number of a key. A key `name_sd` sets the standard deviation.
///
/// # Safety
///
/// `settings` holds a block made by `default`. `key` has a 0 at the end. `detail` is null or valid
/// for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_settings_set(
    settings: *mut u8,
    key: *const c_char,
    value: f64,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: &[&str] = &["settings", "key", "value"];
    let r = guard(|| {
        // SAFETY: the caller guarantees the block and the texts.
        let mut s = unsafe { read_block(settings, P)? };
        // SAFETY: the caller guarantees the block and the texts.
        let k = unsafe { text(key, P, "key")? };
        s.set(k, value).map_err(|e| {
            config(
                &e,
                P,
                if e.kind == ConfigErrorKind::UnknownKey {
                    "key"
                } else {
                    "value"
                },
            )
        })?;
        // SAFETY: as above.
        unsafe { write_block(settings, P, &s) }
    });
    // SAFETY: the caller guarantees `detail`.
    unsafe { done(r, detail) }
}

/// Chooses a named set for a key (`dust_curve`, `air_index`, `velocity_convention`).
///
/// # Safety
///
/// `settings` holds a block made by `default`. `key` and `name` have a 0 at the end. `detail` is
/// null or valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_settings_set_named(
    settings: *mut u8,
    key: *const c_char,
    name: *const c_char,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: &[&str] = &["settings", "key", "name"];
    let r = guard(|| {
        // SAFETY: the caller guarantees the block and the texts.
        let mut s = unsafe { read_block(settings, P)? };
        // SAFETY: the caller guarantees the block and the texts.
        let k = unsafe { text(key, P, "key")? };
        // SAFETY: the caller guarantees the block and the texts.
        let n = unsafe { text(name, P, "name")? };
        s.set_named(k, n).map_err(|e| {
            config(
                &e,
                P,
                if e.kind == ConfigErrorKind::UnknownKey {
                    "key"
                } else {
                    "name"
                },
            )
        })?;
        // SAFETY: as above.
        unsafe { write_block(settings, P, &s) }
    });
    // SAFETY: the caller guarantees `detail`.
    unsafe { done(r, detail) }
}

/// Writes the name of a set key into the buffer with a 0 at the end; `out_len` gets its length.
///
/// # Safety
///
/// `settings` holds a block made by `default`. `key` has a 0 at the end. `buffer` is valid for
/// `capacity` bytes. `out_len` and `detail` are null or valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_settings_get_named(
    settings: *const u8,
    key: *const c_char,
    buffer: *mut c_char,
    capacity: usize,
    out_len: *mut usize,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: &[&str] = &["settings", "key", "buffer", "capacity", "out_len"];
    let r = guard(|| {
        // SAFETY: the caller guarantees the block and the texts.
        let s = unsafe { read_block(settings, P)? };
        // SAFETY: the caller guarantees the block and the texts.
        let k = unsafe { text(key, P, "key")? };
        let n = s.get_named(k).map_err(|e| config(&e, P, "key"))?;
        // SAFETY: the caller guarantees the buffer and `out_len`.
        unsafe { emit(&n, buffer, capacity, out_len, P) }
    });
    // SAFETY: the caller guarantees `detail`.
    unsafe { done(r, detail) }
}

macro_rules! apply {
    { $name:ident, $method:ident, $doc:literal } => {
        #[doc = $doc]
        ///
        /// A refused text changes nothing. `out_count` gets the number of entries applied.
        ///
        /// # Safety
        ///
        /// `settings` holds a block made by `default`. `text` has a 0 at the end. `out_count` and
        /// `detail` are null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            settings: *mut u8,
            text: *const c_char,
            out_count: *mut usize,
            detail: *mut RmAstroobsErrorDetail,
        ) -> i32 {
            const P: &[&str] = &["settings", "text", "out_count"];
            let r = guard(|| {
                // SAFETY: the caller guarantees the block and the texts.
                let mut s = unsafe { read_block(settings, P)? };
                // SAFETY: the caller guarantees the block and the texts.
                let t = unsafe { self::text(text, P, "text")? };
                let n = s.$method(t).map_err(|e| config(&e, P, "text"))?;
                // SAFETY: the caller guarantees the block.
                unsafe { write_block(settings, P, &s)? };
                // SAFETY: the caller guarantees the output.
                unsafe { put(out_count, n, P, "out_count") }
            });
            // SAFETY: the caller guarantees `detail`.
            unsafe { done(r, detail) }
        }
    };
}

apply! { rm_astroobs_settings_apply_yaml, apply_yaml, "Applies `.yml` config text (section `astroobs`)." }
apply! { rm_astroobs_settings_apply_env_text, apply_env_text, "Applies `.env` config text (`RICEMATH_ASTROOBS_*` lines)." }

/// Applies one environment variable. `out_applied` is 1 when the name has the prefix
/// `RICEMATH_ASTROOBS_`, else 0 and nothing changes.
///
/// # Safety
///
/// `settings` holds a block made by `default`. `name` and `value` have a 0 at the end.
/// `out_applied` and `detail` are null or valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_settings_apply_env_var(
    settings: *mut u8,
    name: *const c_char,
    value: *const c_char,
    out_applied: *mut i32,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: &[&str] = &["settings", "name", "value", "out_applied"];
    let r = guard(|| {
        // SAFETY: the caller guarantees the block and the texts.
        let mut s = unsafe { read_block(settings, P)? };
        // SAFETY: the caller guarantees the block and the texts.
        let n = unsafe { text(name, P, "name")? };
        // SAFETY: the caller guarantees the block and the texts.
        let v = unsafe { text(value, P, "value")? };
        let hit = s.apply_env_var(n, v).map_err(|e| config(&e, P, "value"))?;
        // SAFETY: the caller guarantees the block.
        unsafe { write_block(settings, P, &s)? };
        // SAFETY: the caller guarantees the output.
        unsafe { put(out_applied, i32::from(hit), P, "out_applied") }
    });
    // SAFETY: the caller guarantees `detail`.
    unsafe { done(r, detail) }
}

/// Writes the settings as `.yml` text into the buffer, with a 0 at the end; `out_len` gets the
/// length without the 0. When the buffer is too small the code points at `capacity` and
/// `detail.expected` is the size that is needed, with the 0.
///
/// # Safety
///
/// `settings` holds a block made by `default`. `buffer` is valid for `capacity` bytes. `out_len`
/// and `detail` are null or valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_settings_write_yaml(
    settings: *const u8,
    buffer: *mut c_char,
    capacity: usize,
    out_len: *mut usize,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: &[&str] = &["settings", "buffer", "capacity", "out_len"];
    let r = guard(|| {
        // SAFETY: the caller guarantees the block.
        let s = unsafe { read_block(settings, P)? };
        // SAFETY: the caller guarantees the buffer and `out_len`.
        unsafe { emit(&s.yaml(), buffer, capacity, out_len, P) }
    });
    // SAFETY: the caller guarantees `detail`.
    unsafe { done(r, detail) }
}

/// Writes the fingerprint (FNV-1a of the `.yml` text) of the settings.
///
/// # Safety
///
/// `settings` holds a block made by `default`. `out` and `detail` are null or valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_settings_fingerprint(
    settings: *const u8,
    out: *mut u64,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: &[&str] = &["settings", "out"];
    let r = guard(|| {
        // SAFETY: the caller guarantees the block and `out`.
        let s = unsafe { read_block(settings, P)? };
        // SAFETY: as above.
        unsafe { put(out, s.fingerprint(), P, "out") }
    });
    // SAFETY: the caller guarantees `detail`.
    unsafe { done(r, detail) }
}

/// Checks that every value of the settings is in range.
///
/// # Safety
///
/// `settings` holds a block made by `default`. `detail` is null or valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_settings_validate(
    settings: *const u8,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: &[&str] = &["settings"];
    let r = guard(|| {
        // SAFETY: the caller guarantees the block.
        let s = unsafe { read_block(settings, P)? };
        s.validate().map_err(|e| config(&e, P, "settings"))
    });
    // SAFETY: the caller guarantees `detail`.
    unsafe { done(r, detail) }
}

/// Writes the facts about key number `index` (0 to `key_count - 1`).
///
/// # Safety
///
/// `out` and `detail` are null or valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_settings_info(
    index: usize,
    out: *mut RmAstroobsKeyInfo,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: &[&str] = &["index", "out"];
    let r = guard(|| {
        let k = Settings::info()
            .get(index)
            .ok_or_else(|| bad(P, "index", "the index is not a key"))?;
        let mut v = RmAstroobsKeyInfo {
            kind: u32::from(k.kind == KeyKind::Set),
            default_value: k.default,
            min: k.min,
            max: k.max,
            key: [0; 32],
            default_name: [0; 32],
            unit: [0; 128],
            citation: [0; 128],
            locator: [0; 128],
            text: [0; 128],
        };
        copy_text(k.key, &mut v.key);
        copy_text(k.default_name, &mut v.default_name);
        copy_text(k.unit, &mut v.unit);
        copy_text(k.citation, &mut v.citation);
        copy_text(k.locator, &mut v.locator);
        copy_text(k.text, &mut v.text);
        // SAFETY: the caller guarantees `out`.
        unsafe { put(out, v, P, "out") }
    });
    // SAFETY: the caller guarantees `detail`.
    unsafe { done(r, detail) }
}

macro_rules! with {
    { $doc:literal, $name:ident, $path:path, $($arg:ident),+ } => {
        #[doc = concat!("Computes the value in ", $doc)]
        ///
        /// The curve, set, convention and constants come from the settings block.
        ///
        /// # Safety
        ///
        /// `settings` holds a block made by `default`. `out` is null or valid for one write.
        /// `detail` is null, or aligned and valid for a write of one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(settings: *const u8, $($arg: f64,)+ out: *mut f64, detail: *mut RmAstroobsErrorDetail) -> i32 {
            const P: &[&str] = &["settings", $(stringify!($arg),)+ "out"];
            let r = guard(|| {
                // SAFETY: the caller guarantees the block.
                let s = unsafe { read_block(settings, P)? };
                // SAFETY: the caller guarantees `out`; the core call is made inside `call`.
                unsafe { call(P, out, || $path(&s, $($arg),+)) }.map_err(Failure::from)
            });
            // SAFETY: the caller guarantees `detail`.
            unsafe { done(r, detail) }
        }
    };
}

with! { "magnitudes (flux density in erg/s/cm^2/Hz).", rm_astroobs_ab_magnitude_with, fluxdensity::ab_magnitude_with, flux_density }
with! { "erg/s/cm^2/Hz.", rm_astroobs_flux_density_from_ab_with, fluxdensity::flux_density_from_ab_with, magnitude }
with! { "magnitudes (flux density in erg/s/cm^2/A).", rm_astroobs_st_magnitude_with, fluxdensity::st_magnitude_with, flux_density }
with! { "erg/s/cm^2/A.", rm_astroobs_flux_density_from_st_with, fluxdensity::flux_density_from_st_with, magnitude }
with! { "dimensionless (vacuum wavelength in angstrom).", rm_astroobs_air_refractivity_with, spectrum::air_refractivity_with, vacuum_wavelength }
with! { "angstrom.", rm_astroobs_air_wavelength_from_vacuum_with, spectrum::air_wavelength_from_vacuum_with, vacuum_wavelength }
with! { "angstrom.", rm_astroobs_vacuum_wavelength_from_air_with, spectrum::vacuum_wavelength_from_air_with, air_wavelength }
with! { "km/s.", rm_astroobs_velocity_from_redshift_with, spectrum::velocity_from_redshift_with, redshift }
with! { "dimensionless (velocity in km/s).", rm_astroobs_redshift_from_velocity_with, spectrum::redshift_from_velocity_with, velocity_km_s }
with! { "km/s (wavelengths in one unit).", rm_astroobs_velocity_from_wavelength_with, spectrum::velocity_from_wavelength_with, wavelength, rest_wavelength }
with! { "dimensionless (wavelength in micrometre).", rm_astroobs_dust_extinction_ratio_with, dust::dust_extinction_ratio_with, wavelength_um }
with! { "dimensionless (wavelength in micrometre).", rm_astroobs_dust_extinction_coefficient_with, dust::dust_extinction_coefficient_with, wavelength_um }
with! { "magnitudes (wavelength in micrometre).", rm_astroobs_dust_extinction_magnitude_with, dust::dust_extinction_magnitude_with, wavelength_um, colour_excess }
with! { "magnitudes.", rm_astroobs_stellar_colour_excess_with, dust::stellar_colour_excess_with, nebular_colour_excess }
with! { "dimensionless.", rm_astroobs_rayleigh_optical_depth_with, extinction::rayleigh_optical_depth_with, tau_ref, wavelength, wavelength_ref, pressure, pressure_ref }
with! { "arcsecond (aperture in millimetre).", rm_astroobs_dawes_limit_with, seeing::dawes_limit_with, aperture }
with! { "the unit of the FWHM (Fried form).", rm_astroobs_seeing_fwhm_fried_with, seeing::seeing_fwhm_fried_with, wavelength, r0 }
with! { "the unit of the reference FWHM (power form).", rm_astroobs_seeing_fwhm_power_with, seeing::seeing_fwhm_power_with, fwhm_ref, wavelength, reference_wavelength }

// Uncertain forms of the functions that take the settings: `_u` (measured inputs, one measured
// output) and `_propagate` (arrays, optional correlation, gradient). The settings block comes
// first, then the plain real arguments, then the measured colour-excess input. The standard
// deviation of the constants in the block adds to the result as in the Rust `_with_u` forms.
// There is no `_f32` form: the plain `_with` functions work in `f64` only.

macro_rules! with_u {
    { $name:ident, $path:path, $meas:ident, [$($arg:ident),*] } => {
        #[doc = concat!("Measured form of `", stringify!($path), "`; the settings come from the block.")]
        ///
        /// Returns 0 or the status of the plain call. A failed call leaves `out` unchanged.
        /// Read `out.note` after every call, also when the status is 0.
        ///
        /// # Safety
        ///
        /// `settings` holds a block made by `default`. `out` is null or valid for one write.
        /// `detail` is null, or aligned and valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            settings: *const u8, $($arg: f64,)* $meas: RmMeasured<f64>,
            out: *mut RmMeasuredOut<f64>, detail: *mut RmAstroobsErrorDetail,
        ) -> i32 {
            const P: &[&str] = &["settings", $(stringify!($arg),)* stringify!($meas), "out"];
            // SAFETY: the caller guarantees the block.
            let s = match unsafe { read_block(settings, P) } {
                Ok(s) => s,
                // SAFETY: the caller guarantees `detail`.
                Err(f) => return unsafe { done(Err(f), detail) },
            };
            let mut sds = [0.0_f64; P.len() - 1];
            if let Some(last) = sds.last_mut() {
                *last = $meas.std_dev;
            }
            // SAFETY: the caller guarantees `out`.
            let r = unsafe {
                measured_call(P, &sds, out, || {
                    $path(&s, $($arg,)* Measured::new($meas.value, $meas.std_dev)?)
                })
            };
            // SAFETY: the caller guarantees `detail`.
            unsafe { finish(r, detail) }
        }
    };
}

macro_rules! with_propagate {
    { $name:ident, $path:path, $input:literal, [$($arg:ident),*] } => {
        #[doc = concat!("Value, standard deviation, note and gradient of `", stringify!($path), "`.")]
        ///
        /// Returns 0 or an error code. A failed call leaves every output unchanged; `out_grad`
        /// may be null. `corr` is 1 by 1 or null. The settings come from the block.
        ///
        /// # Safety
        ///
        /// `settings` holds a block made by `default`. `value` and `std_dev` hold one element;
        /// the outputs are null or valid for one write (`out_grad`: one write); `detail` is null
        /// or valid for one write. No overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            settings: *const u8, $($arg: f64,)*
            value: *const f64, std_dev: *const f64, corr: *const f64,
            out_value: *mut f64, out_std_dev: *mut f64, out_note: *mut i32,
            out_grad: *mut f64, detail: *mut RmAstroobsErrorDetail,
        ) -> i32 {
            const P: &[&str] = &[
                "settings", $(stringify!($arg),)* "value", "std_dev", "corr",
                "out_value", "out_std_dev", "out_note", "out_grad",
            ];
            // SAFETY: the caller guarantees the block.
            let s = match unsafe { read_block(settings, P) } {
                Ok(s) => s,
                // SAFETY: the caller guarantees `detail`.
                Err(f) => return unsafe { done(Err(f), detail) },
            };
            // SAFETY: the caller guarantees the contract of the export.
            unsafe {
                propagate_call::<1>(
                    &[$input], P,
                    |v, sd, c| $path(&s, $($arg,)* v, sd, c),
                    Ptrs { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail },
                )
            }
        }
    };
}

with_u! { rm_astroobs_dust_extinction_magnitude_with_u, dust::dust_extinction_magnitude_with_u, colour_excess, [wavelength_um] }
with_u! { rm_astroobs_stellar_colour_excess_with_u, dust::stellar_colour_excess_with_u, nebular_colour_excess, [] }
with_propagate! { rm_astroobs_dust_extinction_magnitude_with_propagate, dust::dust_extinction_magnitude_with_propagate, "colour_excess", [wavelength_um] }
with_propagate! { rm_astroobs_stellar_colour_excess_with_propagate, dust::stellar_colour_excess_with_propagate, "nebular_colour_excess", [] }
