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

/// Returns the difference in magnitude between two sources, when you know how many times one is
/// brighter than the other.
///
/// A magnitude is a brightness number; a lower value means a brighter source.
///
/// The magnitude difference `-2.5 log10(ratio)` for a flux ratio.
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
/// # Examples
///
/// ```
/// use ricemath_astro_obs::magnitude_from_flux_ratio;
/// let dm = magnitude_from_flux_ratio(100.0_f64).unwrap();
/// assert!((dm + 5.0).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// The reverse step is [`flux_ratio_from_magnitude`].
/// To add two sources, use [`magnitude_sum`]. Read about
/// [magnitude scale](https://en.wikipedia.org/wiki/Apparent_magnitude).
///
/// # See also
///
/// - [`flux_ratio_from_magnitude`]: the inverse.
/// - [`magnitude_sum`]: combines two magnitudes, not a ratio.
/// # References
/// - Method: `docs/methods/magnitude.md#magnitude_from_flux_ratio` (kind: definition).
/// - No source text was read for this function.
pub fn magnitude_from_flux_ratio<T: Float>(ratio: T) -> Result<T, Error> {
    check_positive("ratio", ratio)?;
    value(-(T::from(5) * T::HALF * ratio.log10()))
}

/// Returns how many times brighter one source is than another, when you know the difference in
/// their magnitudes.
///
/// A magnitude is a brightness number; a lower value means a brighter source.
///
/// The flux ratio `10^(-0.4 magnitude_difference)`.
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
/// # Examples
///
/// ```
/// use ricemath_astro_obs::flux_ratio_from_magnitude;
/// let ratio = flux_ratio_from_magnitude(2.5_f64).unwrap();
/// assert!((ratio - 0.1).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use [`magnitude_from_flux_ratio`] to go the other
/// way. Use the ratio with [`count_rate`] when you compare counts.
/// Read about [magnitude](https://en.wikipedia.org/wiki/Apparent_magnitude).
///
/// # See also
///
/// - [`magnitude_from_flux_ratio`]: the inverse.
/// - [`count_rate`]: the ratio relative to an instrument zero point.
/// # References
/// - Method: `docs/methods/magnitude.md#flux_ratio_from_magnitude` (kind: definition).
/// - No source text was read for this function.
pub fn flux_ratio_from_magnitude<T: Float>(magnitude_difference: T) -> Result<T, Error> {
    check_finite("magnitude_difference", magnitude_difference)?;
    let c = T::TWO / T::from(5) * T::LN_10;
    value((-(c * magnitude_difference)).exp())
}

/// Returns the magnitude of two sources that you cannot see apart, for example a close pair of
/// stars.
///
/// A magnitude is a brightness number; a lower value means a brighter source.
///
/// The combined magnitude `min(m1, m2) - 2.5 log10(1 + 10^(-0.4 |m1 - m2|))`.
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
/// # Examples
///
/// ```
/// use ricemath_astro_obs::magnitude_sum;
/// let total = magnitude_sum(10.0_f64, 10.0).unwrap();
/// assert!((total - (10.0 - 2.5 * 2.0_f64.log10())).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// To compare two sources, use
/// [`magnitude_from_flux_ratio`]. To go from a
/// magnitude to a flux ratio, use
/// [`flux_ratio_from_magnitude`]. Read about
/// [magnitude](https://en.wikipedia.org/wiki/Apparent_magnitude).
///
/// # See also
///
/// - [`flux_ratio_from_magnitude`]: compares two sources instead of adding them.
/// - [`magnitude_from_flux_ratio`]: a difference from a flux ratio.
/// # References
/// - Method: `docs/methods/magnitude.md#magnitude_sum` (kind: derived).
/// - No source text was read for this function.
pub fn magnitude_sum<T: Float>(magnitude_1: T, magnitude_2: T) -> Result<T, Error> {
    check_finite("magnitude_1", magnitude_1)?;
    check_finite("magnitude_2", magnitude_2)?;
    let lo = magnitude_1.min(magnitude_2);
    let d = (magnitude_1 - magnitude_2).abs();
    let c = T::TWO / T::from(5) * T::LN_10;
    let g = T::from(5) * T::HALF;
    value(lo - g * T::LOG10_E * (-(c * d)).exp().ln_1p())
}

/// Returns the apparent magnitude minus the absolute magnitude when you know the distance.
///
/// The apparent magnitude is the observed brightness number. The absolute magnitude is the
/// brightness number at 10 parsecs.
///
/// The distance modulus `5 log10(distance_pc) - 5` for a distance in parsecs.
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
/// # Examples
///
/// ```
/// use ricemath_astro_obs::distance_modulus;
/// let mu = distance_modulus(100.0_f64).unwrap();
/// assert!((mu - 5.0).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// The reverse step is [`distance_from_modulus`]. Use it
/// with [`absolute_magnitude`]. Read about [distance
/// modulus](https://en.wikipedia.org/wiki/Distance_modulus).
///
/// # See also
///
/// - [`distance_from_modulus`]: the inverse.
/// - [`absolute_magnitude`]: applies the modulus to a magnitude.
/// # References
/// - Method: `docs/methods/magnitude.md#distance_modulus` (kind: derived).
/// - No source text was read for this function.
pub fn distance_modulus<T: Float>(distance_pc: T) -> Result<T, Error> {
    check_positive("distance_pc", distance_pc)?;
    value(T::from(5) * distance_pc.log10() - T::from(5))
}

