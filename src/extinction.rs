//! Atmospheric extinction: Bouguer's law in magnitudes, the transmission, the conversion
//! between the extinction coefficient and the optical depth, and the Langley (Bouguer) line fit
//! of magnitudes against the airmass.
//!
//! `LineFit` is `crate::LineFit` (seed, `src/types.rs`). Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv`; `langley_fit` has the variants `slope`
//! and `intercept`, and its arguments `a1 ..` are the airmass values followed by the same
//! number of magnitudes (the test closure splits the argument list in half).
//!
//! Inputs, checked first in the order of the arguments: `magnitude`, `coefficient` finite;
//! `airmass` (scalar) finite and at least 0; `optical_depth` of `transmission` finite and at
//! least 0, of `extinction_from_optical_depth` finite (any sign); `coefficient` of
//! `optical_depth_from_extinction` finite. `langley_fit`: the slices have the same length (else
//! `InvalidInput` `"magnitude"`), at least 2 points (else `InvalidInput` `"airmass"`), every
//! value finite (the first non-finite value names its slice: `"airmass"` or `"magnitude"`,
//! airmass values checked first); all airmass values equal gives `Error::NoValue`.
//!
//! Methods (`c = 0.4 ln 10 = T::from(2) / T::from(5) * T::LN_10`):
//!
//! ```text
//! observed_magnitude           m + k X
//! extra_atmospheric_magnitude  m - k X
//! transmission                 exp(-(tau X))
//! extinction_from_optical_depth  2.5 log10(e) tau      (T::from(5) * T::HALF * T::LOG10_E * tau)
//! optical_depth_from_extinction  c k
//! langley_fit: two passes (no allocation): the means mx, my; then sxx = sum (x - mx)^2,
//!   sxy = sum (x - mx)(y - my); slope = sxy / sxx; intercept = my - slope mx
//! ```
//!
//! A float64 and a float32 mirror of these methods met the bounds with a factor of 50 to spare.
//! Tolerance: `k = 32` (`langley_fit`: 64) times `eps` times the condition scale. Results
//! below the smallest normal value of the type are left out of the fixtures (`transmission`
//! of a large `tau X` underflows to 0).

use crate::error::{check_closed, check_finite, invalid, no_value, value};
use crate::{Error, Float, LineFit};

/// Observed magnitude `m + k X` for a finite magnitude and coefficient, and finite
/// nonnegative airmass. The coefficient may have either sign.
///
/// # Usage
///
/// Use to add atmospheric extinction to an extra-atmospheric magnitude; use
/// [`extra_atmospheric_magnitude`] to remove it instead.
/// `magnitude` (mag) and `coefficient` (mag per unit airmass) must be finite;
/// `airmass` is finite, dimensionless, and at least zero. The result is in magnitudes.
/// A negative coefficient is accepted. Do not pass optical depth as the coefficient.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for non-finite `magnitude` or `coefficient`,
/// or non-finite or negative `airmass`, checked in argument order.
/// Returns [`Error::NoValue`] if the magnitude calculation overflows or is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::observed_magnitude;
/// assert_eq!(observed_magnitude(12.0_f64, 0.5, 2.0), Ok(13.0));
/// ```
///
/// # See also
///
/// [`extra_atmospheric_magnitude`]: inverse correction; [`langley_fit`]: estimate the coefficient;
/// [`transmission`]: attenuation as a flux fraction.
pub fn observed_magnitude<T: Float>(magnitude: T, coefficient: T, airmass: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_finite("coefficient", coefficient)?;
    check_airmass(airmass)?;
    value(magnitude + coefficient * airmass)
}

/// Extra-atmospheric magnitude `m - k X` for a finite magnitude and coefficient,
/// and finite nonnegative airmass. The coefficient may have either sign.
///
/// # Usage
///
/// Use to remove atmospheric extinction from an observed magnitude; use
/// [`observed_magnitude`] to apply it instead.
/// `magnitude` (mag) and `coefficient` (mag per unit airmass) must be finite;
/// `airmass` is finite, dimensionless, and at least zero. The result is in magnitudes.
/// A negative coefficient is accepted. Do not subtract the extinction twice.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for non-finite `magnitude` or `coefficient`,
/// or non-finite or negative `airmass`, checked in argument order.
/// Returns [`Error::NoValue`] if the magnitude calculation overflows or is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::extra_atmospheric_magnitude;
/// assert_eq!(extra_atmospheric_magnitude(13.0_f64, 0.5, 2.0), Ok(12.0));
/// ```
///
/// # See also
///
/// [`observed_magnitude`]: inverse correction; [`langley_fit`]: fit the extra-atmospheric intercept.
pub fn extra_atmospheric_magnitude<T: Float>(
    magnitude: T,
    coefficient: T,
    airmass: T,
) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_finite("coefficient", coefficient)?;
    check_airmass(airmass)?;
    value(magnitude - coefficient * airmass)
}

/// Transmission `exp(-tau X)` for finite nonnegative optical depth and airmass.
/// Underflow at large optical depth times airmass gives zero transmission.
///
/// # Usage
///
/// Use for the fraction of flux transmitted, rather than a change in magnitudes.
/// `optical_depth` and `airmass` are finite, dimensionless, and at least zero.
/// Convert a magnitude coefficient with [`optical_depth_from_extinction`] first.
/// Large products can underflow to zero; this is a valid opaque limit.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for non-finite or negative `optical_depth` or
/// `airmass`, checked in that order, or [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::transmission;
/// assert_eq!(transmission(0.0_f64, 2.0), Ok(1.0));
/// ```
///
/// # See also
///
/// [`optical_depth_from_extinction`]: convert a magnitude coefficient to optical depth;
/// [`observed_magnitude`]: attenuation expressed in magnitudes.
pub fn transmission<T: Float>(optical_depth: T, airmass: T) -> Result<T, Error> {
    check_closed(
        "optical_depth",
        optical_depth,
        T::ZERO,
        T::MAX,
        "must be at least 0",
    )?;
    check_airmass(airmass)?;
    value((-(optical_depth * airmass)).exp())
}

