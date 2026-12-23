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

/// Returns how many radians of sky fit in one unit of length on the camera sensor.
///
/// The focal length is the distance from the lens or mirror to the sensor.
///
/// Returns the on-axis plate scale `1 / focal_length` in radians per length unit.
///
/// The focal length must be finite and greater than zero.
///
/// # Usage
///
/// Use for radians per unit length at the optical axis; `focal_length` is finite, `> 0`.
/// The result is per the same length unit, and is not in arcseconds.
/// For the angle of a finite length, use [`angular_size`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `focal_length` is not finite or not above zero,
/// or [`Error::NoValue`] if the reciprocal is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::plate_scale;
/// let scale = plate_scale(2.0_f64).unwrap();
/// assert_eq!(scale, 0.5); // Exact reciprocal.
/// ```
///
/// # How it fits
///
/// For a pixel or a whole sensor, use [`angular_size`] (exact for
/// a length centred on the axis). Pass the result with the pixel area to
/// [`magnitude_per_pixel`](crate::magnitude::magnitude_per_pixel). Read about [plate
/// scale](https://en.wikipedia.org/wiki/Plate_scale).
///
/// # See also
///
/// - [`angular_size`]: the exact angle of a finite centred length.
/// - [`focal_plane_angle`]: the field angle of an off-axis point.
pub fn plate_scale<T: Float>(focal_length: T) -> Result<T, Error> {
    check_positive("focal_length", focal_length)?;
    value(T::ONE / focal_length)
}

/// Returns how much sky a pixel or a sensor covers, when you know its size and the focal length.
///
/// The focal length is the distance from the lens or mirror to the sensor.
///
/// Returns the centred angular size `2 atan(size / (focal_length + focal_length))`.
///
/// The size must be finite and nonnegative; the focal length must be finite and positive.
///
/// # Usage
///
/// Use for the angle (radians) of a length centred on the axis, such as a pixel or detector
/// side. `size >= 0`, `focal_length > 0`, both in one length unit (do not mix mm and m).
/// For a point at a distance from the axis, use [`focal_plane_angle`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `size` is negative or not finite, or `focal_length`
/// is not finite or not above zero, or [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::angular_size;
/// let angle = angular_size(2.0_f64, 1.0).unwrap();
/// assert!((angle - core::f64::consts::FRAC_PI_2).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// The reverse step is [`size_from_angle`]. For a first
/// estimate, use [`plate_scale`]. Read about [plate
/// scale](https://en.wikipedia.org/wiki/Plate_scale).
///
/// # See also
///
/// - [`size_from_angle`]: the inverse.
/// - [`plate_scale`]: the small-angle factor at the axis.
/// - [`focal_plane_angle`]: measured from the axis to one point.
pub fn angular_size<T: Float>(size: T, focal_length: T) -> Result<T, Error> {
    check_closed("size", size, T::ZERO, T::MAX, "must be nonnegative")?;
    check_positive("focal_length", focal_length)?;
    value(T::TWO * (size / (focal_length + focal_length)).atan())
}

/// Returns how long a patch of sky is on the sensor, when you know the angle.
///
/// The focal length is the distance from the lens or mirror to the sensor.
///
/// Returns the centred focal-plane size `2 focal_length tan(angle / 2)`.
///
/// The angle must be finite in `[0, T::PI)`; the focal length must be finite and positive.
///
/// # Usage
///
/// Use for the length that a centred angle covers. `angle` is in radians (not degrees or
/// arcseconds) in `[0, pi)`; `focal_length > 0` sets the length unit of the result.
/// For a signed offset from the axis, use [`focal_plane_offset`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `angle` is not in `[0, pi)`, or `focal_length` is
/// not finite or not above zero, or [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::size_from_angle;
/// let size = size_from_angle(core::f64::consts::FRAC_PI_2, 1.0_f64).unwrap();
/// assert!((size - 2.0).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`angular_size`] to go the other way. For one point, not a
/// centred patch, use [`focal_plane_offset`]. Read about
/// [focal length](https://en.wikipedia.org/wiki/Focal_length).
///
/// # See also
///
/// - [`angular_size`]: the inverse.
/// - [`focal_plane_offset`]: measured from the axis to one point.
pub fn size_from_angle<T: Float>(angle: T, focal_length: T) -> Result<T, Error> {
    check_half_open("angle", angle, T::ZERO, T::PI, "must be in [0, pi)")?;
    check_positive("focal_length", focal_length)?;
    value(T::TWO * focal_length * (angle * T::HALF).tan())
}

/// Returns the angle in the sky of a point on the sensor, when you know how far it is from the
/// centre.
///
/// The focal length is the distance from the lens or mirror to the sensor.
///
/// Returns the field angle `atan2(offset, focal_length)` in radians.
///
/// The offset must be finite; the focal length must be finite and greater than zero.
///
/// # Usage
///
/// Use for the field angle (radians) of a point at a signed `offset` from the axis of a flat
/// focal plane. `offset` is finite; `focal_length > 0`, in the same length unit.
/// For the full width of a centred length, use [`angular_size`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `offset` is not finite, or `focal_length` is not
/// finite or not above zero, or [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::focal_plane_angle;
/// let angle = focal_plane_angle(2.0_f64, 2.0).unwrap();
/// assert!((angle - core::f64::consts::FRAC_PI_4).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// The reverse step is [`focal_plane_offset`]. For the full
/// size of a centred patch, use [`angular_size`]. Read about
/// [gnomonic](https://en.wikipedia.org/wiki/Gnomonic_projection).
///
/// # See also
///
/// - [`focal_plane_offset`]: the inverse.
/// - [`angular_size`]: the angle of a length centred on the axis.
pub fn focal_plane_angle<T: Float>(offset: T, focal_length: T) -> Result<T, Error> {
    check_finite("offset", offset)?;
    check_positive("focal_length", focal_length)?;
    value(offset.atan2(focal_length))
}

/// Returns where on the sensor a point of the sky lands, when you know its angle from the centre.
///
/// The focal length is the distance from the lens or mirror to the sensor.
///
/// Returns the signed focal-plane offset `focal_length tan(angle)`.
///
/// The angle must be finite with `|angle| < T::FRAC_PI_2`; the focal length must be
/// finite and greater than zero.
///
/// # Usage
///
/// Use for the signed distance from the axis at which a field angle falls in a flat focal
/// plane. `angle` is in radians (not degrees) with `|angle| < pi/2`; `focal_length > 0`.
/// For the length covered by a centred angle, use [`size_from_angle`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `angle` is not finite with `|angle| < pi/2`, or
/// `focal_length` is not finite or not above zero, or [`Error::NoValue`] if the result is
/// not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::focal_plane_offset;
/// let offset = focal_plane_offset(core::f64::consts::FRAC_PI_4, 2.0_f64).unwrap();
/// assert!((offset - 2.0).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`focal_plane_angle`] to go the other way. For a patch
/// centred on the axis, use [`size_from_angle`]. Read about
/// [gnomonic projection](https://en.wikipedia.org/wiki/Gnomonic_projection).
///
/// # See also
///
/// - [`focal_plane_angle`]: the inverse.
/// - [`size_from_angle`]: the full length of a centred angle.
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

/// Returns the smallest detail that a telescope can show, set by the wave nature of light.
///
/// The Airy pattern is the bright disc and dark rings that a perfect telescope makes from a star.
///
/// Returns the Airy first-dark-ring radius `asin(T::AIRY_FIRST_ZERO * wavelength / aperture)`.
///
/// The wavelength and aperture must both be finite and greater than zero, in the same unit.
/// The wavelength-to-aperture ratio is evaluated before multiplication by the Airy constant.
///
/// # Usage
///
/// Use for the angular radius (radians) of the first Airy dark ring of a circular aperture.
/// `wavelength` and `aperture` are `> 0` in one unit. Common mistakes: wavelength in nm with
/// aperture in m, or reading the radius as a diameter.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `wavelength` or `aperture` is not finite or not above
/// zero, or [`Error::NoValue`] if the sine of the radius is above one or not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::diffraction_limit;
/// let angle = diffraction_limit(5.5e-7_f64, 8.2).unwrap(); // Both in metres.
/// assert!((angle - 8.180_712_685_324_116e-8).abs() < 1e-20);
/// ```
///
/// # How it fits
///
/// Compare the result with the blur of the air from
/// [`seeing_fwhm_fried`](crate::seeing::seeing_fwhm_fried). For a simple rule of thumb for double
/// stars, use [`dawes_limit`](crate::seeing::dawes_limit). Read about [Airy
/// pattern](https://en.wikipedia.org/wiki/Airy_disk).
///
/// # See also
///
/// - [`plate_scale`]: converts a small focal-plane length to an angle.
/// - [`size_from_angle`]: the length that an angle covers.
pub fn diffraction_limit<T: Float>(wavelength: T, aperture: T) -> Result<T, Error> {
    check_positive("wavelength", wavelength)?;
    check_positive("aperture", aperture)?;
    let sine = T::AIRY_FIRST_ZERO * (wavelength / aperture);
    if sine > T::ONE {
        return Err(no_value("the sine of the diffraction angle exceeds one"));
    }
    value(sine.asin())
}
