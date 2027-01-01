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
/// The inputs are checked in argument order: the first invalid input is the one named.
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
/// # References
/// - Method: `docs/methods/horizon.md#zenith_distance` (kind: derived).
/// - No source text was read for this function.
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
/// The inputs are checked in argument order: the first invalid input is the one named.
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
/// # References
/// - Method: `docs/methods/horizon.md#parallactic_angle` (kind: derived).
/// - No source text was read for this function.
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
/// The inputs are checked in argument order: the first invalid input is the one named.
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
/// # References
/// - Method: `docs/methods/horizon.md#hour_angle_at_zenith_distance` (kind: derived).
/// - No source text was read for this function.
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
/// # References
/// - Method: `docs/methods/horizon.md#zenith_distance_rate` (kind: derived).
/// - No source text was read for this function.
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
/// # References
/// - Method: `docs/methods/horizon.md#parallactic_angle_rate` (kind: derived).
/// - No source text was read for this function.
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

use crate::uncertain::{
    Limit, Measured, Propagated, PropagationPolicy, Unavailable, Uncertain, UncertainError, narrow,
    propagate_with,
};

fn hav(x: f64) -> f64 {
    let s = libm::sin(x * 0.5);
    s * s
}

fn pick(a: &[f64; 3], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(0.0)
}

/// The two terms of the parallactic angle, `(y, x)`, in `f64`.
fn para_xy(v: [f64; 3]) -> (f64, f64) {
    let y = libm::sin(v[0]) * libm::cos(v[2]);
    let x = libm::sin(v[2] - v[1]) + 2.0 * libm::cos(v[2]) * libm::sin(v[1]) * hav(v[0]);
    (y, x)
}

/// The partial derivatives of `x` and `y` of [`para_xy`] with respect to the three inputs.
fn para_xy_partials(v: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let (sh, ch) = (libm::sin(v[0]), libm::cos(v[0]));
    let (sd, cd) = (libm::sin(v[1]), libm::cos(v[1]));
    let (sl, cl) = (libm::sin(v[2]), libm::cos(v[2]));
    let cdiff = libm::cos(v[2] - v[1]);
    let hh = hav(v[0]);
    let yt = [ch * cl, 0.0, -sh * sl];
    let xt = [
        cl * sd * sh,
        -cdiff + 2.0 * cl * cd * hh,
        cdiff - 2.0 * sl * sd * hh,
    ];
    (xt, yt)
}

/// The haversine of the hour angle at a zenith distance, and its partial derivatives.
fn hh_parts(v: [f64; 3]) -> (f64, [f64; 3]) {
    let d = v[2] - v[1];
    let big_d = libm::cos(v[2]) * libm::cos(v[1]);
    let hh = libm::sin(f64::midpoint(v[0], d)) * libm::sin(f64::midpoint(v[0], -d)) / big_d;
    let dh = [
        libm::sin(v[0]) / (2.0 * big_d),
        libm::sin(d) / (2.0 * big_d) + hh * libm::cos(v[2]) * libm::sin(v[1]) / big_d,
        -libm::sin(d) / (2.0 * big_d) + hh * libm::sin(v[2]) * libm::cos(v[1]) / big_d,
    ];
    (hh, dh)
}

/// The slope of the zenith distance, the parallactic angle and their rates depends on the
/// direction at the zenith and at its opposite point: no single slope within 2 standard
/// deviations of the position of either.
fn zenith_guard(v: [f64; 3], s: [f64; 3]) -> Result<(), UncertainError> {
    let pos =
        libm::cos(v[2]) * libm::cos(v[1]) * libm::fabs(s[0]) + libm::fabs(s[1]) + libm::fabs(s[2]);
    if !(pos > 0.0 && pos.is_finite()) {
        return Ok(());
    }
    let Ok(z) = zenith_distance::<f64>(v[0], v[1], v[2]) else {
        return Ok(());
    };
    if z <= 2.0 * pos || core::f64::consts::PI - z <= 2.0 * pos {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "no single slope for hour_angle, declination, latitude within 2 standard deviations of the zenith or of its opposite point",
        }));
    }
    Ok(())
}

