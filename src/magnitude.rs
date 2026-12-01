//! Magnitudes: flux ratios and magnitude differences, the magnitude of two sources together,
//! the distance modulus and the absolute magnitude, the magnitude of a pixel from a surface
//! brightness, and the count rate from an instrument zero point.
//!
//! Status: planned. Row `MAGNITUDES` writes this module and its test file `tests/magnitude.rs`,
//! and sets `status: implemented` in `spec/magnitude.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn magnitude_from_flux_ratio<T: Float>(ratio: T) -> Result<T, Error>
//! pub fn flux_ratio_from_magnitude<T: Float>(magnitude_difference: T) -> Result<T, Error>
//! pub fn magnitude_sum<T: Float>(magnitude_1: T, magnitude_2: T) -> Result<T, Error>
//! pub fn distance_modulus<T: Float>(distance_pc: T) -> Result<T, Error>
//! pub fn distance_from_modulus<T: Float>(modulus: T) -> Result<T, Error>
//! pub fn absolute_magnitude<T: Float>(magnitude: T, distance_pc: T) -> Result<T, Error>
//! pub fn magnitude_per_pixel<T: Float>(surface_brightness: T, pixel_area: T) -> Result<T, Error>
//! pub fn count_rate<T: Float>(magnitude: T, zero_point: T) -> Result<T, Error>
//! ```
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
