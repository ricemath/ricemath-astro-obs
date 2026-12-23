//! The observer's sky: the zenith distance and the parallactic angle of an object from its hour
//! angle, declination and the latitude, and the hour angle at which an object reaches a given
//! zenith distance (for example the airmass limit of an observation).
//!
//! Row: `HORIZON-GEOMETRY`. Spec: `spec/horizon.yaml`. Fixture rows: `tests/fixtures/values.tsv`
//! (and the `_f32` twin), functions `zenith_distance`, `parallactic_angle` and
//! `hour_angle_at_zenith_distance`, variant `-`.
//!
//! Units and signs: radians; the hour angle is positive to the west (after the meridian
//! passage); latitude and declination positive to the north. The parallactic angle is the angle
//! at the object from the direction to the north celestial pole to the direction to the zenith,
//! positive when the object is west of the meridian, in `(-pi, pi]`.
//! `hour_angle_at_zenith_distance` gives the hour angle in `[0, pi]` (the object is at that
//! zenith distance at `+h` and `-h`).
//! [`zenith_distance_rate`] and [`parallactic_angle_rate`] differentiate these angles
//! per radian of westward hour angle, with the same signs. Their chain-rule forms
//! preserve the haversine geometry; multiply by the hour angle rate for rates per time.
//! Rate spec: `spec/horizonrate.yaml`; fixtures: `tests/data/horizonrate.tsv` and its `_f32` twin.
//!
//! Inputs, checked first in the order of the arguments: `hour_angle` finite; `declination` and
//! `latitude` finite in `[-T::FRAC_PI_2, T::FRAC_PI_2]`; `zenith` finite in `[0, T::PI]`.
//! `parallactic_angle`: both `atan2` arguments 0 (the object at the zenith or at the pole) gives
//! [`Error::NoValue`]. `hour_angle_at_zenith_distance`: the haversine of the hour angle below 0
//! or above 1 (the object never reaches the zenith distance, or is always beyond it) gives
//! [`Error::NoValue`].
//!
//! Methods (haversine forms; `hav(x) = sin^2(x / 2)`):
//!
//! ```text
//! zenith_distance   hav_z = sin^2((lat - dec) / 2) + cos lat cos dec sin^2(h / 2);
//!                   z = 2 asin(sqrt(min(hav_z, 1)))
//! parallactic_angle y = sin h cos lat;
//!                   x = sin(lat - dec) + 2 cos lat sin dec sin^2(h / 2);
//!                   q = atan2(y, x)
//! hour_angle_at_zenith_distance
//!                   d = lat - dec;
//!                   hav_h = sin((z + d) / 2) sin((z - d) / 2) / (cos lat cos dec);
//!                   h = 2 asin(sqrt(hav_h))
//! ```
//!
//! The textbook `acos(sin lat sin dec + cos lat cos dec cos h)` loses half the digits near the
//! zenith (the fixtures have `h = 1e-9` with `dec = lat`) and fails the bound; so does the
//! `tan lat` form of the parallactic angle near the pole. A float64 and a float32 mirror of the
//! methods met the bounds with a factor of 15 to spare. Tolerance: `k = 32` (`zenith_distance`,
//! `parallactic_angle`) and 64 (`hour_angle_at_zenith_distance`) times `eps` times the condition
//! scale. Fixture cases near a `NoValue` edge or near the wrap of the parallactic angle at `pi`
//! are left out.

use crate::error::{Error, check_closed, check_finite, no_value, value};
use crate::float::Float;

/// `sin^2(angle / 2)`, the haversine of `angle`.
fn haversine<T: Float>(angle: T) -> T {
    let sine = (angle * T::HALF).sin();
    sine * sine
}

/// True for `+0` and `-0` (the two `atan2` arguments are then both zero).
fn is_zero<T: Float>(v: T) -> bool {
    v.abs() <= T::ZERO
}

/// `declination` and `latitude` in `[-pi/2, pi/2]`, the bounds rounded to the type.
fn check_latitude_like<T: Float>(name: &'static str, angle: T) -> Result<(), Error> {
    check_closed(
        name,
        angle,
        -T::FRAC_PI_2,
        T::FRAC_PI_2,
        "must be finite and in [-pi/2, pi/2]",
    )
}

/// The shared inputs of [`zenith_distance`] and [`parallactic_angle`], in argument order.
fn check_sky<T: Float>(hour_angle: T, declination: T, latitude: T) -> Result<(), Error> {
    check_finite("hour_angle", hour_angle)?;
    check_latitude_like("declination", declination)?;
    check_latitude_like("latitude", latitude)
}

