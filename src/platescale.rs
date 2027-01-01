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
/// # References
/// - Method: `docs/methods/platescale.md#plate_scale` (kind: derived).
/// - No source text was read for this function.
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
/// The inputs are checked in argument order: the first invalid input is the one named.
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
/// # References
/// - Method: `docs/methods/platescale.md#angular_size` (kind: derived).
/// - No source text was read for this function.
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
/// The inputs are checked in argument order: the first invalid input is the one named.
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
/// # References
/// - Method: `docs/methods/platescale.md#size_from_angle` (kind: derived).
/// - No source text was read for this function.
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
/// The inputs are checked in argument order: the first invalid input is the one named.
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
/// # References
/// - Method: `docs/methods/platescale.md#focal_plane_angle` (kind: derived).
/// - No source text was read for this function.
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
/// The inputs are checked in argument order: the first invalid input is the one named.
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
/// # References
/// - Method: `docs/methods/platescale.md#focal_plane_offset` (kind: derived).
/// - No source text was read for this function.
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
/// The inputs are checked in argument order: the first invalid input is the one named.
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
/// # References
/// - Method: `docs/methods/platescale.md#diffraction_limit` (kind: derived).
/// - No source text was read for this function.
pub fn diffraction_limit<T: Float>(wavelength: T, aperture: T) -> Result<T, Error> {
    check_positive("wavelength", wavelength)?;
    check_positive("aperture", aperture)?;
    let sine = T::AIRY_FIRST_ZERO * (wavelength / aperture);
    if sine > T::ONE {
        return Err(no_value("the sine of the diffraction angle exceeds one"));
    }
    value(sine.asin())
}

use crate::uncertain::{
    Limit, Measured, Propagated, PropagationPolicy, Uncertain, UncertainError, narrow,
    propagate_with,
};

fn sqrt_complement_f64(v: f64) -> f64 {
    libm::sqrt((1.0 - v) * (1.0 + v))
}

fn plate_scale_core(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
    tolerant: bool,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "focal_length",
        lo: 0.0,
        hi: f64::INFINITY,
    }];
    const REASONS: [&str; 1] = ["no single finite slope with respect to focal_length"];
    let v = value;
    let x = plate_scale(v[0])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        plate_scale_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn plate_scale_gradient(v: [f64; 1]) -> [f64; 1] {
    [-1.0 / (v[0] * v[0])]
}

/// The plate scale, radians per unit length, of a focal length with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`plate_scale`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::plate_scale_propagate;
/// let p = plate_scale_propagate([1000.0], [0.001; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`plate_scale`] carries a standard deviation with each number.
///
/// # See also
///
/// [`plate_scale`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`plate_scale`].
pub fn plate_scale_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    plate_scale_core(value, std_dev, correlation, false)
}

/// The plate scale, radians per unit length, of a focal length with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`plate_scale`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::plate_scale_u;
/// let y = plate_scale_u(Measured::new(1000.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`plate_scale`] carries a standard deviation with each number.
///
/// # See also
///
/// [`plate_scale`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`plate_scale`].
pub fn plate_scale_u(focal_length: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    plate_scale_core([focal_length.value()], [focal_length.std_dev()], None, true).map(|p| p.output)
}

