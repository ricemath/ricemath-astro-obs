//! Measured `_u` and `_f32_u` exports of the optional uncertainty C ABI.
//!
//! Each export replaces every real input of the plain call with a measured input (value, then
//! standard deviation), in the plain order, and writes one measured output (value, standard
//! deviation, note). The error detail stays last. A failed call writes no output. A status of 0
//! can come with a nonzero note. The value is the plain result bit for bit; this file only
//! converts between the C types and the `_u` functions of the core crate.
//! This file is generated from the list of `_propagate` exports; the rows below it are one per
//! scoped function.

use ricemath_astro_obs::uncertain::{Measured, Uncertain, UncertainError};
use ricemath_astro_obs::{
    airmass, chapman, extinction, fluxdensity, horizon, magnitude, ozone, platescale, refraction,
    seeing, snr,
};

use crate::note::{RM_ASTRO_OBS_NOTE_NEAR_LIMIT, RM_ASTRO_OBS_NOTE_UNAVAILABLE};
use crate::{
    Fault, RM_ASTROOBS_INVALID_INPUT, RM_ASTROOBS_NO_VALUE, RM_ASTROOBS_NULL_POINTER,
    RM_ASTROOBS_PANIC, RM_ASTROOBS_UNKNOWN_ERROR, RmAstroobsErrorDetail, at, fault_of, finish,
};

/// A measured input: value, then standard deviation in the unit of the value (C `rm_measured`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// The value.
    pub value: T,
    /// The standard deviation, at least 0 and finite.
    pub std_dev: T,
}

/// A measured output (C `rm_measured_out`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Note kind of an unavailable output, kept for the tests.
pub const NOTE_UNAVAILABLE: i32 = RM_ASTRO_OBS_NOTE_UNAVAILABLE;

#[cfg(feature = "std")]
fn guarded<N>(f: impl FnOnce() -> N) -> Result<N, ()> {
    std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| ())
}

#[cfg(not(feature = "std"))]
fn guarded<N>(f: impl FnOnce() -> N) -> Result<N, ()> {
    Ok(f())
}

/// The fault of the first standard deviation that is negative, infinite or NaN.
fn bad_std_dev(params: &[&str], sds: &[f64]) -> Option<Fault> {
    let i = sds.iter().position(|s| !(s.is_finite() && *s >= 0.0))?;
    Some(Fault {
        code: at(
            RM_ASTROOBS_INVALID_INPUT,
            params.get(i).copied().unwrap_or(""),
            params,
        ),
        field: "std_dev",
        reason: "std_dev is negative, infinite or NaN",
    })
}

