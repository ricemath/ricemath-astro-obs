//! The AB and ST magnitude systems, and the conversion between the flux density per unit
//! frequency `f_nu` and per unit wavelength `f_lambda`.
//!
//! Row: `FLUX-DENSITY`. Spec: `spec/fluxdensity.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same names,
//! variant `-`.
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
//! flux_density_from_st   exp(-(((m + st) ln 10) * 2) / 5)
//! flux_nu_from_lambda    f lambda lambda K        (in this order: ((f lambda) lambda) K)
//! flux_lambda_from_nu    f / lambda / lambda / K
//! ```
//!
//! A float64 and a float32 mirror of `c (m + st)` met the bounds (the closest: 0.66 of the
//! bound at `flux_density_from_st` in f64). The function scales the one sum `(m + st)` by
//! `ln 10` and then by `2/5`, which keeps that cancellation and the inverse inside 32 eps.
//! Tolerance: `k = 32` times `eps` times the condition scale.

use crate::error::{Error, check_finite, check_positive, value};
use crate::float::Float;

/// The AB magnitude of the flux density `flux_density` in jansky.
///
/// `m_AB = 8.90 - 2.5 log10(f_nu)`, with `8.90 = 89/10` and `2.5 = 5/2`. `flux_density` is
/// finite and greater than 0. Method in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"flux_density"` when `flux_density` is not finite or not greater
/// than 0; [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// // 1 Jy has AB magnitude 8.90 exactly: log10(1) = 0.
/// let m = ricemath_astro_obs::fluxdensity::ab_magnitude(1.0_f64).unwrap();
/// assert_eq!(m.to_bits(), (89.0_f64 / 10.0).to_bits());
/// ```
pub fn ab_magnitude<T: Float>(flux_density: T) -> Result<T, Error> {
    check_positive("flux_density", flux_density)?;
    let ab = T::from(89) / T::from(10);
    let g = T::from(5) * T::HALF;
    value(ab - g * flux_density.log10())
}

/// The flux density in jansky of the AB magnitude `magnitude`.
///
/// `f_nu = exp(c (8.90 - m))` with `c = 0.4 ln 10`, as one product. `magnitude` is finite.
/// Method in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"magnitude"` when `magnitude` is not finite; [`Error::NoValue`]
/// when the result is not finite (a very bright magnitude overflows the type).
///
/// # Example
///
/// ```
/// // AB magnitude 8.90 is 1 Jy exactly.
/// let f = ricemath_astro_obs::fluxdensity::flux_density_from_ab(89.0_f64 / 10.0).unwrap();
/// assert_eq!(f.to_bits(), 1.0_f64.to_bits());
/// ```
pub fn flux_density_from_ab<T: Float>(magnitude: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    let c = T::from(2) / T::from(5) * T::LN_10;
    let ab = T::from(89) / T::from(10);
    value((c * (ab - magnitude)).exp())
}

/// The ST magnitude of the flux density `flux_density` in erg s^-1 cm^-2 A^-1.
///
/// `m_ST = -(2.5 log10(f_lambda) + 21.10)`, with `21.10 = 211/10` and `2.5 = 5/2`.
/// `flux_density` is finite and greater than 0. Method in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"flux_density"` when `flux_density` is not finite or not greater
/// than 0; [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// // 1 erg s^-1 cm^-2 A^-1 has ST magnitude -21.10 exactly: log10(1) = 0.
/// let m = ricemath_astro_obs::fluxdensity::st_magnitude(1.0_f64).unwrap();
/// assert_eq!(m.to_bits(), (-(211.0_f64 / 10.0)).to_bits());
/// ```
pub fn st_magnitude<T: Float>(flux_density: T) -> Result<T, Error> {
    check_positive("flux_density", flux_density)?;
    let g = T::from(5) * T::HALF;
    let st = T::from(211) / T::from(10);
    value(-(g * flux_density.log10() + st))
}