/// The plate scale, radians per unit length, of a focal length with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`plate_scale`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::plate_scale_u_f32;
/// let y = plate_scale_u_f32(Measured::new(1000.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`plate_scale`] carries a standard deviation with each number.
///
/// # See also
///
/// [`plate_scale`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`plate_scale`].
pub fn plate_scale_u_f32(focal_length: Measured<f32>) -> Result<Uncertain<f32>, UncertainError> {
    let x = plate_scale(focal_length.value())?;
    let p = plate_scale_core(
        [f64::from(focal_length.value())],
        [f64::from(focal_length.std_dev())],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn angular_size_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "size",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "focal_length",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to size",
        "no single finite slope with respect to focal_length",
    ];
    let v = value;
    let x = angular_size(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        angular_size_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn angular_size_gradient(v: [f64; 2]) -> [f64; 2] {
    {
        let w = v[0] / (v[1] + v[1]);
        let d = 1.0 + w * w;
        [1.0 / (v[1] * d), -v[0] / (v[1] * v[1] * d)]
    }
}

/// The angle that a size at the focal plane covers with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`angular_size`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::angular_size_propagate;
/// let p = angular_size_propagate([10.0, 1000.0], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`angular_size`] carries a standard deviation with each number.
///
/// # See also
///
/// [`angular_size`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`angular_size`].
pub fn angular_size_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    angular_size_core(value, std_dev, correlation, false)
}

/// The angle that a size at the focal plane covers with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`angular_size`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::angular_size_u;
/// let y = angular_size_u(Measured::new(10.0, 0.001).unwrap(), Measured::new(1000.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`angular_size`] carries a standard deviation with each number.
///
/// # See also
///
/// [`angular_size`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`angular_size`].
pub fn angular_size_u(
    size: Measured<f64>,
    focal_length: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    angular_size_core(
        [size.value(), focal_length.value()],
        [size.std_dev(), focal_length.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The angle that a size at the focal plane covers with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`angular_size`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::angular_size_u_f32;
/// let y = angular_size_u_f32(Measured::new(10.0, 0.001).unwrap(), Measured::new(1000.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`angular_size`] carries a standard deviation with each number.
///
/// # See also
///
/// [`angular_size`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`angular_size`].
pub fn angular_size_u_f32(
    size: Measured<f32>,
    focal_length: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = angular_size(size.value(), focal_length.value())?;
    let p = angular_size_core(
        [f64::from(size.value()), f64::from(focal_length.value())],
        [f64::from(size.std_dev()), f64::from(focal_length.std_dev())],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn size_from_angle_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "angle",
            lo: 0.0,
            hi: core::f64::consts::PI,
        },
        Limit {
            name: "focal_length",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to angle",
        "no single finite slope with respect to focal_length",
    ];
    let v = value;
    let x = size_from_angle(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        size_from_angle_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn size_from_angle_gradient(v: [f64; 2]) -> [f64; 2] {
    {
        let t = (v[0] * 0.5).tan();
        [v[1] * (1.0 + t * t), 2.0 * t]
    }
}

/// The size at the focal plane that an angle covers with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`size_from_angle`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::size_from_angle_propagate;
/// let p = size_from_angle_propagate([0.01, 1000.0], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`size_from_angle`] carries a standard deviation with each number.
///
/// # See also
///
/// [`size_from_angle`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`size_from_angle`].
pub fn size_from_angle_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    size_from_angle_core(value, std_dev, correlation, false)
}

/// The size at the focal plane that an angle covers with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`size_from_angle`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::size_from_angle_u;
/// let y = size_from_angle_u(Measured::new(0.01, 0.001).unwrap(), Measured::new(1000.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`size_from_angle`] carries a standard deviation with each number.
///
/// # See also
///
/// [`size_from_angle`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`size_from_angle`].
pub fn size_from_angle_u(
    angle: Measured<f64>,
    focal_length: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    size_from_angle_core(
        [angle.value(), focal_length.value()],
        [angle.std_dev(), focal_length.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The size at the focal plane that an angle covers with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`size_from_angle`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::size_from_angle_u_f32;
/// let y = size_from_angle_u_f32(Measured::new(0.01, 0.001).unwrap(), Measured::new(1000.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`size_from_angle`] carries a standard deviation with each number.
///
/// # See also
///
/// [`size_from_angle`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`size_from_angle`].
pub fn size_from_angle_u_f32(
    angle: Measured<f32>,
    focal_length: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = size_from_angle(angle.value(), focal_length.value())?;
    let p = size_from_angle_core(
        [f64::from(angle.value()), f64::from(focal_length.value())],
        [
            f64::from(angle.std_dev()),
            f64::from(focal_length.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn focal_plane_angle_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "offset",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "focal_length",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to offset",
        "no single finite slope with respect to focal_length",
    ];
    let v = value;
    let x = focal_plane_angle(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        focal_plane_angle_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn focal_plane_angle_gradient(v: [f64; 2]) -> [f64; 2] {
    {
        let d = v[0] * v[0] + v[1] * v[1];
        [v[1] / d, -v[0] / d]
    }
}

/// The angle of an offset in the focal plane with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`focal_plane_angle`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::focal_plane_angle_propagate;
/// let p = focal_plane_angle_propagate([10.0, 1000.0], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`focal_plane_angle`] carries a standard deviation with each number.
///
/// # See also
///
/// [`focal_plane_angle`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`focal_plane_angle`].
pub fn focal_plane_angle_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    focal_plane_angle_core(value, std_dev, correlation, false)
}

/// The angle of an offset in the focal plane with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`focal_plane_angle`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::focal_plane_angle_u;
/// let y = focal_plane_angle_u(Measured::new(10.0, 0.001).unwrap(), Measured::new(1000.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`focal_plane_angle`] carries a standard deviation with each number.
///
/// # See also
///
/// [`focal_plane_angle`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`focal_plane_angle`].
pub fn focal_plane_angle_u(
    offset: Measured<f64>,
    focal_length: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    focal_plane_angle_core(
        [offset.value(), focal_length.value()],
        [offset.std_dev(), focal_length.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The angle of an offset in the focal plane with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`focal_plane_angle`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::focal_plane_angle_u_f32;
/// let y = focal_plane_angle_u_f32(Measured::new(10.0, 0.001).unwrap(), Measured::new(1000.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`focal_plane_angle`] carries a standard deviation with each number.
///
/// # See also
///
/// [`focal_plane_angle`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`focal_plane_angle`].
pub fn focal_plane_angle_u_f32(
    offset: Measured<f32>,
    focal_length: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = focal_plane_angle(offset.value(), focal_length.value())?;
    let p = focal_plane_angle_core(
        [f64::from(offset.value()), f64::from(focal_length.value())],
        [
            f64::from(offset.std_dev()),
            f64::from(focal_length.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn focal_plane_offset_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "angle",
            lo: -core::f64::consts::FRAC_PI_2,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "focal_length",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to angle",
        "no single finite slope with respect to focal_length",
    ];
    let v = value;
    let x = focal_plane_offset(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        focal_plane_offset_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn focal_plane_offset_gradient(v: [f64; 2]) -> [f64; 2] {
    {
        let t = v[0].tan();
        [v[1] * (1.0 + t * t), t]
    }
}

/// The offset in the focal plane of an angle with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`focal_plane_offset`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::focal_plane_offset_propagate;
/// let p = focal_plane_offset_propagate([0.01, 1000.0], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`focal_plane_offset`] carries a standard deviation with each number.
///
/// # See also
///
/// [`focal_plane_offset`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`focal_plane_offset`].
pub fn focal_plane_offset_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    focal_plane_offset_core(value, std_dev, correlation, false)
}

/// The offset in the focal plane of an angle with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`focal_plane_offset`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::focal_plane_offset_u;
/// let y = focal_plane_offset_u(Measured::new(0.01, 0.001).unwrap(), Measured::new(1000.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`focal_plane_offset`] carries a standard deviation with each number.
///
/// # See also
///
/// [`focal_plane_offset`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`focal_plane_offset`].
pub fn focal_plane_offset_u(
    angle: Measured<f64>,
    focal_length: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    focal_plane_offset_core(
        [angle.value(), focal_length.value()],
        [angle.std_dev(), focal_length.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The offset in the focal plane of an angle with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`focal_plane_offset`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::focal_plane_offset_u_f32;
/// let y = focal_plane_offset_u_f32(Measured::new(0.01, 0.001).unwrap(), Measured::new(1000.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`focal_plane_offset`] carries a standard deviation with each number.
///
/// # See also
///
/// [`focal_plane_offset`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`focal_plane_offset`].
pub fn focal_plane_offset_u_f32(
    angle: Measured<f32>,
    focal_length: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = focal_plane_offset(angle.value(), focal_length.value())?;
    let p = focal_plane_offset_core(
        [f64::from(angle.value()), f64::from(focal_length.value())],
        [
            f64::from(angle.std_dev()),
            f64::from(focal_length.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn diffraction_limit_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "wavelength",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "aperture",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to wavelength",
        "no single finite slope with respect to aperture",
    ];
    let v = value;
    let x = diffraction_limit(v[0], v[1])?;
    let edge = {
        let v = value;
        let sd = std_dev;
        let k = <f64 as Float>::AIRY_FIRST_ZERO;
        (
            k * (v[0] / v[1]),
            (k / v[1]).abs() * sd[0] + (k * v[0] / (v[1] * v[1])).abs() * sd[1],
        )
    };
    let extra = (edge.0 + 2.0 * edge.1 > 1.0).then_some("wavelength");
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra,
        },
        x,
        diffraction_limit_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn diffraction_limit_gradient(v: [f64; 2]) -> [f64; 2] {
    {
        let k = <f64 as Float>::AIRY_FIRST_ZERO;
        let r = sqrt_complement_f64(k * (v[0] / v[1]));
        [(k / v[1]) / r, -(k * v[0] / (v[1] * v[1])) / r]
    }
}

/// The diffraction limit angle of a wavelength and an aperture with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`diffraction_limit`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::diffraction_limit_propagate;
/// let p = diffraction_limit_propagate([5.5e-7, 0.1], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`diffraction_limit`] carries a standard deviation with each number.
///
/// # See also
///
/// [`diffraction_limit`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`diffraction_limit`].
pub fn diffraction_limit_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    diffraction_limit_core(value, std_dev, correlation, false)
}

/// The diffraction limit angle of a wavelength and an aperture with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`diffraction_limit`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::diffraction_limit_u;
/// let y = diffraction_limit_u(Measured::new(5.5e-7, 0.001).unwrap(), Measured::new(0.1, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`diffraction_limit`] carries a standard deviation with each number.
///
/// # See also
///
/// [`diffraction_limit`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`diffraction_limit`].
pub fn diffraction_limit_u(
    wavelength: Measured<f64>,
    aperture: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    diffraction_limit_core(
        [wavelength.value(), aperture.value()],
        [wavelength.std_dev(), aperture.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The diffraction limit angle of a wavelength and an aperture with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`diffraction_limit`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::platescale::diffraction_limit_u_f32;
/// let y = diffraction_limit_u_f32(Measured::new(5.5e-7, 0.001).unwrap(), Measured::new(0.1, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`diffraction_limit`] carries a standard deviation with each number.
///
/// # See also
///
/// [`diffraction_limit`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`diffraction_limit`].
pub fn diffraction_limit_u_f32(
    wavelength: Measured<f32>,
    aperture: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = diffraction_limit(wavelength.value(), aperture.value())?;
    let p = diffraction_limit_core(
        [f64::from(wavelength.value()), f64::from(aperture.value())],
        [
            f64::from(wavelength.std_dev()),
            f64::from(aperture.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

#[rustfmt::skip]
#[path = "generated/platescale.rs"]
mod forms;
pub use forms::*;