/// Returns how far away a star is, when you know its distance modulus.
///
/// The distance modulus is the apparent magnitude minus the absolute magnitude.
///
/// The distance in parsecs `10 exp((0.2 ln 10) modulus)`.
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
/// # Examples
///
/// ```
/// use ricemath_astro_obs::distance_from_modulus;
/// let distance_pc = distance_from_modulus(5.0_f64).unwrap();
/// assert!((distance_pc - 100.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Use [`distance_modulus`] to go the other way. Find the
/// modulus as the apparent magnitude minus the absolute magnitude. Read about [distance
/// modulus](https://en.wikipedia.org/wiki/Distance_modulus).
///
/// # See also
///
/// - [`distance_modulus`]: the inverse.
/// - [`absolute_magnitude`]: takes the distance, not the modulus.
/// # References
/// - Method: `docs/methods/magnitude.md#distance_from_modulus` (kind: derived).
/// - No source text was read for this function.
pub fn distance_from_modulus<T: Float>(modulus: T) -> Result<T, Error> {
    check_finite("modulus", modulus)?;
    let c = T::TWO / T::from(5) * T::LN_10;
    value(T::from(10) * (c * T::HALF * modulus).exp())
}

/// Returns how bright a star would look from 10 parsec away.
///
/// A parsec is a unit of distance. A magnitude is a brightness number; lower values mean brighter
/// light.
///
/// The absolute magnitude `magnitude - (5 log10(distance_pc) - 5)`.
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
/// # Examples
///
/// ```
/// use ricemath_astro_obs::absolute_magnitude;
/// let m_abs = absolute_magnitude(12.0_f64, 100.0).unwrap();
/// assert!((m_abs - 7.0).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Correct a ground measurement first with
/// [`extra_atmospheric_magnitude`](crate::extinction::extra_atmospheric_magnitude). Use
/// [`distance_modulus`] for the distance term or
/// [`apparent_magnitude`] to go the other way. Read about
/// [absolute magnitude](https://en.wikipedia.org/wiki/Absolute_magnitude).
///
/// # See also
///
/// - [`distance_modulus`]: the term subtracted here.
/// - [`distance_from_modulus`]: the distance from `m - M`.
/// # References
/// - Method: `docs/methods/magnitude.md#absolute_magnitude` (kind: derived).
/// - No source text was read for this function.
pub fn absolute_magnitude<T: Float>(magnitude: T, distance_pc: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_positive("distance_pc", distance_pc)?;
    value(magnitude - (T::from(5) * distance_pc.log10() - T::from(5)))
}

/// Returns the magnitude in one pixel of a picture, when you know the brightness of the sky or of a
/// nebula for each square arcsecond.
///
/// A magnitude is a brightness number; a lower value means a brighter source.
///
/// The pixel magnitude `surface_brightness - 2.5 log10(pixel_area)`.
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
/// # Examples
///
/// ```
/// use ricemath_astro_obs::magnitude_per_pixel;
/// let m = magnitude_per_pixel(21.0_f64, 4.0).unwrap();
/// assert!((m - (21.0 - 2.5 * 4.0_f64.log10())).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use the result as the magnitude of the sky in one pixel. Pass it to
/// [`count_rate`] to find the sky count in one pixel. Read about
/// [Surface brightness](https://en.wikipedia.org/wiki/Surface_brightness).
///
/// # See also
///
/// - [`count_rate`]: turns the pixel magnitude into a rate.
/// - [`magnitude_sum`]: adds two sources, not a uniform area.
/// # References
/// - Method: `docs/methods/magnitude.md#magnitude_per_pixel` (kind: derived).
/// - No source text was read for this function.
pub fn magnitude_per_pixel<T: Float>(surface_brightness: T, pixel_area: T) -> Result<T, Error> {
    check_finite("surface_brightness", surface_brightness)?;
    check_positive("pixel_area", pixel_area)?;
    value(surface_brightness - T::from(5) * T::HALF * pixel_area.log10())
}

/// Returns how many counts per time unit your camera records from a source, when you know its
/// magnitude and the zero point of your camera.
///
/// A magnitude is a brightness number; lower values mean brighter light. The zero point is the
/// magnitude that gives one count per time unit.
///
/// The count rate `10^(-0.4 (magnitude - zero_point))`.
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
/// # Examples
///
/// ```
/// use ricemath_astro_obs::count_rate;
/// let rate = count_rate(20.0_f64, 25.0).unwrap();
/// assert!((rate - 100.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Pass the count rate as `source_rate` to [`signal_to_noise`](crate::snr::signal_to_noise) or
/// [`exposure_time`](crate::snr::exposure_time). Get a sky magnitude for one pixel from
/// [`magnitude_per_pixel`]. Read about [zero
/// point](https://en.wikipedia.org/wiki/Zero_point_(photometry)).
///
/// # See also
///
/// - [`flux_ratio_from_magnitude`]: the same power law without a zero point.
/// - [`signal_to_noise`](crate::signal_to_noise): uses rates in a CCD equation.
/// # References
/// - Method: `docs/methods/magnitude.md#count_rate` (kind: derived).
/// - No source text was read for this function.
pub fn count_rate<T: Float>(magnitude: T, zero_point: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_finite("zero_point", zero_point)?;
    let c = T::TWO / T::from(5) * T::LN_10;
    value((-(c * (magnitude - zero_point))).exp())
}

/// Returns the magnitude of several sources that you cannot tell apart, when they share one
/// magnitude system.
///
/// A magnitude is a brightness number; a lower value means a brighter source.
///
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
/// # How it fits
///
/// It is the many-source form of [`magnitude_sum`], which takes
/// two.
///
/// # See also
/// - [`magnitude_sum`]: the two-source case, with the same rounding.
/// # References
/// - Method: `docs/methods/magnitude.md#magnitude_total` (kind: derived).
/// - No source text was read for this function.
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

/// Returns how bright a patch of sky or a faint extended object is for each square arcsecond, from
/// the magnitude in one pixel.
///
/// A magnitude is a brightness number; a lower value means a brighter source.
///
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
/// # How it fits
///
/// It is the inverse of [`magnitude_per_pixel`].
///
/// # See also
/// - [`magnitude_per_pixel`]: the inverse.
/// # References
/// - Method: `docs/methods/magnitude.md#surface_brightness` (kind: derived).
/// - No source text was read for this function.
pub fn surface_brightness<T: Float>(magnitude: T, pixel_area: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_positive("pixel_area", pixel_area)?;
    value(magnitude + T::from(5) * T::HALF * pixel_area.log10())
}

/// Returns how bright a star looks when you know its absolute magnitude and distance.
///
/// The absolute magnitude is the brightness number at 10 parsecs.
///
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
/// # How it fits
///
/// It is the inverse of [`absolute_magnitude`] at the same
/// distance. [`distance_modulus`] gives the added term alone.
///
/// # See also
/// - [`absolute_magnitude`]: the inverse at the same distance.
/// # References
/// - Method: `docs/methods/magnitude.md#apparent_magnitude` (kind: derived).
/// - No source text was read for this function.
pub fn apparent_magnitude<T: Float>(absolute: T, distance_pc: T) -> Result<T, Error> {
    check_finite("absolute", absolute)?;
    value(absolute + distance_modulus(distance_pc)?)
}

/// Returns how much error a magnitude has, from the signal-to-noise ratio of the measurement.
///
/// A magnitude is a brightness number; a lower value means a brighter source.
///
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
/// # How it fits
///
/// Use [`signal_to_noise`](crate::snr::signal_to_noise) or
/// [`signal_to_noise_ccd`](crate::snr::signal_to_noise_ccd) to get the ratio.
/// [`magnitude_from_flux_ratio`] is the exact relation
/// between flux and magnitude.
///
/// # See also
/// - [`magnitude_from_flux_ratio`]: the exact logarithmic flux relation.
/// # References
/// - Method: `docs/methods/magnitude.md#magnitude_error_from_snr` (kind: derived).
/// - No source text was read for this function.
pub fn magnitude_error_from_snr<T: Float>(snr: T) -> Result<T, Error> {
    check_positive("snr", snr)?;
    value(T::from(5) * T::HALF * T::LOG10_E / snr)
}

use crate::uncertain::{
    Limit, Measured, Propagated, PropagationPolicy, Uncertain, UncertainError, narrow,
    propagate_with,
};

fn magnitude_from_flux_ratio_core(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
    tolerant: bool,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "ratio",
        lo: 0.0,
        hi: f64::INFINITY,
    }];
    const REASONS: [&str; 1] = ["no single finite slope with respect to ratio"];
    let v = value;
    let x = magnitude_from_flux_ratio(v[0])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        magnitude_from_flux_ratio_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn magnitude_from_flux_ratio_gradient(v: [f64; 1]) -> [f64; 1] {
    [-2.5 / (v[0] * core::f64::consts::LN_10)]
}

/// The magnitude difference of a flux ratio with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`magnitude_from_flux_ratio`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::magnitude_from_flux_ratio_propagate;
/// let p = magnitude_from_flux_ratio_propagate([2.0], [0.001; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`magnitude_from_flux_ratio`] carries a standard deviation with each number.
///
/// # See also
///
/// [`magnitude_from_flux_ratio`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`magnitude_from_flux_ratio`].
pub fn magnitude_from_flux_ratio_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    magnitude_from_flux_ratio_core(value, std_dev, correlation, false)
}

/// The magnitude difference of a flux ratio with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`magnitude_from_flux_ratio`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::magnitude_from_flux_ratio_u;
/// let y = magnitude_from_flux_ratio_u(Measured::new(2.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`magnitude_from_flux_ratio`] carries a standard deviation with each number.
///
/// # See also
///
/// [`magnitude_from_flux_ratio`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`magnitude_from_flux_ratio`].
pub fn magnitude_from_flux_ratio_u(ratio: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    magnitude_from_flux_ratio_core([ratio.value()], [ratio.std_dev()], None, true).map(|p| p.output)
}

/// The magnitude difference of a flux ratio with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`magnitude_from_flux_ratio`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::magnitude_from_flux_ratio_u_f32;
/// let y = magnitude_from_flux_ratio_u_f32(Measured::new(2.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`magnitude_from_flux_ratio`] carries a standard deviation with each number.
///
/// # See also
///
/// [`magnitude_from_flux_ratio`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`magnitude_from_flux_ratio`].
pub fn magnitude_from_flux_ratio_u_f32(
    ratio: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = magnitude_from_flux_ratio(ratio.value())?;
    let p = magnitude_from_flux_ratio_core(
        [f64::from(ratio.value())],
        [f64::from(ratio.std_dev())],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn flux_ratio_from_magnitude_core(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
    tolerant: bool,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "magnitude_difference",
        lo: f64::NEG_INFINITY,
        hi: f64::INFINITY,
    }];
    const REASONS: [&str; 1] = ["no single finite slope with respect to magnitude_difference"];
    let v = value;
    let x = flux_ratio_from_magnitude(v[0])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        flux_ratio_from_magnitude_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn flux_ratio_from_magnitude_gradient(v: [f64; 1]) -> [f64; 1] {
    let y = flux_ratio_from_magnitude::<f64>(v[0]).unwrap_or(0.0);
    [-0.4 * core::f64::consts::LN_10 * y]
}

/// The flux ratio of a magnitude difference with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`flux_ratio_from_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::flux_ratio_from_magnitude_propagate;
/// let p = flux_ratio_from_magnitude_propagate([1.5], [0.001; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`flux_ratio_from_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_ratio_from_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_ratio_from_magnitude`].
pub fn flux_ratio_from_magnitude_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    flux_ratio_from_magnitude_core(value, std_dev, correlation, false)
}

