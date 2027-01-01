//! Observational astronomy for `f32` and `f64`.
//!
//! The airmass of a plane-parallel, a homogeneous spherical and an exponential (isothermal)
//! spherical atmosphere; the refraction of a plane-parallel atmosphere from its refractive
//! index (Snell's law), the differential refraction of two wavelengths and the `tan z` series;
//! extinction (Bouguer's law, optical depth, the Langley fit); magnitudes (flux ratios, the sum
//! of two sources, the distance modulus, surface brightness, count rates); the AB and ST
//! magnitude systems and the `f_nu` / `f_lambda` conversion; the signal-to-noise equation of a
//! CCD and its inverses for the exposure time and the limiting source rate; plate scale, field
//! angles and the diffraction limit; and the zenith distance, the parallactic angle and the
//! hour angle of a given zenith distance. Every function returns a value or an [`Error`]. The
//! functions are generic over the sealed trait [`Float`].
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! Units: angles in radians. The airmass functions take the zenith distance and, for a
//! spherical atmosphere, the ratio of the planet radius to the height (or scale height) of the
//! atmosphere. Lengths of the plate-scale functions are in one unit of the caller. Rates of
//! the signal-to-noise functions are in electrons per unit time, the read noise in electrons,
//! the exposure in the same unit of time. Flux densities: `f_nu` in jansky, `f_lambda` in
//! erg s^-1 cm^-2 A^-1, wavelengths of the flux-density functions in angstrom.
//!
//! Functions are available at the crate root and through their public modules, for example
//! `ricemath_astro_obs::airmass_spherical` and `ricemath_astro_obs::airmass::airmass_spherical`.
//!
//! The functions and [`LineFit`] are available at the crate root:
//!
//! ```
//! use ricemath_astro_obs::{airmass_exponential, refraction_from_apparent, langley_fit,
//!     magnitude_sum, ab_magnitude, diffraction_limit, exposure_time, parallactic_angle, LineFit};
//! let fit: LineFit<f64> = langley_fit(&[1.0, 2.0], &[12.0, 13.0])?;
//! assert_eq!(fit.slope, 1.0);
//! assert_eq!(airmass_exponential(0.0_f64, 758.0)?, 1.0);
//! assert_eq!(refraction_from_apparent(0.0_f64, 1.000293)?, 0.0);
//! assert!(magnitude_sum(10.0_f64, 10.0)? < 10.0);
//! assert!(ab_magnitude(3631.0_f64)?.abs() < 0.001);
//! assert!(diffraction_limit(5.5e-7_f64, 8.2)? > 0.0);
//! assert!(exposure_time(10.0_f64, 100.0, 20.0, 0.01, 5.0, 25.0)? > 0.0);
//! assert!(parallactic_angle(0.3_f64, 0.5, 0.7)?.is_finite());
//! # Ok::<(), ricemath_astro_obs::Error>(())
//! ```
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. It depends on
//! `libm` for elementary math functions and `ricemath-core` for shared measured-value types. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_astro_obs::{airmass_plane_parallel, airmass_spherical};
//! // At the zenith every model gives 1.
//! assert_eq!(airmass_plane_parallel(0.0_f64).unwrap(), 1.0);
//! assert_eq!(airmass_spherical(0.0_f32, 758.0).unwrap(), 1.0);
//! // At the horizon the homogeneous atmosphere gives sqrt(2 r + 1).
//! let x = airmass_spherical(core::f64::consts::FRAC_PI_2, 758.0).unwrap();
//! assert!((x - 1517.0_f64.sqrt()).abs() < 1e-12);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;
mod number;
mod numeric_slope;
mod types;

pub mod airmass;
pub mod batch;
pub mod chapman;
pub mod config;
pub mod dust;
pub mod extinction;
pub mod fluxdensity;
pub mod horizon;
pub mod magnitude;
pub mod ozone;
pub mod platescale;
pub mod refraction;
pub mod seeing;
pub mod settings;
pub mod snr;
pub mod spectrum;
pub mod uncertain;
#[path = "generated/uncertain_rest.rs"]
pub mod uncertain_rest;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use types::LineFit;

pub use airmass::{
    airmass_hardie, airmass_hardie_ratio, airmass_kasten_young, airmass_kasten_young_ratio,
    airmass_pickering, airmass_pickering_ratio, airmass_plane_parallel,
    airmass_plane_parallel_ratio, airmass_rozenberg, airmass_rozenberg_ratio, airmass_spherical,
    airmass_spherical_ratio, airmass_young, airmass_young_irvine, airmass_young_irvine_ratio,
    airmass_young_ratio,
};
pub use chapman::{airmass_exponential, airmass_exponential_ratio};
pub use extinction::{
    extinction_from_optical_depth, extinction_from_optical_depth_ratio,
    extra_atmospheric_magnitude, extra_atmospheric_magnitude_ratio, langley_fit, langley_fit_ratio,
    observed_magnitude, observed_magnitude_ratio, optical_depth_from_extinction,
    optical_depth_from_extinction_ratio, transmission, transmission_ratio,
};
pub use fluxdensity::{
    ab_magnitude, ab_magnitude_ratio, flux_density_from_ab, flux_density_from_ab_ratio,
    flux_density_from_st, flux_density_from_st_ratio, flux_lambda_from_nu,
    flux_lambda_from_nu_ratio, flux_nu_from_lambda, flux_nu_from_lambda_ratio, st_magnitude,
    st_magnitude_ratio,
};
pub use horizon::{
    hour_angle_at_zenith_distance, hour_angle_at_zenith_distance_ratio, parallactic_angle,
    parallactic_angle_ratio, zenith_distance, zenith_distance_ratio,
};
pub use magnitude::{
    absolute_magnitude, absolute_magnitude_ratio, count_rate, count_rate_ratio,
    distance_from_modulus, distance_from_modulus_ratio, distance_modulus, distance_modulus_ratio,
    flux_ratio_from_magnitude, flux_ratio_from_magnitude_ratio, magnitude_from_flux_ratio,
    magnitude_from_flux_ratio_ratio, magnitude_per_pixel, magnitude_per_pixel_ratio, magnitude_sum,
    magnitude_sum_ratio,
};
pub use platescale::{
    angular_size, angular_size_ratio, diffraction_limit, diffraction_limit_ratio,
    focal_plane_angle, focal_plane_angle_ratio, focal_plane_offset, focal_plane_offset_ratio,
    plate_scale, plate_scale_ratio, size_from_angle, size_from_angle_ratio,
};
pub use refraction::{
    differential_refraction, differential_refraction_ratio, refraction_from_apparent,
    refraction_from_apparent_ratio, refraction_from_true, refraction_from_true_ratio,
    refraction_tan_series, refraction_tan_series_ratio,
};
pub use seeing::{
    dawes_limit, dawes_limit_ratio, seeing_fwhm_fried, seeing_fwhm_fried_ratio, seeing_fwhm_power,
    seeing_fwhm_power_ratio,
};
pub use snr::{
    exposure_time, exposure_time_ratio, limiting_source_rate, limiting_source_rate_ratio,
    signal_to_noise, signal_to_noise_ratio,
};

/// The crate version, from `Cargo.toml`.
///
/// Precision and provenance: a string, no numeric evaluation; no source text was read.
///
/// ```
/// assert!(!ricemath_astro_obs::VERSION.is_empty());
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
