//! The observer's sky: the zenith distance and the parallactic angle of an object from its hour
//! angle, declination and the latitude, and the hour angle at which an object reaches a given
//! zenith distance (for example the airmass limit of an observation).
//!
//! Status: planned. Row `HORIZON-GEOMETRY` writes this module and its test file
//! `tests/horizon.rs`, and sets `status: implemented` in `spec/horizon.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn zenith_distance<T: Float>(hour_angle: T, declination: T, latitude: T) -> Result<T, Error>
//! pub fn parallactic_angle<T: Float>(hour_angle: T, declination: T, latitude: T) -> Result<T, Error>
//! pub fn hour_angle_at_zenith_distance<T: Float>(zenith: T, declination: T, latitude: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names, variant `-`.
//!
//! Units and signs: radians; the hour angle is positive to the west (after the meridian
//! passage); latitude and declination positive to the north. The parallactic angle is the angle
//! at the object from the direction to the north celestial pole to the direction to the zenith,
//! positive when the object is west of the meridian, in `(-pi, pi]`.
//! `hour_angle_at_zenith_distance` gives the hour angle in `[0, pi]` (the object is at that
//! zenith distance at `+h` and `-h`).
//!
//! Inputs, checked first in the order of the arguments: `hour_angle` finite; `declination` and
//! `latitude` finite in `[-T::FRAC_PI_2, T::FRAC_PI_2]`; `zenith` finite in `[0, T::PI]`.
//! `parallactic_angle`: both atan2 arguments 0 (the object at the zenith or at the pole) gives
//! `Error::NoValue`. `hour_angle_at_zenith_distance`: `hav_h` below 0 or above 1 (the object
//! never reaches the zenith distance, or is always beyond it) gives `Error::NoValue`.
//!
//! Methods (haversine forms; `hav(x) = sin^2(x / 2)`):
//!
//! ```text
//! zenith_distance   hav_z = sin^2((lat - dec) / 2) + cos lat cos dec sin^2(h / 2);
//!                   z = 2 asin(sqrt(min(hav_z, 1)))
//! parallactic_angle y = sin h cos lat; x = sin(lat - dec) + 2 cos lat sin dec sin^2(h / 2);
//!                   q = atan2(y, x)
//! hour_angle_at_zenith_distance
//!                   d = lat - dec; hav_h = sin((z + d) / 2) sin((z - d) / 2) / (cos lat cos dec);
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
