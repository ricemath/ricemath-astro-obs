//! The refraction of a plane-parallel atmosphere from its refractive index at the observer
//! (Snell's law), the differential refraction of two wavelengths, and the two-term `tan z`
//! series with the caller's coefficients.
//!
//! Row: `REFRACTION-PLANE-PARALLEL`. Spec: `spec/refraction.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), the functions of the same names,
//! variant `-`.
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
//! For `from_true` with `n < 2`, evaluate `n sqrt(1 - v^2)` as
//! `sqrt((n - 1)(n + 1) + cos(z)^2)` to avoid amplifying the rounding of `v` near 1.
//!
//! The textbook forms `asin(n sin z) - z` and `z - asin(sin z / n)` lose about four digits for
//! `n - 1 = 3e-4` and fail the bound. A float64 mirror of the methods above met the bound with a
//! factor of 60 to spare. Tolerance: `k = 32` times `eps` times the condition scale. Fixture
//! cases with `n sin z` within `1e-6` of 1 are left out (rounding could cross the `NoValue` edge).

use crate::error::{Error, check_closed, check_finite, check_half_open, no_value, value};
use crate::float::Float;

/// `sqrt((1 - v) * (1 + v))`: `sqrt(1 - v * v)` without cancellation when `v` is near 1.
fn sqrt_complement<T: Float>(v: T) -> T {
    ((T::ONE - v) * (T::ONE + v)).sqrt()
}

fn check_zenith<T: Float>(name: &'static str, zenith: T) -> Result<(), Error> {
    check_closed(
        name,
        zenith,
        T::ZERO,
        T::FRAC_PI_2,
        "must be finite and in [0, pi/2]",
    )
}

fn check_index<T: Float>(name: &'static str, index: T) -> Result<(), Error> {
    check_closed(name, index, T::ONE, T::MAX, "must be finite and at least 1")
}

/// The refraction `R = z_true - z_apparent` (radians) at the apparent zenith distance
/// `apparent_zenith`, for the refractive index `index` at the observer.
///
/// Snell's law is `index * sin(apparent_zenith) = sin(z_true)`. With `s = sin(apparent_zenith)`,
/// `c = cos(apparent_zenith)` and `u = index * s`,
///
/// ```text
/// R = asin(s * (index - 1) * (index + 1) / (index * c + sqrt((1 - u) * (1 + u))))
/// ```
///
/// `apparent_zenith` is finite and in `[0, T::FRAC_PI_2]`. `index` is finite and at least 1.
/// `index` of 1, and a zenith distance of 0, give 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"apparent_zenith"` or `"index"` when an input is outside its range.
/// [`Error::NoValue`] when `index * sin(apparent_zenith)` is above 1 (no ray leaves the
/// atmosphere) or the result is not finite.
///
/// # Example
///
/// ```
/// let zenith = ricemath_astro_obs::refraction::refraction_from_apparent(0.0_f64, 1.000293);
/// assert_eq!(zenith, Ok(0.0));
/// let z = 0.1_f64;
/// let n = 1.000293_f64;
/// let r = ricemath_astro_obs::refraction::refraction_from_apparent(z, n).unwrap();
/// // First order of the series is `(n - 1) tan z` (about `2.94e-5` here).
/// let first = (n - 1.0) * z.tan();
/// assert!((r - first).abs() < 1e-8);
/// ```
pub fn refraction_from_apparent<T: Float>(apparent_zenith: T, index: T) -> Result<T, Error> {
    check_zenith("apparent_zenith", apparent_zenith)?;
    check_index("index", index)?;
    let s = apparent_zenith.sin();
    let c = apparent_zenith.cos();
    // `n = 1` and `sin z = 0` are identically 0, including where the denominator is 0.
    if s <= T::ZERO || index <= T::ONE {
        return Ok(T::ZERO);
    }
    let u = index * s;
    if u > T::ONE {
        return Err(no_value(
            "no ray: the index times the sine of the zenith distance is above 1",
        ));
    }
    let numer = s * (index - T::ONE) * (index + T::ONE);
    let denom = index * c + sqrt_complement(u);
    value((numer / denom).asin())
}

