//! C library for `ricemath-astro-obs`: stateless functions that return a status code.
//!
//! A code is 0, or `kind + 256 * (position + 1)`, where `position` is the 0-based place of the
//! argument in the C parameter list (inputs, lengths and outputs count). Without an argument the
//! code is the kind alone. The result is written through `out` only when the code is 0.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;

pub mod batch;
pub mod measured;
pub mod note;
pub mod number_forms;
pub mod propagate;
pub mod settings;

use ricemath_astro_obs::{
    Error, LineFit, airmass, chapman, extinction, fluxdensity, horizon, magnitude, ozone,
    platescale, refraction, seeing, snr,
};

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
scalar! { "dimensionless.", rm_astroobs_airmass_young_irvine, rm_astroobs_airmass_young_irvine_f32, airmass::airmass_young_irvine, zenith }
scalar! { "dimensionless.", rm_astroobs_airmass_hardie, rm_astroobs_airmass_hardie_f32, airmass::airmass_hardie, zenith }
scalar! { "dimensionless.", rm_astroobs_airmass_rozenberg, rm_astroobs_airmass_rozenberg_f32, airmass::airmass_rozenberg, zenith }
scalar! { "dimensionless.", rm_astroobs_airmass_kasten_young, rm_astroobs_airmass_kasten_young_f32, airmass::airmass_kasten_young, zenith }
scalar! { "dimensionless.", rm_astroobs_airmass_young, rm_astroobs_airmass_young_f32, airmass::airmass_young, zenith }
scalar! { "dimensionless.", rm_astroobs_airmass_pickering, rm_astroobs_airmass_pickering_f32, airmass::airmass_pickering, zenith }
scalar! { "radians.", rm_astroobs_refraction_from_apparent, rm_astroobs_refraction_from_apparent_f32, refraction::refraction_from_apparent, apparent_zenith, index }
scalar! { "radians.", rm_astroobs_refraction_from_true, rm_astroobs_refraction_from_true_f32, refraction::refraction_from_true, true_zenith, index }
scalar! { "radians.", rm_astroobs_differential_refraction, rm_astroobs_differential_refraction_f32, refraction::differential_refraction, true_zenith, index_1, index_2 }
scalar! { "radians.", rm_astroobs_refraction_tan_series, rm_astroobs_refraction_tan_series_f32, refraction::refraction_tan_series, apparent_zenith, a, b }
scalar! { "radians.", rm_astroobs_zenith_distance, rm_astroobs_zenith_distance_f32, horizon::zenith_distance, hour_angle, declination, latitude }
scalar! { "radians.", rm_astroobs_parallactic_angle, rm_astroobs_parallactic_angle_f32, horizon::parallactic_angle, hour_angle, declination, latitude }
scalar! { "radians.", rm_astroobs_hour_angle_at_zenith_distance, rm_astroobs_hour_angle_at_zenith_distance_f32, horizon::hour_angle_at_zenith_distance, zenith, declination, latitude }

