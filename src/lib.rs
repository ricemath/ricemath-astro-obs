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
//! Units: angles in radians. The airmass functions take the zenith distance and, for a
//! spherical atmosphere, the ratio of the planet radius to the height (or scale height) of the
//! atmosphere. Lengths of the plate-scale functions are in one unit of the caller. Rates of
//! the signal-to-noise functions are in electrons per unit time, the read noise in electrons,
//! the exposure in the same unit of time. Flux densities: `f_nu` in jansky, `f_lambda` in
//! erg s^-1 cm^-2 A^-1, wavelengths of the flux-density functions in angstrom.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`airmass`] is written. Each other function module holds the description
//! of the functions that a row writes; functions are called by their module path, for example
//! `ricemath_astro_obs::airmass::airmass_spherical`.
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
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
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
mod types;

pub mod airmass;
pub mod chapman;
pub mod extinction;
pub mod fluxdensity;
pub mod horizon;
pub mod magnitude;
pub mod platescale;
pub mod refraction;
pub mod snr;

pub use error::Error;
pub use float::Float;
pub use types::LineFit;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use airmass::{airmass_plane_parallel, airmass_spherical};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
