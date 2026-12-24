//! Measured calls of the module: the uncertainty calculation of the core crate, by function number.
//!
//! The argument list is the values of the plain call, then the standard deviations in the same
//! order (twice the plain count). The result list is `kind`, `value`, `std_dev`, `warning` (0, or
//! the 1-based position of the input of a `near_limit` warning) and the gradient, one value per
//! input. `kind` 1 means the standard deviation and the gradient are unavailable (the value is
//! the plain value) and the reason is in the detail record. Inputs are independent.
use ricemath_astro_obs::uncertain::{Propagated, UncertainError};
use ricemath_astro_obs::{
    airmass, chapman, extinction, fluxdensity, horizon, magnitude, ozone, platescale, refraction,
    seeing, snr,
};
use ricemath_astro_obs_capi::fault_of;

use crate::{Fault, call};

type Core<const N: usize> =
    fn([f64; N], [f64; N], Option<&[[f64; N]; N]>) -> Result<Propagated<f64, N>, UncertainError>;

/// Runs one measured call. `plain` is the function number of the plain call.
fn prop_u<const N: usize>(
    args: &[f64],
    out: &mut Vec<f64>,
    names: &[&'static str; N],
    plain: u32,
    core: Core<N>,
) -> Result<Option<&'static str>, Fault> {
    let (values, deviations) = args
        .split_at_checked(N)
        .ok_or(Fault::BadCall("wrong argument count"))?;
    let v: [f64; N] = values
        .try_into()
        .map_err(|_| Fault::BadCall("wrong argument count"))?;
    let s: [f64; N] = deviations
        .try_into()
        .map_err(|_| Fault::BadCall("wrong argument count"))?;
    match core(v, s, None) {
        Ok(p) => {
            let warning = p.output.warning.map_or(0.0, |w| {
                names
                    .iter()
                    .position(|n| *n == w.input)
                    .map_or(0.0, |i| f64::from(u16::try_from(i + 1).unwrap_or(0)))
            });
            out.extend([0.0, p.output.value, p.output.std_dev, warning]);
            out.extend(p.gradient);
            Ok(None)
        }
        Err(UncertainError::Unavailable(u)) => {
            let mut plain_value = Vec::new();
            call::<f64>(plain, values, &mut plain_value)?;
            out.extend([
                1.0,
                plain_value.first().copied().unwrap_or(f64::NAN),
                f64::NAN,
                0.0,
            ]);
            out.extend([f64::NAN; N]);
            Ok(Some(u.reason))
        }
        Err(UncertainError::Plain(e)) => {
            let mut all = names.to_vec();
            all.push("out");
            Err(Fault::Core(fault_of(&e, &all)))
        }
        Err(_) => Err(Fault::BadCall("std_dev is negative, infinite or NaN")),
    }
}