scalar! { "magnitudes.", rm_astroobs_observed_magnitude, rm_astroobs_observed_magnitude_f32, extinction::observed_magnitude, magnitude, coefficient, airmass }
scalar! { "magnitudes.", rm_astroobs_extra_atmospheric_magnitude, rm_astroobs_extra_atmospheric_magnitude_f32, extinction::extra_atmospheric_magnitude, magnitude, coefficient, airmass }
scalar! { "dimensionless.", rm_astroobs_transmission, rm_astroobs_transmission_f32, extinction::transmission, optical_depth, airmass }
scalar! { "magnitudes per airmass.", rm_astroobs_extinction_from_optical_depth, rm_astroobs_extinction_from_optical_depth_f32, extinction::extinction_from_optical_depth, optical_depth }
scalar! { "dimensionless.", rm_astroobs_optical_depth_from_extinction, rm_astroobs_optical_depth_from_extinction_f32, extinction::optical_depth_from_extinction, coefficient }
scalar! { "magnitudes.", rm_astroobs_magnitude_from_flux_ratio, rm_astroobs_magnitude_from_flux_ratio_f32, magnitude::magnitude_from_flux_ratio, ratio }
scalar! { "dimensionless.", rm_astroobs_flux_ratio_from_magnitude, rm_astroobs_flux_ratio_from_magnitude_f32, magnitude::flux_ratio_from_magnitude, magnitude_difference }
scalar! { "magnitudes.", rm_astroobs_magnitude_sum, rm_astroobs_magnitude_sum_f32, magnitude::magnitude_sum, magnitude_1, magnitude_2 }
scalar! { "magnitudes.", rm_astroobs_distance_modulus, rm_astroobs_distance_modulus_f32, magnitude::distance_modulus, distance_pc }
scalar! { "parsecs.", rm_astroobs_distance_from_modulus, rm_astroobs_distance_from_modulus_f32, magnitude::distance_from_modulus, modulus }
scalar! { "magnitudes.", rm_astroobs_absolute_magnitude, rm_astroobs_absolute_magnitude_f32, magnitude::absolute_magnitude, magnitude, distance_pc }
scalar! { "magnitudes (brightness and pixel area use the same solid-angle unit).", rm_astroobs_magnitude_per_pixel, rm_astroobs_magnitude_per_pixel_f32, magnitude::magnitude_per_pixel, surface_brightness, pixel_area }
scalar! { "counts per time unit of the zero point.", rm_astroobs_count_rate, rm_astroobs_count_rate_f32, magnitude::count_rate, magnitude, zero_point }
scalar! { "magnitudes (flux density in Jy).", rm_astroobs_ab_magnitude, rm_astroobs_ab_magnitude_f32, fluxdensity::ab_magnitude, flux_density }
scalar! { "Jy.", rm_astroobs_flux_density_from_ab, rm_astroobs_flux_density_from_ab_f32, fluxdensity::flux_density_from_ab, magnitude }
scalar! { "magnitudes (flux density in erg s^-1 cm^-2 A^-1).", rm_astroobs_st_magnitude, rm_astroobs_st_magnitude_f32, fluxdensity::st_magnitude, flux_density }
scalar! { "erg s^-1 cm^-2 A^-1.", rm_astroobs_flux_density_from_st, rm_astroobs_flux_density_from_st_f32, fluxdensity::flux_density_from_st, magnitude }
scalar! { "Jy (input in erg s^-1 cm^-2 A^-1, wavelength in angstrom).", rm_astroobs_flux_nu_from_lambda, rm_astroobs_flux_nu_from_lambda_f32, fluxdensity::flux_nu_from_lambda, flux_density, wavelength }
scalar! { "erg s^-1 cm^-2 A^-1 (input in Jy, wavelength in angstrom).", rm_astroobs_flux_lambda_from_nu, rm_astroobs_flux_lambda_from_nu_f32, fluxdensity::flux_lambda_from_nu, flux_density, wavelength }
scalar! { "radians per length unit.", rm_astroobs_plate_scale, rm_astroobs_plate_scale_f32, platescale::plate_scale, focal_length }
scalar! { "radians (size and focal length in the same unit).", rm_astroobs_angular_size, rm_astroobs_angular_size_f32, platescale::angular_size, size, focal_length }
scalar! { "the focal length unit (angle in radians).", rm_astroobs_size_from_angle, rm_astroobs_size_from_angle_f32, platescale::size_from_angle, angle, focal_length }
scalar! { "radians (offset and focal length in the same unit).", rm_astroobs_focal_plane_angle, rm_astroobs_focal_plane_angle_f32, platescale::focal_plane_angle, offset, focal_length }
scalar! { "the focal length unit (angle in radians).", rm_astroobs_focal_plane_offset, rm_astroobs_focal_plane_offset_f32, platescale::focal_plane_offset, angle, focal_length }
scalar! { "radians (wavelength and aperture in the same unit).", rm_astroobs_diffraction_limit, rm_astroobs_diffraction_limit_f32, platescale::diffraction_limit, wavelength, aperture }
scalar! { "radians (aperture in millimetres).", rm_astroobs_dawes_limit, rm_astroobs_dawes_limit_f32, seeing::dawes_limit, aperture }
scalar! { "radians (wavelength and r0 in the same length unit).", rm_astroobs_seeing_fwhm_fried, rm_astroobs_seeing_fwhm_fried_f32, seeing::seeing_fwhm_fried, wavelength, r0 }
scalar! { "radians (reference FWHM in radians; the two wavelengths in the same length unit).", rm_astroobs_seeing_fwhm_power, rm_astroobs_seeing_fwhm_power_f32, seeing::seeing_fwhm_power, fwhm_ref, wavelength, reference_wavelength }
scalar! { "dimensionless (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel, exposure in that time unit).", rm_astroobs_signal_to_noise, rm_astroobs_signal_to_noise_f32, snr::signal_to_noise, source_rate, sky_rate, dark_rate, read_noise, pixels, exposure }
scalar! { "the rate time unit (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel).", rm_astroobs_exposure_time, rm_astroobs_exposure_time_f32, snr::exposure_time, snr, source_rate, sky_rate, dark_rate, read_noise, pixels }
scalar! { "electrons per exposure time unit (sky and dark rates per pixel, noise in electrons per pixel).", rm_astroobs_limiting_source_rate, rm_astroobs_limiting_source_rate_f32, snr::limiting_source_rate, snr, exposure, sky_rate, dark_rate, read_noise, pixels }

/// A C-compatible fitted line, `magnitude = intercept + slope * airmass`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmAstroobsLineFit<T> {
    /// Extinction coefficient, in magnitudes per airmass.
    pub slope: T,
    /// Extra-atmospheric magnitude.
    pub intercept: T,
}

impl<T> From<LineFit<T>> for RmAstroobsLineFit<T> {
    fn from(line: LineFit<T>) -> Self {
        Self {
            slope: line.slope,
            intercept: line.intercept,
        }
    }
}

macro_rules! fit {
    { $doc:literal, $name:ident, $name32:ident, $path:path, $a:ident, $al:ident, $m:ident, $ml:ident } => {
        fit!(f64, $doc, $name, $path, $a, $al, $m, $ml);
        fit!(f32, $doc, $name32, $path, $a, $al, $m, $ml);
    };
    ($ty:ty, $doc:literal, $name:ident, $path:path, $a:ident, $al:ident, $m:ident, $ml:ident) => {
        #[doc = concat!("Fits a line in ", $doc)]
        ///
        /// Returns 0 or an error code. Only success writes `out`; optional `detail` receives
        /// the call details. Null array pointers are errors even when their length is zero.
        ///
        /// # Safety
        ///
        /// Each array is null or aligned and valid for its length, at most `isize::MAX` bytes,
        /// and remains readable for this call. `out` is null or valid for one write.
        /// `detail` is null or aligned and valid for one write, and does not overlap another
        /// argument. The output does not overlap either array. Each concurrent call uses
        /// its own output and detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $a: *const $ty, $al: usize, $m: *const $ty, $ml: usize,
            out: *mut RmAstroobsLineFit<$ty>, detail: *mut RmAstroobsErrorDetail,
        ) -> i32 {
            let params = &[stringify!($a), stringify!($al), stringify!($m), stringify!($ml), "out"];
            let first_null = [(stringify!($a), $a.is_null()), (stringify!($m), $m.is_null()), ("out", out.is_null())]
                .into_iter().find(|(_, null)| *null);
            let result = if let Some((field, _)) = first_null {
                Err(Fault { code: at(RM_ASTROOBS_NULL_POINTER, field, params), field, reason: "the pointer is null" })
            } else {
                // SAFETY: the caller guarantees the non-null array is valid for its length.
                let a = unsafe { core::slice::from_raw_parts($a, $al) };
                // SAFETY: the caller guarantees the non-null array is valid for its length.
                let m = unsafe { core::slice::from_raw_parts($m, $ml) };
                // SAFETY: the caller guarantees `out` is valid for one write.
                unsafe { call(params, out, || $path(a, m).map(RmAstroobsLineFit::from)) }
            };
            // SAFETY: the caller guarantees optional `detail` is valid for one write.
            unsafe { finish(result, detail) }
        }
    };
}

fit! { "magnitudes per airmass and magnitudes.", rm_astroobs_langley_fit, rm_astroobs_langley_fit_f32, extinction::langley_fit, airmass, airmass_len, magnitude, magnitude_len }
scalar! { "dimensionless.", rm_astroobs_optical_depth_power_law, rm_astroobs_optical_depth_power_law_f32, extinction::optical_depth_power_law, tau_ref, wavelength, wavelength_ref, exponent }
scalar! { "dimensionless.", rm_astroobs_angstrom_exponent, rm_astroobs_angstrom_exponent_f32, extinction::angstrom_exponent, tau_1, wavelength_1, tau_2, wavelength_2 }
scalar! { "dimensionless.", rm_astroobs_rayleigh_optical_depth, rm_astroobs_rayleigh_optical_depth_f32, extinction::rayleigh_optical_depth, tau_ref, wavelength, wavelength_ref, pressure, pressure_ref }
scalar! { "radians per radian of hour angle.", rm_astroobs_zenith_distance_rate, rm_astroobs_zenith_distance_rate_f32, horizon::zenith_distance_rate, hour_angle, declination, latitude }
scalar! { "radians per radian of hour angle.", rm_astroobs_parallactic_angle_rate, rm_astroobs_parallactic_angle_rate_f32, horizon::parallactic_angle_rate, hour_angle, declination, latitude }

scalar! { "magnitudes.", rm_astroobs_surface_brightness, rm_astroobs_surface_brightness_f32, magnitude::surface_brightness, magnitude, pixel_area }
scalar! { "magnitudes.", rm_astroobs_apparent_magnitude, rm_astroobs_apparent_magnitude_f32, magnitude::apparent_magnitude, absolute, distance_pc }
scalar! { "magnitudes.", rm_astroobs_magnitude_error_from_snr, rm_astroobs_magnitude_error_from_snr_f32, magnitude::magnitude_error_from_snr, snr }
scalar! { "radians.", rm_astroobs_refraction_shell_from_apparent, rm_astroobs_refraction_shell_from_apparent_f32, refraction::refraction_shell_from_apparent, apparent_zenith, index, radius_ratio }
scalar! { "radians.", rm_astroobs_refraction_shell_from_true, rm_astroobs_refraction_shell_from_true_f32, refraction::refraction_shell_from_true, true_zenith, index, radius_ratio }
scalar! { "dimensionless.", rm_astroobs_signal_to_noise_ccd, rm_astroobs_signal_to_noise_ccd_f32, snr::signal_to_noise_ccd, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure }
scalar! { "the rate time unit.", rm_astroobs_exposure_time_ccd, rm_astroobs_exposure_time_ccd_f32, snr::exposure_time_ccd, snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels }
scalar! { "electrons per time unit.", rm_astroobs_limiting_source_rate_ccd, rm_astroobs_limiting_source_rate_ccd_f32, snr::limiting_source_rate_ccd, snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels }

macro_rules! table {
    { $doc:literal, $name:ident, $name32:ident, $path:path, $w:ident, $wl:ident, $c:ident, $cl:ident, $($s:ident),+ } => {
        table!(f64, $doc, $name, $path, $w, $wl, $c, $cl, $($s),+);
        table!(f32, $doc, $name32, $path, $w, $wl, $c, $cl, $($s),+);
    };
    ($ty:ty, $doc:literal, $name:ident, $path:path, $w:ident, $wl:ident, $c:ident, $cl:ident, $($s:ident),+) => {
        #[doc = concat!("Table function with result in ", $doc)]
        ///
        /// Returns 0 or an error code. Only success writes `out`; optional `detail` receives
        /// the call details. Null array pointers are errors even when their length is zero.
        ///
        /// # Safety
        ///
        /// Each array is null or aligned and valid for its length, at most `isize::MAX` bytes,
        /// and remains readable for this call. `out` is null or valid for one write.
        /// `detail` is null or aligned and valid for one write, and does not overlap another
        /// argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $w: *const $ty, $wl: usize, $c: *const $ty, $cl: usize, $($s: $ty,)+
            out: *mut $ty, detail: *mut RmAstroobsErrorDetail,
        ) -> i32 {
            let params = &[stringify!($w), stringify!($wl), stringify!($c), stringify!($cl), $(stringify!($s),)+ "out"];
            let first_null = [(stringify!($w), $w.is_null()), (stringify!($c), $c.is_null()), ("out", out.is_null())]
                .into_iter().find(|(_, null)| *null);
            let result = if let Some((field, _)) = first_null {
                Err(Fault { code: at(RM_ASTROOBS_NULL_POINTER, field, params), field, reason: "the pointer is null" })
            } else {
                // SAFETY: the caller guarantees the non-null array is valid for its length.
                let w = unsafe { core::slice::from_raw_parts($w, $wl) };
                // SAFETY: the caller guarantees the non-null array is valid for its length.
                let c = unsafe { core::slice::from_raw_parts($c, $cl) };
                // SAFETY: the caller guarantees `out` is valid for one write.
                unsafe { call(params, out, || $path(w, c, $($s),+)) }
            };
            // SAFETY: the caller guarantees optional `detail` is valid for one write.
            unsafe { finish(result, detail) }
        }
    };
}
table! { "dimensionless (cross sections in cm^2 per molecule, ozone column in Dobson units).", rm_astroobs_ozone_optical_depth_from_table, rm_astroobs_ozone_optical_depth_from_table_f32, ozone::ozone_optical_depth_from_table, wavelengths, wavelengths_len, cross_sections, cross_sections_len, wavelength, dobson }
table! { "cm^2 per molecule (wavelengths in any one unit, the same as the query).", rm_astroobs_ozone_cross_section_interpolated, rm_astroobs_ozone_cross_section_interpolated_f32, ozone::ozone_cross_section_interpolated, wavelengths, wavelengths_len, cross_sections, cross_sections_len, wavelength }
scalar! { "molecules per cm^2 (column in Dobson units).", rm_astroobs_ozone_column_from_dobson, rm_astroobs_ozone_column_from_dobson_f32, ozone::ozone_column_from_dobson, dobson }
scalar! { "dimensionless (cross section in cm^2 per molecule, column in Dobson units).", rm_astroobs_ozone_optical_depth, rm_astroobs_ozone_optical_depth_f32, ozone::ozone_optical_depth, cross_section, dobson }
scalar! { "magnitudes.", rm_astroobs_ozone_extinction_magnitude, rm_astroobs_ozone_extinction_magnitude_f32, ozone::ozone_extinction_magnitude, optical_depth, airmass }

macro_rules! array {
    { $doc:literal, $name:ident, $name32:ident, $path:path, $a:ident, $al:ident } => {
        array!(f64, $doc, $name, $path, $a, $al);
        array!(f32, $doc, $name32, $path, $a, $al);
    };
    ($ty:ty, $doc:literal, $name:ident, $path:path, $a:ident, $al:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// The array is null or readable and aligned for its length, at most
        /// `isize::MAX` bytes. `out` and optional `detail` are valid for one write
        /// and do not overlap each other or the input array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $a: *const $ty, $al: usize, out: *mut $ty, detail: *mut RmAstroobsErrorDetail,
        ) -> i32 {
            let params = &[stringify!($a), stringify!($al), "out"];
            let result = if $a.is_null() {
                Err(Fault { code: at(RM_ASTROOBS_NULL_POINTER, stringify!($a), params),
                    field: stringify!($a), reason: "the pointer is null" })
            } else {
                // SAFETY: the caller guarantees the non-null array is valid for its length.
                let values = unsafe { core::slice::from_raw_parts($a, $al) };
                // SAFETY: the caller guarantees `out` is null or valid for one write.
                unsafe { call(params, out, || $path(values)) }
            };
            // SAFETY: the caller guarantees optional `detail` is valid for one write.
            unsafe { finish(result, detail) }
        }
    };
}
array! { "Combined magnitude in magnitudes.", rm_astroobs_magnitude_total, rm_astroobs_magnitude_total_f32, magnitude::magnitude_total, magnitudes, magnitudes_len }

/// Selectors of the dust and spectrum exports: an integer picks a curve, an air set or a convention.
mod sel {
    use ricemath_astro_obs::Error;
    use ricemath_astro_obs::dust::{self, DustCurve};
    use ricemath_astro_obs::spectrum::{self, AirIndexSet, VelocityConvention};

    /// A velocity convention held by value in a type that is not `Copy`, so the export macro can pass it by reference.
    pub(crate) struct Convention(pub(crate) VelocityConvention);

    fn bad(name: &'static str) -> Error {
        Error::InvalidInput {
            name,
            reason: "is not a known identifier",
        }
    }

    /// Curve of an identifier: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003).
    pub(crate) fn curve(id: i32) -> Result<DustCurve, Error> {
        match id {
            0 => Ok(dust::CCM89.into()),
            1 => Ok(dust::CCM89_ODONNELL94.into()),
            2 => Ok(dust::CALZETTI00.into()),
            3 => Ok(dust::SMC_BAR_G03.into()),
            _ => Err(bad("curve")),
        }
    }