fn fault_of_u(e: &UncertainError, params: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { .. } => Fault {
            code: RM_ASTROOBS_INVALID_INPUT,
            field: "std_dev",
            reason: "std_dev is negative, infinite or NaN",
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_ASTROOBS_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(p) => fault_of(p, params),
        _ => Fault {
            code: RM_ASTROOBS_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

/// Note of a warning: `near_limit` with the 1-based position of the input.
fn note_of<T>(u: &Uncertain<T>, params: &[&str]) -> i32 {
    u.warning
        .map_or(0, |w| at(RM_ASTRO_OBS_NOTE_NEAR_LIMIT, w.input, params))
}

/// Shared body: validate, call, write the output only on success.
///
/// # Safety
///
/// `out` is null or valid for one write.
pub(crate) unsafe fn measured_call<T: Copy>(
    params: &[&str],
    sds: &[f64],
    out: *mut RmMeasuredOut<T>,
    core_fn: impl FnOnce() -> Result<Uncertain<T>, UncertainError>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(Fault {
            code: at(RM_ASTROOBS_NULL_POINTER, "out", params),
            field: "out",
            reason: "the pointer is null",
        });
    }
    if let Some(f) = bad_std_dev(params, sds) {
        return Err(f);
    }
    match guarded(core_fn) {
        Err(()) => Err(Fault {
            code: RM_ASTROOBS_PANIC,
            field: "",
            reason: "the library had an internal error",
        }),
        Ok(Err(e)) => Err(fault_of_u(&e, params)),
        Ok(Ok(u)) => {
            let note = note_of(&u, params);
            // SAFETY: `out` is not null and the caller guarantees it is valid for one write.
            unsafe {
                out.write(RmMeasuredOut {
                    value: u.value,
                    std_dev: u.std_dev,
                    note,
                });
            }
            Ok(())
        }
    }
}

macro_rules! export_u {
    ($ty:ty, $name:ident, $path:path, $($arg:ident),+) => {
        #[doc = concat!("Measured form of the plain call; see `", stringify!($path), "`.")]
        ///
        /// Returns 0 or the status of the plain call. A failed call leaves `out` unchanged.
        /// Read `out.note` after every call, also when the status is 0.
        ///
        /// # Safety
        ///
        /// `out` is null or valid for one write. `detail` is null, or aligned and valid for one
        /// write, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($arg: RmMeasured<$ty>,)+ out: *mut RmMeasuredOut<$ty>,
            detail: *mut RmAstroobsErrorDetail,
        ) -> i32 {
            let params = &[$(stringify!($arg),)+ "out"];
            let sds = [$(f64::from($arg.std_dev)),+];
            // SAFETY: the caller guarantees `out` is null or valid for one write.
            let result = unsafe {
                measured_call(params, &sds, out, || {
                    $path($(Measured::new($arg.value, $arg.std_dev)?),+)
                })
            };
            // SAFETY: the caller guarantees `detail` is null or valid for one write.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! meas {
    { $name:ident, $name32:ident, $path:path, $path32:path, $($arg:ident),+ } => {
        export_u!(f64, $name, $path, $($arg),+);
        export_u!(f32, $name32, $path32, $($arg),+);
    };
}

meas! { rm_astroobs_airmass_plane_parallel_u, rm_astroobs_airmass_plane_parallel_f32_u, airmass::airmass_plane_parallel_u, airmass::airmass_plane_parallel_u_f32, zenith }
meas! { rm_astroobs_airmass_spherical_u, rm_astroobs_airmass_spherical_f32_u, airmass::airmass_spherical_u, airmass::airmass_spherical_u_f32, zenith, radius_ratio }
meas! { rm_astroobs_airmass_exponential_u, rm_astroobs_airmass_exponential_f32_u, chapman::airmass_exponential_u, chapman::airmass_exponential_u_f32, zenith, radius_ratio }
meas! { rm_astroobs_observed_magnitude_u, rm_astroobs_observed_magnitude_f32_u, extinction::observed_magnitude_u, extinction::observed_magnitude_u_f32, magnitude, coefficient, airmass }
meas! { rm_astroobs_extra_atmospheric_magnitude_u, rm_astroobs_extra_atmospheric_magnitude_f32_u, extinction::extra_atmospheric_magnitude_u, extinction::extra_atmospheric_magnitude_u_f32, magnitude, coefficient, airmass }
meas! { rm_astroobs_transmission_u, rm_astroobs_transmission_f32_u, extinction::transmission_u, extinction::transmission_u_f32, optical_depth, airmass }
meas! { rm_astroobs_extinction_from_optical_depth_u, rm_astroobs_extinction_from_optical_depth_f32_u, extinction::extinction_from_optical_depth_u, extinction::extinction_from_optical_depth_u_f32, optical_depth }
meas! { rm_astroobs_optical_depth_from_extinction_u, rm_astroobs_optical_depth_from_extinction_f32_u, extinction::optical_depth_from_extinction_u, extinction::optical_depth_from_extinction_u_f32, coefficient }
meas! { rm_astroobs_optical_depth_power_law_u, rm_astroobs_optical_depth_power_law_f32_u, extinction::optical_depth_power_law_u, extinction::optical_depth_power_law_u_f32, tau_ref, wavelength, wavelength_ref, exponent }
meas! { rm_astroobs_angstrom_exponent_u, rm_astroobs_angstrom_exponent_f32_u, extinction::angstrom_exponent_u, extinction::angstrom_exponent_u_f32, tau_1, wavelength_1, tau_2, wavelength_2 }
meas! { rm_astroobs_rayleigh_optical_depth_u, rm_astroobs_rayleigh_optical_depth_f32_u, extinction::rayleigh_optical_depth_u, extinction::rayleigh_optical_depth_u_f32, tau_ref, wavelength, wavelength_ref, pressure, pressure_ref }
meas! { rm_astroobs_ab_magnitude_u, rm_astroobs_ab_magnitude_f32_u, fluxdensity::ab_magnitude_u, fluxdensity::ab_magnitude_u_f32, flux_density }
meas! { rm_astroobs_flux_density_from_ab_u, rm_astroobs_flux_density_from_ab_f32_u, fluxdensity::flux_density_from_ab_u, fluxdensity::flux_density_from_ab_u_f32, magnitude }
meas! { rm_astroobs_st_magnitude_u, rm_astroobs_st_magnitude_f32_u, fluxdensity::st_magnitude_u, fluxdensity::st_magnitude_u_f32, flux_density }
meas! { rm_astroobs_flux_density_from_st_u, rm_astroobs_flux_density_from_st_f32_u, fluxdensity::flux_density_from_st_u, fluxdensity::flux_density_from_st_u_f32, magnitude }
meas! { rm_astroobs_flux_nu_from_lambda_u, rm_astroobs_flux_nu_from_lambda_f32_u, fluxdensity::flux_nu_from_lambda_u, fluxdensity::flux_nu_from_lambda_u_f32, flux_density, wavelength }
meas! { rm_astroobs_flux_lambda_from_nu_u, rm_astroobs_flux_lambda_from_nu_f32_u, fluxdensity::flux_lambda_from_nu_u, fluxdensity::flux_lambda_from_nu_u_f32, flux_density, wavelength }
meas! { rm_astroobs_zenith_distance_u, rm_astroobs_zenith_distance_f32_u, horizon::zenith_distance_u, horizon::zenith_distance_u_f32, hour_angle, declination, latitude }
meas! { rm_astroobs_parallactic_angle_u, rm_astroobs_parallactic_angle_f32_u, horizon::parallactic_angle_u, horizon::parallactic_angle_u_f32, hour_angle, declination, latitude }
meas! { rm_astroobs_hour_angle_at_zenith_distance_u, rm_astroobs_hour_angle_at_zenith_distance_f32_u, horizon::hour_angle_at_zenith_distance_u, horizon::hour_angle_at_zenith_distance_u_f32, zenith, declination, latitude }
meas! { rm_astroobs_zenith_distance_rate_u, rm_astroobs_zenith_distance_rate_f32_u, horizon::zenith_distance_rate_u, horizon::zenith_distance_rate_u_f32, hour_angle, declination, latitude }
meas! { rm_astroobs_parallactic_angle_rate_u, rm_astroobs_parallactic_angle_rate_f32_u, horizon::parallactic_angle_rate_u, horizon::parallactic_angle_rate_u_f32, hour_angle, declination, latitude }
meas! { rm_astroobs_magnitude_from_flux_ratio_u, rm_astroobs_magnitude_from_flux_ratio_f32_u, magnitude::magnitude_from_flux_ratio_u, magnitude::magnitude_from_flux_ratio_u_f32, ratio }
meas! { rm_astroobs_flux_ratio_from_magnitude_u, rm_astroobs_flux_ratio_from_magnitude_f32_u, magnitude::flux_ratio_from_magnitude_u, magnitude::flux_ratio_from_magnitude_u_f32, magnitude_difference }
meas! { rm_astroobs_magnitude_sum_u, rm_astroobs_magnitude_sum_f32_u, magnitude::magnitude_sum_u, magnitude::magnitude_sum_u_f32, magnitude_1, magnitude_2 }
meas! { rm_astroobs_distance_modulus_u, rm_astroobs_distance_modulus_f32_u, magnitude::distance_modulus_u, magnitude::distance_modulus_u_f32, distance_pc }
meas! { rm_astroobs_distance_from_modulus_u, rm_astroobs_distance_from_modulus_f32_u, magnitude::distance_from_modulus_u, magnitude::distance_from_modulus_u_f32, modulus }
meas! { rm_astroobs_absolute_magnitude_u, rm_astroobs_absolute_magnitude_f32_u, magnitude::absolute_magnitude_u, magnitude::absolute_magnitude_u_f32, magnitude, distance_pc }
meas! { rm_astroobs_magnitude_per_pixel_u, rm_astroobs_magnitude_per_pixel_f32_u, magnitude::magnitude_per_pixel_u, magnitude::magnitude_per_pixel_u_f32, surface_brightness, pixel_area }
meas! { rm_astroobs_count_rate_u, rm_astroobs_count_rate_f32_u, magnitude::count_rate_u, magnitude::count_rate_u_f32, magnitude, zero_point }
meas! { rm_astroobs_surface_brightness_u, rm_astroobs_surface_brightness_f32_u, magnitude::surface_brightness_u, magnitude::surface_brightness_u_f32, magnitude, pixel_area }
meas! { rm_astroobs_apparent_magnitude_u, rm_astroobs_apparent_magnitude_f32_u, magnitude::apparent_magnitude_u, magnitude::apparent_magnitude_u_f32, absolute, distance_pc }
meas! { rm_astroobs_magnitude_error_from_snr_u, rm_astroobs_magnitude_error_from_snr_f32_u, magnitude::magnitude_error_from_snr_u, magnitude::magnitude_error_from_snr_u_f32, snr }
meas! { rm_astroobs_ozone_column_from_dobson_u, rm_astroobs_ozone_column_from_dobson_f32_u, ozone::ozone_column_from_dobson_u, ozone::ozone_column_from_dobson_u_f32, dobson }
meas! { rm_astroobs_ozone_optical_depth_u, rm_astroobs_ozone_optical_depth_f32_u, ozone::ozone_optical_depth_u, ozone::ozone_optical_depth_u_f32, cross_section, dobson }
meas! { rm_astroobs_ozone_extinction_magnitude_u, rm_astroobs_ozone_extinction_magnitude_f32_u, ozone::ozone_extinction_magnitude_u, ozone::ozone_extinction_magnitude_u_f32, optical_depth, airmass }
meas! { rm_astroobs_plate_scale_u, rm_astroobs_plate_scale_f32_u, platescale::plate_scale_u, platescale::plate_scale_u_f32, focal_length }
meas! { rm_astroobs_angular_size_u, rm_astroobs_angular_size_f32_u, platescale::angular_size_u, platescale::angular_size_u_f32, size, focal_length }
meas! { rm_astroobs_size_from_angle_u, rm_astroobs_size_from_angle_f32_u, platescale::size_from_angle_u, platescale::size_from_angle_u_f32, angle, focal_length }
meas! { rm_astroobs_focal_plane_angle_u, rm_astroobs_focal_plane_angle_f32_u, platescale::focal_plane_angle_u, platescale::focal_plane_angle_u_f32, offset, focal_length }
meas! { rm_astroobs_focal_plane_offset_u, rm_astroobs_focal_plane_offset_f32_u, platescale::focal_plane_offset_u, platescale::focal_plane_offset_u_f32, angle, focal_length }
meas! { rm_astroobs_diffraction_limit_u, rm_astroobs_diffraction_limit_f32_u, platescale::diffraction_limit_u, platescale::diffraction_limit_u_f32, wavelength, aperture }
meas! { rm_astroobs_refraction_from_apparent_u, rm_astroobs_refraction_from_apparent_f32_u, refraction::refraction_from_apparent_u, refraction::refraction_from_apparent_u_f32, apparent_zenith, index }
meas! { rm_astroobs_refraction_from_true_u, rm_astroobs_refraction_from_true_f32_u, refraction::refraction_from_true_u, refraction::refraction_from_true_u_f32, true_zenith, index }
meas! { rm_astroobs_differential_refraction_u, rm_astroobs_differential_refraction_f32_u, refraction::differential_refraction_u, refraction::differential_refraction_u_f32, true_zenith, index_1, index_2 }
meas! { rm_astroobs_refraction_tan_series_u, rm_astroobs_refraction_tan_series_f32_u, refraction::refraction_tan_series_u, refraction::refraction_tan_series_u_f32, apparent_zenith, a, b }
meas! { rm_astroobs_refraction_shell_from_apparent_u, rm_astroobs_refraction_shell_from_apparent_f32_u, refraction::refraction_shell_from_apparent_u, refraction::refraction_shell_from_apparent_u_f32, apparent_zenith, index, radius_ratio }
meas! { rm_astroobs_refraction_shell_from_true_u, rm_astroobs_refraction_shell_from_true_f32_u, refraction::refraction_shell_from_true_u, refraction::refraction_shell_from_true_u_f32, true_zenith, index, radius_ratio }
meas! { rm_astroobs_dawes_limit_u, rm_astroobs_dawes_limit_f32_u, seeing::dawes_limit_u, seeing::dawes_limit_u_f32, aperture }
meas! { rm_astroobs_seeing_fwhm_fried_u, rm_astroobs_seeing_fwhm_fried_f32_u, seeing::seeing_fwhm_fried_u, seeing::seeing_fwhm_fried_u_f32, wavelength, r0 }
meas! { rm_astroobs_seeing_fwhm_power_u, rm_astroobs_seeing_fwhm_power_f32_u, seeing::seeing_fwhm_power_u, seeing::seeing_fwhm_power_u_f32, fwhm_ref, wavelength, reference_wavelength }
meas! { rm_astroobs_signal_to_noise_u, rm_astroobs_signal_to_noise_f32_u, snr::signal_to_noise_u, snr::signal_to_noise_u_f32, source_rate, sky_rate, dark_rate, read_noise, pixels, exposure }
meas! { rm_astroobs_exposure_time_u, rm_astroobs_exposure_time_f32_u, snr::exposure_time_u, snr::exposure_time_u_f32, snr, source_rate, sky_rate, dark_rate, read_noise, pixels }
meas! { rm_astroobs_limiting_source_rate_u, rm_astroobs_limiting_source_rate_f32_u, snr::limiting_source_rate_u, snr::limiting_source_rate_u_f32, snr, exposure, sky_rate, dark_rate, read_noise, pixels }
meas! { rm_astroobs_signal_to_noise_ccd_u, rm_astroobs_signal_to_noise_ccd_f32_u, snr::signal_to_noise_ccd_u, snr::signal_to_noise_ccd_u_f32, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure }
meas! { rm_astroobs_exposure_time_ccd_u, rm_astroobs_exposure_time_ccd_f32_u, snr::exposure_time_ccd_u, snr::exposure_time_ccd_u_f32, snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels }
meas! { rm_astroobs_limiting_source_rate_ccd_u, rm_astroobs_limiting_source_rate_ccd_f32_u, snr::limiting_source_rate_ccd_u, snr::limiting_source_rate_ccd_u_f32, snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels }
