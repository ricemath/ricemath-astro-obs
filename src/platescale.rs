//! Plate scale, the angle of a length in the focal plane and its inverse, the field angle of an
//! offset in a flat focal plane and its inverse, and the diffraction limit of a circular
//! aperture.
//!
//! Status: planned. Row `PLATE-SCALE` writes this module and its test file
//! `tests/platescale.rs`, and sets `status: implemented` in `spec/platescale.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn plate_scale<T: Float>(focal_length: T) -> Result<T, Error>
//! pub fn angular_size<T: Float>(size: T, focal_length: T) -> Result<T, Error>
//! pub fn size_from_angle<T: Float>(angle: T, focal_length: T) -> Result<T, Error>
//! pub fn focal_plane_angle<T: Float>(offset: T, focal_length: T) -> Result<T, Error>
//! pub fn focal_plane_offset<T: Float>(angle: T, focal_length: T) -> Result<T, Error>
//! pub fn diffraction_limit<T: Float>(wavelength: T, aperture: T) -> Result<T, Error>
//! ```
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
