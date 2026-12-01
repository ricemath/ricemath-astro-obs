//! Magnitudes: flux ratios and magnitude differences, the magnitude of two sources together,
//! the distance modulus and the absolute magnitude, the magnitude of a pixel from a surface
//! brightness, and the count rate from an instrument zero point.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names, variant `-`.
//!
//! Inputs, checked first in the order of the arguments: `ratio`, `distance_pc`, `pixel_area`
//! finite and greater than 0 (`check_positive`); the others finite (`check_finite`). Names:
//! the argument names. A result that is not finite (an overflow of `10^x`) gives
//! `Error::NoValue` (`crate::error::value`). Units: the distance in parsec; the surface
//! brightness in magnitudes per square arcsecond and the pixel area in square arcseconds (any
//! unit of solid angle works when both use it); the count rate is in the unit of the zero point
//! (the magnitude that gives one count per unit time).
//!
//! Methods (`c = 0.4 ln 10 = T::from(2) / T::from(5) * T::LN_10`, `g = 2.5 = T::from(5) * T::HALF`):
//!
//! ```text
//! magnitude_from_flux_ratio  -(g log10(ratio))
//! flux_ratio_from_magnitude  exp(-(c dm))
//! magnitude_sum              lo = min(m1, m2), d = |m1 - m2|; lo - g log10(e) ln_1p(exp(-(c d)))
//! distance_modulus           5 log10(d) - 5
//! distance_from_modulus      10 exp((c / 2) mu)
//! absolute_magnitude         m - (5 log10(d) - 5)
//! magnitude_per_pixel        mu - g log10(area)
//! count_rate                 exp(-(c (m - zp)))
//! ```
//!
//! The textbook `-2.5 log10(10^(-0.4 m1) + 10^(-0.4 m2))` overflows for large negative
//! magnitudes and loses the fainter source; the form above does not. A float64 and a float32
//! mirror of these methods met the bounds with a factor of 25 to spare. Tolerance: `k = 32`
//! times `eps` times the condition scale.

use crate::error::{Error, check_finite, check_positive, value};
use crate::float::Float;

/// The magnitude difference `-2.5 log10(ratio)` for a flux ratio.
///
/// `ratio` must be finite and greater than zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid `ratio`, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
///
/// ```
/// let dm = ricemath_astro_obs::magnitude::magnitude_from_flux_ratio(100.0_f64).unwrap();
/// assert!((dm + 5.0).abs() < 1e-14);
/// ```
pub fn magnitude_from_flux_ratio<T: Float>(ratio: T) -> Result<T, Error> {
    check_positive("ratio", ratio)?;
    value(-(T::from(5) * T::HALF * ratio.log10()))
}

/// The flux ratio `10^(-0.4 magnitude_difference)`.
///
/// `magnitude_difference` must be finite. Underflow may give zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite `magnitude_difference`, or
/// [`Error::NoValue`] if the result overflows.
///
/// # Example
///
/// ```
/// let r = ricemath_astro_obs::magnitude::flux_ratio_from_magnitude(5.0_f64).unwrap();
/// assert!((r - 0.01).abs() < 1e-16);
/// ```
pub fn flux_ratio_from_magnitude<T: Float>(magnitude_difference: T) -> Result<T, Error> {
    check_finite("magnitude_difference", magnitude_difference)?;
    let c = T::TWO / T::from(5) * T::LN_10;
    value((-(c * magnitude_difference)).exp())
}

/// The combined magnitude `min(m1, m2) - 2.5 log10(1 + 10^(-0.4 |m1 - m2|))`.
///
/// Both magnitudes must be finite. The method in the module doc avoids a flux-sum overflow.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite `magnitude_1` or `magnitude_2`,
/// checked in that order, or [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// let m = ricemath_astro_obs::magnitude::magnitude_sum(0.0_f64, 0.0).unwrap();
/// assert!((m + 2.5 * 2.0_f64.log10()).abs() < 1e-15);
/// ```
pub fn magnitude_sum<T: Float>(magnitude_1: T, magnitude_2: T) -> Result<T, Error> {
    check_finite("magnitude_1", magnitude_1)?;
    check_finite("magnitude_2", magnitude_2)?;
    let lo = magnitude_1.min(magnitude_2);
    let d = (magnitude_1 - magnitude_2).abs();
    let c = T::TWO / T::from(5) * T::LN_10;
    let g = T::from(5) * T::HALF;
    value(lo - g * T::LOG10_E * (-(c * d)).exp().ln_1p())
}

