//! Lower-level `_propagate` exports of the optional uncertainty C ABI.
//!
//! Each export takes `value` and `std_dev` arrays (plain input order), an optional row-major
//! `corr` matrix (null means independent inputs), and writes `out_value`, `out_std_dev`,
//! `out_note` and, when not null, the row-major gradient `out_grad`, only when the call succeeds.
//! The status code is the same as for the plain exports; `detail` is optional.

use ricemath_astro_obs::uncertain::{Propagated, UncertainError, WarningKind};
use ricemath_astro_obs::{
    Error, airmass, chapman, extinction, fluxdensity, horizon, magnitude, ozone, platescale,
    refraction, seeing, snr,
};

use crate::note::{RM_ASTRO_OBS_NOTE_NEAR_LIMIT, RM_ASTRO_OBS_NOTE_UNAVAILABLE};
use crate::{
    Fault, RM_ASTROOBS_INVALID_INPUT, RM_ASTROOBS_NO_VALUE, RM_ASTROOBS_NULL_POINTER,
    RM_ASTROOBS_OK, RM_ASTROOBS_PANIC, RmAstroobsErrorDetail, at, fault_of, finish,
};

/// C parameter names of every `_propagate` export, in order; a status code counts from here.
const C_PARAMS: [&str; 7] = [
    "value",
    "std_dev",
    "corr",
    "out_value",
    "out_std_dev",
    "out_note",
    "out_grad",
];

