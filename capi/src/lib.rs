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

/// Common rules of every export: null check, core call, status code, one write on code 0.
///
/// # Safety
///
/// `out` is null or valid for one write of `O`.
unsafe fn call<O>(params: &[&str], out: *mut O, f: impl FnOnce() -> Result<O, Error>) -> i32 {
    if out.is_null() {
        return at(RM_ASTROOBS_NULL_POINTER, "out", params);
    }
    match run(f) {
        Err(()) => RM_ASTROOBS_PANIC,
        Ok(Err(e)) => error_code(&e, params),
        Ok(Ok(v)) => {
            // SAFETY: `out` is not null and the caller guarantees it is valid for one write.
            unsafe { out.write(v) };
            RM_ASTROOBS_OK
        }
    }
}

macro_rules! export {
    ($ty:ty, $doc:expr, $name:ident, $path:path, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// Returns 0, or an error code (see the crate documentation).
        ///
        /// # Safety
        ///
        /// `out` is null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)+ out: *mut $ty) -> i32 {
            // SAFETY: the caller guarantees `out` is null or valid for one write.
            unsafe { call(&[$(stringify!($arg),)+ "out"], out, || $path($($arg),+)) }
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
            let code = unsafe { $f($($a,)+ &mut out) };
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
            let code = unsafe { $f($($a,)+ core::ptr::null_mut()) };
            assert_eq!(code, $code);
        }};
    }

    #[test]
    fn valid_airmass_give_core_bits() {
        bits!(
            rm_astroobs_airmass_plane_parallel,
            rm_astroobs_airmass_plane_parallel_f32,
            airmass::airmass_plane_parallel,
            0.5
        );
        bits!(
            rm_astroobs_airmass_spherical,
            rm_astroobs_airmass_spherical_f32,
            airmass::airmass_spherical,
            0.5,
            758.0
        );
        bits!(
            rm_astroobs_airmass_exponential,
            rm_astroobs_airmass_exponential_f32,
            chapman::airmass_exponential,
            0.5,
            758.0
        );
    }

    #[test]
    fn valid_refraction_give_core_bits() {
        bits!(
            rm_astroobs_refraction_from_apparent,
            rm_astroobs_refraction_from_apparent_f32,
            refraction::refraction_from_apparent,
            0.5,
            1.000_293
        );
        bits!(
            rm_astroobs_refraction_from_true,
            rm_astroobs_refraction_from_true_f32,
            refraction::refraction_from_true,
            0.5,
            1.000_293
        );
        bits!(
            rm_astroobs_differential_refraction,
            rm_astroobs_differential_refraction_f32,
            refraction::differential_refraction,
            0.5,
            1.000_293,
            1.0003
        );
        bits!(
            rm_astroobs_refraction_tan_series,
            rm_astroobs_refraction_tan_series_f32,
            refraction::refraction_tan_series,
            0.5,
            1.0,
            0.0
        );
    }

    #[test]
    fn valid_horizon_give_core_bits() {
        bits!(
            rm_astroobs_zenith_distance,
            rm_astroobs_zenith_distance_f32,
            horizon::zenith_distance,
            0.3,
            0.5,
            0.7
        );
        bits!(
            rm_astroobs_parallactic_angle,
            rm_astroobs_parallactic_angle_f32,
            horizon::parallactic_angle,
            0.3,
            0.5,
            0.7
        );
        bits!(
            rm_astroobs_hour_angle_at_zenith_distance,
            rm_astroobs_hour_angle_at_zenith_distance_f32,
            horizon::hour_angle_at_zenith_distance,
            0.3,
            0.5,
            0.7
        );
    }

    #[test]
    fn invalid_inputs_give_codes_and_keep_marker() {
        fails!(
            257,
            rm_astroobs_airmass_plane_parallel,
            rm_astroobs_airmass_plane_parallel_f32,
            -1.0
        );
        fails!(
            513,
            rm_astroobs_airmass_spherical,
            rm_astroobs_airmass_spherical_f32,
            0.5,
            0.0
        );
        fails!(
            769,
            rm_astroobs_differential_refraction,
            rm_astroobs_differential_refraction_f32,
            0.5,
            1.000_293,
            0.5
        );
        fails!(
            769,
            rm_astroobs_zenith_distance,
            rm_astroobs_zenith_distance_f32,
            0.3,
            0.5,
            2.0
        );
        fails!(
            2,
            rm_astroobs_refraction_from_apparent,
            rm_astroobs_refraction_from_apparent_f32,
            1.2,
            1.5
        );
        fails!(
            2,
            rm_astroobs_parallactic_angle,
            rm_astroobs_parallactic_angle_f32,
            0.0,
            0.5,
            0.5
        );
        fails!(
            2,
            rm_astroobs_hour_angle_at_zenith_distance,
            rm_astroobs_hour_angle_at_zenith_distance_f32,
            0.0,
            0.5,
            0.7
        );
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
        let code = unsafe {
            call(&["out"], &raw mut out, || -> Result<f64, Error> {
                std::panic::resume_unwind(Box::new("test"))
            })
        };
        assert_eq!((code, out.to_bits()), (4, MARK.to_bits()));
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
