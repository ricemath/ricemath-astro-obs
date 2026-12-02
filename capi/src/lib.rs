//! C library for `ricemath-astro-obs`: stateless functions that return a status code.
//!
//! A code is 0, or `kind + 256 * (position + 1)`, where `position` is the 0-based place of the
//! argument in the C parameter list (inputs, lengths and outputs count). Without an argument the
//! code is the kind alone. The result is written through `out` only when the code is 0.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;

use ricemath_astro_obs::{Error, airmass, chapman, horizon, refraction};

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_ASTROOBS_OK: i32 = 0;
/// An input is outside its domain.
pub const RM_ASTROOBS_INVALID_INPUT: i32 = 1;
/// The inputs are valid but the function has no value there.
pub const RM_ASTROOBS_NO_VALUE: i32 = 2;
/// A pointer argument is null.
pub const RM_ASTROOBS_NULL_POINTER: i32 = 3;
/// The core function panicked.
pub const RM_ASTROOBS_PANIC: i32 = 4;
/// An error variant that this library does not know.
pub const RM_ASTROOBS_UNKNOWN_ERROR: i32 = 5;

/// Code of `kind` for the parameter `name` in `params`; the kind alone if `name` is not there.
fn at(kind: i32, name: &str, params: &[&str]) -> i32 {
    params
        .iter()
        .position(|p| *p == name)
        .and_then(|p| i32::try_from(p).ok())
        .map_or(kind, |p| kind + 256 * (p + 1))
}

/// Status code of a core error; `params` are the C parameter names of the export.
#[must_use]
pub fn error_code(e: &Error, params: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => at(RM_ASTROOBS_INVALID_INPUT, name, params),
        Error::NoValue { .. } => RM_ASTROOBS_NO_VALUE,
        _ => RM_ASTROOBS_UNKNOWN_ERROR,
    }
}

#[cfg(feature = "std")]
fn run<O>(f: impl FnOnce() -> Result<O, Error>) -> Result<Result<O, Error>, ()> {
    std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| ())
}

#[cfg(not(feature = "std"))]
fn run<O>(f: impl FnOnce() -> Result<O, Error>) -> Result<Result<O, Error>, ()> {
    Ok(f())
}

/// Bit of `set`: `expected` is valid.
pub const RM_ASTROOBS_DETAIL_EXPECTED: u32 = 1;
/// Bit of `set`: `found` is valid.
pub const RM_ASTROOBS_DETAIL_FOUND: u32 = 2;
/// Bit of `set`: `index` is valid.
pub const RM_ASTROOBS_DETAIL_INDEX: u32 = 4;
/// Bit of `set`: `expected_value` is valid.
pub const RM_ASTROOBS_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Bit of `set`: `found_value` is valid.
pub const RM_ASTROOBS_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned details of an error. A number is valid only if its bit in `set` is set; else it is 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmAstroobsErrorDetail {
    /// The status code that the function returns.
    pub code: i32,
    /// Bits of the numbers that are valid.
    pub set: u32,
    /// Expected count or size (bit 1).
    pub expected: u64,
    /// Found count or size (bit 2).
    pub found: u64,
    /// Index of an element (bit 4).
    pub index: u64,
    /// Expected value (bit 8).
    pub expected_value: f64,
    /// Found value (bit 16).
    pub found_value: f64,
    /// Core name of the input, as a UTF-8 text with a 0 at the end; empty if none.
    pub field: [c_char; 32],
    /// Reason, as a UTF-8 text with a 0 at the end.
    pub reason: [c_char; 128],
}

/// Code, field and reason of a failed call.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// The fault of a core error; `inputs` are the C parameter names of the export.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

/// Copies `text` into `dst`, cut at a character boundary so that a 0 stays at the end.
fn copy_text(text: &str, dst: &mut [c_char]) {
    let max = dst.len().saturating_sub(1).min(text.len());
    let n = (0..=max)
        .rev()
        .find(|n| text.is_char_boundary(*n))
        .unwrap_or(0);
    for (d, b) in dst.iter_mut().zip(text.as_bytes().iter().take(n)) {
        *d = c_char::from_ne_bytes([*b]);
    }
}

impl Fault {
    /// The detail struct of this fault: all zero except the code, the field and the reason.
    #[must_use]
    pub fn detail(&self) -> RmAstroobsErrorDetail {
        let mut d = RmAstroobsErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}

/// Common rules of every export: null check, core call, fault, one write on success.
///
/// # Safety
///
/// `out` is null or valid for one write of `O`.
unsafe fn call<O>(
    params: &[&str],
    out: *mut O,
    f: impl FnOnce() -> Result<O, Error>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(Fault {
            code: at(RM_ASTROOBS_NULL_POINTER, "out", params),
            field: "out",
            reason: "the pointer is null",
        });
    }
    match run(f) {
        Err(()) => Err(Fault {
            code: RM_ASTROOBS_PANIC,
            field: "",
            reason: "the library had an internal error",
        }),
        Ok(Err(e)) => Err(fault_of(&e, params)),
        Ok(Ok(v)) => {
            // SAFETY: `out` is not null and the caller guarantees it is valid for one write.
            unsafe { out.write(v) };
            Ok(())
        }
    }
}

/// Writes the detail struct once if `detail` is not null; returns the code.
///
/// # Safety
///
/// `detail` is null, or aligned and valid for one write.
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmAstroobsErrorDetail) -> i32 {
    let (code, d) = match result {
        Ok(()) => (
            RM_ASTROOBS_OK,
            Fault {
                code: 0,
                field: "",
                reason: "",
            }
            .detail(),
        ),
        Err(f) => (f.code, f.detail()),
    };
    if !detail.is_null() {
        // SAFETY: `detail` is not null and the caller guarantees it is valid for one write.
        unsafe { detail.write(d) };
    }
    code
}

macro_rules! export {
    ($ty:ty, $doc:expr, $name:ident, $path:path, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// Returns 0, or an error code (see the crate documentation). `detail` is null or
        /// receives the details of the call.
        ///
        /// # Safety
        ///
        /// `out` is null or valid for one write. `detail` is null, or aligned and valid for a
        /// write of one struct, and it does not overlap another argument. Overlap is not
        /// checked. A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)+ out: *mut $ty, detail: *mut RmAstroobsErrorDetail) -> i32 {
            // SAFETY: the caller guarantees `out` is null or valid for one write.
            let result = unsafe { call(&[$(stringify!($arg),)+ "out"], out, || $path($($arg),+)) };
            // SAFETY: the caller guarantees `detail` is null or valid for one write.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! scalar {
    { $doc:literal, $name:ident, $name32:ident, $path:path, $($arg:ident),+ } => {
        export!(f64, concat!("Computes the value in ", $doc), $name, $path, $($arg),+);
        export!(f32, concat!("Computes the value in ", $doc), $name32, $path, $($arg),+);
    };
}

scalar! { "dimensionless.", rm_astroobs_airmass_plane_parallel, rm_astroobs_airmass_plane_parallel_f32, airmass::airmass_plane_parallel, zenith }
scalar! { "dimensionless.", rm_astroobs_airmass_spherical, rm_astroobs_airmass_spherical_f32, airmass::airmass_spherical, zenith, radius_ratio }
scalar! { "dimensionless.", rm_astroobs_airmass_exponential, rm_astroobs_airmass_exponential_f32, chapman::airmass_exponential, zenith, radius_ratio }
scalar! { "radians.", rm_astroobs_refraction_from_apparent, rm_astroobs_refraction_from_apparent_f32, refraction::refraction_from_apparent, apparent_zenith, index }
scalar! { "radians.", rm_astroobs_refraction_from_true, rm_astroobs_refraction_from_true_f32, refraction::refraction_from_true, true_zenith, index }
scalar! { "radians.", rm_astroobs_differential_refraction, rm_astroobs_differential_refraction_f32, refraction::differential_refraction, true_zenith, index_1, index_2 }
scalar! { "radians.", rm_astroobs_refraction_tan_series, rm_astroobs_refraction_tan_series_f32, refraction::refraction_tan_series, apparent_zenith, a, b }
scalar! { "radians.", rm_astroobs_zenith_distance, rm_astroobs_zenith_distance_f32, horizon::zenith_distance, hour_angle, declination, latitude }
scalar! { "radians.", rm_astroobs_parallactic_angle, rm_astroobs_parallactic_angle_f32, horizon::parallactic_angle, hour_angle, declination, latitude }
scalar! { "radians.", rm_astroobs_hour_angle_at_zenith_distance, rm_astroobs_hour_angle_at_zenith_distance_f32, horizon::hour_angle_at_zenith_distance, zenith, declination, latitude }

/// Kind of a status code: its low byte.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_error_kind(code: i32) -> i32 {
    code & 255
}