fn fault_of_uncertain(e: &UncertainError, params: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { .. } => Fault {
            code: at(RM_ASTROOBS_INVALID_INPUT, "std_dev", params),
            field: "std_dev",
            reason: "std_dev is negative, infinite or NaN",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: at(RM_ASTROOBS_INVALID_INPUT, "corr", params),
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_ASTROOBS_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(Error::InvalidInput { name, reason }) => Fault {
            code: at(RM_ASTROOBS_INVALID_INPUT, "value", params),
            field: name,
            reason,
        },
        UncertainError::Plain(p) => fault_of(p, params),
        _ => Fault {
            code: crate::RM_ASTROOBS_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

fn null_fault(name: &'static str, params: &[&str]) -> Fault {
    Fault {
        code: at(RM_ASTROOBS_NULL_POINTER, name, params),
        field: name,
        reason: "the pointer is null",
    }
}

#[cfg(feature = "std")]
fn guarded<N>(f: impl FnOnce() -> N) -> Result<N, ()> {
    std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| ())
}

#[cfg(not(feature = "std"))]
fn guarded<N>(f: impl FnOnce() -> N) -> Result<N, ()> {
    Ok(f())
}

/// Note of a warning: `near_limit` with the 1-based position of the input, or kind alone.
fn note_of<const N: usize>(p: &Propagated<f64, N>, names: &[&str]) -> i32 {
    match p.output.warning {
        None => 0,
        Some(w) => match w.kind {
            WarningKind::NearLimit | _ => at(RM_ASTRO_OBS_NOTE_NEAR_LIMIT, w.input, names),
        },
    }
}

/// The pointer arguments of one export.
#[derive(Clone, Copy)]
pub(crate) struct Ptrs {
    pub(crate) value: *const f64,
    pub(crate) std_dev: *const f64,
    pub(crate) corr: *const f64,
    pub(crate) out_value: *mut f64,
    pub(crate) out_std_dev: *mut f64,
    pub(crate) out_note: *mut i32,
    pub(crate) out_grad: *mut f64,
    pub(crate) detail: *mut RmAstroobsErrorDetail,
}

/// Shared body of every `_propagate` export.
///
/// # Safety
///
/// `value` and `std_dev` are null or valid for `N` reads; `corr` is null or valid for `N * N`
/// reads; each output pointer is null or valid for its writes (`out_grad` for `N`); `detail` is
/// null or valid for one write.
pub(crate) unsafe fn propagate_call<const N: usize>(
    names: &[&str],
    params: &[&str],
    core_fn: impl FnOnce(
        [f64; N],
        [f64; N],
        Option<&[[f64; N]; N]>,
    ) -> Result<Propagated<f64, N>, UncertainError>,
    ptrs: Ptrs,
) -> i32 {
    let Ptrs {
        value,
        std_dev,
        corr,
        out_value,
        out_std_dev,
        out_note,
        out_grad,
        detail,
    } = ptrs;
    let required = [
        ("value", value.is_null()),
        ("std_dev", std_dev.is_null()),
        ("out_value", out_value.is_null()),
        ("out_std_dev", out_std_dev.is_null()),
        ("out_note", out_note.is_null()),
    ];
    let result = if let Some((name, _)) = required.iter().find(|(_, null)| *null) {
        Err(null_fault(name, params))
    } else {
        // SAFETY: not null; the caller guarantees `N` readable elements.
        let v: [f64; N] =
            core::array::from_fn(|i| unsafe { core::ptr::read(value.wrapping_add(i)) });
        // SAFETY: as above.
        let s: [f64; N] =
            core::array::from_fn(|i| unsafe { core::ptr::read(std_dev.wrapping_add(i)) });
        let r: Option<[[f64; N]; N]> = if corr.is_null() {
            None
        } else {
            Some(core::array::from_fn(|i| {
                // SAFETY: not null; the caller guarantees `N * N` readable elements.
                core::array::from_fn(|j| unsafe { core::ptr::read(corr.wrapping_add(i * N + j)) })
            }))
        };
        match guarded(move || core_fn(v, s, r.as_ref())) {
            Err(()) => Err(Fault {
                code: RM_ASTROOBS_PANIC,
                field: "",
                reason: "the library had an internal error",
            }),
            Ok(Err(e)) => Err(fault_of_uncertain(&e, params)),
            Ok(Ok(p)) => {
                // SAFETY: every required pointer is not null and valid for one write.
                unsafe { core::ptr::write(out_value, p.output.value) };
                // SAFETY: as above.
                unsafe { core::ptr::write(out_std_dev, p.output.std_dev) };
                // SAFETY: as above.
                unsafe { core::ptr::write(out_note, note_of(&p, names)) };
                if !out_grad.is_null() {
                    for (i, g) in p.gradient.iter().enumerate() {
                        // SAFETY: not null; the caller guarantees `N` writable elements.
                        unsafe { core::ptr::write(out_grad.wrapping_add(i), *g) };
                    }
                }
                Ok(())
            }
        }
    };
    // SAFETY: the caller guarantees `detail` is null or valid for one write.
    let code = unsafe { finish(result, detail) };
    debug_assert!(code == RM_ASTROOBS_OK || code != 0);
    code
}

/// Kind of the note for an unavailable output (kept for the header and the tests).
pub const NOTE_UNAVAILABLE: i32 = RM_ASTRO_OBS_NOTE_UNAVAILABLE;

macro_rules! prop {
    { $base:ident, $name:ident, $path:path, $n:literal, $($arg:ident),+ } => {
        #[doc = concat!("Value, standard deviation, note and full gradient of `", stringify!($base), "`.")]
        ///
        /// Returns 0 or an error code. A failed call leaves every output unchanged; `out_grad`
        /// may be null. `corr` is row-major, n by n, or null for independent inputs.
        ///
        /// # Safety
        ///
        /// The arrays hold n elements (`corr` n by n); the outputs are null or valid for one
        /// write (`out_grad`: n writes); `detail` is null or valid for one write. No overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const f64, std_dev: *const f64, corr: *const f64,
            out_value: *mut f64, out_std_dev: *mut f64, out_note: *mut i32,
            out_grad: *mut f64, detail: *mut RmAstroobsErrorDetail,
        ) -> i32 {
            // SAFETY: the caller guarantees the contract of the export.
            unsafe {
                propagate_call::<$n>(
                    &[$(stringify!($arg)),+], &C_PARAMS, $path,
                    Ptrs { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail },
                )
            }
        }
    };
}

prop! { airmass_plane_parallel, rm_astroobs_airmass_plane_parallel_propagate, airmass::airmass_plane_parallel_propagate, 1, zenith }
prop! { airmass_spherical, rm_astroobs_airmass_spherical_propagate, airmass::airmass_spherical_propagate, 2, zenith, radius_ratio }
prop! { airmass_exponential, rm_astroobs_airmass_exponential_propagate, chapman::airmass_exponential_propagate, 2, zenith, radius_ratio }
prop! { observed_magnitude, rm_astroobs_observed_magnitude_propagate, extinction::observed_magnitude_propagate, 3, magnitude, coefficient, airmass }
prop! { extra_atmospheric_magnitude, rm_astroobs_extra_atmospheric_magnitude_propagate, extinction::extra_atmospheric_magnitude_propagate, 3, magnitude, coefficient, airmass }
prop! { transmission, rm_astroobs_transmission_propagate, extinction::transmission_propagate, 2, optical_depth, airmass }
prop! { extinction_from_optical_depth, rm_astroobs_extinction_from_optical_depth_propagate, extinction::extinction_from_optical_depth_propagate, 1, optical_depth }
prop! { optical_depth_from_extinction, rm_astroobs_optical_depth_from_extinction_propagate, extinction::optical_depth_from_extinction_propagate, 1, coefficient }
prop! { optical_depth_power_law, rm_astroobs_optical_depth_power_law_propagate, extinction::optical_depth_power_law_propagate, 4, tau_ref, wavelength, wavelength_ref, exponent }
prop! { angstrom_exponent, rm_astroobs_angstrom_exponent_propagate, extinction::angstrom_exponent_propagate, 4, tau_1, wavelength_1, tau_2, wavelength_2 }
prop! { rayleigh_optical_depth, rm_astroobs_rayleigh_optical_depth_propagate, extinction::rayleigh_optical_depth_propagate, 5, tau_ref, wavelength, wavelength_ref, pressure, pressure_ref }
prop! { ab_magnitude, rm_astroobs_ab_magnitude_propagate, fluxdensity::ab_magnitude_propagate, 1, flux_density }
prop! { flux_density_from_ab, rm_astroobs_flux_density_from_ab_propagate, fluxdensity::flux_density_from_ab_propagate, 1, magnitude }
prop! { st_magnitude, rm_astroobs_st_magnitude_propagate, fluxdensity::st_magnitude_propagate, 1, flux_density }
prop! { flux_density_from_st, rm_astroobs_flux_density_from_st_propagate, fluxdensity::flux_density_from_st_propagate, 1, magnitude }
prop! { flux_nu_from_lambda, rm_astroobs_flux_nu_from_lambda_propagate, fluxdensity::flux_nu_from_lambda_propagate, 2, flux_density, wavelength }
prop! { flux_lambda_from_nu, rm_astroobs_flux_lambda_from_nu_propagate, fluxdensity::flux_lambda_from_nu_propagate, 2, flux_density, wavelength }
prop! { zenith_distance, rm_astroobs_zenith_distance_propagate, horizon::zenith_distance_propagate, 3, hour_angle, declination, latitude }
prop! { parallactic_angle, rm_astroobs_parallactic_angle_propagate, horizon::parallactic_angle_propagate, 3, hour_angle, declination, latitude }
prop! { hour_angle_at_zenith_distance, rm_astroobs_hour_angle_at_zenith_distance_propagate, horizon::hour_angle_at_zenith_distance_propagate, 3, zenith, declination, latitude }
prop! { zenith_distance_rate, rm_astroobs_zenith_distance_rate_propagate, horizon::zenith_distance_rate_propagate, 3, hour_angle, declination, latitude }
prop! { parallactic_angle_rate, rm_astroobs_parallactic_angle_rate_propagate, horizon::parallactic_angle_rate_propagate, 3, hour_angle, declination, latitude }
prop! { magnitude_from_flux_ratio, rm_astroobs_magnitude_from_flux_ratio_propagate, magnitude::magnitude_from_flux_ratio_propagate, 1, ratio }
prop! { flux_ratio_from_magnitude, rm_astroobs_flux_ratio_from_magnitude_propagate, magnitude::flux_ratio_from_magnitude_propagate, 1, magnitude_difference }
prop! { magnitude_sum, rm_astroobs_magnitude_sum_propagate, magnitude::magnitude_sum_propagate, 2, magnitude_1, magnitude_2 }
prop! { distance_modulus, rm_astroobs_distance_modulus_propagate, magnitude::distance_modulus_propagate, 1, distance_pc }
prop! { distance_from_modulus, rm_astroobs_distance_from_modulus_propagate, magnitude::distance_from_modulus_propagate, 1, modulus }
prop! { absolute_magnitude, rm_astroobs_absolute_magnitude_propagate, magnitude::absolute_magnitude_propagate, 2, magnitude, distance_pc }
prop! { magnitude_per_pixel, rm_astroobs_magnitude_per_pixel_propagate, magnitude::magnitude_per_pixel_propagate, 2, surface_brightness, pixel_area }
prop! { count_rate, rm_astroobs_count_rate_propagate, magnitude::count_rate_propagate, 2, magnitude, zero_point }
prop! { surface_brightness, rm_astroobs_surface_brightness_propagate, magnitude::surface_brightness_propagate, 2, magnitude, pixel_area }
prop! { apparent_magnitude, rm_astroobs_apparent_magnitude_propagate, magnitude::apparent_magnitude_propagate, 2, absolute, distance_pc }
prop! { magnitude_error_from_snr, rm_astroobs_magnitude_error_from_snr_propagate, magnitude::magnitude_error_from_snr_propagate, 1, snr }
prop! { ozone_column_from_dobson, rm_astroobs_ozone_column_from_dobson_propagate, ozone::ozone_column_from_dobson_propagate, 1, dobson }
prop! { ozone_optical_depth, rm_astroobs_ozone_optical_depth_propagate, ozone::ozone_optical_depth_propagate, 2, cross_section, dobson }
prop! { ozone_extinction_magnitude, rm_astroobs_ozone_extinction_magnitude_propagate, ozone::ozone_extinction_magnitude_propagate, 2, optical_depth, airmass }
prop! { plate_scale, rm_astroobs_plate_scale_propagate, platescale::plate_scale_propagate, 1, focal_length }
prop! { angular_size, rm_astroobs_angular_size_propagate, platescale::angular_size_propagate, 2, size, focal_length }
prop! { size_from_angle, rm_astroobs_size_from_angle_propagate, platescale::size_from_angle_propagate, 2, angle, focal_length }
prop! { focal_plane_angle, rm_astroobs_focal_plane_angle_propagate, platescale::focal_plane_angle_propagate, 2, offset, focal_length }
prop! { focal_plane_offset, rm_astroobs_focal_plane_offset_propagate, platescale::focal_plane_offset_propagate, 2, angle, focal_length }
prop! { diffraction_limit, rm_astroobs_diffraction_limit_propagate, platescale::diffraction_limit_propagate, 2, wavelength, aperture }
prop! { refraction_from_apparent, rm_astroobs_refraction_from_apparent_propagate, refraction::refraction_from_apparent_propagate, 2, apparent_zenith, index }
prop! { refraction_from_true, rm_astroobs_refraction_from_true_propagate, refraction::refraction_from_true_propagate, 2, true_zenith, index }
prop! { differential_refraction, rm_astroobs_differential_refraction_propagate, refraction::differential_refraction_propagate, 3, true_zenith, index_1, index_2 }
prop! { refraction_tan_series, rm_astroobs_refraction_tan_series_propagate, refraction::refraction_tan_series_propagate, 3, apparent_zenith, a, b }
prop! { refraction_shell_from_apparent, rm_astroobs_refraction_shell_from_apparent_propagate, refraction::refraction_shell_from_apparent_propagate, 3, apparent_zenith, index, radius_ratio }
prop! { refraction_shell_from_true, rm_astroobs_refraction_shell_from_true_propagate, refraction::refraction_shell_from_true_propagate, 3, true_zenith, index, radius_ratio }
prop! { dawes_limit, rm_astroobs_dawes_limit_propagate, seeing::dawes_limit_propagate, 1, aperture }
prop! { seeing_fwhm_fried, rm_astroobs_seeing_fwhm_fried_propagate, seeing::seeing_fwhm_fried_propagate, 2, wavelength, r0 }
prop! { seeing_fwhm_power, rm_astroobs_seeing_fwhm_power_propagate, seeing::seeing_fwhm_power_propagate, 3, fwhm_ref, wavelength, reference_wavelength }
prop! { signal_to_noise, rm_astroobs_signal_to_noise_propagate, snr::signal_to_noise_propagate, 6, source_rate, sky_rate, dark_rate, read_noise, pixels, exposure }
prop! { exposure_time, rm_astroobs_exposure_time_propagate, snr::exposure_time_propagate, 6, snr, source_rate, sky_rate, dark_rate, read_noise, pixels }
prop! { limiting_source_rate, rm_astroobs_limiting_source_rate_propagate, snr::limiting_source_rate_propagate, 6, snr, exposure, sky_rate, dark_rate, read_noise, pixels }
prop! { signal_to_noise_ccd, rm_astroobs_signal_to_noise_ccd_propagate, snr::signal_to_noise_ccd_propagate, 8, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure }
prop! { exposure_time_ccd, rm_astroobs_exposure_time_ccd_propagate, snr::exposure_time_ccd_propagate, 8, snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels }
prop! { limiting_source_rate_ccd, rm_astroobs_limiting_source_rate_ccd_propagate, snr::limiting_source_rate_ccd_propagate, 8, snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels }
