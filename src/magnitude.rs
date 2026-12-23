//! Magnitudes: flux ratios and magnitude differences, the magnitude of two sources together,
//! the distance modulus and the absolute magnitude, the magnitude of a pixel from a surface
//! brightness, and the count rate from an instrument zero point. Also includes the total
//! magnitude of N sources, the surface brightness and apparent magnitude inverses, and the
//! first-order magnitude error from a signal-to-noise ratio.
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
//! magnitude_total            lo = min(m_i); s = sum exp(-(c (m_i - lo))), skipping one lo;
//!                            lo - g log10(e) ln_1p(s)
//! surface_brightness         m + g log10(area)
//! apparent_magnitude         M + (5 log10(d) - 5)
//! magnitude_error_from_snr    g log10(e) / snr
//! ```
//!
//! Extension fixtures: `tests/data/magsum{,_f32}.tsv`; present arguments form the magnitude slice.
//!
//! The textbook `-2.5 log10(10^(-0.4 m1) + 10^(-0.4 m2))` overflows for large negative
//! magnitudes and loses the fainter source; the form above does not. A float64 and a float32
//! mirror of these methods met the bounds with a factor of 25 to spare. Tolerance: `k = 32`
//! times `eps` times the condition scale.

use crate::error::{Error, check_finite, check_positive, invalid, value};
use crate::float::Float;

/// Tells you the difference in magnitude between two sources, when you know how many times one
/// is brighter than the other. The result is `-2.5 log10(ratio)` in magnitudes.
///
/// `ratio` must be finite and greater than zero.
///
/// # Usage
///
/// Use to turn a flux ratio `F1 / F2` (no unit, finite, `> 0`) into `m1 - m2`; for the
/// reverse, use [`flux_ratio_from_magnitude`]. Common mistakes: expecting a positive result
/// when `F1` is the brighter source, or passing a magnitude instead of a ratio.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid `ratio`, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # How it fits
///
/// The reverse step is [`flux_ratio_from_magnitude`]. To add two sources, use
/// [`magnitude_sum`]. Background: [Magnitude
/// (astronomy)](https://en.wikipedia.org/wiki/Magnitude_(astronomy)).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::magnitude_from_flux_ratio;
/// let dm = magnitude_from_flux_ratio(100.0_f64).unwrap();
/// assert!((dm + 5.0).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`flux_ratio_from_magnitude`]: the inverse.
/// - [`magnitude_sum`]: combines two magnitudes, not a ratio.
pub fn magnitude_from_flux_ratio<T: Float>(ratio: T) -> Result<T, Error> {
    check_positive("ratio", ratio)?;
    value(-(T::from(5) * T::HALF * ratio.log10()))
}

/// Tells you how many times brighter one source is than another, when you know the difference
/// in their magnitudes. It is the reverse of [`magnitude_from_flux_ratio`].
///
/// `magnitude_difference` must be finite. Underflow may give zero.
///
/// # Usage
///
/// Use to turn a difference `m1 - m2` (finite, in magnitudes) into the ratio `F1 / F2`.
/// Common mistake: a wrong sign of the difference gives the reciprocal ratio.
/// For a rate from a zero point, use [`count_rate`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite `magnitude_difference`, or
/// [`Error::NoValue`] if the result overflows.
///
/// # How it fits
///
/// Use [`magnitude_from_flux_ratio`] to go the other way. Use the ratio with [`count_rate`]
/// when you compare counts. Background: [Magnitude
/// (astronomy)](https://en.wikipedia.org/wiki/Magnitude_(astronomy)).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::flux_ratio_from_magnitude;
/// let ratio = flux_ratio_from_magnitude(2.5_f64).unwrap();
/// assert!((ratio - 0.1).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`magnitude_from_flux_ratio`]: the inverse.
/// - [`count_rate`]: the ratio relative to an instrument zero point.
pub fn flux_ratio_from_magnitude<T: Float>(magnitude_difference: T) -> Result<T, Error> {
    check_finite("magnitude_difference", magnitude_difference)?;
    let c = T::TWO / T::from(5) * T::LN_10;
    value((-(c * magnitude_difference)).exp())
}