/// Name of the kind of a full status code, as a static C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_error_kind_name(code: i32) -> *const c_char {
    match code & 255 {
        RM_ASTROOBS_OK => c"ok",
        RM_ASTROOBS_INVALID_INPUT => c"invalid_input",
        RM_ASTROOBS_NO_VALUE => c"no_value",
        RM_ASTROOBS_NULL_POINTER => c"null_pointer",
        RM_ASTROOBS_PANIC => c"panic",
        RM_ASTROOBS_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

/// Version of the library, as a static C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use core::ffi::CStr;

    const MARK: f64 = 777.0;
    const MARK32: f32 = 777.0;

    /// Calls an export with a marker in `out`; returns the code and the final `out`.
    macro_rules! go {
        ($f:ident, $mark:expr, $($a:expr),+) => {{
            let mut out = $mark;
            // SAFETY: `out` is a valid local for one write.
            let code = unsafe { $f($($a,)+ &mut out, core::ptr::null_mut()) };
            (code, out)
        }};
    }

    /// Both types: the output has the bits of the core result.
    macro_rules! bits {
        ($f:ident, $f32:ident, $core:path, $($a:literal),+) => {{
            let (code, out) = go!($f, MARK, $($a),+);
            let want: Result<f64, Error> = $core($($a),+);
            assert_eq!(code, 0);
            assert_eq!(out.to_bits(), want.unwrap().to_bits());
            let (code, out) = go!($f32, MARK32, $($a),+);
            let want: Result<f32, Error> = $core($($a),+);
            assert_eq!(code, 0);
            assert_eq!(out.to_bits(), want.unwrap().to_bits());
        }};
    }

    /// Both types: the code, and the marker kept in `out`.
    macro_rules! fails {
        ($code:expr, $f:ident, $f32:ident, $($a:literal),+) => {{
            let (code, out) = go!($f, MARK, $($a),+);
            assert_eq!((code, out.to_bits()), ($code, MARK.to_bits()));
            let (code, out) = go!($f32, MARK32, $($a),+);
            assert_eq!((code, out.to_bits()), ($code, MARK32.to_bits()));
        }};
    }

    /// A null `out` gives this code.
    macro_rules! null_out {
        ($code:expr, $f:ident, $($a:literal),+) => {{
            // SAFETY: a null `out` is allowed and gives a code.
            let code = unsafe { $f($($a,)+ core::ptr::null_mut(), core::ptr::null_mut()) };
            assert_eq!(code, $code);
        }};
    }

    #[test]
    #[rustfmt::skip]
    fn valid_airmass_give_core_bits() {
        bits!(rm_astroobs_airmass_plane_parallel, rm_astroobs_airmass_plane_parallel_f32, airmass::airmass_plane_parallel, 0.5);
        bits!(rm_astroobs_airmass_spherical, rm_astroobs_airmass_spherical_f32, airmass::airmass_spherical, 0.5, 758.0);
        bits!(rm_astroobs_airmass_exponential, rm_astroobs_airmass_exponential_f32, chapman::airmass_exponential, 0.5, 758.0);
    }

    #[test]
    #[rustfmt::skip]
    fn valid_refraction_give_core_bits() {
        bits!(rm_astroobs_refraction_from_apparent, rm_astroobs_refraction_from_apparent_f32, refraction::refraction_from_apparent, 0.5, 1.000_293);
        bits!(rm_astroobs_refraction_from_true, rm_astroobs_refraction_from_true_f32, refraction::refraction_from_true, 0.5, 1.000_293);
        bits!(rm_astroobs_differential_refraction, rm_astroobs_differential_refraction_f32, refraction::differential_refraction, 0.5, 1.000_293, 1.0003);
        bits!(rm_astroobs_refraction_tan_series, rm_astroobs_refraction_tan_series_f32, refraction::refraction_tan_series, 0.5, 1.0, 0.0);
    }

    #[test]
    #[rustfmt::skip]
    fn valid_horizon_give_core_bits() {
        bits!(rm_astroobs_zenith_distance, rm_astroobs_zenith_distance_f32, horizon::zenith_distance, 0.3, 0.5, 0.7);
        bits!(rm_astroobs_parallactic_angle, rm_astroobs_parallactic_angle_f32, horizon::parallactic_angle, 0.3, 0.5, 0.7);
        bits!(rm_astroobs_hour_angle_at_zenith_distance, rm_astroobs_hour_angle_at_zenith_distance_f32, horizon::hour_angle_at_zenith_distance, 0.3, 0.5, 0.7);
    }

    #[test]
    #[rustfmt::skip]
    fn invalid_inputs_give_codes_and_keep_marker() {
        fails!(257, rm_astroobs_airmass_plane_parallel, rm_astroobs_airmass_plane_parallel_f32, -1.0);
        fails!(513, rm_astroobs_airmass_spherical, rm_astroobs_airmass_spherical_f32, 0.5, 0.0);
        fails!(769, rm_astroobs_differential_refraction, rm_astroobs_differential_refraction_f32, 0.5, 1.000_293, 0.5);
        fails!(769, rm_astroobs_zenith_distance, rm_astroobs_zenith_distance_f32, 0.3, 0.5, 2.0);
        fails!(2, rm_astroobs_refraction_from_apparent, rm_astroobs_refraction_from_apparent_f32, 1.2, 1.5);
        fails!(2, rm_astroobs_parallactic_angle, rm_astroobs_parallactic_angle_f32, 0.0, 0.5, 0.5);
        fails!(2, rm_astroobs_hour_angle_at_zenith_distance, rm_astroobs_hour_angle_at_zenith_distance_f32, 0.0, 0.5, 0.7);
    }

    #[test]
    fn null_out_gives_position_codes() {
        null_out!(515, rm_astroobs_airmass_plane_parallel, 0.5);
        null_out!(771, rm_astroobs_airmass_spherical, 0.5, 758.0);
        null_out!(1027, rm_astroobs_zenith_distance, 0.3, 0.5, 0.7);
        null_out!(1027, rm_astroobs_zenith_distance_f32, 0.3, 0.5, 0.7);
    }

    #[test]
    fn error_code_rules() {
        let e = Error::InvalidInput {
            name: "nope",
            reason: "x",
        };
        assert_eq!(error_code(&e, &["a", "out"]), 1);
        let e = Error::InvalidInput {
            name: "out",
            reason: "x",
        };
        assert_eq!(error_code(&e, &["a", "out"]), 513);
    }

    #[test]
    fn panic_in_helper_gives_4() {
        let mut out = MARK;
        // SAFETY: `out` is a valid local for one write.
        let r = unsafe {
            call(&["out"], &raw mut out, || -> Result<f64, Error> {
                std::panic::resume_unwind(Box::new("test"))
            })
        };
        // SAFETY: a null `detail` is allowed.
        let code = unsafe { finish(r, core::ptr::null_mut()) };
        assert_eq!((code, out.to_bits()), (4, MARK.to_bits()));
    }

    fn blank() -> RmAstroobsErrorDetail {
        RmAstroobsErrorDetail {
            code: -9,
            set: 0xff,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [0x7f; 32],
            reason: [0x7f; 128],
        }
    }

    fn text(a: &[c_char]) -> String {
        let bytes: Vec<u8> = a
            .iter()
            .map(|c| c.to_ne_bytes()[0])
            .take_while(|b| *b != 0)
            .collect();
        assert!(a.contains(&0), "no 0 at the end");
        String::from_utf8(bytes).unwrap_or_default()
    }

    /// Checks a detail: code, field, reason, zero numbers and zero bytes after each text.
    fn check(d: &RmAstroobsErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!(text(&d.field), field);
        assert_eq!(text(&d.reason), reason);
        assert_eq!(d.set, 0);
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!((d.expected_value, d.found_value), (0.0, 0.0));
        assert!(d.field.iter().skip(field.len()).all(|b| *b == 0));
        assert!(d.reason.iter().skip(reason.len()).all(|b| *b == 0));
    }

    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmAstroobsErrorDetail>(), 208);
        assert_eq!(offset_of!(RmAstroobsErrorDetail, code), 0);
        assert_eq!(offset_of!(RmAstroobsErrorDetail, set), 4);
        assert_eq!(offset_of!(RmAstroobsErrorDetail, expected), 8);
        assert_eq!(offset_of!(RmAstroobsErrorDetail, found), 16);
        assert_eq!(offset_of!(RmAstroobsErrorDetail, index), 24);
        assert_eq!(offset_of!(RmAstroobsErrorDetail, expected_value), 32);
        assert_eq!(offset_of!(RmAstroobsErrorDetail, found_value), 40);
        assert_eq!(offset_of!(RmAstroobsErrorDetail, field), 48);
        assert_eq!(offset_of!(RmAstroobsErrorDetail, reason), 80);
    }

    #[test]
    fn error_calls_fill_detail_and_null_detail_gives_same_code() {
        let mut o = MARK;
        let mut o32 = MARK32;
        let mut d = blank();
        // SAFETY: all pointers are valid locals.
        let c = unsafe { rm_astroobs_airmass_plane_parallel(-1.0, &raw mut o, &raw mut d) };
        assert_eq!((c, o.to_bits()), (257, MARK.to_bits()));
        check(
            &d,
            257,
            "zenith",
            "must be finite, at least 0 and less than pi/2",
        );
        let mut d = blank();
        // SAFETY: all pointers are valid locals.
        let c = unsafe { rm_astroobs_airmass_plane_parallel_f32(-1.0, &raw mut o32, &raw mut d) };
        assert_eq!((c, o32.to_bits()), (257, MARK32.to_bits()));
        check(
            &d,
            257,
            "zenith",
            "must be finite, at least 0 and less than pi/2",
        );
        let mut d = blank();
        // SAFETY: all pointers are valid locals.
        let c = unsafe { rm_astroobs_zenith_distance(0.3, 0.5, 2.0, &raw mut o, &raw mut d) };
        assert_eq!((c, o.to_bits()), (769, MARK.to_bits()));
        check(&d, 769, "latitude", "must be finite and in [-pi/2, pi/2]");
        let mut d = blank();
        // SAFETY: all pointers are valid locals.
        let c = unsafe { rm_astroobs_zenith_distance_f32(0.3, 0.5, 2.0, &raw mut o32, &raw mut d) };
        assert_eq!(c, 769);
        check(&d, 769, "latitude", "must be finite and in [-pi/2, pi/2]");
        let mut d = blank();
        // SAFETY: all pointers are valid locals.
        let c = unsafe { rm_astroobs_refraction_from_apparent(1.2, 1.5, &raw mut o, &raw mut d) };
        assert_eq!((c, o.to_bits()), (2, MARK.to_bits()));
        check(
            &d,
            2,
            "",
            "no ray: the index times the sine of the zenith distance is above 1",
        );
        let mut d = blank();
        // SAFETY: a null `out` is allowed; `d` is a valid local.
        let c =
            unsafe { rm_astroobs_airmass_spherical(0.5, 758.0, core::ptr::null_mut(), &raw mut d) };
        assert_eq!(c, 771);
        check(&d, 771, "out", "the pointer is null");
        let mut d = blank();
        // SAFETY: a null `out` is allowed; `d` is a valid local.
        let c = unsafe {
            rm_astroobs_airmass_spherical_f32(0.5, 758.0, core::ptr::null_mut(), &raw mut d)
        };
        assert_eq!(c, 771);
        check(&d, 771, "out", "the pointer is null");
    }

    #[test]
    fn success_zeroes_detail() {
        let mut d = blank();
        let mut o = MARK;
        // SAFETY: all pointers are valid locals.
        let c = unsafe { rm_astroobs_airmass_plane_parallel(0.5, &raw mut o, &raw mut d) };
        assert_eq!(c, 0);
        check(&d, 0, "", "");
    }

    #[test]
    fn fault_of_rules() {
        let e = Error::InvalidInput {
            name: "radius_ratio",
            reason: "r",
        };
        let f = fault_of(&e, &["zenith", "radius_ratio", "out"]);
        check(&f.detail(), 513, "radius_ratio", "r");
        check(
            &fault_of(&e, &["a", "out"]).detail(),
            1,
            "radius_ratio",
            "r",
        );
        let e = Error::NoValue { reason: "r" };
        check(&fault_of(&e, &["a", "out"]).detail(), 2, "", "r");
    }

    #[test]
    fn text_copy_cuts_at_boundary() {
        for (s, want) in [(31, 31), (32, 31), (40, 31)] {
            let t = "a".repeat(s);
            let mut b = [0; 32];
            copy_text(&t, &mut b);
            assert_eq!(text(&b), "a".repeat(want));
        }
        let t = format!("{}\u{e9}", "a".repeat(30));
        let mut b = [0; 32];
        copy_text(&t, &mut b);
        assert_eq!(text(&b), "a".repeat(30));
        assert!(b.iter().skip(30).all(|x| *x == 0));
    }

    #[test]
    fn panic_fills_detail() {
        let mut out = MARK;
        let mut d = blank();
        // SAFETY: `out` is a valid local.
        let r = unsafe {
            call(&["out"], &raw mut out, || -> Result<f64, Error> {
                std::panic::resume_unwind(Box::new("test"))
            })
        };
        // SAFETY: `d` is a valid local.
        let code = unsafe { finish(r, &raw mut d) };
        assert_eq!(code, 4);
        check(&d, 4, "", "the library had an internal error");
    }

    #[test]
    fn threads_use_own_structs() {
        let hs: Vec<_> = (0..4)
            .map(|i| {
                std::thread::spawn(move || {
                    let mut d = blank();
                    let mut o = MARK;
                    // SAFETY: all pointers are valid locals.
                    let c = if i % 2 == 0 {
                        // SAFETY: all pointers are valid locals.
                        unsafe { rm_astroobs_airmass_plane_parallel(-1.0, &raw mut o, &raw mut d) }
                    } else {
                        // SAFETY: all pointers are valid locals.
                        unsafe {
                            rm_astroobs_zenith_distance(0.3, 0.5, 2.0, &raw mut o, &raw mut d)
                        }
                    };
                    (c, d)
                })
            })
            .collect();
        for (i, h) in hs.into_iter().enumerate() {
            let (c, d) = h.join().unwrap();
            if i % 2 == 0 {
                check(
                    &d,
                    257,
                    "zenith",
                    "must be finite, at least 0 and less than pi/2",
                );
                assert_eq!(c, 257);
            } else {
                check(&d, 769, "latitude", "must be finite and in [-pi/2, pi/2]");
                assert_eq!(c, 769);
            }
        }
    }

    #[test]
    fn kinds_names_and_version() {
        assert_eq!(rm_astroobs_error_kind(769), 1);
        let name = |c| {
            // SAFETY: the function returns a static NUL-terminated string.
            unsafe { CStr::from_ptr(rm_astroobs_error_kind_name(c)) }
                .to_str()
                .unwrap()
        };
        assert_eq!(name(0), "ok");
        assert_eq!(name(1), "invalid_input");
        assert_eq!(name(769), "invalid_input");
        assert_eq!(name(2), "no_value");
        assert_eq!(name(3), "null_pointer");
        assert_eq!(name(4), "panic");
        assert_eq!(name(5), "unknown_error");
        assert_eq!(name(99), "unknown");
        // SAFETY: the function returns a static NUL-terminated string.
        let v = unsafe { CStr::from_ptr(rm_astroobs_version()) }
            .to_str()
            .unwrap();
        assert_eq!(v, ricemath_astro_obs::VERSION);
    }
}