/// The slope of the hour angle is infinite where the haversine reaches 0 or 1, at the edge of its
/// range: a nominal point within 2 standard deviations of that edge gives the result with a
/// `near_limit` warning.
fn hh_edge(v: [f64; 3], s: [f64; 3]) -> Option<&'static str> {
    let (hh, dh) = hh_parts(v);
    let sig = libm::fabs(dh[0] * s[0]) + libm::fabs(dh[1] * s[1]) + libm::fabs(dh[2] * s[2]);
    if sig > 0.0 && (hh - 2.0 * sig < 0.0 || hh + 2.0 * sig > 1.0) {
        Some("zenith")
    } else {
        None
    }
}

fn zenith_distance_core(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
    tolerant: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    const LIMITS: [Limit; 3] = [
        Limit {
            name: "hour_angle",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "declination",
            lo: -core::f64::consts::FRAC_PI_2,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "latitude",
            lo: -core::f64::consts::FRAC_PI_2,
            hi: core::f64::consts::FRAC_PI_2,
        },
    ];
    const REASONS: [&str; 3] = [
        "no single finite slope with respect to hour_angle",
        "no single finite slope with respect to declination",
        "no single finite slope with respect to latitude",
    ];
    let v = value;
    let x = zenith_distance(v[0], v[1], v[2])?;
    zenith_guard(value, std_dev)?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        zenith_distance_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn zenith_distance_gradient(v: [f64; 3]) -> [f64; 3] {
    let d = v[2] - v[1];
    let cc = libm::cos(v[2]) * libm::cos(v[1]);
    let hh = hav(v[0]);
    let h = hav(d) + cc * hh;
    let q = 1.0 / libm::sqrt(h * (1.0 - h));
    [
        q * cc * libm::sin(v[0]) * 0.5,
        q * (-libm::sin(d) * 0.5 - libm::cos(v[2]) * libm::sin(v[1]) * hh),
        q * (libm::sin(d) * 0.5 - libm::sin(v[2]) * libm::cos(v[1]) * hh),
    ]
}

/// The zenith distance of an object with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`zenith_distance`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::zenith_distance_propagate;
/// let p = zenith_distance_propagate([0.3, 0.2, 0.5], [0.001; 3], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # How it fits
///
/// This form of [`zenith_distance`] carries a standard deviation with each number.
///
/// # See also
///
/// [`zenith_distance`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`zenith_distance`].
pub fn zenith_distance_propagate(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    zenith_distance_core(value, std_dev, correlation, false)
}

/// The zenith distance of an object with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`zenith_distance`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::zenith_distance_u;
/// let y = zenith_distance_u(Measured::new(0.3, 0.001).unwrap(), Measured::new(0.2, 0.001).unwrap(), Measured::new(0.5, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`zenith_distance`] carries a standard deviation with each number.
///
/// # See also
///
/// [`zenith_distance`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`zenith_distance`].
pub fn zenith_distance_u(
    hour_angle: Measured<f64>,
    declination: Measured<f64>,
    latitude: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    zenith_distance_core(
        [hour_angle.value(), declination.value(), latitude.value()],
        [
            hour_angle.std_dev(),
            declination.std_dev(),
            latitude.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The zenith distance of an object with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`zenith_distance`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::zenith_distance_u_f32;
/// let y = zenith_distance_u_f32(Measured::new(0.3, 0.001).unwrap(), Measured::new(0.2, 0.001).unwrap(), Measured::new(0.5, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`zenith_distance`] carries a standard deviation with each number.
///
/// # See also
///
/// [`zenith_distance`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`zenith_distance`].
pub fn zenith_distance_u_f32(
    hour_angle: Measured<f32>,
    declination: Measured<f32>,
    latitude: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = zenith_distance(hour_angle.value(), declination.value(), latitude.value())?;
    let p = zenith_distance_core(
        [
            f64::from(hour_angle.value()),
            f64::from(declination.value()),
            f64::from(latitude.value()),
        ],
        [
            f64::from(hour_angle.std_dev()),
            f64::from(declination.std_dev()),
            f64::from(latitude.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn parallactic_angle_core(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
    tolerant: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    const LIMITS: [Limit; 3] = [
        Limit {
            name: "hour_angle",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "declination",
            lo: -core::f64::consts::FRAC_PI_2,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "latitude",
            lo: -core::f64::consts::FRAC_PI_2,
            hi: core::f64::consts::FRAC_PI_2,
        },
    ];
    const REASONS: [&str; 3] = [
        "no single finite slope with respect to hour_angle",
        "no single finite slope with respect to declination",
        "no single finite slope with respect to latitude",
    ];
    let v = value;
    let x = parallactic_angle(v[0], v[1], v[2])?;
    zenith_guard(value, std_dev)?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        parallactic_angle_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn parallactic_angle_gradient(v: [f64; 3]) -> [f64; 3] {
    let (y, x) = para_xy(v);
    let r2 = x * x + y * y;
    let (xt, yt) = para_xy_partials(v);
    let part = |a: usize| (x * pick(&yt, a) - y * pick(&xt, a)) / r2;
    [part(0), part(1), part(2)]
}

/// The parallactic angle of an object with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`parallactic_angle`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::parallactic_angle_propagate;
/// let p = parallactic_angle_propagate([0.3, 0.2, 0.5], [0.001; 3], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # How it fits
///
/// This form of [`parallactic_angle`] carries a standard deviation with each number.
///
/// # See also
///
/// [`parallactic_angle`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`parallactic_angle`].
pub fn parallactic_angle_propagate(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    parallactic_angle_core(value, std_dev, correlation, false)
}

/// The parallactic angle of an object with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`parallactic_angle`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::parallactic_angle_u;
/// let y = parallactic_angle_u(Measured::new(0.3, 0.001).unwrap(), Measured::new(0.2, 0.001).unwrap(), Measured::new(0.5, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`parallactic_angle`] carries a standard deviation with each number.
///
/// # See also
///
/// [`parallactic_angle`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`parallactic_angle`].
pub fn parallactic_angle_u(
    hour_angle: Measured<f64>,
    declination: Measured<f64>,
    latitude: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    parallactic_angle_core(
        [hour_angle.value(), declination.value(), latitude.value()],
        [
            hour_angle.std_dev(),
            declination.std_dev(),
            latitude.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The parallactic angle of an object with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`parallactic_angle`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::parallactic_angle_u_f32;
/// let y = parallactic_angle_u_f32(Measured::new(0.3, 0.001).unwrap(), Measured::new(0.2, 0.001).unwrap(), Measured::new(0.5, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`parallactic_angle`] carries a standard deviation with each number.
///
/// # See also
///
/// [`parallactic_angle`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`parallactic_angle`].
pub fn parallactic_angle_u_f32(
    hour_angle: Measured<f32>,
    declination: Measured<f32>,
    latitude: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = parallactic_angle(hour_angle.value(), declination.value(), latitude.value())?;
    let p = parallactic_angle_core(
        [
            f64::from(hour_angle.value()),
            f64::from(declination.value()),
            f64::from(latitude.value()),
        ],
        [
            f64::from(hour_angle.std_dev()),
            f64::from(declination.std_dev()),
            f64::from(latitude.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn hour_angle_at_zenith_distance_core(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
    tolerant: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    const LIMITS: [Limit; 3] = [
        Limit {
            name: "zenith",
            lo: 0.0,
            hi: core::f64::consts::PI,
        },
        Limit {
            name: "declination",
            lo: -core::f64::consts::FRAC_PI_2,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "latitude",
            lo: -core::f64::consts::FRAC_PI_2,
            hi: core::f64::consts::FRAC_PI_2,
        },
    ];
    const REASONS: [&str; 3] = [
        "no single finite slope with respect to zenith",
        "no single finite slope with respect to declination",
        "no single finite slope with respect to latitude",
    ];
    let v = value;
    let x = hour_angle_at_zenith_distance(v[0], v[1], v[2])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: hh_edge(value, std_dev),
        },
        x,
        hour_angle_at_zenith_distance_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn hour_angle_at_zenith_distance_gradient(v: [f64; 3]) -> [f64; 3] {
    let (hh, dh) = hh_parts(v);
    let q = 1.0 / libm::sqrt(hh * (1.0 - hh));
    [q * pick(&dh, 0), q * pick(&dh, 1), q * pick(&dh, 2)]
}

/// The hour angle at which an object has a given zenith distance with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`hour_angle_at_zenith_distance`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::hour_angle_at_zenith_distance_propagate;
/// let p = hour_angle_at_zenith_distance_propagate([1.0, 0.2, 0.5], [0.001; 3], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # How it fits
///
/// This form of [`hour_angle_at_zenith_distance`] carries a standard deviation with each number.
///
/// # See also
///
/// [`hour_angle_at_zenith_distance`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`hour_angle_at_zenith_distance`].
pub fn hour_angle_at_zenith_distance_propagate(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    hour_angle_at_zenith_distance_core(value, std_dev, correlation, false)
}

/// The hour angle at which an object has a given zenith distance with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`hour_angle_at_zenith_distance`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::hour_angle_at_zenith_distance_u;
/// let y = hour_angle_at_zenith_distance_u(Measured::new(1.0, 0.001).unwrap(), Measured::new(0.2, 0.001).unwrap(), Measured::new(0.5, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`hour_angle_at_zenith_distance`] carries a standard deviation with each number.
///
/// # See also
///
/// [`hour_angle_at_zenith_distance`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`hour_angle_at_zenith_distance`].
pub fn hour_angle_at_zenith_distance_u(
    zenith: Measured<f64>,
    declination: Measured<f64>,
    latitude: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    hour_angle_at_zenith_distance_core(
        [zenith.value(), declination.value(), latitude.value()],
        [zenith.std_dev(), declination.std_dev(), latitude.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The hour angle at which an object has a given zenith distance with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`hour_angle_at_zenith_distance`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::hour_angle_at_zenith_distance_u_f32;
/// let y = hour_angle_at_zenith_distance_u_f32(Measured::new(1.0, 0.001).unwrap(), Measured::new(0.2, 0.001).unwrap(), Measured::new(0.5, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`hour_angle_at_zenith_distance`] carries a standard deviation with each number.
///
/// # See also
///
/// [`hour_angle_at_zenith_distance`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`hour_angle_at_zenith_distance`].
pub fn hour_angle_at_zenith_distance_u_f32(
    zenith: Measured<f32>,
    declination: Measured<f32>,
    latitude: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = hour_angle_at_zenith_distance(zenith.value(), declination.value(), latitude.value())?;
    let p = hour_angle_at_zenith_distance_core(
        [
            f64::from(zenith.value()),
            f64::from(declination.value()),
            f64::from(latitude.value()),
        ],
        [
            f64::from(zenith.std_dev()),
            f64::from(declination.std_dev()),
            f64::from(latitude.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn zenith_distance_rate_core(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
    tolerant: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    const LIMITS: [Limit; 3] = [
        Limit {
            name: "hour_angle",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "declination",
            lo: -core::f64::consts::FRAC_PI_2,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "latitude",
            lo: -core::f64::consts::FRAC_PI_2,
            hi: core::f64::consts::FRAC_PI_2,
        },
    ];
    const REASONS: [&str; 3] = [
        "no single finite slope with respect to hour_angle",
        "no single finite slope with respect to declination",
        "no single finite slope with respect to latitude",
    ];
    let v = value;
    let x = zenith_distance_rate(v[0], v[1], v[2])?;
    zenith_guard(value, std_dev)?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        zenith_distance_rate_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn zenith_distance_rate_gradient(v: [f64; 3]) -> [f64; 3] {
    let cc = libm::cos(v[2]) * libm::cos(v[1]);
    let d = v[2] - v[1];
    let hh = hav(v[0]);
    let h = (hav(d) + cc * hh).min(1.0);
    let q = libm::sqrt(h * (1.0 - h));
    let (sh, ch) = (libm::sin(v[0]), libm::cos(v[0]));
    let dh = [
        cc * sh * 0.5,
        -libm::sin(d) * 0.5 - libm::cos(v[2]) * libm::sin(v[1]) * hh,
        libm::sin(d) * 0.5 - libm::sin(v[2]) * libm::cos(v[1]) * hh,
    ];
    let dc = [
        0.0,
        -libm::cos(v[2]) * libm::sin(v[1]),
        -libm::sin(v[2]) * libm::cos(v[1]),
    ];
    let dsc = [ch * 0.5, 0.0, 0.0];
    let r = cc * sh * 0.5 / q;
    let part = |a: usize| {
        (pick(&dc, a) * sh * 0.5 + cc * pick(&dsc, a)) / q
            - r * (1.0 - 2.0 * h) / (2.0 * q * q) * pick(&dh, a)
    };
    [part(0), part(1), part(2)]
}

/// The rate of change of the zenith distance with the hour angle with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`zenith_distance_rate`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::zenith_distance_rate_propagate;
/// let p = zenith_distance_rate_propagate([0.3, 0.2, 0.5], [0.001; 3], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # How it fits
///
/// This form of [`zenith_distance_rate`] carries a standard deviation with each number.
///
/// # See also
///
/// [`zenith_distance_rate`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`zenith_distance_rate`].
pub fn zenith_distance_rate_propagate(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    zenith_distance_rate_core(value, std_dev, correlation, false)
}

/// The rate of change of the zenith distance with the hour angle with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`zenith_distance_rate`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::zenith_distance_rate_u;
/// let y = zenith_distance_rate_u(Measured::new(0.3, 0.001).unwrap(), Measured::new(0.2, 0.001).unwrap(), Measured::new(0.5, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`zenith_distance_rate`] carries a standard deviation with each number.
///
/// # See also
///
/// [`zenith_distance_rate`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`zenith_distance_rate`].
pub fn zenith_distance_rate_u(
    hour_angle: Measured<f64>,
    declination: Measured<f64>,
    latitude: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    zenith_distance_rate_core(
        [hour_angle.value(), declination.value(), latitude.value()],
        [
            hour_angle.std_dev(),
            declination.std_dev(),
            latitude.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The rate of change of the zenith distance with the hour angle with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`zenith_distance_rate`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::zenith_distance_rate_u_f32;
/// let y = zenith_distance_rate_u_f32(Measured::new(0.3, 0.001).unwrap(), Measured::new(0.2, 0.001).unwrap(), Measured::new(0.5, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`zenith_distance_rate`] carries a standard deviation with each number.
///
/// # See also
///
/// [`zenith_distance_rate`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`zenith_distance_rate`].
pub fn zenith_distance_rate_u_f32(
    hour_angle: Measured<f32>,
    declination: Measured<f32>,
    latitude: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = zenith_distance_rate(hour_angle.value(), declination.value(), latitude.value())?;
    let p = zenith_distance_rate_core(
        [
            f64::from(hour_angle.value()),
            f64::from(declination.value()),
            f64::from(latitude.value()),
        ],
        [
            f64::from(hour_angle.std_dev()),
            f64::from(declination.std_dev()),
            f64::from(latitude.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn parallactic_angle_rate_core(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
    tolerant: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    const LIMITS: [Limit; 3] = [
        Limit {
            name: "hour_angle",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "declination",
            lo: -core::f64::consts::FRAC_PI_2,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "latitude",
            lo: -core::f64::consts::FRAC_PI_2,
            hi: core::f64::consts::FRAC_PI_2,
        },
    ];
    const REASONS: [&str; 3] = [
        "no single finite slope with respect to hour_angle",
        "no single finite slope with respect to declination",
        "no single finite slope with respect to latitude",
    ];
    let v = value;
    let x = parallactic_angle_rate(v[0], v[1], v[2])?;
    zenith_guard(value, std_dev)?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        parallactic_angle_rate_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn parallactic_angle_rate_gradient(v: [f64; 3]) -> [f64; 3] {
    let (y, x) = para_xy(v);
    let (xt, yt) = para_xy_partials(v);
    let cl = libm::cos(v[2]);
    let (sh, ch) = (libm::sin(v[0]), libm::cos(v[0]));
    let (sd, cd) = (libm::sin(v[1]), libm::cos(v[1]));
    let sl = libm::sin(v[2]);
    let yp = ch * cl;
    let xp = cl * sd * sh;
    let ypt = [-sh * cl, -ch * sl, 0.0];
    let xpt = [cl * sd * ch, -sl * sd * sh, cl * cd * sh];
    let n = x * yp - y * xp;
    let r2 = x * x + y * y;
    let part = |i: usize| {
        let nt = pick(&xt, i) * yp + x * pick(&ypt, i) - pick(&yt, i) * xp - y * pick(&xpt, i);
        let dt = 2.0 * (x * pick(&xt, i) + y * pick(&yt, i));
        nt / r2 - n * dt / (r2 * r2)
    };
    [part(0), part(1), part(2)]
}

/// The rate of change of the parallactic angle with the hour angle with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`parallactic_angle_rate`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::parallactic_angle_rate_propagate;
/// let p = parallactic_angle_rate_propagate([0.3, 0.2, 0.5], [0.001; 3], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # How it fits
///
/// This form of [`parallactic_angle_rate`] carries a standard deviation with each number.
///
/// # See also
///
/// [`parallactic_angle_rate`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`parallactic_angle_rate`].
pub fn parallactic_angle_rate_propagate(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    parallactic_angle_rate_core(value, std_dev, correlation, false)
}

/// The rate of change of the parallactic angle with the hour angle with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`parallactic_angle_rate`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::parallactic_angle_rate_u;
/// let y = parallactic_angle_rate_u(Measured::new(0.3, 0.001).unwrap(), Measured::new(0.2, 0.001).unwrap(), Measured::new(0.5, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`parallactic_angle_rate`] carries a standard deviation with each number.
///
/// # See also
///
/// [`parallactic_angle_rate`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`parallactic_angle_rate`].
pub fn parallactic_angle_rate_u(
    hour_angle: Measured<f64>,
    declination: Measured<f64>,
    latitude: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    parallactic_angle_rate_core(
        [hour_angle.value(), declination.value(), latitude.value()],
        [
            hour_angle.std_dev(),
            declination.std_dev(),
            latitude.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The rate of change of the parallactic angle with the hour angle with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`parallactic_angle_rate`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::horizon::parallactic_angle_rate_u_f32;
/// let y = parallactic_angle_rate_u_f32(Measured::new(0.3, 0.001).unwrap(), Measured::new(0.2, 0.001).unwrap(), Measured::new(0.5, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`parallactic_angle_rate`] carries a standard deviation with each number.
///
/// # See also
///
/// [`parallactic_angle_rate`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`parallactic_angle_rate`].
pub fn parallactic_angle_rate_u_f32(
    hour_angle: Measured<f32>,
    declination: Measured<f32>,
    latitude: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = parallactic_angle_rate(hour_angle.value(), declination.value(), latitude.value())?;
    let p = parallactic_angle_rate_core(
        [
            f64::from(hour_angle.value()),
            f64::from(declination.value()),
            f64::from(latitude.value()),
        ],
        [
            f64::from(hour_angle.std_dev()),
            f64::from(declination.std_dev()),
            f64::from(latitude.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

#[rustfmt::skip]
#[path = "generated/horizon.rs"]
mod forms;
pub use forms::*;
