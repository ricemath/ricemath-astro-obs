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

use crate::error::{
    Error, check_closed, check_finite, check_half_open, check_radius_ratio, no_value, value,
};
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

/// Returns how much the air lifts a star, when you know where you see it.
///
/// Refraction is the bend of light in the air. Zenith distance is the angle from straight overhead.
///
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
/// # Usage
///
/// Use with the apparent (observed) zenith distance; with the true one, use
/// [`refraction_from_true`]. Radians in `[0, pi/2]`; `index >= 1`.
/// Common mistakes: degrees, or passing `n - 1` instead of the index `n`.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// [`Error::InvalidInput`] `"apparent_zenith"` or `"index"` when an input is outside its range.
/// [`Error::NoValue`] when `index * sin(apparent_zenith)` is above 1 (no ray leaves the
/// atmosphere) or the result is not finite.
///
/// The inputs are checked in argument order: the first invalid input is the one named.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::refraction_from_apparent;
/// let (z, n) = (0.5_f64, 1.000293);
/// let r = refraction_from_apparent(z, n).unwrap();
/// assert!((r - (n - 1.0) * z.tan()).abs() < 1e-7); // First order.
/// ```
///
/// # How it fits
///
/// Use it when you know where you see the star. If you know where the star truly is, use
/// [`refraction_from_true`]. Read about [Snell's
/// law](https://en.wikipedia.org/wiki/Snell's_law).
///
/// # See also
///
/// - [`refraction_from_true`]: starts from the true zenith distance.
/// - [`refraction_tan_series`]: a series with your coefficients.
/// - [`differential_refraction`]: between two indices.
/// # References
/// - Method: `docs/methods/refraction.md#refraction_from_apparent` (kind: derived).
/// - No source text was read for this function.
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

/// Returns how much the air lifts a star, when you know where the star truly is.
///
/// Refraction is the bend of light in the air. Zenith distance is the angle from straight overhead.
///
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
/// # Usage
///
/// Use with the true (unrefracted) zenith distance; with the observed one, use
/// [`refraction_from_apparent`]. Radians in `[0, pi/2]`; `index >= 1`.
/// Common mistakes: degrees, or passing `n - 1` instead of the index `n`.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// [`Error::InvalidInput`] `"true_zenith"` or `"index"` when an input is outside its range.
/// [`Error::NoValue`] when the result is not finite.
///
/// The inputs are checked in argument order: the first invalid input is the one named.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::refraction_from_true;
/// let (z, n) = (0.5_f64, 1.000293);
/// let r = refraction_from_true(z, n).unwrap();
/// assert!((r - (n - 1.0) * z.tan()).abs() < 1e-7); // First order.
/// ```
///
/// # How it fits
///
/// Use it when you know where the star truly is. If you know where you see it, use
/// [`refraction_from_apparent`]. Read about [Snell's
/// law](https://en.wikipedia.org/wiki/Snell's_law).
///
/// # See also
///
/// - [`refraction_from_apparent`]: starts from the apparent zenith distance.
/// - [`differential_refraction`]: between two indices.
/// # References
/// - Method: `docs/methods/refraction.md#refraction_from_true` (kind: derived).
/// - No source text was read for this function.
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

/// Returns how far apart the air puts two colours of one star.
///
/// Refraction is the bend of light in the air. Zenith distance is the angle from straight overhead.
///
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
/// # Usage
///
/// Use for the shift between two wavelengths, given the index at each (`>= 1`).
/// `true_zenith` is the true zenith distance in radians, in `[0, pi/2]`.
/// Common mistakes: an apparent zenith distance, or swapped indices (the sign changes).
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// [`Error::InvalidInput`] `"true_zenith"`, `"index_1"` or `"index_2"` when an input is outside
/// its range. [`Error::NoValue`] when the result is not finite.
///
/// The inputs are checked in argument order: the first invalid input is the one named.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::differential_refraction;
/// let d = differential_refraction(0.5_f64, 1.000293, 1.0003).unwrap();
/// assert!((d - 7e-6 * 0.5_f64.tan()).abs() < 1e-7); // First order.
/// ```
///
/// # How it fits
///
/// The smear lies along the line to the zenith, so combine it with
/// [`parallactic_angle`](crate::horizon::parallactic_angle). For one colour, use
/// [`refraction_from_true`]. Read about [atmospheric
/// refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction).
///
/// # See also
///
/// - [`refraction_from_true`]: the refraction for one index.
/// - [`refraction_from_apparent`]: one index, from the apparent distance.
/// # References
/// - Method: `docs/methods/refraction.md#differential_refraction` (kind: derived).
/// - No source text was read for this function.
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

/// Returns the bend of the air from a short formula with your own two coefficients.
///
/// Refraction is the bend of light in the air. Zenith distance is the angle from straight overhead.
///
/// The two-term refraction series `a tan z + b tan^3 z` (radians) at the apparent zenith
/// distance `apparent_zenith`, with the caller's coefficients `a` and `b`.
///
/// With `t = tan(apparent_zenith)`, the value is `t * (a + b * t * t)`. `apparent_zenith` is
/// finite and in `[0, T::FRAC_PI_2)`. `a` and `b` are finite.
///
/// # Usage
///
/// Use with your own coefficients `a`, `b` (finite, radians); with a refractive index,
/// use [`refraction_from_apparent`]. `apparent_zenith` is in radians, in `[0, pi/2)`.
/// Common mistakes: coefficients in arcseconds, or `pi/2` itself, which is rejected.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// [`Error::InvalidInput`] `"apparent_zenith"`, `"a"` or `"b"` when an input is outside its
/// range. [`Error::NoValue`] when the result is not finite.
///
/// The inputs are checked in argument order: the first invalid input is the one named.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::refraction_tan_series;
/// let (a, b) = (2.9e-4_f64, -3.0e-7); // Illustrative coefficients.
/// let r = refraction_tan_series(core::f64::consts::FRAC_PI_4, a, b).unwrap();
/// assert!((r - (a + b)).abs() < 1e-15); // tan(pi/4) is 1.
/// ```
///
/// # How it fits
///
/// For a result from the refractive index, use
/// [`refraction_from_apparent`]. For two colours, use
/// [`differential_refraction`]. Read about [atmospheric
/// refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction).
///
/// # See also
///
/// - [`refraction_from_apparent`]: Snell's law from the index.
/// - [`refraction_from_true`]: the same law from the true distance.
/// # References
/// - Method: `docs/methods/refraction.md#refraction_tan_series` (kind: definition).
/// - No source text was read for this function.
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

/// Returns how much the air bends the light, when the air is a round shell of equal density, from
/// the angle that you see.
///
/// Refraction is the bend of light in the air. Zenith distance is the angle from straight overhead.
///
/// Refraction `z_true - z_apparent` in radians through a homogeneous spherical shell.
///
/// With `r = radius_ratio = R/H`, the top incidence sine is `v = sin(z) r/(r+1)`.
/// Evaluate `asin(index v) - asin(v)` as one asin, scaled to avoid overflow.
///
/// # Usage
/// Supply finite radians in `[0, T::FRAC_PI_2]`, index at least 1 and radius ratio
/// in `(0, T::MAX/4]`. Zenith and index 1 give zero; curvature reduces refraction.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`]
/// means the outgoing sine exceeds 1 (no ray), or the result is not finite.
///
/// # Examples
/// ```
/// use ricemath_astro_obs::refraction::refraction_shell_from_apparent;
/// assert!(refraction_shell_from_apparent(0.5_f64, 1.0003, 800.0).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// [`refraction_shell_from_true`] starts from the
/// true angle instead.
///
/// # See also
/// [`refraction_shell_from_true`], [`refraction_from_apparent`] (plane-parallel).
/// # References
/// - Method: `docs/methods/refraction.md#refraction_shell_from_apparent` (kind: derived).
/// - No source text was read for this function.
pub fn refraction_shell_from_apparent<T: Float>(
    apparent_zenith: T,
    index: T,
    radius_ratio: T,
) -> Result<T, Error> {
    check_zenith("apparent_zenith", apparent_zenith)?;
    check_index("index", index)?;
    check_radius_ratio(radius_ratio)?;
    let s = apparent_zenith.sin();
    let ratio = radius_ratio / (radius_ratio + T::ONE);
    let v = s * ratio;
    if s <= T::ZERO || index <= T::ONE {
        return Ok(T::ZERO);
    }
    let u = (index * ratio) * s;
    if u > T::ONE {
        return Err(no_value(
            "no ray: the outgoing sine at the shell top is above 1",
        ));
    }
    // Rationalize sin(asin(n v) - asin(v)), then divide by n to avoid overflow.
    let numer = ((index - T::ONE) * ratio) * s * (T::ONE + T::ONE / index);
    let denom = sqrt_complement(v) + sqrt_complement(u) / index;
    value((numer / denom).min(T::ONE).asin())
}

/// Returns how much the air bends the light, when the air is a round shell of equal density, from
/// the true angle of the object.
///
/// Refraction is the bend of light in the air. Zenith distance is the angle from straight overhead.
///
/// Homogeneous shell refraction in radians, starting from the true zenith distance.
///
/// Bisects `z + refraction_shell_from_apparent(z, n, r)` on `[0, true_zenith]`
/// with at most 200 halvings. No-ray trials bound the solution from above.
///
/// # Usage
/// Use the true angle with the ranges of [`refraction_shell_from_apparent`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`]
/// means the final refraction is not finite.
///
/// # Examples
/// ```
/// use ricemath_astro_obs::refraction::refraction_shell_from_true;
/// assert!(refraction_shell_from_true(0.5_f64, 1.0003, 800.0).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// It is the inverse of
/// [`refraction_shell_from_apparent`].
/// [`refraction_from_true`] is the flat sheet form.
///
/// # See also
/// [`refraction_shell_from_apparent`]; [`refraction_from_true`] (plane-parallel).
/// # References
/// - Method: `docs/methods/refraction.md#refraction_shell_from_true` (kind: algorithm).
/// - No source text was read for this function.
pub fn refraction_shell_from_true<T: Float>(
    true_zenith: T,
    index: T,
    radius_ratio: T,
) -> Result<T, Error> {
    check_zenith("true_zenith", true_zenith)?;
    check_index("index", index)?;
    check_radius_ratio(radius_ratio)?;
    if true_zenith <= T::ZERO || index <= T::ONE {
        return Ok(T::ZERO);
    }
    let mut lo = T::ZERO;
    let mut hi = true_zenith;
    for _ in 0..200 {
        let mid = lo + (hi - lo) * T::HALF;
        if mid <= lo || mid >= hi {
            break;
        }
        match refraction_shell_from_apparent(mid, index, radius_ratio) {
            Ok(r) if mid + r <= true_zenith => lo = mid,
            _ => hi = mid,
        }
    }
    value(true_zenith - lo)
}

use crate::uncertain::{
    Limit, Measured, Propagated, PropagationPolicy, Uncertain, UncertainError, narrow,
    propagate_with,
};

fn sqrt_complement_f64(v: f64) -> f64 {
    libm::sqrt((1.0 - v) * (1.0 + v))
}

/// `sqrt(index^2 - sin^2 z)`, by the stable form of the plain call.
fn root_q_f64(index: f64, s: f64, c: f64) -> f64 {
    if index < 2.0 {
        libm::sqrt((index - 1.0) * (index + 1.0) + c * c)
    } else {
        index * sqrt_complement_f64(s / index)
    }
}