/// Calls the measured form of function `function`; see the module doc for the lists.
///
/// # Errors
///
/// `Fault::BadCall` for a wrong count, an unknown number or a function without a measured form;
/// `Fault::Core` for a core error of the nominal point.
#[rustfmt::skip]
pub(crate) fn call_u(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<Option<&'static str>, Fault> {
    match function {
        0 => prop_u::<1>(args, out, &["zenith"], 0, airmass::airmass_plane_parallel_propagate),
        1 => prop_u::<2>(args, out, &["zenith", "radius_ratio"], 1, airmass::airmass_spherical_propagate),
        2 => prop_u::<2>(args, out, &["zenith", "radius_ratio"], 2, chapman::airmass_exponential_propagate),
        10 => prop_u::<3>(args, out, &["magnitude", "coefficient", "airmass"], 10, extinction::observed_magnitude_propagate),
        11 => prop_u::<3>(args, out, &["magnitude", "coefficient", "airmass"], 11, extinction::extra_atmospheric_magnitude_propagate),
        12 => prop_u::<2>(args, out, &["optical_depth", "airmass"], 12, extinction::transmission_propagate),
        13 => prop_u::<1>(args, out, &["optical_depth"], 13, extinction::extinction_from_optical_depth_propagate),
        14 => prop_u::<1>(args, out, &["coefficient"], 14, extinction::optical_depth_from_extinction_propagate),
        39 => prop_u::<4>(args, out, &["tau_ref", "wavelength", "wavelength_ref", "exponent"], 39, extinction::optical_depth_power_law_propagate),
        40 => prop_u::<4>(args, out, &["tau_1", "wavelength_1", "tau_2", "wavelength_2"], 40, extinction::angstrom_exponent_propagate),
        41 => prop_u::<5>(args, out, &["tau_ref", "wavelength", "wavelength_ref", "pressure", "pressure_ref"], 41, extinction::rayleigh_optical_depth_propagate),
        23 => prop_u::<1>(args, out, &["flux_density"], 23, fluxdensity::ab_magnitude_propagate),
        24 => prop_u::<1>(args, out, &["magnitude"], 24, fluxdensity::flux_density_from_ab_propagate),
        25 => prop_u::<1>(args, out, &["flux_density"], 25, fluxdensity::st_magnitude_propagate),
        26 => prop_u::<1>(args, out, &["magnitude"], 26, fluxdensity::flux_density_from_st_propagate),
        27 => prop_u::<2>(args, out, &["flux_density", "wavelength"], 27, fluxdensity::flux_nu_from_lambda_propagate),
        28 => prop_u::<2>(args, out, &["flux_density", "wavelength"], 28, fluxdensity::flux_lambda_from_nu_propagate),
        7 => prop_u::<3>(args, out, &["hour_angle", "declination", "latitude"], 7, horizon::zenith_distance_propagate),
        8 => prop_u::<3>(args, out, &["hour_angle", "declination", "latitude"], 8, horizon::parallactic_angle_propagate),
        9 => prop_u::<3>(args, out, &["zenith", "declination", "latitude"], 9, horizon::hour_angle_at_zenith_distance_propagate),
        42 => prop_u::<3>(args, out, &["hour_angle", "declination", "latitude"], 42, horizon::zenith_distance_rate_propagate),
        43 => prop_u::<3>(args, out, &["hour_angle", "declination", "latitude"], 43, horizon::parallactic_angle_rate_propagate),
        15 => prop_u::<1>(args, out, &["ratio"], 15, magnitude::magnitude_from_flux_ratio_propagate),
        16 => prop_u::<1>(args, out, &["magnitude_difference"], 16, magnitude::flux_ratio_from_magnitude_propagate),
        17 => prop_u::<2>(args, out, &["magnitude_1", "magnitude_2"], 17, magnitude::magnitude_sum_propagate),
        18 => prop_u::<1>(args, out, &["distance_pc"], 18, magnitude::distance_modulus_propagate),
        19 => prop_u::<1>(args, out, &["modulus"], 19, magnitude::distance_from_modulus_propagate),
        20 => prop_u::<2>(args, out, &["magnitude", "distance_pc"], 20, magnitude::absolute_magnitude_propagate),
        21 => prop_u::<2>(args, out, &["surface_brightness", "pixel_area"], 21, magnitude::magnitude_per_pixel_propagate),
        22 => prop_u::<2>(args, out, &["magnitude", "zero_point"], 22, magnitude::count_rate_propagate),
        45 => prop_u::<2>(args, out, &["magnitude", "pixel_area"], 45, magnitude::surface_brightness_propagate),
        46 => prop_u::<2>(args, out, &["absolute", "distance_pc"], 46, magnitude::apparent_magnitude_propagate),
        47 => prop_u::<1>(args, out, &["snr"], 47, magnitude::magnitude_error_from_snr_propagate),
        56 => prop_u::<1>(args, out, &["dobson"], 56, ozone::ozone_column_from_dobson_propagate),
        57 => prop_u::<2>(args, out, &["cross_section", "dobson"], 57, ozone::ozone_optical_depth_propagate),
        58 => prop_u::<2>(args, out, &["optical_depth", "airmass"], 58, ozone::ozone_extinction_magnitude_propagate),
        29 => prop_u::<1>(args, out, &["focal_length"], 29, platescale::plate_scale_propagate),
        30 => prop_u::<2>(args, out, &["size", "focal_length"], 30, platescale::angular_size_propagate),
        31 => prop_u::<2>(args, out, &["angle", "focal_length"], 31, platescale::size_from_angle_propagate),
        32 => prop_u::<2>(args, out, &["offset", "focal_length"], 32, platescale::focal_plane_angle_propagate),
        33 => prop_u::<2>(args, out, &["angle", "focal_length"], 33, platescale::focal_plane_offset_propagate),
        34 => prop_u::<2>(args, out, &["wavelength", "aperture"], 34, platescale::diffraction_limit_propagate),
        3 => prop_u::<2>(args, out, &["apparent_zenith", "index"], 3, refraction::refraction_from_apparent_propagate),
        4 => prop_u::<2>(args, out, &["true_zenith", "index"], 4, refraction::refraction_from_true_propagate),
        5 => prop_u::<3>(args, out, &["true_zenith", "index_1", "index_2"], 5, refraction::differential_refraction_propagate),
        6 => prop_u::<3>(args, out, &["apparent_zenith", "a", "b"], 6, refraction::refraction_tan_series_propagate),
        48 => prop_u::<3>(args, out, &["apparent_zenith", "index", "radius_ratio"], 48, refraction::refraction_shell_from_apparent_propagate),
        49 => prop_u::<3>(args, out, &["true_zenith", "index", "radius_ratio"], 49, refraction::refraction_shell_from_true_propagate),
        53 => prop_u::<1>(args, out, &["aperture"], 53, seeing::dawes_limit_propagate),
        54 => prop_u::<2>(args, out, &["wavelength", "r0"], 54, seeing::seeing_fwhm_fried_propagate),
        55 => prop_u::<3>(args, out, &["fwhm_ref", "wavelength", "reference_wavelength"], 55, seeing::seeing_fwhm_power_propagate),
        35 => prop_u::<6>(args, out, &["source_rate", "sky_rate", "dark_rate", "read_noise", "pixels", "exposure"], 35, snr::signal_to_noise_propagate),
        36 => prop_u::<6>(args, out, &["snr", "source_rate", "sky_rate", "dark_rate", "read_noise", "pixels"], 36, snr::exposure_time_propagate),
        37 => prop_u::<6>(args, out, &["snr", "exposure", "sky_rate", "dark_rate", "read_noise", "pixels"], 37, snr::limiting_source_rate_propagate),
        50 => prop_u::<8>(args, out, &["source_rate", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels", "exposure"], 50, snr::signal_to_noise_ccd_propagate),
        51 => prop_u::<8>(args, out, &["snr", "source_rate", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels"], 51, snr::exposure_time_ccd_propagate),
        52 => prop_u::<8>(args, out, &["snr", "exposure", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels"], 52, snr::limiting_source_rate_ccd_propagate),
        _ => Err(Fault::BadCall("no measured form for this function number")),
    }
}
