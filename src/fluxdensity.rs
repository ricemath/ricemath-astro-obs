//! The AB and ST magnitude systems, and the conversion between the flux density per unit
//! frequency `f_nu` and per unit wavelength `f_lambda`.
//!
//! Status: planned. Row `FLUX-DENSITY` writes this module and its test file
//! `tests/fluxdensity.rs`, and sets `status: implemented` in `spec/fluxdensity.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn ab_magnitude<T: Float>(flux_density: T) -> Result<T, Error>
//! pub fn flux_density_from_ab<T: Float>(magnitude: T) -> Result<T, Error>
//! pub fn st_magnitude<T: Float>(flux_density: T) -> Result<T, Error>
//! pub fn flux_density_from_st<T: Float>(magnitude: T) -> Result<T, Error>
//! pub fn flux_nu_from_lambda<T: Float>(flux_density: T, wavelength: T) -> Result<T, Error>
//! pub fn flux_lambda_from_nu<T: Float>(flux_density: T, wavelength: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names, variant `-`.
//!
//! Units: `f_nu` in jansky (1 Jy = 1e-23 erg s^-1 cm^-2 Hz^-1); `f_lambda` in
//! erg s^-1 cm^-2 A^-1; the wavelength in angstrom. Definitions of the systems:
//! `m_AB = -2.5 log10(f_nu / (erg s^-1 cm^-2 Hz^-1)) - 48.60`, so `m_AB = 8.90 - 2.5 log10(f_nu / Jy)`;
//! `m_ST = -2.5 log10(f_lambda / (erg s^-1 cm^-2 A^-1)) - 21.10`. `f_nu = f_lambda lambda^2 / c`.
//!
//! Inputs, checked first in the order of the arguments: `flux_density` of the magnitude
//! functions finite and greater than 0 (`check_positive`); of the conversions finite (any sign:
//! a measured flux can be negative); `magnitude` finite; `wavelength` finite and greater than 0.
//! A result that is not finite gives `Error::NoValue` (`crate::error::value`).
//!
//! Methods (`c = 0.4 ln 10 = T::from(2) / T::from(5) * T::LN_10`, `g = T::from(5) * T::HALF`,
//! `ab = T::from(89) / T::from(10)`, `st = T::from(211) / T::from(10)`, `K = T::JY_PER_FLAMBDA_A2`):
//!
//! ```text
//! ab_magnitude           ab - g log10(f)
//! flux_density_from_ab   exp(c (ab - m))
//! st_magnitude           -(g log10(f) + st)
//! flux_density_from_st   exp(-(c (m + st)))
//! flux_nu_from_lambda    f lambda lambda K        (in this order: ((f lambda) lambda) K)
//! flux_lambda_from_nu    f / lambda / lambda / K
//! ```
//!
//! A float64 and a float32 mirror of these methods met the bounds (the closest: 0.66 of the
//! bound at `flux_density_from_st` in f64). Tolerance: `k = 32` times `eps` times the condition
//! scale.