fn refraction_from_apparent_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "apparent_zenith",
            lo: 0.0,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "index",
            lo: 1.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to apparent_zenith",
        "no single finite slope with respect to index",
    ];
    let v = value;
    let x = refraction_from_apparent(v[0], v[1])?;
    let edge = {
        let v = value;
        let sd = std_dev;
        let (s, c) = (v[0].sin(), v[0].cos());
        (v[1] * s, (v[1] * c).abs() * sd[0] + s.abs() * sd[1])
    };
    let extra = (edge.0 + 2.0 * edge.1 > 1.0).then_some("apparent_zenith");
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra,
        },
        x,
        refraction_from_apparent_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn refraction_from_apparent_gradient(v: [f64; 2]) -> [f64; 2] {
    {
        let (s, c) = (v[0].sin(), v[0].cos());
        let r = sqrt_complement_f64(v[1] * s);
        [(v[1] - 1.0) * (v[1] + 1.0) / (r * (v[1] * c + r)), s / r]
    }
}

/// The refraction of a ray from the apparent zenith distance and the index with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`refraction_from_apparent`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_from_apparent_propagate;
/// let p = refraction_from_apparent_propagate([0.8, 1.0003], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_from_apparent`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_from_apparent`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_from_apparent`].
pub fn refraction_from_apparent_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    refraction_from_apparent_core(value, std_dev, correlation, false)
}