/// The distance modulus `5 log10(distance_pc) - 5` for a distance in parsecs.
///
/// `distance_pc` must be finite and greater than zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid `distance_pc`, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// let mu = ricemath_astro_obs::magnitude::distance_modulus(100.0_f64).unwrap();
/// assert!((mu - 5.0).abs() < 1e-14);
/// ```
pub fn distance_modulus<T: Float>(distance_pc: T) -> Result<T, Error> {
    check_positive("distance_pc", distance_pc)?;
    value(T::from(5) * distance_pc.log10() - T::from(5))
}

/// The distance in parsecs `10 exp((0.2 ln 10) modulus)`.
///
/// `modulus` must be finite. Underflow may give zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite `modulus`, or
/// [`Error::NoValue`] if the result overflows.
///
/// # Example
///
/// ```
/// let d = ricemath_astro_obs::magnitude::distance_from_modulus(0.0_f64).unwrap();
/// assert_eq!(d.to_bits(), 10.0_f64.to_bits());
/// ```
pub fn distance_from_modulus<T: Float>(modulus: T) -> Result<T, Error> {
    check_finite("modulus", modulus)?;
    let c = T::TWO / T::from(5) * T::LN_10;
    value(T::from(10) * (c * T::HALF * modulus).exp())
}

/// The absolute magnitude `magnitude - (5 log10(distance_pc) - 5)`.
///
/// `magnitude` must be finite; `distance_pc` must be finite and greater than zero.
/// The distance is in parsecs.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid argument, checked in signature
/// order, or [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// let m = ricemath_astro_obs::magnitude::absolute_magnitude(12.0_f64, 10.0).unwrap();
/// assert!((m - 12.0).abs() < 1e-14);
/// ```
pub fn absolute_magnitude<T: Float>(magnitude: T, distance_pc: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_positive("distance_pc", distance_pc)?;
    value(magnitude - (T::from(5) * distance_pc.log10() - T::from(5)))
}

/// The pixel magnitude `surface_brightness - 2.5 log10(pixel_area)`.
///
/// `surface_brightness` must be finite; `pixel_area` must be finite and greater
/// than zero. Use the same solid-angle unit for the brightness and area.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid argument, checked in signature
/// order, or [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// let m = ricemath_astro_obs::magnitude::magnitude_per_pixel(20.0_f64, 1.0).unwrap();
/// assert_eq!(m.to_bits(), 20.0_f64.to_bits());
/// ```
pub fn magnitude_per_pixel<T: Float>(surface_brightness: T, pixel_area: T) -> Result<T, Error> {
    check_finite("surface_brightness", surface_brightness)?;
    check_positive("pixel_area", pixel_area)?;
    value(surface_brightness - T::from(5) * T::HALF * pixel_area.log10())
}

/// The count rate `10^(-0.4 (magnitude - zero_point))`.
///
/// Both arguments must be finite. `zero_point` is the magnitude giving one count
/// per time unit. Underflow may give zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite argument, checked in signature
/// order, or [`Error::NoValue`] if the result overflows.
///
/// # Example
///
/// ```
/// let r = ricemath_astro_obs::magnitude::count_rate(20.0_f64, 20.0).unwrap();
/// assert_eq!(r.to_bits(), 1.0_f64.to_bits());
/// ```
pub fn count_rate<T: Float>(magnitude: T, zero_point: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_finite("zero_point", zero_point)?;
    let c = T::TWO / T::from(5) * T::LN_10;
    value((-(c * (magnitude - zero_point))).exp())
}
