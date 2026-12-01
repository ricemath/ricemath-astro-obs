//! Plate scale, the angle of a length in the focal plane and its inverse, the field angle of an
//! offset in a flat focal plane and its inverse, and the diffraction limit of a circular
//! aperture.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names, variant `-`.
//!
//! Units: angles in radians; `size`, `offset`, `focal_length` in one length unit;
//! `wavelength` and `aperture` in one length unit. `plate_scale` is in radians per length unit
//! (at the optical axis). `angular_size` is the angle that a length `size` centred on the axis
//! subtends (a pixel, a detector side); `focal_plane_angle` is the field angle of a point at
//! `offset` from the axis in a flat (gnomonic) focal plane. `diffraction_limit` is the angular
//! radius of the first dark ring of the Airy pattern.
//!
//! Inputs, checked first in the order of the arguments: `focal_length`, `wavelength`, `aperture`
//! finite and greater than 0; `size` finite and at least 0; `offset` finite; `angle` of
//! `size_from_angle` finite in `[0, T::PI)` (`check_half_open`); `angle` of
//! `focal_plane_offset` finite with `|angle| < T::FRAC_PI_2` (write it with
//! `crate::error::invalid`, name `"angle"`). `diffraction_limit`: `u > 1` gives
//! `Error::NoValue`.
//!
//! Methods:
//!
//! ```text
//! plate_scale        1 / f
//! angular_size       2 atan(size / (f + f))
//! size_from_angle    2 f tan(angle / 2)            (angle * T::HALF)
//! focal_plane_angle  atan2(offset, f)
//! focal_plane_offset f tan(angle)
//! diffraction_limit  u = T::AIRY_FIRST_ZERO * (wavelength / aperture); asin(u)
//! ```
//!
//! A float64 and a float32 mirror of these methods met the bounds with a factor of 100 to
//! spare. Tolerance: `k = 32` times `eps` times the condition scale. Fixture cases with `u`
//! within `1e-6` of 1 are left out.

use crate::error::{
    Error, check_closed, check_finite, check_half_open, check_positive, invalid, no_value, value,
};
use crate::float::Float;

/// Returns the on-axis plate scale `1 / focal_length` in radians per length unit.
///
/// The focal length must be finite and greater than zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid focal length, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
///
/// ```
/// let scale = ricemath_astro_obs::platescale::plate_scale(2.0_f64)?;
/// assert_eq!(scale, 0.5); // Exact reciprocal.
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
pub fn plate_scale<T: Float>(focal_length: T) -> Result<T, Error> {
    check_positive("focal_length", focal_length)?;
    value(T::ONE / focal_length)
}

/// Returns the centred angular size `2 atan(size / (focal_length + focal_length))`.
///
/// The size must be finite and nonnegative; the focal length must be finite and positive.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
///
/// ```
/// let angle = ricemath_astro_obs::platescale::angular_size(0.0_f64, 2.0)?;
/// assert_eq!(angle, 0.0); // Exact at zero size.
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
pub fn angular_size<T: Float>(size: T, focal_length: T) -> Result<T, Error> {
    check_closed("size", size, T::ZERO, T::MAX, "must be nonnegative")?;
    check_positive("focal_length", focal_length)?;
    value(T::TWO * (size / (focal_length + focal_length)).atan())
}

/// Returns the centred focal-plane size `2 focal_length tan(angle / 2)`.
///
/// The angle must be finite in `[0, T::PI)`; the focal length must be finite and positive.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
///
/// ```
/// let size = ricemath_astro_obs::platescale::size_from_angle(0.0_f64, 2.0)?;
/// assert_eq!(size, 0.0); // Exact at zero angle.
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
pub fn size_from_angle<T: Float>(angle: T, focal_length: T) -> Result<T, Error> {
    check_half_open("angle", angle, T::ZERO, T::PI, "must be in [0, pi)")?;
    check_positive("focal_length", focal_length)?;
    value(T::TWO * focal_length * (angle * T::HALF).tan())
}

/// Returns the field angle `atan2(offset, focal_length)` in radians.
///
/// The offset must be finite; the focal length must be finite and greater than zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
///
/// ```
/// let angle = ricemath_astro_obs::platescale::focal_plane_angle(0.0_f64, 2.0)?;
/// assert_eq!(angle, 0.0); // Exact on the optical axis.
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
pub fn focal_plane_angle<T: Float>(offset: T, focal_length: T) -> Result<T, Error> {
    check_finite("offset", offset)?;
    check_positive("focal_length", focal_length)?;
    value(offset.atan2(focal_length))
}

/// Returns the signed focal-plane offset `focal_length tan(angle)`.
///
/// The angle must be finite with `|angle| < T::FRAC_PI_2`; the focal length must be
/// finite and greater than zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
///
/// ```
/// let offset = ricemath_astro_obs::platescale::focal_plane_offset(0.0_f64, 2.0)?;
/// assert_eq!(offset, 0.0); // Exact on the optical axis.
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
pub fn focal_plane_offset<T: Float>(angle: T, focal_length: T) -> Result<T, Error> {
    if !(angle.is_finite() && angle.abs() < T::FRAC_PI_2) {
        return Err(invalid(
            "angle",
            "must be finite and less than pi/2 in size",
        ));
    }
    check_positive("focal_length", focal_length)?;
    value(focal_length * angle.tan())
}

/// Returns the Airy first-dark-ring radius `asin(T::AIRY_FIRST_ZERO * wavelength / aperture)`.
///
/// The wavelength and aperture must both be finite and greater than zero, in the same unit.
/// The wavelength-to-aperture ratio is evaluated before multiplication by the Airy constant.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid input, or [`Error::NoValue`] if
/// the sine of the radius exceeds one or the result is not finite.
///
/// # Example
///
/// ```
/// let angle = ricemath_astro_obs::platescale::diffraction_limit(5.5e-7_f64, 8.2)?;
/// assert!((angle - 8.180_712_685_324_116e-8).abs() < 1e-20);
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
pub fn diffraction_limit<T: Float>(wavelength: T, aperture: T) -> Result<T, Error> {
    check_positive("wavelength", wavelength)?;
    check_positive("aperture", aperture)?;
    let sine = T::AIRY_FIRST_ZERO * (wavelength / aperture);
    if sine > T::ONE {
        return Err(no_value("the sine of the diffraction angle exceeds one"));
    }
    value(sine.asin())
}