/// Returns how far an object is from straight overhead.
///
/// The zenith is the point straight overhead. Zenith distance is the angle from that point.
///
/// The zenith distance of an object at `hour_angle` and `declination`, from `latitude`.
///
/// Radians. The hour angle is positive to the west. With `hav(x) = sin^2(x / 2)`,
///
/// ```text
/// hav z = hav(latitude - declination) + cos(latitude) cos(declination) hav(hour_angle)
/// z = 2 asin(sqrt(min(hav z, 1)))
/// ```
///
/// `hour_angle` is finite. `declination` and `latitude` are finite and in `[-pi/2, pi/2]`
/// (`T::FRAC_PI_2`, rounded to the type).
///
/// # Usage
///
/// Use to find an object's angle from the zenith, for example before computing airmass;
/// use [`hour_angle_at_zenith_distance`] to solve for the observing time angle instead.
/// All inputs are radians: `hour_angle` is finite and positive westward;
/// `declination` and `latitude` are finite in `[-T::FRAC_PI_2, T::FRAC_PI_2]`, north positive.
/// The result is in `[0, T::PI]`. Do not confuse zenith distance with altitude;
/// objects below the horizon have distances outside the airmass functions' domains.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// [`Error::InvalidInput`] `"hour_angle"`, `"declination"` or `"latitude"` when an input is
/// outside its range; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::zenith_distance;
/// // At the zenith of the equator the distance is 0.
/// let z = zenith_distance(0.0_f64, 0.0, 0.0).unwrap();
/// assert_eq!(z, 0.0);
/// assert!(zenith_distance(0.0_f64, 0.0, 2.0).is_err());
/// ```
///
/// # How it fits
///
/// Pass the result to [`airmass_plane_parallel`](crate::airmass::airmass_plane_parallel),
/// [`airmass_spherical`](crate::airmass::airmass_spherical) or
/// [`airmass_exponential`](crate::chapman::airmass_exponential). To go the other way, from a wanted
/// zenith distance to a time, use
/// [`hour_angle_at_zenith_distance`]. Read about
/// [zenith](https://en.wikipedia.org/wiki/Zenith).
///
/// # See also
///
/// [`hour_angle_at_zenith_distance`]: inverse for hour angle; [`parallactic_angle`]: sky orientation;
/// [`airmass_spherical`](crate::airmass_spherical): airmass from zenith distance.
pub fn zenith_distance<T: Float>(hour_angle: T, declination: T, latitude: T) -> Result<T, Error> {
    check_sky(hour_angle, declination, latitude)?;
    let hav_z = haversine(latitude - declination)
        + latitude.cos() * declination.cos() * haversine(hour_angle);
    value(T::TWO * hav_z.min(T::ONE).sqrt().asin())
}

/// Returns how the up direction of the sky tilts at an object.
///
/// The parallactic angle is the tilt of the sky’s up direction at the object.
///
/// The parallactic angle of an object at `hour_angle` and `declination`, from `latitude`.
///
/// Radians, in `(-pi, pi]`: the angle at the object from the direction of the north celestial
/// pole to the direction of the zenith, positive when the object is west of the meridian.
///
/// ```text
/// y = sin(hour_angle) cos(latitude)
/// x = sin(latitude - declination) + 2 cos(latitude) sin(declination) sin^2(hour_angle / 2)
/// q = atan2(y, x)
/// ```
///
/// `hour_angle` is finite. `declination` and `latitude` are finite and in `[-pi/2, pi/2]`
/// (`T::FRAC_PI_2`, rounded to the type).
///
/// # Usage
///
/// Use for the orientation of the zenith direction relative to the north celestial pole
/// at the object; use [`zenith_distance`] for its distance from the zenith instead.
/// All inputs are radians: `hour_angle` is finite and positive westward;
/// `declination` and `latitude` are finite in `[-T::FRAC_PI_2, T::FRAC_PI_2]`, north positive.
/// The result is in `(-pi, pi]`. Do not treat it as azimuth; the direction is undefined
/// when both direction components vanish, including at the zenith.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// [`Error::InvalidInput`] `"hour_angle"`, `"declination"` or `"latitude"` when an input is
/// outside its range; [`Error::NoValue`] when both `atan2` arguments are 0 (the object is at
/// the zenith or at a pole, so the angle has no direction) or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::parallactic_angle;
/// // On the meridian, with the object south of the zenith, the angle is 0.
/// let q = parallactic_angle(0.0_f64, 0.0, 0.5).unwrap();
/// assert_eq!(q, 0.0);
/// assert!(parallactic_angle(f64::NAN, 0.0, 0.5).is_err());
/// ```
///
/// # How it fits
///
/// Use it with [`differential_refraction`](crate::refraction::differential_refraction): the air
/// splits colours along the line to the zenith. Find how high the object is with
/// [`zenith_distance`]. Read about [parallactic
/// angle](https://en.wikipedia.org/wiki/Parallactic_angle).
///
/// # See also
///
/// [`zenith_distance`]: angular distance from the zenith;
/// [`hour_angle_at_zenith_distance`]: hour angle of a selected zenith distance.
pub fn parallactic_angle<T: Float>(hour_angle: T, declination: T, latitude: T) -> Result<T, Error> {
    check_sky(hour_angle, declination, latitude)?;
    let y = hour_angle.sin() * latitude.cos();
    let x = (latitude - declination).sin()
        + T::TWO * latitude.cos() * declination.sin() * haversine(hour_angle);
    if is_zero(x) && is_zero(y) {
        return Err(no_value(
            "the object is at the zenith or at a pole, so the parallactic angle has no direction",
        ));
    }
    value(y.atan2(x))
}

/// Returns when an object reaches a zenith distance that you choose.
///
/// The zenith is the point straight overhead. Zenith distance is the angle from that point.
///
/// The hour angle in `[0, pi]` at which an object reaches the zenith distance `zenith`.
///
/// Radians. The object is at that zenith distance at `+h` and at `-h`. With `d` the latitude
/// minus the declination,
///
/// ```text
/// hav h = sin((zenith + d) / 2) sin((zenith - d) / 2) / (cos(latitude) cos(declination))
/// h = 2 asin(sqrt(hav h))
/// ```
///
/// `zenith` is finite and in `[0, pi]` (`T::PI`, rounded to the type). `declination` and
/// `latitude` are finite and in `[-pi/2, pi/2]` (`T::FRAC_PI_2`, rounded to the type).
///
/// # Usage
///
/// Use to find when an object reaches a selected zenith distance; use
/// [`zenith_distance`] to evaluate the distance at a known hour angle instead.
/// All inputs are finite radians: `zenith` is in `[0, T::PI]`; `declination` and
/// `latitude` are in `[-T::FRAC_PI_2, T::FRAC_PI_2]`, north positive.
/// The result `h` is in `[0, T::PI]`; crossings occur at both `+h` and `-h`.
/// A valid zenith distance need not be reachable from the given latitude.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// [`Error::InvalidInput`] `"zenith"`, `"declination"` or `"latitude"` when an input is outside
/// its range; [`Error::NoValue`] when the haversine of the hour angle is below 0 or above 1
/// (the object never reaches this zenith distance, or is always beyond it) or the result is not
/// finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::hour_angle_at_zenith_distance;
/// // An object at declination 0, seen from latitude 0.5, stands at zenith distance 0.5 on the meridian.
/// let h = hour_angle_at_zenith_distance(0.5_f64, 0.0, 0.5).unwrap();
/// assert_eq!(h, 0.0);
/// assert!(
///     hour_angle_at_zenith_distance(0.1_f64, -1.2, 0.6981).is_err()
/// );
/// ```
///
/// # How it fits
///
/// Find the zenith distance for a chosen airmass limit first. For the flat-sheet model of
/// [`airmass_plane_parallel`](crate::airmass::airmass_plane_parallel) it is `acos(1 / airmass)`.
/// Read about [spherical law of cosines](https://en.wikipedia.org/wiki/Spherical_law_of_cosines).
///
/// # See also
///
/// [`zenith_distance`]: evaluate the distance at an hour angle;
/// [`parallactic_angle`]: orientation at that hour angle.
pub fn hour_angle_at_zenith_distance<T: Float>(
    zenith: T,
    declination: T,
    latitude: T,
) -> Result<T, Error> {
    check_closed(
        "zenith",
        zenith,
        T::ZERO,
        T::PI,
        "must be finite and in [0, pi]",
    )?;
    check_latitude_like("declination", declination)?;
    check_latitude_like("latitude", latitude)?;
    let d = latitude - declination;
    let denominator = latitude.cos() * declination.cos();
    let hav_h = ((zenith + d) * T::HALF).sin() * ((zenith - d) * T::HALF).sin() / denominator;
    if hav_h < T::ZERO || hav_h > T::ONE {
        return Err(no_value(
            "the object never reaches this zenith distance, or is always beyond it",
        ));
    }
    value(T::TWO * hav_h.sqrt().asin())
}