/// Tells you the magnitude of two sources that you cannot see apart, for example a close pair
/// of stars. The two magnitudes must be in the same system.
///
/// Both magnitudes must be finite. The method in the module doc avoids a flux-sum overflow.
///
/// # Usage
///
/// Use for the total magnitude of two unresolved sources; both inputs are finite
/// magnitudes in the same system. Common mistake: adding the magnitudes themselves.
/// For the ratio of the two fluxes, use [`flux_ratio_from_magnitude`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite `magnitude_1` or `magnitude_2`,
/// checked in that order, or [`Error::NoValue`] if the result is not finite.
///
/// # How it fits
///
/// To compare two sources, use [`magnitude_from_flux_ratio`]. To go from a magnitude to a flux
/// ratio, use [`flux_ratio_from_magnitude`]. Both magnitudes must be in the same system.
/// Background: [Magnitude (astronomy)](https://en.wikipedia.org/wiki/Magnitude_(astronomy)).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::magnitude_sum;
/// let total = magnitude_sum(10.0_f64, 10.0).unwrap();
/// assert!((total - (10.0 - 2.5 * 2.0_f64.log10())).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`flux_ratio_from_magnitude`]: compares two sources instead of adding them.
/// - [`magnitude_from_flux_ratio`]: a difference from a flux ratio.
pub fn magnitude_sum<T: Float>(magnitude_1: T, magnitude_2: T) -> Result<T, Error> {
    check_finite("magnitude_1", magnitude_1)?;
    check_finite("magnitude_2", magnitude_2)?;
    let lo = magnitude_1.min(magnitude_2);
    let d = (magnitude_1 - magnitude_2).abs();
    let c = T::TWO / T::from(5) * T::LN_10;
    let g = T::from(5) * T::HALF;
    value(lo - g * T::LOG10_E * (-(c * d)).exp().ln_1p())
}

/// Tells you the difference between the apparent and the true brightness of a star, when you
/// know its distance. It ignores dust. The result is `5 log10(distance_pc) - 5` in magnitudes.
///
/// `distance_pc` must be finite and greater than zero.
///
/// # Usage
///
/// Use for `m - M` from a distance in parsecs (finite, `> 0`; not light years or
/// kiloparsecs). No extinction term is included. If you have an apparent magnitude and
/// want `M`, use [`absolute_magnitude`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid `distance_pc`, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # How it fits
///
/// The reverse step is [`distance_from_modulus`]. Use it with [`absolute_magnitude`]. To
/// correct for dust or air, use
/// [`extra_atmospheric_magnitude`](crate::extra_atmospheric_magnitude). Background: [Distance
/// modulus](https://en.wikipedia.org/wiki/Distance_modulus).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::distance_modulus;
/// let mu = distance_modulus(100.0_f64).unwrap();
/// assert!((mu - 5.0).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`distance_from_modulus`]: the inverse.
/// - [`absolute_magnitude`]: applies the modulus to a magnitude.
pub fn distance_modulus<T: Float>(distance_pc: T) -> Result<T, Error> {
    check_positive("distance_pc", distance_pc)?;
    value(T::from(5) * distance_pc.log10() - T::from(5))
}

/// Tells you how far away a star is, when you know its distance modulus. It is the reverse of
/// [`distance_modulus`]. The result is in parsec.
///
/// `modulus` must be finite. Underflow may give zero.
///
/// # Usage
///
/// Use for the distance in parsecs from a modulus `m - M` (finite, in magnitudes).
/// Common mistakes: passing an apparent magnitude as the modulus, or leaving
/// extinction in the modulus, which this function does not remove.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite `modulus`, or
/// [`Error::NoValue`] if the result overflows.
///
/// # How it fits
///
/// Use [`distance_modulus`] to go the other way. Find the modulus as the apparent magnitude
/// minus the absolute magnitude. Compare with [`absolute_magnitude`]. Background: [Distance
/// modulus](https://en.wikipedia.org/wiki/Distance_modulus).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::distance_from_modulus;
/// let distance_pc = distance_from_modulus(5.0_f64).unwrap();
/// assert!((distance_pc - 100.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`distance_modulus`]: the inverse.
/// - [`absolute_magnitude`]: takes the distance, not the modulus.
pub fn distance_from_modulus<T: Float>(modulus: T) -> Result<T, Error> {
    check_finite("modulus", modulus)?;
    let c = T::TWO / T::from(5) * T::LN_10;
    value(T::from(10) * (c * T::HALF * modulus).exp())
}

/// Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one
/// fair distance. The result is `magnitude - (5 log10(distance_pc) - 5)`.
///
/// `magnitude` must be finite; `distance_pc` must be finite and greater than zero.
/// The distance is in parsecs.
///
/// # Usage
///
/// Use for the magnitude a source would have at 10 pc, from its apparent `magnitude`
/// (finite) and `distance_pc` (parsecs, `> 0`). No extinction term is included.
/// Common mistake: a distance in light years or kiloparsecs.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid argument, checked in signature
/// order, or [`Error::NoValue`] if the result is not finite.
///
/// # How it fits
///
/// Correct a ground measurement first with
/// [`extra_atmospheric_magnitude`](crate::extra_atmospheric_magnitude). The step uses
/// [`distance_modulus`]. To go the other way, from an absolute magnitude to what you see, use
/// `apparent_magnitude` in the module `ricemath_astro_obs::magnitude`. Background: [Absolute
/// magnitude](https://en.wikipedia.org/wiki/Absolute_magnitude).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::absolute_magnitude;
/// let m_abs = absolute_magnitude(12.0_f64, 100.0).unwrap();
/// assert!((m_abs - 7.0).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`distance_modulus`]: the term subtracted here.
/// - [`distance_from_modulus`]: the distance from `m - M`.
pub fn absolute_magnitude<T: Float>(magnitude: T, distance_pc: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_positive("distance_pc", distance_pc)?;
    value(magnitude - (T::from(5) * distance_pc.log10() - T::from(5)))
}

/// Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky
/// or of a nebula for each square arcsecond. The result is `surface_brightness - 2.5
/// log10(pixel_area)`.
///
/// `surface_brightness` must be finite; `pixel_area` must be finite and greater
/// than zero. Use the same solid-angle unit for the brightness and area.
///
/// # Usage
///
/// Use for the magnitude in one pixel from a surface brightness (for example mag per
/// square arcsecond) and the pixel area (square arcseconds, `> 0`). Common mistake:
/// passing the pixel side instead of its area. For a rate, then use [`count_rate`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid argument, checked in signature
/// order, or [`Error::NoValue`] if the result is not finite.
///
/// # How it fits
///
/// Use the result as the magnitude of the sky in one pixel. Pass it to [`count_rate`] to find
/// the sky count in one pixel. For the pixel area, take the pixel angle from
/// [`angular_size`](crate::angular_size) and square it in arcseconds. Background: [Surface
/// brightness](https://en.wikipedia.org/wiki/Surface_brightness).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::magnitude_per_pixel;
/// let m = magnitude_per_pixel(21.0_f64, 4.0).unwrap();
/// assert!((m - (21.0 - 2.5 * 4.0_f64.log10())).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`count_rate`]: turns the pixel magnitude into a rate.
/// - [`magnitude_sum`]: adds two sources, not a uniform area.
pub fn magnitude_per_pixel<T: Float>(surface_brightness: T, pixel_area: T) -> Result<T, Error> {
    check_finite("surface_brightness", surface_brightness)?;
    check_positive("pixel_area", pixel_area)?;
    value(surface_brightness - T::from(5) * T::HALF * pixel_area.log10())
}

/// Tells you how many counts each time unit your camera records from a source, when you know
/// its magnitude and the zero point of your camera. The result is `10^(-0.4 (magnitude -
/// zero_point))`.
///
/// Both arguments must be finite. `zero_point` is the magnitude giving one count
/// per time unit. Underflow may give zero.
///
/// # Usage
///
/// Use for the count rate of a source from its `magnitude` and the instrument
/// `zero_point` (both finite). The time unit is that of the zero point.
/// Common mistake: swapping the two arguments, which gives the reciprocal.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite argument, checked in signature
/// order, or [`Error::NoValue`] if the result overflows.
///
/// # How it fits
///
/// Pass the count rate as `source_rate` to [`signal_to_noise`](crate::signal_to_noise) or
/// [`exposure_time`](crate::exposure_time). Get a sky magnitude for one pixel from
/// [`magnitude_per_pixel`]. Background: [Zero point
/// (photometry)](https://en.wikipedia.org/wiki/Zero_point_(photometry)).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::count_rate;
/// let rate = count_rate(20.0_f64, 25.0).unwrap();
/// assert!((rate - 100.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`flux_ratio_from_magnitude`]: the same power law without a zero point.
/// - [`signal_to_noise`](crate::signal_to_noise): uses rates in a CCD equation.
pub fn count_rate<T: Float>(magnitude: T, zero_point: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_finite("zero_point", zero_point)?;
    let c = T::TWO / T::from(5) * T::LN_10;
    value((-(c * (magnitude - zero_point))).exp())
}