    /// Air set of an identifier: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999.
    pub(crate) fn set(id: i32) -> Result<AirIndexSet, Error> {
        match id {
            0 => Ok(spectrum::AIR_CIDDOR_1996),
            1 => Ok(spectrum::AIR_PECK_REEDER),
            2 => Ok(spectrum::AIR_EDLEN_1953),
            3 => Ok(spectrum::AIR_IUGG_1999),
            _ => Err(bad("set")),
        }
    }

    /// Convention of an identifier: 0 radio, 1 optical, 2 relativistic.
    pub(crate) fn convention(id: i32) -> Result<Convention, Error> {
        match id {
            0 => Ok(Convention(VelocityConvention::Radio)),
            1 => Ok(Convention(VelocityConvention::Optical)),
            2 => Ok(Convention(VelocityConvention::Relativistic)),
            _ => Err(bad("convention")),
        }
    }

    pub(crate) fn dust_ratio(c: &DustCurve, a: f64, b: f64) -> Result<f64, Error> {
        dust::dust_extinction_ratio(c, a, b)
    }
    pub(crate) fn dust_coefficient(c: &DustCurve, a: f64, b: f64) -> Result<f64, Error> {
        dust::dust_extinction_coefficient(c, a, b)
    }
    pub(crate) fn dust_magnitude(c: &DustCurve, a: f64, b: f64, e: f64) -> Result<f64, Error> {
        dust::dust_extinction_magnitude(c, a, b, e)
    }
    pub(crate) fn air_refractivity(s: &AirIndexSet, w: f64) -> Result<f64, Error> {
        spectrum::air_refractivity(s, w)
    }
    pub(crate) fn air_from_vacuum(s: &AirIndexSet, w: f64) -> Result<f64, Error> {
        spectrum::air_wavelength_from_vacuum(s, w)
    }
    pub(crate) fn vacuum_from_air(s: &AirIndexSet, w: f64) -> Result<f64, Error> {
        spectrum::vacuum_wavelength_from_air(s, w)
    }
    pub(crate) fn velocity_z(c: &Convention, z: f64) -> Result<f64, Error> {
        spectrum::velocity_from_redshift(c.0, z)
    }
    pub(crate) fn z_velocity(c: &Convention, v: f64) -> Result<f64, Error> {
        spectrum::redshift_from_velocity(c.0, v)
    }
    pub(crate) fn velocity_wavelength(c: &Convention, w: f64, r: f64) -> Result<f64, Error> {
        spectrum::velocity_from_wavelength(c.0, w, r)
    }
}

macro_rules! plain {
    { $doc:literal, $name:ident, $path:path, $($arg:ident),+ } => {
        export!(f64, concat!("Computes the value in ", $doc), $name, $path, $($arg),+);
    };
}

macro_rules! select {
    ($doc:literal, $name:ident, $resolve:path, $path:path, $sel:ident, $($arg:ident),+) => {
        #[doc = concat!("Computes the value in ", $doc)]
        ///
        /// `selector` picks the curve, set or convention; an unknown value is an invalid input.
        ///
        /// # Safety
        ///
        /// `out` is null or valid for one write. `detail` is null, or aligned and valid for a
        /// write of one struct, and it does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($sel: i32, $($arg: f64,)+ out: *mut f64, detail: *mut RmAstroobsErrorDetail) -> i32 {
            // SAFETY: the caller guarantees `out` is null or valid for one write.
            let result = unsafe {
                call(&[stringify!($sel), $(stringify!($arg),)+ "out"], out, || {
                    let chosen = $resolve($sel)?;
                    $path(&chosen, $($arg),+)
                })
            };
            // SAFETY: the caller guarantees `detail` is null or valid for one write.
            unsafe { finish(result, detail) }
        }
    };
}