/// The refraction of a ray from the apparent zenith distance and the index with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`refraction_from_apparent`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_from_apparent_u;
/// let y = refraction_from_apparent_u(Measured::new(0.8, 0.001).unwrap(), Measured::new(1.0003, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_from_apparent`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_from_apparent`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_from_apparent`].
pub fn refraction_from_apparent_u(
    apparent_zenith: Measured<f64>,
    index: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    refraction_from_apparent_core(
        [apparent_zenith.value(), index.value()],
        [apparent_zenith.std_dev(), index.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The refraction of a ray from the apparent zenith distance and the index with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`refraction_from_apparent`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_from_apparent_u_f32;
/// let y = refraction_from_apparent_u_f32(Measured::new(0.8, 0.001).unwrap(), Measured::new(1.0003, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_from_apparent`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_from_apparent`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_from_apparent`].
pub fn refraction_from_apparent_u_f32(
    apparent_zenith: Measured<f32>,
    index: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = refraction_from_apparent(apparent_zenith.value(), index.value())?;
    let p = refraction_from_apparent_core(
        [f64::from(apparent_zenith.value()), f64::from(index.value())],
        [
            f64::from(apparent_zenith.std_dev()),
            f64::from(index.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn refraction_from_true_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "true_zenith",
            lo: 0.0,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "index",
            lo: 1.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to true_zenith",
        "no single finite slope with respect to index",
    ];
    let v = value;
    let x = refraction_from_true(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        refraction_from_true_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn refraction_from_true_gradient(v: [f64; 2]) -> [f64; 2] {
    {
        let (s, c) = (v[0].sin(), v[0].cos());
        let q = root_q_f64(v[1], s, c);
        [(v[1] - 1.0) * (v[1] + 1.0) / (q * (q + c)), s / (v[1] * q)]
    }
}

/// The refraction of a ray from the true zenith distance and the index with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`refraction_from_true`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_from_true_propagate;
/// let p = refraction_from_true_propagate([0.8, 1.0003], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_from_true`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_from_true`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_from_true`].
pub fn refraction_from_true_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    refraction_from_true_core(value, std_dev, correlation, false)
}

/// The refraction of a ray from the true zenith distance and the index with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`refraction_from_true`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_from_true_u;
/// let y = refraction_from_true_u(Measured::new(0.8, 0.001).unwrap(), Measured::new(1.0003, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_from_true`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_from_true`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_from_true`].
pub fn refraction_from_true_u(
    true_zenith: Measured<f64>,
    index: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    refraction_from_true_core(
        [true_zenith.value(), index.value()],
        [true_zenith.std_dev(), index.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The refraction of a ray from the true zenith distance and the index with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`refraction_from_true`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_from_true_u_f32;
/// let y = refraction_from_true_u_f32(Measured::new(0.8, 0.001).unwrap(), Measured::new(1.0003, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_from_true`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_from_true`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_from_true`].
pub fn refraction_from_true_u_f32(
    true_zenith: Measured<f32>,
    index: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = refraction_from_true(true_zenith.value(), index.value())?;
    let p = refraction_from_true_core(
        [f64::from(true_zenith.value()), f64::from(index.value())],
        [f64::from(true_zenith.std_dev()), f64::from(index.std_dev())],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn differential_refraction_core(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
    tolerant: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    const LIMITS: [Limit; 3] = [
        Limit {
            name: "true_zenith",
            lo: 0.0,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "index_1",
            lo: 1.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "index_2",
            lo: 1.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 3] = [
        "no single finite slope with respect to true_zenith",
        "no single finite slope with respect to index_1",
        "no single finite slope with respect to index_2",
    ];
    let v = value;
    let x = differential_refraction(v[0], v[1], v[2])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        differential_refraction_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn differential_refraction_gradient(v: [f64; 3]) -> [f64; 3] {
    {
        let (s, c) = (v[0].sin(), v[0].cos());
        let q1 = root_q_f64(v[1], s, c);
        let q2 = root_q_f64(v[2], s, c);
        [
            c * (v[2] - v[1]) * (v[1] + v[2]) / ((q1 + q2) * q1 * q2),
            -s / (v[1] * q1),
            s / (v[2] * q2),
        ]
    }
}

/// The difference of the refraction at two indices, from the true zenith distance with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`differential_refraction`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::differential_refraction_propagate;
/// let p = differential_refraction_propagate([0.8, 1.0003, 1.0004], [0.001; 3], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # How it fits
///
/// This form of [`differential_refraction`] carries a standard deviation with each number.
///
/// # See also
///
/// [`differential_refraction`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`differential_refraction`].
pub fn differential_refraction_propagate(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    differential_refraction_core(value, std_dev, correlation, false)
}

/// The difference of the refraction at two indices, from the true zenith distance with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`differential_refraction`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::differential_refraction_u;
/// let y = differential_refraction_u(Measured::new(0.8, 0.001).unwrap(), Measured::new(1.0003, 0.001).unwrap(), Measured::new(1.0004, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`differential_refraction`] carries a standard deviation with each number.
///
/// # See also
///
/// [`differential_refraction`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`differential_refraction`].
pub fn differential_refraction_u(
    true_zenith: Measured<f64>,
    index_1: Measured<f64>,
    index_2: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    differential_refraction_core(
        [true_zenith.value(), index_1.value(), index_2.value()],
        [true_zenith.std_dev(), index_1.std_dev(), index_2.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The difference of the refraction at two indices, from the true zenith distance with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`differential_refraction`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::differential_refraction_u_f32;
/// let y = differential_refraction_u_f32(Measured::new(0.8, 0.001).unwrap(), Measured::new(1.0003, 0.001).unwrap(), Measured::new(1.0004, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`differential_refraction`] carries a standard deviation with each number.
///
/// # See also
///
/// [`differential_refraction`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`differential_refraction`].
pub fn differential_refraction_u_f32(
    true_zenith: Measured<f32>,
    index_1: Measured<f32>,
    index_2: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = differential_refraction(true_zenith.value(), index_1.value(), index_2.value())?;
    let p = differential_refraction_core(
        [
            f64::from(true_zenith.value()),
            f64::from(index_1.value()),
            f64::from(index_2.value()),
        ],
        [
            f64::from(true_zenith.std_dev()),
            f64::from(index_1.std_dev()),
            f64::from(index_2.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}
fn refraction_tan_series_gradient(v: [f64; 3], _x: f64) -> [f64; 3] {
    let [z, a, b] = v;
    let t = libm::tan(z);
    let t2 = t * t;
    [(1.0 + t2) * (a + 3.0 * b * t2), t, t * t2]
}

fn refraction_tan_series_core(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
    tolerant: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    const LIMITS: [Limit; 3] = [
        Limit {
            name: "apparent_zenith",
            lo: 0.0,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "a",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "b",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 3] = [
        "no single finite slope with respect to apparent_zenith",
        "no single finite slope with respect to a",
        "no single finite slope with respect to b",
    ];
    let v = value;
    let x = refraction_tan_series(v[0], v[1], v[2])?;
    let g = refraction_tan_series_gradient(v, x);
    let extra = None;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra,
        },
        x,
        g,
        value,
        std_dev,
        correlation,
    )
}

/// The tangent-series refraction of an apparent zenith distance, with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`refraction_tan_series`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_tan_series_propagate;
/// let p = refraction_tan_series_propagate([0.5, 0.00029, -2.6e-07], [0.005, 2.9e-06, 2.6e-09], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_tan_series`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_tan_series`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_tan_series`].
pub fn refraction_tan_series_propagate(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    refraction_tan_series_core(value, std_dev, correlation, false)
}

/// The tangent-series refraction of an apparent zenith distance, with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`refraction_tan_series`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_tan_series_u;
/// let y = refraction_tan_series_u(
/// Measured::new(0.5, 0.005).unwrap(),
/// Measured::new(0.00029, 2.9e-06).unwrap(),
/// Measured::new(-2.6e-07, 2.6e-09).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_tan_series`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_tan_series`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_tan_series`].
pub fn refraction_tan_series_u(
    apparent_zenith: Measured<f64>,
    a: Measured<f64>,
    b: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    refraction_tan_series_core(
        [apparent_zenith.value(), a.value(), b.value()],
        [apparent_zenith.std_dev(), a.std_dev(), b.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The tangent-series refraction of an apparent zenith distance, with its standard deviation (`f32` form: the derivatives run in `f64`, the value is the
/// plain `f32` result).
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`refraction_tan_series`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_tan_series_u_f32;
/// let y = refraction_tan_series_u_f32(
/// Measured::new(0.5, 0.005).unwrap(),
/// Measured::new(0.00029, 2.9e-06).unwrap(),
/// Measured::new(-2.6e-07, 2.6e-09).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_tan_series`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_tan_series`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_tan_series`].
pub fn refraction_tan_series_u_f32(
    apparent_zenith: Measured<f32>,
    a: Measured<f32>,
    b: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = refraction_tan_series(apparent_zenith.value(), a.value(), b.value())?;
    let p = refraction_tan_series_core(
        [
            f64::from(apparent_zenith.value()),
            f64::from(a.value()),
            f64::from(b.value()),
        ],
        [
            f64::from(apparent_zenith.std_dev()),
            f64::from(a.std_dev()),
            f64::from(b.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn refraction_shell_from_apparent_gradient(v: [f64; 3], _x: f64) -> [f64; 3] {
    let [z, n, k] = v;
    let s = libm::sin(z);
    let c = libm::cos(z);
    let rho = k / (k + 1.0);
    let vv = s * rho;
    let u = n * vv;
    let a = libm::sqrt((1.0 - u) * (1.0 + u));
    let b = libm::sqrt((1.0 - vv) * (1.0 + vv));
    let cb = (n - 1.0) * (n + 1.0);
    let br = cb / (a * b * (n * b + a));
    [rho * c * br, vv / a, s / ((k + 1.0) * (k + 1.0)) * br]
}

fn refraction_shell_from_apparent_edge(
    v: [f64; 3],
    sd: [f64; 3],
    _x: f64,
    _g: [f64; 3],
) -> Option<&'static str> {
    let [z, n, k] = v;
    let [d0, d1, d2] = sd;
    let rho = k / (k + 1.0);
    let (s, c) = (libm::sin(z), libm::cos(z));
    let k1 = (k + 1.0) * (k + 1.0);
    let sd_u = (n * rho * c).abs() * d0 + (rho * s).abs() * d1 + (n * s / k1).abs() * d2;
    (n * rho * s + 2.0 * sd_u > 1.0).then_some("apparent_zenith")
}

fn refraction_shell_from_apparent_core(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
    tolerant: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    const LIMITS: [Limit; 3] = [
        Limit {
            name: "apparent_zenith",
            lo: 0.0,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "index",
            lo: 1.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "radius_ratio",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 3] = [
        "no single finite slope with respect to apparent_zenith",
        "no single finite slope with respect to index",
        "no single finite slope with respect to radius_ratio",
    ];
    let v = value;
    let x = refraction_shell_from_apparent(v[0], v[1], v[2])?;
    let g = refraction_shell_from_apparent_gradient(v, x);
    let extra = refraction_shell_from_apparent_edge(v, std_dev, x, g);
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra,
        },
        x,
        g,
        value,
        std_dev,
        correlation,
    )
}

/// The refraction of a thin air shell, from the apparent zenith distance, with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`refraction_shell_from_apparent`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_shell_from_apparent_propagate;
/// let p = refraction_shell_from_apparent_propagate([0.8, 1.000277, 800.0], [0.008, 0.010002770000000001, 8.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_shell_from_apparent`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_shell_from_apparent`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_shell_from_apparent`].
pub fn refraction_shell_from_apparent_propagate(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    refraction_shell_from_apparent_core(value, std_dev, correlation, false)
}

/// The refraction of a thin air shell, from the apparent zenith distance, with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`refraction_shell_from_apparent`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_shell_from_apparent_u;
/// let y = refraction_shell_from_apparent_u(
/// Measured::new(0.8, 0.008).unwrap(),
/// Measured::new(1.000277, 0.010002770000000001).unwrap(),
/// Measured::new(800.0, 8.0).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_shell_from_apparent`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_shell_from_apparent`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_shell_from_apparent`].
pub fn refraction_shell_from_apparent_u(
    apparent_zenith: Measured<f64>,
    index: Measured<f64>,
    radius_ratio: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    refraction_shell_from_apparent_core(
        [apparent_zenith.value(), index.value(), radius_ratio.value()],
        [
            apparent_zenith.std_dev(),
            index.std_dev(),
            radius_ratio.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The refraction of a thin air shell, from the apparent zenith distance, with its standard deviation (`f32` form: the derivatives run in `f64`, the value is the
/// plain `f32` result).
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`refraction_shell_from_apparent`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_shell_from_apparent_u_f32;
/// let y = refraction_shell_from_apparent_u_f32(
/// Measured::new(0.8, 0.008).unwrap(),
/// Measured::new(1.000277, 0.010002770000000001).unwrap(),
/// Measured::new(800.0, 8.0).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_shell_from_apparent`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_shell_from_apparent`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_shell_from_apparent`].
pub fn refraction_shell_from_apparent_u_f32(
    apparent_zenith: Measured<f32>,
    index: Measured<f32>,
    radius_ratio: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = refraction_shell_from_apparent(
        apparent_zenith.value(),
        index.value(),
        radius_ratio.value(),
    )?;
    let p = refraction_shell_from_apparent_core(
        [
            f64::from(apparent_zenith.value()),
            f64::from(index.value()),
            f64::from(radius_ratio.value()),
        ],
        [
            f64::from(apparent_zenith.std_dev()),
            f64::from(index.std_dev()),
            f64::from(radius_ratio.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn refraction_shell_from_true_gradient(v: [f64; 3], x: f64) -> [f64; 3] {
    let [zt, n, k] = v;
    let za = zt - x;
    let s = libm::sin(za);
    let c = libm::cos(za);
    let rho = k / (k + 1.0);
    let vv = s * rho;
    let u = n * vv;
    let a = libm::sqrt((1.0 - u) * (1.0 + u));
    let b = libm::sqrt((1.0 - vv) * (1.0 + vv));
    let cb = (n - 1.0) * (n + 1.0);
    let nb = n * b + a;
    let w = rho * c * cb / (b * nb);
    let den = a + w;
    [
        w / den,
        vv / den,
        s / ((k + 1.0) * (k + 1.0)) * cb / (b * nb) / den,
    ]
}

fn refraction_shell_from_true_edge(
    v: [f64; 3],
    sd: [f64; 3],
    x: f64,
    g: [f64; 3],
) -> Option<&'static str> {
    let [zt, n, k] = v;
    let za = zt - x;
    let rho = k / (k + 1.0);
    let (s, c) = (libm::sin(za), libm::cos(za));
    let k1 = (k + 1.0) * (k + 1.0);
    let [g0, g1, g2] = g;
    let [e0, e1, e2] = [
        n * rho * c * (1.0 - g0),
        rho * s - n * rho * c * g1,
        n * s / k1 - n * rho * c * g2,
    ];
    let [d0, d1, d2] = sd;
    let sd_u = e0.abs() * d0 + e1.abs() * d1 + e2.abs() * d2;
    (n * rho * s + 2.0 * sd_u > 1.0).then_some("true_zenith")
}

fn refraction_shell_from_true_core(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
    tolerant: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    const LIMITS: [Limit; 3] = [
        Limit {
            name: "true_zenith",
            lo: 0.0,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "index",
            lo: 1.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "radius_ratio",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 3] = [
        "no single finite slope with respect to true_zenith",
        "no single finite slope with respect to index",
        "no single finite slope with respect to radius_ratio",
    ];
    let v = value;
    let x = refraction_shell_from_true(v[0], v[1], v[2])?;
    let g = refraction_shell_from_true_gradient(v, x);
    let extra = refraction_shell_from_true_edge(v, std_dev, x, g);
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra,
        },
        x,
        g,
        value,
        std_dev,
        correlation,
    )
}

/// The refraction of a thin air shell, from the true zenith distance, with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`refraction_shell_from_true`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_shell_from_true_propagate;
/// let p = refraction_shell_from_true_propagate([0.8, 1.000277, 800.0], [0.008, 0.010002770000000001, 8.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_shell_from_true`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_shell_from_true`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_shell_from_true`].
pub fn refraction_shell_from_true_propagate(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    refraction_shell_from_true_core(value, std_dev, correlation, false)
}

/// The refraction of a thin air shell, from the true zenith distance, with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`refraction_shell_from_true`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_shell_from_true_u;
/// let y = refraction_shell_from_true_u(
/// Measured::new(0.8, 0.008).unwrap(),
/// Measured::new(1.000277, 0.010002770000000001).unwrap(),
/// Measured::new(800.0, 8.0).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_shell_from_true`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_shell_from_true`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_shell_from_true`].
pub fn refraction_shell_from_true_u(
    true_zenith: Measured<f64>,
    index: Measured<f64>,
    radius_ratio: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    refraction_shell_from_true_core(
        [true_zenith.value(), index.value(), radius_ratio.value()],
        [
            true_zenith.std_dev(),
            index.std_dev(),
            radius_ratio.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The refraction of a thin air shell, from the true zenith distance, with its standard deviation (`f32` form: the derivatives run in `f64`, the value is the
/// plain `f32` result).
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`refraction_shell_from_true`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::refraction::refraction_shell_from_true_u_f32;
/// let y = refraction_shell_from_true_u_f32(
/// Measured::new(0.8, 0.008).unwrap(),
/// Measured::new(1.000277, 0.010002770000000001).unwrap(),
/// Measured::new(800.0, 8.0).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`refraction_shell_from_true`] carries a standard deviation with each number.
///
/// # See also
///
/// [`refraction_shell_from_true`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`refraction_shell_from_true`].
pub fn refraction_shell_from_true_u_f32(
    true_zenith: Measured<f32>,
    index: Measured<f32>,
    radius_ratio: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = refraction_shell_from_true(true_zenith.value(), index.value(), radius_ratio.value())?;
    let p = refraction_shell_from_true_core(
        [
            f64::from(true_zenith.value()),
            f64::from(index.value()),
            f64::from(radius_ratio.value()),
        ],
        [
            f64::from(true_zenith.std_dev()),
            f64::from(index.std_dev()),
            f64::from(radius_ratio.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

#[rustfmt::skip]
#[path = "generated/refraction.rs"]
mod forms;
pub use forms::*;