/// The flux ratio of a magnitude difference with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`flux_ratio_from_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::flux_ratio_from_magnitude_u;
/// let y = flux_ratio_from_magnitude_u(Measured::new(1.5, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`flux_ratio_from_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_ratio_from_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_ratio_from_magnitude`].
pub fn flux_ratio_from_magnitude_u(
    magnitude_difference: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    flux_ratio_from_magnitude_core(
        [magnitude_difference.value()],
        [magnitude_difference.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The flux ratio of a magnitude difference with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`flux_ratio_from_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::flux_ratio_from_magnitude_u_f32;
/// let y = flux_ratio_from_magnitude_u_f32(Measured::new(1.5, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`flux_ratio_from_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_ratio_from_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_ratio_from_magnitude`].
pub fn flux_ratio_from_magnitude_u_f32(
    magnitude_difference: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = flux_ratio_from_magnitude(magnitude_difference.value())?;
    let p = flux_ratio_from_magnitude_core(
        [f64::from(magnitude_difference.value())],
        [f64::from(magnitude_difference.std_dev())],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn magnitude_sum_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "magnitude_1",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "magnitude_2",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to magnitude_1",
        "no single finite slope with respect to magnitude_2",
    ];
    let v = value;
    let x = magnitude_sum(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        magnitude_sum_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn magnitude_sum_gradient(v: [f64; 2]) -> [f64; 2] {
    let c = 0.4 * core::f64::consts::LN_10;
    let w1 = 1.0 / (1.0 + libm::exp(c * (v[0] - v[1])));
    let w2 = 1.0 / (1.0 + libm::exp(c * (v[1] - v[0])));
    [w1, w2]
}

/// The magnitude of two summed fluxes with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`magnitude_sum`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::magnitude_sum_propagate;
/// let p = magnitude_sum_propagate([10.0, 11.0], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`magnitude_sum`] carries a standard deviation with each number.
///
/// # See also
///
/// [`magnitude_sum`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`magnitude_sum`].
pub fn magnitude_sum_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    magnitude_sum_core(value, std_dev, correlation, false)
}

/// The magnitude of two summed fluxes with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`magnitude_sum`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::magnitude_sum_u;
/// let y = magnitude_sum_u(Measured::new(10.0, 0.001).unwrap(), Measured::new(11.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`magnitude_sum`] carries a standard deviation with each number.
///
/// # See also
///
/// [`magnitude_sum`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`magnitude_sum`].
pub fn magnitude_sum_u(
    magnitude_1: Measured<f64>,
    magnitude_2: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    magnitude_sum_core(
        [magnitude_1.value(), magnitude_2.value()],
        [magnitude_1.std_dev(), magnitude_2.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The magnitude of two summed fluxes with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`magnitude_sum`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::magnitude_sum_u_f32;
/// let y = magnitude_sum_u_f32(Measured::new(10.0, 0.001).unwrap(), Measured::new(11.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`magnitude_sum`] carries a standard deviation with each number.
///
/// # See also
///
/// [`magnitude_sum`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`magnitude_sum`].
pub fn magnitude_sum_u_f32(
    magnitude_1: Measured<f32>,
    magnitude_2: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = magnitude_sum(magnitude_1.value(), magnitude_2.value())?;
    let p = magnitude_sum_core(
        [
            f64::from(magnitude_1.value()),
            f64::from(magnitude_2.value()),
        ],
        [
            f64::from(magnitude_1.std_dev()),
            f64::from(magnitude_2.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn distance_modulus_core(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
    tolerant: bool,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "distance_pc",
        lo: 0.0,
        hi: f64::INFINITY,
    }];
    const REASONS: [&str; 1] = ["no single finite slope with respect to distance_pc"];
    let v = value;
    let x = distance_modulus(v[0])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        distance_modulus_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn distance_modulus_gradient(v: [f64; 1]) -> [f64; 1] {
    [5.0 / (v[0] * core::f64::consts::LN_10)]
}

/// The distance modulus of a distance with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`distance_modulus`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::distance_modulus_propagate;
/// let p = distance_modulus_propagate([100.0], [0.001; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`distance_modulus`] carries a standard deviation with each number.
///
/// # See also
///
/// [`distance_modulus`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`distance_modulus`].
pub fn distance_modulus_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    distance_modulus_core(value, std_dev, correlation, false)
}

/// The distance modulus of a distance with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`distance_modulus`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::distance_modulus_u;
/// let y = distance_modulus_u(Measured::new(100.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`distance_modulus`] carries a standard deviation with each number.
///
/// # See also
///
/// [`distance_modulus`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`distance_modulus`].
pub fn distance_modulus_u(distance_pc: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    distance_modulus_core([distance_pc.value()], [distance_pc.std_dev()], None, true)
        .map(|p| p.output)
}

/// The distance modulus of a distance with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`distance_modulus`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::distance_modulus_u_f32;
/// let y = distance_modulus_u_f32(Measured::new(100.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`distance_modulus`] carries a standard deviation with each number.
///
/// # See also
///
/// [`distance_modulus`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`distance_modulus`].
pub fn distance_modulus_u_f32(
    distance_pc: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = distance_modulus(distance_pc.value())?;
    let p = distance_modulus_core(
        [f64::from(distance_pc.value())],
        [f64::from(distance_pc.std_dev())],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn distance_from_modulus_core(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
    tolerant: bool,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "modulus",
        lo: f64::NEG_INFINITY,
        hi: f64::INFINITY,
    }];
    const REASONS: [&str; 1] = ["no single finite slope with respect to modulus"];
    let v = value;
    let x = distance_from_modulus(v[0])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        distance_from_modulus_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn distance_from_modulus_gradient(v: [f64; 1]) -> [f64; 1] {
    let y = distance_from_modulus::<f64>(v[0]).unwrap_or(0.0);
    [0.2 * core::f64::consts::LN_10 * y]
}

/// The distance of a distance modulus with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`distance_from_modulus`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::distance_from_modulus_propagate;
/// let p = distance_from_modulus_propagate([5.0], [0.001; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`distance_from_modulus`] carries a standard deviation with each number.
///
/// # See also
///
/// [`distance_from_modulus`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`distance_from_modulus`].
pub fn distance_from_modulus_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    distance_from_modulus_core(value, std_dev, correlation, false)
}

/// The distance of a distance modulus with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`distance_from_modulus`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::distance_from_modulus_u;
/// let y = distance_from_modulus_u(Measured::new(5.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`distance_from_modulus`] carries a standard deviation with each number.
///
/// # See also
///
/// [`distance_from_modulus`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`distance_from_modulus`].
pub fn distance_from_modulus_u(modulus: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    distance_from_modulus_core([modulus.value()], [modulus.std_dev()], None, true).map(|p| p.output)
}

/// The distance of a distance modulus with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`distance_from_modulus`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::distance_from_modulus_u_f32;
/// let y = distance_from_modulus_u_f32(Measured::new(5.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`distance_from_modulus`] carries a standard deviation with each number.
///
/// # See also
///
/// [`distance_from_modulus`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`distance_from_modulus`].
pub fn distance_from_modulus_u_f32(
    modulus: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = distance_from_modulus(modulus.value())?;
    let p = distance_from_modulus_core(
        [f64::from(modulus.value())],
        [f64::from(modulus.std_dev())],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn absolute_magnitude_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "magnitude",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "distance_pc",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to magnitude",
        "no single finite slope with respect to distance_pc",
    ];
    let v = value;
    let x = absolute_magnitude(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        absolute_magnitude_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn absolute_magnitude_gradient(v: [f64; 2]) -> [f64; 2] {
    [1.0, -5.0 / (v[1] * core::f64::consts::LN_10)]
}

/// The absolute magnitude of an apparent magnitude and a distance with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`absolute_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::absolute_magnitude_propagate;
/// let p = absolute_magnitude_propagate([15.0, 100.0], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`absolute_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`absolute_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`absolute_magnitude`].
pub fn absolute_magnitude_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    absolute_magnitude_core(value, std_dev, correlation, false)
}

/// The absolute magnitude of an apparent magnitude and a distance with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`absolute_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::absolute_magnitude_u;
/// let y = absolute_magnitude_u(Measured::new(15.0, 0.001).unwrap(), Measured::new(100.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`absolute_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`absolute_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`absolute_magnitude`].
pub fn absolute_magnitude_u(
    magnitude: Measured<f64>,
    distance_pc: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    absolute_magnitude_core(
        [magnitude.value(), distance_pc.value()],
        [magnitude.std_dev(), distance_pc.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The absolute magnitude of an apparent magnitude and a distance with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`absolute_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::absolute_magnitude_u_f32;
/// let y = absolute_magnitude_u_f32(Measured::new(15.0, 0.001).unwrap(), Measured::new(100.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`absolute_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`absolute_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`absolute_magnitude`].
pub fn absolute_magnitude_u_f32(
    magnitude: Measured<f32>,
    distance_pc: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = absolute_magnitude(magnitude.value(), distance_pc.value())?;
    let p = absolute_magnitude_core(
        [f64::from(magnitude.value()), f64::from(distance_pc.value())],
        [
            f64::from(magnitude.std_dev()),
            f64::from(distance_pc.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn magnitude_per_pixel_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "surface_brightness",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "pixel_area",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to surface_brightness",
        "no single finite slope with respect to pixel_area",
    ];
    let v = value;
    let x = magnitude_per_pixel(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        magnitude_per_pixel_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn magnitude_per_pixel_gradient(v: [f64; 2]) -> [f64; 2] {
    [1.0, -2.5 / (v[1] * core::f64::consts::LN_10)]
}

/// The magnitude per pixel of a surface brightness with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`magnitude_per_pixel`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::magnitude_per_pixel_propagate;
/// let p = magnitude_per_pixel_propagate([21.0, 0.25], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`magnitude_per_pixel`] carries a standard deviation with each number.
///
/// # See also
///
/// [`magnitude_per_pixel`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`magnitude_per_pixel`].
pub fn magnitude_per_pixel_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    magnitude_per_pixel_core(value, std_dev, correlation, false)
}

/// The magnitude per pixel of a surface brightness with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`magnitude_per_pixel`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::magnitude_per_pixel_u;
/// let y = magnitude_per_pixel_u(Measured::new(21.0, 0.001).unwrap(), Measured::new(0.25, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`magnitude_per_pixel`] carries a standard deviation with each number.
///
/// # See also
///
/// [`magnitude_per_pixel`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`magnitude_per_pixel`].
pub fn magnitude_per_pixel_u(
    surface_brightness: Measured<f64>,
    pixel_area: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    magnitude_per_pixel_core(
        [surface_brightness.value(), pixel_area.value()],
        [surface_brightness.std_dev(), pixel_area.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The magnitude per pixel of a surface brightness with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`magnitude_per_pixel`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::magnitude_per_pixel_u_f32;
/// let y = magnitude_per_pixel_u_f32(Measured::new(21.0, 0.001).unwrap(), Measured::new(0.25, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`magnitude_per_pixel`] carries a standard deviation with each number.
///
/// # See also
///
/// [`magnitude_per_pixel`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`magnitude_per_pixel`].
pub fn magnitude_per_pixel_u_f32(
    surface_brightness: Measured<f32>,
    pixel_area: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = magnitude_per_pixel(surface_brightness.value(), pixel_area.value())?;
    let p = magnitude_per_pixel_core(
        [
            f64::from(surface_brightness.value()),
            f64::from(pixel_area.value()),
        ],
        [
            f64::from(surface_brightness.std_dev()),
            f64::from(pixel_area.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn count_rate_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "magnitude",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "zero_point",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to magnitude",
        "no single finite slope with respect to zero_point",
    ];
    let v = value;
    let x = count_rate(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        count_rate_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn count_rate_gradient(v: [f64; 2]) -> [f64; 2] {
    let y = count_rate::<f64>(v[0], v[1]).unwrap_or(0.0);
    let c = 0.4 * core::f64::consts::LN_10;
    [-c * y, c * y]
}

/// The count rate of a magnitude and a zero point with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`count_rate`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::count_rate_propagate;
/// let p = count_rate_propagate([18.0, 25.0], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`count_rate`] carries a standard deviation with each number.
///
/// # See also
///
/// [`count_rate`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`count_rate`].
pub fn count_rate_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    count_rate_core(value, std_dev, correlation, false)
}

/// The count rate of a magnitude and a zero point with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`count_rate`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::count_rate_u;
/// let y = count_rate_u(Measured::new(18.0, 0.001).unwrap(), Measured::new(25.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`count_rate`] carries a standard deviation with each number.
///
/// # See also
///
/// [`count_rate`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`count_rate`].
pub fn count_rate_u(
    magnitude: Measured<f64>,
    zero_point: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    count_rate_core(
        [magnitude.value(), zero_point.value()],
        [magnitude.std_dev(), zero_point.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The count rate of a magnitude and a zero point with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`count_rate`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::count_rate_u_f32;
/// let y = count_rate_u_f32(Measured::new(18.0, 0.001).unwrap(), Measured::new(25.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`count_rate`] carries a standard deviation with each number.
///
/// # See also
///
/// [`count_rate`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`count_rate`].
pub fn count_rate_u_f32(
    magnitude: Measured<f32>,
    zero_point: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = count_rate(magnitude.value(), zero_point.value())?;
    let p = count_rate_core(
        [f64::from(magnitude.value()), f64::from(zero_point.value())],
        [
            f64::from(magnitude.std_dev()),
            f64::from(zero_point.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn surface_brightness_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "magnitude",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "pixel_area",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to magnitude",
        "no single finite slope with respect to pixel_area",
    ];
    let v = value;
    let x = surface_brightness(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        surface_brightness_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn surface_brightness_gradient(v: [f64; 2]) -> [f64; 2] {
    [1.0, 2.5 / (v[1] * core::f64::consts::LN_10)]
}

/// The surface brightness of a magnitude spread over a pixel area with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`surface_brightness`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::magnitude::surface_brightness_propagate;
/// let p = surface_brightness_propagate([21.0, 0.25], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`surface_brightness`] carries a standard deviation with each number.
///
/// # See also
///
/// [`surface_brightness`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`surface_brightness`].
pub fn surface_brightness_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    surface_brightness_core(value, std_dev, correlation, false)
}

/// The surface brightness of a magnitude spread over a pixel area with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`surface_brightness`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::surface_brightness_u;
/// let y = surface_brightness_u(Measured::new(21.0, 0.001).unwrap(), Measured::new(0.25, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`surface_brightness`] carries a standard deviation with each number.
///
/// # See also
///
/// [`surface_brightness`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`surface_brightness`].
pub fn surface_brightness_u(
    magnitude: Measured<f64>,
    pixel_area: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    surface_brightness_core(
        [magnitude.value(), pixel_area.value()],
        [magnitude.std_dev(), pixel_area.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The surface brightness of a magnitude spread over a pixel area with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`surface_brightness`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::surface_brightness_u_f32;
/// let y = surface_brightness_u_f32(Measured::new(21.0, 0.001).unwrap(), Measured::new(0.25, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`surface_brightness`] carries a standard deviation with each number.
///
/// # See also
///
/// [`surface_brightness`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`surface_brightness`].
pub fn surface_brightness_u_f32(
    magnitude: Measured<f32>,
    pixel_area: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = surface_brightness(magnitude.value(), pixel_area.value())?;
    let p = surface_brightness_core(
        [f64::from(magnitude.value()), f64::from(pixel_area.value())],
        [
            f64::from(magnitude.std_dev()),
            f64::from(pixel_area.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn apparent_magnitude_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "absolute",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "distance_pc",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to absolute",
        "no single finite slope with respect to distance_pc",
    ];
    let v = value;
    let x = apparent_magnitude(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        apparent_magnitude_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn apparent_magnitude_gradient(v: [f64; 2]) -> [f64; 2] {
    [1.0, 5.0 / (v[1] * core::f64::consts::LN_10)]
}

/// The apparent magnitude of a star from its absolute magnitude and distance with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`apparent_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::magnitude::apparent_magnitude_propagate;
/// let p = apparent_magnitude_propagate([5.0, 100.0], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`apparent_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`apparent_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`apparent_magnitude`].
pub fn apparent_magnitude_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    apparent_magnitude_core(value, std_dev, correlation, false)
}

/// The apparent magnitude of a star from its absolute magnitude and distance with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`apparent_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::apparent_magnitude_u;
/// let y = apparent_magnitude_u(Measured::new(5.0, 0.001).unwrap(), Measured::new(100.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`apparent_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`apparent_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`apparent_magnitude`].
pub fn apparent_magnitude_u(
    absolute: Measured<f64>,
    distance_pc: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    apparent_magnitude_core(
        [absolute.value(), distance_pc.value()],
        [absolute.std_dev(), distance_pc.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The apparent magnitude of a star from its absolute magnitude and distance with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`apparent_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::apparent_magnitude_u_f32;
/// let y = apparent_magnitude_u_f32(Measured::new(5.0, 0.001).unwrap(), Measured::new(100.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`apparent_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`apparent_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`apparent_magnitude`].
pub fn apparent_magnitude_u_f32(
    absolute: Measured<f32>,
    distance_pc: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = apparent_magnitude(absolute.value(), distance_pc.value())?;
    let p = apparent_magnitude_core(
        [f64::from(absolute.value()), f64::from(distance_pc.value())],
        [
            f64::from(absolute.std_dev()),
            f64::from(distance_pc.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn magnitude_error_from_snr_core(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
    tolerant: bool,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "snr",
        lo: 0.0,
        hi: f64::INFINITY,
    }];
    const REASONS: [&str; 1] = ["no single finite slope with respect to snr"];
    let v = value;
    let x = magnitude_error_from_snr(v[0])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        magnitude_error_from_snr_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn magnitude_error_from_snr_gradient(v: [f64; 1]) -> [f64; 1] {
    [-2.5 * core::f64::consts::LOG10_E / (v[0] * v[0])]
}

/// The magnitude error from a signal-to-noise ratio with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`magnitude_error_from_snr`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::magnitude::magnitude_error_from_snr_propagate;
/// let p = magnitude_error_from_snr_propagate([100.0], [0.001; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`magnitude_error_from_snr`] carries a standard deviation with each number.
///
/// # See also
///
/// [`magnitude_error_from_snr`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`magnitude_error_from_snr`].
pub fn magnitude_error_from_snr_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    magnitude_error_from_snr_core(value, std_dev, correlation, false)
}

/// The magnitude error from a signal-to-noise ratio with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`magnitude_error_from_snr`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::magnitude_error_from_snr_u;
/// let y = magnitude_error_from_snr_u(Measured::new(100.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`magnitude_error_from_snr`] carries a standard deviation with each number.
///
/// # See also
///
/// [`magnitude_error_from_snr`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`magnitude_error_from_snr`].
pub fn magnitude_error_from_snr_u(snr: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    magnitude_error_from_snr_core([snr.value()], [snr.std_dev()], None, true).map(|p| p.output)
}

/// The magnitude error from a signal-to-noise ratio with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`magnitude_error_from_snr`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or an output that
/// is unavailable because an input has no single finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::magnitude::magnitude_error_from_snr_u_f32;
/// let y = magnitude_error_from_snr_u_f32(Measured::new(100.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`magnitude_error_from_snr`] carries a standard deviation with each number.
///
/// # See also
///
/// [`magnitude_error_from_snr`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`magnitude_error_from_snr`].
pub fn magnitude_error_from_snr_u_f32(
    snr: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = magnitude_error_from_snr(snr.value())?;
    let p = magnitude_error_from_snr_core(
        [f64::from(snr.value())],
        [f64::from(snr.std_dev())],
        None,
        true,
    )?;
    narrow(x, p.output)
}

#[rustfmt::skip]
#[path = "generated/magnitude.rs"]
mod forms;
pub use forms::*;

/// Total magnitude of independent measured sources with its standard deviation.
///
/// # Usage
///
/// Pass one measured magnitude per source and a work slice of the same length. The work slice
/// receives the nominal magnitudes and is passed to [`magnitude_total`] for the value.
/// The derivative for source `i` is its fraction of the total flux, `F_i / sum(F)`.
///
/// Precision: the value has exactly the bits of the plain `f64` call. Analytic derivatives
/// use fluxes scaled by the brightest source, and the standard deviation uses `libm::hypot`
/// to avoid squaring very large or very small uncertainties. No allocation is performed.
///
/// # Errors
///
/// Returns the error of the plain call for an empty list or an invalid nominal value, or
/// `InvalidInput` for a work slice whose length differs from the input length.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::magnitude::magnitude_total_u;
/// use ricemath_astro_obs::uncertain::Measured;
/// let sources = [Measured::new(12.0, 0.01).unwrap(); 2];
/// let total = magnitude_total_u(&sources, &mut [0.0; 2]).unwrap();
/// assert!((total.std_dev - 0.01 / libm::sqrt(2.0)).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// This is the first-order uncertainty form of [`magnitude_total`] for independent sources.
/// Correlated measurements require propagation with the caller's covariance matrix.
///
/// # See also
///
/// [`magnitude_sum_u`] for two sources, [`magnitude_total`] for nominal magnitudes.
///
/// # References
///
/// - Method: `docs/methods/magnitude.md#magnitude_total_u` (kind: derived).
/// - No source text was read for this function.
pub fn magnitude_total_u(
    magnitudes: &[Measured<f64>],
    work: &mut [f64],
) -> Result<Uncertain<f64>, UncertainError> {
    if magnitudes.len() != work.len() {
        return Err(invalid("work", "must have the same length as magnitudes").into());
    }
    for (m, v) in magnitudes.iter().zip(work.iter_mut()) {
        *v = m.value();
    }
    let value = magnitude_total(work)?;
    let lo = work.iter().copied().fold(f64::INFINITY, f64::min);
    let c = 2.0 / 5.0 * core::f64::consts::LN_10;
    let flux = |m: f64| libm::exp(-(c * (m - lo)));
    let sum = work.iter().map(|&m| flux(m)).sum::<f64>();
    let mut std_dev = 0.0;
    for m in magnitudes {
        std_dev = libm::hypot(std_dev, (flux(m.value()) / sum) * m.std_dev());
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning: None,
    })
}