select! { "dimensionless (wavelength in micrometre).", rm_astroobs_dust_extinction_ratio, sel::curve, sel::dust_ratio, curve, wavelength_um, r_v }
select! { "dimensionless (wavelength in micrometre).", rm_astroobs_dust_extinction_coefficient, sel::curve, sel::dust_coefficient, curve, wavelength_um, r_v }
select! { "magnitudes (wavelength in micrometre).", rm_astroobs_dust_extinction_magnitude, sel::curve, sel::dust_magnitude, curve, wavelength_um, r_v, colour_excess }
plain! { "the unit of the flux.", rm_astroobs_flux_corrected_for_extinction, ricemath_astro_obs::dust::flux_corrected_for_extinction, flux, extinction_magnitude }
plain! { "magnitudes.", rm_astroobs_colour_excess_from_line_ratio, ricemath_astro_obs::dust::colour_excess_from_line_ratio, observed_ratio, intrinsic_ratio, k_numerator, k_denominator }
plain! { "magnitudes.", rm_astroobs_stellar_colour_excess, ricemath_astro_obs::dust::stellar_colour_excess, nebular_colour_excess, stellar_to_nebular }
select! { "dimensionless (vacuum wavelength in angstrom).", rm_astroobs_air_refractivity, sel::set, sel::air_refractivity, set, vacuum_wavelength }
select! { "angstrom.", rm_astroobs_air_wavelength_from_vacuum, sel::set, sel::air_from_vacuum, set, vacuum_wavelength }
select! { "angstrom.", rm_astroobs_vacuum_wavelength_from_air, sel::set, sel::vacuum_from_air, set, air_wavelength }
select! { "km/s.", rm_astroobs_velocity_from_redshift, sel::convention, sel::velocity_z, convention, redshift }
select! { "dimensionless.", rm_astroobs_redshift_from_velocity, sel::convention, sel::z_velocity, convention, velocity_km_s }
select! { "km/s (wavelengths in angstrom).", rm_astroobs_velocity_from_wavelength, sel::convention, sel::velocity_wavelength, convention, wavelength, rest_wavelength }
plain! { "km/s (width and wavelength in one unit).", rm_astroobs_line_width_km_s, ricemath_astro_obs::spectrum::line_width_km_s, width, wavelength }
plain! { "the unit of the widths.", rm_astroobs_line_width_intrinsic, ricemath_astro_obs::spectrum::line_width_intrinsic, observed_width, instrumental_width }
plain! { "magnitudes.", rm_astroobs_k_correction_power_law, ricemath_astro_obs::spectrum::k_correction_power_law, redshift, spectral_index }
plain! { "the log10 of nu L_nu in erg/s (flux density in Jy, wavelength in angstrom, distance in parsec).", rm_astroobs_log10_nu_l_nu, ricemath_astro_obs::spectrum::log10_nu_l_nu, flux_density_jy, wavelength, luminosity_distance_pc }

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
    fn valid_extinction_give_core_bits() {
        bits!(rm_astroobs_observed_magnitude, rm_astroobs_observed_magnitude_f32, extinction::observed_magnitude, 12.5, 0.3, 2.0);
        bits!(rm_astroobs_extra_atmospheric_magnitude, rm_astroobs_extra_atmospheric_magnitude_f32, extinction::extra_atmospheric_magnitude, 12.5, 0.3, 2.0);
        bits!(rm_astroobs_transmission, rm_astroobs_transmission_f32, extinction::transmission, 0.2, 2.0);
        bits!(rm_astroobs_extinction_from_optical_depth, rm_astroobs_extinction_from_optical_depth_f32, extinction::extinction_from_optical_depth, 0.2);
    }

    #[test]
    #[rustfmt::skip]
    fn valid_extinction_remaining_give_core_bits() {
        bits!(rm_astroobs_optical_depth_from_extinction, rm_astroobs_optical_depth_from_extinction_f32, extinction::optical_depth_from_extinction, 0.3);
    }

    #[test]
    #[rustfmt::skip]
    fn valid_magnitude_give_core_bits() {
        bits!(rm_astroobs_magnitude_from_flux_ratio, rm_astroobs_magnitude_from_flux_ratio_f32, magnitude::magnitude_from_flux_ratio, 2.0);
        bits!(rm_astroobs_flux_ratio_from_magnitude, rm_astroobs_flux_ratio_from_magnitude_f32, magnitude::flux_ratio_from_magnitude, 1.5);
        bits!(rm_astroobs_magnitude_sum, rm_astroobs_magnitude_sum_f32, magnitude::magnitude_sum, 12.0, 13.0);
        bits!(rm_astroobs_distance_modulus, rm_astroobs_distance_modulus_f32, magnitude::distance_modulus, 100.0);
    }

    #[test]
    #[rustfmt::skip]
    fn valid_magnitude_remaining_give_core_bits() {
        bits!(rm_astroobs_distance_from_modulus, rm_astroobs_distance_from_modulus_f32, magnitude::distance_from_modulus, 5.0);
        bits!(rm_astroobs_absolute_magnitude, rm_astroobs_absolute_magnitude_f32, magnitude::absolute_magnitude, 12.0, 100.0);
        bits!(rm_astroobs_magnitude_per_pixel, rm_astroobs_magnitude_per_pixel_f32, magnitude::magnitude_per_pixel, 20.0, 0.25);
        bits!(rm_astroobs_count_rate, rm_astroobs_count_rate_f32, magnitude::count_rate, 12.0, 25.0);
    }

    #[test]
    #[rustfmt::skip]
    fn valid_fluxdensity_give_core_bits() {
        bits!(rm_astroobs_ab_magnitude, rm_astroobs_ab_magnitude_f32, fluxdensity::ab_magnitude, 1.0);
        bits!(rm_astroobs_flux_density_from_ab, rm_astroobs_flux_density_from_ab_f32, fluxdensity::flux_density_from_ab, 12.0);
        bits!(rm_astroobs_st_magnitude, rm_astroobs_st_magnitude_f32, fluxdensity::st_magnitude, 1e-15);
        bits!(rm_astroobs_flux_density_from_st, rm_astroobs_flux_density_from_st_f32, fluxdensity::flux_density_from_st, 12.0);
    }

    #[test]
    #[rustfmt::skip]
    fn valid_fluxdensity_remaining_give_core_bits() {
        bits!(rm_astroobs_flux_nu_from_lambda, rm_astroobs_flux_nu_from_lambda_f32, fluxdensity::flux_nu_from_lambda, 1e-15, 5500.0);
        bits!(rm_astroobs_flux_lambda_from_nu, rm_astroobs_flux_lambda_from_nu_f32, fluxdensity::flux_lambda_from_nu, 1.0, 5500.0);
    }

    #[test]
    #[rustfmt::skip]
    fn valid_platescale_give_core_bits() {
        bits!(rm_astroobs_plate_scale, rm_astroobs_plate_scale_f32, platescale::plate_scale, 1000.0);
        bits!(rm_astroobs_angular_size, rm_astroobs_angular_size_f32, platescale::angular_size, 1.0, 1000.0);
        bits!(rm_astroobs_size_from_angle, rm_astroobs_size_from_angle_f32, platescale::size_from_angle, 0.1, 1000.0);
        bits!(rm_astroobs_focal_plane_angle, rm_astroobs_focal_plane_angle_f32, platescale::focal_plane_angle, -1.0, 1000.0);
    }

    #[test]
    #[rustfmt::skip]
    fn valid_platescale_remaining_give_core_bits() {
        bits!(rm_astroobs_focal_plane_offset, rm_astroobs_focal_plane_offset_f32, platescale::focal_plane_offset, -0.1, 1000.0);
        bits!(rm_astroobs_diffraction_limit, rm_astroobs_diffraction_limit_f32, platescale::diffraction_limit, 5.5e-7, 8.2);
    }

    #[test]
    #[rustfmt::skip]
    fn valid_snr_give_core_bits() {
        bits!(rm_astroobs_signal_to_noise, rm_astroobs_signal_to_noise_f32, snr::signal_to_noise, 4.0, 0.0, 0.0, 0.0, 1.0, 1.0);
        bits!(rm_astroobs_exposure_time, rm_astroobs_exposure_time_f32, snr::exposure_time, 10.0, 100.0, 20.0, 0.01, 5.0, 25.0);
        bits!(rm_astroobs_limiting_source_rate, rm_astroobs_limiting_source_rate_f32, snr::limiting_source_rate, 2.0, 1.0, 0.0, 0.0, 0.0, 1.0);
    }

    #[test]
    #[rustfmt::skip]
    fn photometry_optics_snr_errors_keep_marker() {
        fails!(2, rm_astroobs_signal_to_noise, rm_astroobs_signal_to_noise_f32, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0);
        fails!(2, rm_astroobs_diffraction_limit, rm_astroobs_diffraction_limit_f32, 2.0, 1.0);
        fails!(257, rm_astroobs_focal_plane_offset, rm_astroobs_focal_plane_offset_f32, 2.0, 1.0);
        fails!(257, rm_astroobs_magnitude_from_flux_ratio, rm_astroobs_magnitude_from_flux_ratio_f32, 0.0);
        fails!(769, rm_astroobs_exposure_time, rm_astroobs_exposure_time_f32, 2.0, 4.0, -1.0, 0.0, 0.0, 1.0);
        null_out!(1795, rm_astroobs_signal_to_noise, 4.0, 0.0, 0.0, 0.0, 1.0, 1.0);
        null_out!(1795, rm_astroobs_signal_to_noise_f32, 4.0, 0.0, 0.0, 0.0, 1.0, 1.0);
    }

    macro_rules! fit_tests {
        ($module:ident, $ty:ty, $fit:ident, $exposure:ident, $size:literal, $offset:literal) => {
            mod $module {
                use super::*;

                #[test]
                fn valid_fit_and_layout() {
                    let a: [$ty; 2] = [1.0, 2.0];
                    let m = [12.5, 13.0];
                    let mut out = RmAstroobsLineFit {
                        slope: 777.0,
                        intercept: 777.0,
                    };
                    let want = extinction::langley_fit(&a, &m).unwrap();
                    // SAFETY: the arrays and output are valid locals; detail may be null.
                    let code = unsafe {
                        $fit(
                            a.as_ptr(),
                            2,
                            m.as_ptr(),
                            2,
                            &raw mut out,
                            core::ptr::null_mut(),
                        )
                    };
                    assert_eq!(code, 0);
                    assert_eq!(out.slope.to_bits(), want.slope.to_bits());
                    assert_eq!(out.intercept.to_bits(), want.intercept.to_bits());
                    assert_eq!(out.slope.to_bits(), <$ty>::from(0.5_f32).to_bits());
                    assert_eq!(out.intercept.to_bits(), <$ty>::from(12.0_f32).to_bits());
                    assert_eq!(core::mem::size_of::<RmAstroobsLineFit<$ty>>(), $size);
                    assert_eq!(
                        core::mem::offset_of!(RmAstroobsLineFit<$ty>, intercept),
                        $offset
                    );
                }

                #[test]
                fn fit_errors_and_null_precedence() {
                    let a: [$ty; 3] = [1.0, 2.0, 3.0];
                    let m = [12.5, 13.0, 13.5];
                    let same = [1.5, 1.5];
                    let bad = [<$ty>::NAN, 2.0];
                    let marker = RmAstroobsLineFit {
                        slope: 777.0,
                        intercept: 778.0,
                    };
                    let mut out = marker;
                    let null = core::ptr::null();
                    let cases = [
                        (a.as_ptr(), 2, m.as_ptr(), 3, &raw mut out, 769),
                        (a.as_ptr(), 1, m.as_ptr(), 1, &raw mut out, 257),
                        (a.as_ptr(), 0, m.as_ptr(), 0, &raw mut out, 257),
                        (same.as_ptr(), 2, m.as_ptr(), 2, &raw mut out, 2),
                        (bad.as_ptr(), 2, m.as_ptr(), 2, &raw mut out, 257),
                        (a.as_ptr(), 2, bad.as_ptr(), 2, &raw mut out, 769),
                        (null, 0, null, 0, core::ptr::null_mut(), 259),
                        (null, 2, m.as_ptr(), 2, &raw mut out, 259),
                        (a.as_ptr(), 2, null, 2, core::ptr::null_mut(), 771),
                        (a.as_ptr(), 2, m.as_ptr(), 2, core::ptr::null_mut(), 1283),
                    ];
                    for (ap, al, mp, ml, op, expected) in cases {
                        // SAFETY: non-null pointers reference locals valid for the stated lengths.
                        let code = unsafe { $fit(ap, al, mp, ml, op, core::ptr::null_mut()) };
                        assert_eq!(code, expected);
                        assert_eq!(out.slope.to_bits(), marker.slope.to_bits());
                        assert_eq!(out.intercept.to_bits(), marker.intercept.to_bits());
                    }
                }

                #[test]
                fn error_details_match_with_or_without_detail() {
                    let a: [$ty; 3] = [1.0, 2.0, 3.0];
                    let m = [12.5, 13.0, 13.5];
                    let mut out = RmAstroobsLineFit {
                        slope: 777.0,
                        intercept: 778.0,
                    };
                    let mut scalar: $ty = 777.0;
                    let mut d = blank();
                    for detailed in [true, false] {
                        let detail = if detailed {
                            &raw mut d
                        } else {
                            core::ptr::null_mut()
                        };
                        let (ap, mp) = (a.as_ptr(), m.as_ptr());
                        // SAFETY: all non-null pointers refer to valid, separate locals.
                        let code = unsafe { $fit(ap, 2, mp, 3, &raw mut out, detail) };
                        assert_eq!(code, 769);
                        if detailed {
                            check(&d, 769, "magnitude", "must have the same length as airmass");
                        }
                        // SAFETY: the arrays, output, and optional detail are valid locals.
                        let code = unsafe {
                            $fit(a.as_ptr(), 2, core::ptr::null(), 2, &raw mut out, detail)
                        };
                        assert_eq!(code, 771);
                        if detailed {
                            check(&d, 771, "magnitude", "the pointer is null");
                        }
                        // SAFETY: the output and optional detail are separate valid locals.
                        let code = unsafe {
                            $exposure(2.0, 4.0, -1.0, 0.0, 0.0, 1.0, &raw mut scalar, detail)
                        };
                        assert_eq!(code, 769);
                        if detailed {
                            check(&d, 769, "sky_rate", "must be at least 0");
                        }
                    }
                }
            }
        };
    }

    fit_tests!(
        fit64,
        f64,
        rm_astroobs_langley_fit,
        rm_astroobs_exposure_time,
        16,
        8
    );
    fit_tests!(
        fit32,
        f32,
        rm_astroobs_langley_fit_f32,
        rm_astroobs_exposure_time_f32,
        8,
        4
    );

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

    #[test]
    fn blank_keeps_every_dirty_sentinel() {
        let d = blank();
        assert_eq!(d.code, -9);
        assert_eq!(d.set, 255);
        assert_eq!((d.expected, d.found, d.index), (9, 9, 9));
        assert_eq!(d.expected_value.to_bits(), 9.0_f64.to_bits());
        assert_eq!(d.found_value.to_bits(), 9.0_f64.to_bits());
        assert_eq!(d.field, [127; 32]);
        assert_eq!(d.reason, [127; 128]);
    }

    #[test]
    fn check_rejects_each_corrupt_detail_field() {
        let clean = Fault {
            code: 0,
            field: "",
            reason: "",
        }
        .detail();
        check(&clean, 0, "", "");
        let corrupt = [
            RmAstroobsErrorDetail { code: 1, ..clean },
            RmAstroobsErrorDetail { set: 1, ..clean },
            RmAstroobsErrorDetail {
                expected: 1,
                ..clean
            },
            RmAstroobsErrorDetail { found: 1, ..clean },
            RmAstroobsErrorDetail { index: 1, ..clean },
            RmAstroobsErrorDetail {
                expected_value: 1.0,
                ..clean
            },
            RmAstroobsErrorDetail {
                found_value: 1.0,
                ..clean
            },
            RmAstroobsErrorDetail {
                field: [1; 32],
                ..clean
            },
            RmAstroobsErrorDetail {
                reason: [1; 128],
                ..clean
            },
        ];
        for d in corrupt {
            assert!(std::panic::catch_unwind(|| check(&d, 0, "", "")).is_err());
        }
    }

    #[test]
    fn copy_text_exact_capacity_and_short_buffers() {
        for (source, expected) in [("abcd", "abc"), ("abc", "abc"), ("abé", "ab"), ("aé", "aé")]
        {
            let mut dst = [0; 4];
            copy_text(source, &mut dst);
            assert_eq!(text(&dst), expected);
            assert!(dst.iter().skip(expected.len()).all(|v| *v == 0));
        }
        let mut one = [0; 1];
        copy_text("a", &mut one);
        assert_eq!(one, [0]);
        let mut empty = [];
        copy_text("a", &mut empty);
        assert_eq!(empty.len(), 0);
    }
}

#[cfg(all(test, not(feature = "std")))]
#[path = "../tests/mutants_2_run.rs"]
mod mutants_2_run;
