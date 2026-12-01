//! The refraction of a plane-parallel atmosphere from its refractive index at the observer
//! (Snell's law), the differential refraction of two wavelengths, and the two-term `tan z`
//! series with the caller's coefficients.
//!
//! Status: planned. Row `REFRACTION-PLANE-PARALLEL` writes this module and its test file
//! `tests/refraction.rs`, and sets `status: implemented` in `spec/refraction.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn refraction_from_apparent<T: Float>(apparent_zenith: T, index: T) -> Result<T, Error>
//! pub fn refraction_from_true<T: Float>(true_zenith: T, index: T) -> Result<T, Error>
//! pub fn differential_refraction<T: Float>(true_zenith: T, index_1: T, index_2: T) -> Result<T, Error>
//! pub fn refraction_tan_series<T: Float>(apparent_zenith: T, a: T, b: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names, variant `-`.
//!
//! Inputs, checked first in the order of the arguments: a zenith distance finite in
//! `[0, T::FRAC_PI_2]` (`check_closed`), except `refraction_tan_series`: `[0, T::FRAC_PI_2)`
//! (`check_half_open`); an index finite and at least 1 (`check_closed(name, v, T::ONE, T::MAX,
//! ..)`); `a` and `b` finite (`check_finite`). Names: the argument names.
//!
//! Definitions: Snell's law at the bottom of a plane-parallel atmosphere with the index `n`
//! gives `n sin(z_apparent) = sin(z_true)`; the refraction is `R = z_true - z_apparent >= 0`.
//! The differential refraction is `z_apparent(index_1) - z_apparent(index_2)` at the same true
//! zenith distance (positive when `index_2 > index_1`). Methods (no cancellation in `n - 1`,
//! which is exact for `1 <= n < 2`):
//!
//! ```text
//! from_apparent: s = sin z, c = cos z, u = n s; u > 1 gives Error::NoValue (no ray);
//!                R = asin(s (n - 1)(n + 1) / (n c + sqrt((1 - u)(1 + u))))
//! from_true:     s = sin z, v = s / n;
//!                R = asin(v (n - 1)(n + 1) / (n sqrt((1 - v)(1 + v)) + cos z))
//! differential:  s = sin z; s = 0 gives 0; v1 = s / n1, v2 = s / n2;
//!                d = asin(s ((n2 - n1) / (n1 n2)) (v1 + v2) / (v1 sqrt((1 - v2)(1 + v2)) + v2 sqrt((1 - v1)(1 + v1))))
//! tan series:    t = tan z; R = t (a + b t t)
//! ```
//!
//! The textbook forms `asin(n sin z) - z` and `z - asin(sin z / n)` lose about four digits for
//! `n - 1 = 3e-4` and fail the bound. A float64 mirror of the methods above met the bound with a
//! factor of 60 to spare. Tolerance: `k = 32` times `eps` times the condition scale. Fixture
//! cases with `n sin z` within `1e-6` of 1 are left out (rounding could cross the `NoValue` edge).