/// Returns how fast the angle from straight overhead changes as the sky turns, for an object at a
/// given place.
///
/// The zenith is the point straight overhead. Zenith distance is the angle from that point.
///
/// Rate of zenith distance per radian of westward hour angle, `dz/dh`.
///
/// Differentiates the module's haversine form: `hav_z' / sqrt(hav_z (1 - hav_z))`,
/// where `hav_z' = cos(lat) cos(dec) sin(h/2) cos(h/2)`.
///
/// # Usage
///
/// All inputs are radians, with the signs and bounds of [`zenith_distance`].
/// Multiply by the hour angle rate to obtain a rate per unit time. Positive values
/// mean increasing zenith distance. The derivative is undefined at the zenith.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument: `hour_angle` must be
/// finite; `declination` and `latitude` must be finite in `[-T::FRAC_PI_2, T::FRAC_PI_2]`.
/// [`Error::NoValue`] means zero zenith distance or a nonfinite result, including
/// a vanishing denominator at the nadir.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::horizon::zenith_distance_rate;
/// assert_eq!(zenith_distance_rate(0.0_f64, 0.0, 0.5).unwrap(), 0.0);
/// assert!(zenith_distance_rate(0.0_f64, 0.5, 0.5).is_err());
/// ```
///
/// # How it fits
///
/// It is the rate form of [`zenith_distance`].
/// [`parallactic_angle_rate`] is the matching rate of the
/// turn of the field.
///
/// # See also
///
/// [`zenith_distance`], [`parallactic_angle_rate`].
pub fn zenith_distance_rate<T: Float>(
    hour_angle: T,
    declination: T,
    latitude: T,
) -> Result<T, Error> {
    check_sky(hour_angle, declination, latitude)?;
    let cosine_product = latitude.cos() * declination.cos();
    let half_hour = hour_angle * T::HALF;
    let sine = half_hour.sin();
    let hav_z = (haversine(latitude - declination) + cosine_product * sine * sine).min(T::ONE);
    if is_zero(hav_z) {
        return Err(no_value(
            "the zenith distance rate is undefined at the zenith",
        ));
    }
    value(cosine_product * sine * half_hour.cos() / (hav_z * (T::ONE - hav_z)).sqrt())
}

/// Returns how fast the picture turns on a telescope with an altitude and azimuth mount, as the sky
/// moves.
///
/// The parallactic angle is the tilt of the sky’s up direction at the object.
///
/// Rate of parallactic angle per radian of westward hour angle, `dq/dh`.
///
/// Differentiates the module's `atan2(y, x)` as `(x y' - y x') / (x^2 + y^2)`,
/// with `y' = cos(h) cos(lat)` and `x' = 2 cos(lat) sin(dec) sin(h/2) cos(h/2)`.
///
/// # Usage
///
/// All inputs are radians, with the signs and bounds of [`parallactic_angle`].
/// Multiply by the hour angle rate for alt-az field rotation per unit time.
/// This is the local derivative of the continuous angle, including across its
/// `atan2` branch cut; it is undefined when the direction components both vanish.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument: `hour_angle` must be
/// finite; `declination` and `latitude` must be finite in `[-T::FRAC_PI_2, T::FRAC_PI_2]`.
/// [`Error::NoValue`] means both `atan2` arguments are zero or the result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::horizon::parallactic_angle_rate;
/// assert!(parallactic_angle_rate(0.0_f64, 0.0, 0.5).unwrap() > 0.0);
/// assert!(parallactic_angle_rate(0.0_f64, 0.5, 0.5).is_err());
/// ```
///
/// # How it fits
///
/// It is the rate form of [`parallactic_angle`].
/// [`zenith_distance_rate`] is the matching change of the
/// zenith angle.
///
/// # See also
///
/// [`parallactic_angle`], [`zenith_distance_rate`].
pub fn parallactic_angle_rate<T: Float>(
    hour_angle: T,
    declination: T,
    latitude: T,
) -> Result<T, Error> {
    check_sky(hour_angle, declination, latitude)?;
    let cos_lat = latitude.cos();
    let half_hour = hour_angle * T::HALF;
    let sine = half_hour.sin();
    let factor = T::TWO * cos_lat * declination.sin();
    let y = hour_angle.sin() * cos_lat;
    let x = (latitude - declination).sin() + factor * sine * sine;
    if is_zero(x) && is_zero(y) {
        return Err(no_value("the parallactic angle rate has no direction"));
    }
    let dy = hour_angle.cos() * cos_lat;
    let dx = factor * sine * half_hour.cos();
    value((x * dy - y * dx) / (x * x + y * y))
}