/// Extinction coefficient `2.5 log10(e) tau` from a finite optical depth of either sign.
///
/// # Usage
///
/// Use to express dimensionless `optical_depth` as magnitudes per unit airmass;
/// use [`optical_depth_from_extinction`] for the inverse conversion.
/// The input must be finite; either sign is accepted.
/// Negative optical depth is accepted here but rejected by [`transmission`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for non-finite optical depth, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::extinction_from_optical_depth;
/// let k = extinction_from_optical_depth(1.0_f64).unwrap();
/// assert!((k - 2.5 / core::f64::consts::LN_10).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`optical_depth_from_extinction`]: inverse conversion; [`observed_magnitude`]: apply the coefficient.
pub fn extinction_from_optical_depth<T: Float>(optical_depth: T) -> Result<T, Error> {
    check_finite("optical_depth", optical_depth)?;
    value(T::from(5) * T::HALF * T::LOG10_E * optical_depth)
}

/// Optical depth `0.4 ln(10) k` from a finite extinction coefficient of either sign.
///
/// # Usage
///
/// Use to express `coefficient` in magnitudes per unit airmass as dimensionless
/// optical depth; use [`extinction_from_optical_depth`] for the inverse conversion.
/// The input must be finite; either sign is accepted.
/// Negative optical depths are rejected by [`transmission`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a non-finite coefficient, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::optical_depth_from_extinction;
/// let tau = optical_depth_from_extinction(2.5_f64).unwrap();
/// assert!((tau - core::f64::consts::LN_10).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`extinction_from_optical_depth`]: inverse conversion; [`transmission`]: apply optical depth.
pub fn optical_depth_from_extinction<T: Float>(coefficient: T) -> Result<T, Error> {
    check_finite("coefficient", coefficient)?;
    value(T::from(2) / T::from(5) * T::LN_10 * coefficient)
}

/// Least-squares line `m = intercept + slope X`, using two-pass centered sums:
/// `slope = sum((X - mx)(m - my)) / sum((X - mx)^2)` and
/// `intercept = my - slope mx`. No allocation is needed.
///
/// Both slices must have the same length and at least two finite points. Airmass
/// values in this fit may have either sign. All airmass values are validated before
/// any magnitude value.
///
/// # Usage
///
/// Use to estimate extinction (the slope, mag per unit airmass) and the
/// extra-atmospheric magnitude (the intercept) from paired observations.
/// `airmass` is dimensionless and `magnitude` is in mag; both slices must have equal
/// length, at least two points, and finite values. Either sign of airmass is accepted.
/// Keep the pairs aligned and use distinct airmass values; a constant airmass cannot
/// constrain the slope. Use [`observed_magnitude`] to evaluate the fitted relation.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"magnitude"` for unequal lengths,
/// `"airmass"` for fewer than two points, or the slice name for a non-finite value.
/// Returns [`Error::NoValue`] for equal airmass values, zero centered variance,
/// or a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::langley_fit;
/// let line = langley_fit(&[1.0_f64, 2.0], &[12.5, 13.0]).unwrap();
/// assert_eq!(line.slope, 0.5);
/// assert_eq!(line.intercept, 12.0);
/// ```
///
/// # See also
///
/// [`observed_magnitude`]: predict an observed magnitude;
/// [`extra_atmospheric_magnitude`]: correct one observation with a known coefficient.
pub fn langley_fit<T: Float>(airmass: &[T], magnitude: &[T]) -> Result<LineFit<T>, Error> {
    if airmass.len() != magnitude.len() {
        return Err(invalid("magnitude", "must have the same length as airmass"));
    }
    if airmass.len() < 2 {
        return Err(invalid("airmass", "must contain at least two points"));
    }
    for &x in airmass {
        check_finite("airmass", x)?;
    }
    for &y in magnitude {
        check_finite("magnitude", y)?;
    }
    let (sx, sy, n, varying) = airmass.iter().zip(magnitude).fold(
        (T::ZERO, T::ZERO, T::ZERO, false),
        |(sx, sy, n, varying), (&x, &y)| {
            let differs = airmass
                .first()
                .is_some_and(|&first| (x - first).abs() > T::ZERO);
            (sx + x, sy + y, n + T::ONE, varying || differs)
        },
    );
    let mx = sx / n;
    let my = sy / n;
    let (sxx, sxy) =
        airmass
            .iter()
            .zip(magnitude)
            .fold((T::ZERO, T::ZERO), |(sxx, sxy), (&x, &y)| {
                let dx = x - mx;
                (sxx + dx * dx, sxy + dx * (y - my))
            });
    if !varying || sxx <= T::ZERO {
        return Err(no_value("airmass must have nonzero centered variance"));
    }
    let slope = value(sxy / sxx)?;
    let intercept = value(my - slope * mx)?;
    Ok(LineFit { slope, intercept })
}

/// Checks a scalar airmass before evaluating an extinction relation.
fn check_airmass<T: Float>(airmass: T) -> Result<(), Error> {
    check_closed("airmass", airmass, T::ZERO, T::MAX, "must be at least 0")
}