/// The total magnitude of a nonempty slice of sources in the same magnitude system.
/// # Usage
/// Use finite magnitudes of unresolved sources. Relative fluxes and `ln_1p` avoid overflow.
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
/// Returns [`Error::InvalidInput`] named `magnitudes` for an empty slice or any
/// nonfinite element, or [`Error::NoValue`] if the result is not finite.
/// # Examples
/// ```
/// use ricemath_astro_obs::magnitude::magnitude_total;
/// assert!(magnitude_total(&[12.0_f64; 4]).unwrap() < 12.0);
/// ```
/// # See also
/// - [`magnitude_sum`]: the two-source case, with the same rounding.
pub fn magnitude_total<T: Float>(magnitudes: &[T]) -> Result<T, Error> {
    let Some(&first) = magnitudes.first() else {
        return Err(invalid("magnitudes", "must not be empty"));
    };
    let mut lo = first;
    for &m in magnitudes {
        check_finite("magnitudes", m)?;
        lo = lo.min(m);
    }
    let c = T::TWO / T::from(5) * T::LN_10;
    let g = T::from(5) * T::HALF;
    let mut skipped = false;
    let mut sum = T::ZERO;
    for &m in magnitudes {
        if !skipped && m == lo {
            skipped = true;
        } else {
            sum = sum + (-(c * (m - lo))).exp();
        }
    }
    value(lo - g * T::LOG10_E * sum.ln_1p())
}

/// The surface brightness `magnitude + 2.5 log10(pixel_area)`.
/// # Usage
/// Use pixel magnitude and area in square arcseconds to get magnitudes per square arcsecond.
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite `magnitude` or a nonpositive or
/// nonfinite `pixel_area`, checked in that order, or [`Error::NoValue`] for overflow.
/// # Examples
/// ```
/// use ricemath_astro_obs::magnitude::surface_brightness;
/// assert!(surface_brightness(20.0_f64, 4.0).unwrap() > 20.0);
/// ```
/// # See also
/// - [`magnitude_per_pixel`]: the inverse.
pub fn surface_brightness<T: Float>(magnitude: T, pixel_area: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_positive("pixel_area", pixel_area)?;
    value(magnitude + T::from(5) * T::HALF * pixel_area.log10())
}

/// The apparent magnitude `absolute + (5 log10(distance_pc) - 5)`.
/// # Usage
/// Use an absolute magnitude and a distance in parsecs. No extinction is included.
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite `absolute` or a nonpositive or
/// nonfinite `distance_pc`, checked in that order, or [`Error::NoValue`] for overflow.
/// # Examples
/// ```
/// use ricemath_astro_obs::magnitude::apparent_magnitude;
/// assert!(apparent_magnitude(5.0_f64, 100.0).unwrap() > 5.0);
/// ```
/// # See also
/// - [`absolute_magnitude`]: the inverse at the same distance.
pub fn apparent_magnitude<T: Float>(absolute: T, distance_pc: T) -> Result<T, Error> {
    check_finite("absolute", absolute)?;
    value(absolute + distance_modulus(distance_pc)?)
}

/// The first-order magnitude error `2.5 log10(e) / snr`.
/// # Usage
/// Use a finite positive SNR. This high-SNR approximation omits asymmetric low-SNR errors.
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite or nonpositive `snr`, or
/// [`Error::NoValue`] if the result overflows.
/// # Examples
/// ```
/// use ricemath_astro_obs::magnitude::magnitude_error_from_snr;
/// assert!(magnitude_error_from_snr(100.0_f64).unwrap() < 0.02);
/// ```
/// # See also
/// - [`magnitude_from_flux_ratio`]: the exact logarithmic flux relation.
pub fn magnitude_error_from_snr<T: Float>(snr: T) -> Result<T, Error> {
    check_positive("snr", snr)?;
    value(T::from(5) * T::HALF * T::LOG10_E / snr)
}