/// The flux density in erg s^-1 cm^-2 A^-1 of the ST magnitude `magnitude`.
///
/// `f_lambda = exp(-(((m + 21.10) ln 10) * 2) / 5)`. The sum `m + 21.10` is one sum, so a
/// magnitude of -21.10 cancels before the scaling. `magnitude` is finite. Method in the
/// module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"magnitude"` when `magnitude` is not finite; [`Error::NoValue`]
/// when the result is not finite (a very bright magnitude overflows the type).
///
/// # Example
///
/// ```
/// // ST magnitude -21.10 is 1 erg s^-1 cm^-2 A^-1 exactly.
/// let f = ricemath_astro_obs::fluxdensity::flux_density_from_st(-(211.0_f64 / 10.0)).unwrap();
/// assert_eq!(f.to_bits(), 1.0_f64.to_bits());
/// ```
pub fn flux_density_from_st<T: Float>(magnitude: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    let st = T::from(211) / T::from(10);
    // One sum, then ((sum * ln 10) * 2) / 5. A pre-rounded `0.4 ln 10` times that sum
    // misses the inverse bound at 1e-17 erg s^-1 cm^-2 A^-1.
    let sum = magnitude + st;
    value((-(sum * T::LN_10 * T::from(2) / T::from(5))).exp())
}

/// The flux density per unit frequency, in jansky, of `flux_density` per unit wavelength.
///
/// `flux_density` is `f_lambda` in erg s^-1 cm^-2 A^-1 and `wavelength` is in angstrom.
/// `f_nu = ((f_lambda * wavelength) * wavelength) * K` with `K = T::JY_PER_FLAMBDA_A2`.
/// `flux_density` is finite (a measured flux may be negative); `wavelength` is finite and
/// greater than 0. Method in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"flux_density"` or `"wavelength"` when an input is outside its
/// range (the first failing argument); [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// // At 1 angstrom, 1 erg s^-1 cm^-2 A^-1 is exactly K jansky.
/// let k = <f64 as ricemath_astro_obs::Float>::JY_PER_FLAMBDA_A2;
/// let jy = ricemath_astro_obs::fluxdensity::flux_nu_from_lambda(1.0_f64, 1.0).unwrap();
/// assert_eq!(jy.to_bits(), k.to_bits());
/// ```
pub fn flux_nu_from_lambda<T: Float>(flux_density: T, wavelength: T) -> Result<T, Error> {
    check_finite("flux_density", flux_density)?;
    check_positive("wavelength", wavelength)?;
    value(flux_density * wavelength * wavelength * T::JY_PER_FLAMBDA_A2)
}

/// The flux density per unit wavelength, in erg s^-1 cm^-2 A^-1, of `flux_density` per unit
/// frequency.
///
/// `flux_density` is `f_nu` in jansky and `wavelength` is in angstrom.
/// `f_lambda = ((f_nu / wavelength) / wavelength) / K` with `K = T::JY_PER_FLAMBDA_A2`.
/// `flux_density` is finite (a measured flux may be negative); `wavelength` is finite and
/// greater than 0. Method in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"flux_density"` or `"wavelength"` when an input is outside its
/// range (the first failing argument); [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// // K jansky at 1 angstrom is exactly 1 erg s^-1 cm^-2 A^-1.
/// let k = <f64 as ricemath_astro_obs::Float>::JY_PER_FLAMBDA_A2;
/// let f = ricemath_astro_obs::fluxdensity::flux_lambda_from_nu(k, 1.0).unwrap();
/// assert_eq!(f.to_bits(), 1.0_f64.to_bits());
/// ```
pub fn flux_lambda_from_nu<T: Float>(flux_density: T, wavelength: T) -> Result<T, Error> {
    check_finite("flux_density", flux_density)?;
    check_positive("wavelength", wavelength)?;
    value(flux_density / wavelength / wavelength / T::JY_PER_FLAMBDA_A2)
}