/// The refraction `R = z_true - z_apparent` (radians) at the true zenith distance
/// `true_zenith`, for the refractive index `index` at the observer.
///
/// Snell's law is `sin(true_zenith) = index * sin(z_apparent)`. With `s = sin(true_zenith)`
/// and `v = s / index`,
///
/// ```text
/// R = asin(v * (index - 1) * (index + 1) / (index * sqrt((1 - v) * (1 + v)) + cos(true_zenith)))
/// ```
///
/// `true_zenith` is finite and in `[0, T::FRAC_PI_2]`. `index` is finite and at least 1.
/// `index` of 1, and a zenith distance of 0, give 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"true_zenith"` or `"index"` when an input is outside its range.
/// [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// let zenith = ricemath_astro_obs::refraction::refraction_from_true(0.0_f64, 1.5);
/// assert_eq!(zenith, Ok(0.0));
/// let z = 0.1_f64;
/// let n = 1.000293_f64;
/// let r = ricemath_astro_obs::refraction::refraction_from_true(z, n).unwrap();
/// // First order is `(n - 1) tan z` (about `2.94e-5` here).
/// let first = (n - 1.0) * z.tan();
/// assert!((r - first).abs() < 1e-8);
/// ```
pub fn refraction_from_true<T: Float>(true_zenith: T, index: T) -> Result<T, Error> {
    check_zenith("true_zenith", true_zenith)?;
    check_index("index", index)?;
    let s = true_zenith.sin();
    if s <= T::ZERO || index <= T::ONE {
        return Ok(T::ZERO);
    }
    let v = s / index;
    let numer = v * (index - T::ONE) * (index + T::ONE);
    let c = true_zenith.cos();
    let root = if index < T::TWO {
        // n^2 - sin(z)^2 = (n - 1)(n + 1) + cos(z)^2.
        ((index - T::ONE) * (index + T::ONE) + c * c).sqrt()
    } else {
        // For larger indices v is far from 1; avoid forming n^2, which could overflow.
        index * sqrt_complement(v)
    };
    let denom = root + c;
    value((numer / denom).asin())
}

/// The differential refraction `z_apparent(index_1) - z_apparent(index_2)` (radians) at the
/// true zenith distance `true_zenith`.
///
/// Positive when `index_2 > index_1`. With `s = sin(true_zenith)`, `v1 = s / index_1` and
/// `v2 = s / index_2`,
///
/// ```text
/// d = asin(s * ((index_2 - index_1) / (index_1 * index_2)) * (v1 + v2)
///     / (v1 * sqrt((1 - v2) * (1 + v2)) + v2 * sqrt((1 - v1) * (1 + v1))))
/// ```
///
/// `s = 0` gives 0. `true_zenith` is finite and in `[0, T::FRAC_PI_2]`. Each index is finite
/// and at least 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"true_zenith"`, `"index_1"` or `"index_2"` when an input is outside
/// its range. [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// let same = ricemath_astro_obs::refraction::differential_refraction(0.5_f64, 1.000293, 1.000293);
/// assert_eq!(same, Ok(0.0));
/// let d = ricemath_astro_obs::refraction::differential_refraction(0.5_f64, 1.000293, 1.0003)
///     .unwrap();
/// // The two indices differ by `7e-6`, so `d` is a few millionths of a radian.
/// assert!(d > 0.0 && d < 1e-4);
/// ```
pub fn differential_refraction<T: Float>(
    true_zenith: T,
    index_1: T,
    index_2: T,
) -> Result<T, Error> {
    check_zenith("true_zenith", true_zenith)?;
    check_index("index_1", index_1)?;
    check_index("index_2", index_2)?;
    let s = true_zenith.sin();
    // `sin z = 0` makes both factors of the denominator 0; the difference is 0.
    // Equal indices make the numerator 0, including where both sines of the ratios are 1.
    let gap = index_2 - index_1;
    if s <= T::ZERO || gap == T::ZERO {
        return Ok(T::ZERO);
    }
    let v1 = s / index_1;
    let v2 = s / index_2;
    let numer = s * (gap / (index_1 * index_2)) * (v1 + v2);
    let denom = v1 * sqrt_complement(v2) + v2 * sqrt_complement(v1);
    value((numer / denom).asin())
}

/// The two-term refraction series `a tan z + b tan^3 z` (radians) at the apparent zenith
/// distance `apparent_zenith`, with the caller's coefficients `a` and `b`.
///
/// With `t = tan(apparent_zenith)`, the value is `t * (a + b * t * t)`. `apparent_zenith` is
/// finite and in `[0, T::FRAC_PI_2)`. `a` and `b` are finite.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"apparent_zenith"`, `"a"` or `"b"` when an input is outside its
/// range. [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// let z = 0.5_f64;
/// let r = ricemath_astro_obs::refraction::refraction_tan_series(z, 1.0, 0.0).unwrap();
/// // `b = 0` and `a = 1` leave the tangent itself.
/// assert!((r - z.tan()).abs() <= 4.0 * f64::EPSILON * (1.0 + r.abs()));
/// ```
pub fn refraction_tan_series<T: Float>(apparent_zenith: T, a: T, b: T) -> Result<T, Error> {
    check_half_open(
        "apparent_zenith",
        apparent_zenith,
        T::ZERO,
        T::FRAC_PI_2,
        "must be finite, at least 0 and less than pi/2",
    )?;
    check_finite("a", a)?;
    check_finite("b", b)?;
    let t = apparent_zenith.tan();
    value(t * (a + b * t * t))
}
