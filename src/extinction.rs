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
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid argument, checked in argument order,
/// or [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_astro_obs::extinction::observed_magnitude;
/// assert_eq!(observed_magnitude(12.0_f64, 0.5, 2.0), Ok(13.0));
/// ```
pub fn observed_magnitude<T: Float>(magnitude: T, coefficient: T, airmass: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_finite("coefficient", coefficient)?;
    check_airmass(airmass)?;
    value(magnitude + coefficient * airmass)
}

/// Extra-atmospheric magnitude `m - k X` for a finite magnitude and coefficient,
/// and finite nonnegative airmass. The coefficient may have either sign.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid argument, checked in argument order,
/// or [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_astro_obs::extinction::extra_atmospheric_magnitude;
/// assert_eq!(extra_atmospheric_magnitude(13.0_f64, 0.5, 2.0), Ok(12.0));
/// ```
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
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid optical depth or airmass, checked
/// in that order, or [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_astro_obs::extinction::transmission;
/// assert_eq!(transmission(0.0_f64, 2.0), Ok(1.0));
/// ```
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
/// # Errors
///
/// Returns [`Error::InvalidInput`] for non-finite optical depth, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_astro_obs::extinction::extinction_from_optical_depth;
/// let k = extinction_from_optical_depth(1.0_f64).unwrap();
/// assert!((k - 2.5 / core::f64::consts::LN_10).abs() <= 4.0 * f64::EPSILON);
/// ```
pub fn extinction_from_optical_depth<T: Float>(optical_depth: T) -> Result<T, Error> {
    check_finite("optical_depth", optical_depth)?;
    value(T::from(5) * T::HALF * T::LOG10_E * optical_depth)
}

/// Optical depth `0.4 ln(10) k` from a finite extinction coefficient of either sign.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a non-finite coefficient, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_astro_obs::extinction::optical_depth_from_extinction;
/// let tau = optical_depth_from_extinction(2.5_f64).unwrap();
/// assert!((tau - core::f64::consts::LN_10).abs() <= 4.0 * f64::EPSILON);
/// ```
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
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"magnitude"` for unequal lengths,
/// `"airmass"` for fewer than two points, or the slice name for a non-finite value.
/// Returns [`Error::NoValue`] for equal airmass values, zero centered variance,
/// or a non-finite result.
///
/// # Example
///
/// ```
/// use ricemath_astro_obs::extinction::langley_fit;
/// let line = langley_fit(&[1.0_f64, 2.0], &[12.5, 13.0]).unwrap();
/// assert_eq!(line.slope, 0.5);
/// assert_eq!(line.intercept, 12.0);
/// ```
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
