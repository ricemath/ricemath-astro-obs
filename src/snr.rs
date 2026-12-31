//! The signal-to-noise equation of a CCD (or CMOS) measurement, and its inverses: the exposure
//! time for a wanted signal-to-noise ratio, and the faintest source rate that reaches it.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names, variant `-`.
//!
//! Units: `source_rate` in electrons per unit time from the whole source; `sky_rate` and
//! `dark_rate` in electrons per pixel per unit time; `read_noise` in electrons (rms) per pixel;
//! `pixels` the number of pixels in the aperture (a real number: a partial pixel counts);
//! `exposure` in the unit of time. Model: Poisson noise of the source, sky and dark counts and
//! Gaussian read noise. The original functions omit digitization and sky-estimate noise:
//!
//! ```text
//! SNR = S t / sqrt(S t + n ((B + D) t + R^2))
//! ```
//!
//! Inputs, checked first in the order of the arguments: `snr` finite and greater than 0;
//! `source_rate` of `signal_to_noise` finite and at least 0, of `exposure_time` finite and greater
//! than 0; `sky_rate`, `dark_rate`, `read_noise` finite and at least 0; `pixels` and `exposure`
//! finite and greater than 0. `signal_to_noise` with a zero variance (no source, no noise)
//! gives `Error::NoValue`; a result that is not finite gives `Error::NoValue`.
//!
//! Methods (no cancellation: every sum has positive terms):
//!
//! ```text
//! signal_to_noise       s = S t; q = n ((B + D) t + R R); s / sqrt(s + q)
//! exposure_time         a = snr^2 (S + n (B + D)); b = 2 S snr R sqrt(n); t = (a + hypot(a, b)) / (2 S S)
//! limiting_source_rate  N = n ((B + D) t + R R); S = snr (snr + hypot(snr, 2 sqrt(N))) / (2 t)
//! ```
//!
//! A float64 and a float32 mirror of these methods met the bounds with a factor of 70 to
//! spare. Tolerance: `k = 32` times `eps` times the condition scale.

//! The `_ccd` functions add digitization noise `G` (electrons rms per pixel) and
//! sky-estimate uncertainty from `sky_pixels = n_B` pixels. They validate inputs
//! first, replace `n` by `n (1+n/n_B)` and `R` by `hypot(R,G)`, and call the original
//! methods. Thus `SNR = S t / sqrt(S t + n (1+n/n_B) ((B+D) t + R^2 + G^2))`.
//! Digitization noise follows the read-noise input rule; sky pixels must be positive.
//! Nonfinite effective noise gives `NoValue`. Data: `tests/data/ccdeq{,_f32}.tsv`.

use crate::error::{check_closed, check_positive, no_value, value};
use crate::{Error, Float};

fn nonnegative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_closed(name, v, T::ZERO, T::MAX, "must be at least 0")
}

fn check_noise<T: Float>(sky_rate: T, dark_rate: T, read_noise: T) -> Result<(), Error> {
    nonnegative("sky_rate", sky_rate)?;
    nonnegative("dark_rate", dark_rate)?;
    nonnegative("read_noise", read_noise)
}

/// Returns how clean a measurement will be, when you know the source, the sky, the camera and the
/// exposure time.
///
/// The signal-to-noise ratio is the signal divided by the typical size of its random noise.
///
/// Returns `S t / sqrt(S t + n ((B + D) t + R^2))` for the CCD noise model.
///
/// All inputs must be finite. Source, sky and dark rates and read noise must be
/// at least zero; pixels and exposure must be greater than zero. Units are
/// electrons and a consistent time unit, as described in the module documentation.
/// # Usage
///
/// Use this to predict the ratio of a known source in a known exposure. To find the exposure
/// for a wanted ratio use [`exposure_time`]; to find the faintest source use
/// [`limiting_source_rate`]. Rates are electrons per time unit (sky and dark per pixel), read
/// noise is electrons rms per pixel, `pixels` may be fractional, and `exposure` uses the same
/// time unit as the rates. Works for `f32` and `f64`; prefer `f64` for long exposures or large
/// counts. Common mistakes: sky rate given for the whole aperture instead of per pixel, and
/// all-zero noise with zero source, which gives `Error::NoValue`.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The CCD equation follows Howell, Handbook of CCD Astronomy, as a usual source; that text was not read and no page, equation or DOI is cited. The code is written from the equation in the spec.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, or
/// [`Error::NoValue`] for zero variance or a nonfinite result.
///
/// # Examples
///
/// With no background or read noise, four electrons give a ratio of exactly two.
/// ```
/// let ratio = ricemath_astro_obs::snr::signal_to_noise(4.0_f64, 0.0, 0.0, 0.0, 1.0, 1.0)?;
/// assert_eq!(ratio, 2.0);
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
///
/// # How it fits
///
/// Get the source rate from [`count_rate`](crate::magnitude::count_rate). To find the exposure for
/// a wanted ratio, use [`exposure_time`]. Read about [signal-to-noise
/// ratio](https://en.wikipedia.org/wiki/Signal-to-noise_ratio).
///
/// # See also
///
/// - [`exposure_time`]: the exposure for a wanted ratio.
/// - [`limiting_source_rate`]: the faintest source rate for a wanted ratio.
/// # References
/// - Method: `docs/methods/snr.md#signal_to_noise` (kind: derived).
/// - No source text was read for this function.
pub fn signal_to_noise<T: Float>(
    source_rate: T,
    sky_rate: T,
    dark_rate: T,
    read_noise: T,
    pixels: T,
    exposure: T,
) -> Result<T, Error> {
    nonnegative("source_rate", source_rate)?;
    check_noise(sky_rate, dark_rate, read_noise)?;
    check_positive("pixels", pixels)?;
    check_positive("exposure", exposure)?;

    let signal = source_rate * exposure;
    let noise = pixels * ((sky_rate + dark_rate) * exposure + read_noise * read_noise);
    let variance = signal + noise;
    if variance == T::ZERO {
        return Err(no_value("the variance is zero"));
    }
    value(signal / variance.sqrt())
}

/// Returns the exposure time that reaches the requested signal-to-noise ratio.
///
/// The signal-to-noise ratio is the signal divided by the typical size of its random noise.
///
/// Computes `(a + hypot(a, b)) / (2 S^2)`, where
/// `a = snr^2 (S + n (B + D))` and `b = 2 S snr R sqrt(n)`.
/// All inputs must be finite. The ratio, source rate and pixels must be greater
/// than zero; sky and dark rates and read noise must be at least zero.
/// # Usage
///
/// Use this to plan an exposure for a wanted ratio. To predict the ratio of a given exposure
/// use [`signal_to_noise`]. `snr` and `source_rate` must be greater than 0 (a zero source has
/// no finite time). Sky and dark rates are per pixel per time unit, read noise is electrons rms
/// per pixel, and the result is in the time unit of the rates. Works for `f32` and `f64`.
/// Common mistakes: a total sky rate instead of a per-pixel one, and read noise in
/// electrons squared.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The CCD equation follows Howell, Handbook of CCD Astronomy, as a usual source; that text was not read and no page, equation or DOI is cited. The code is written from the equation in the spec.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, or
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// A noiseless source of four electrons per time unit reaches two in exactly one time unit.
/// ```
/// let time = ricemath_astro_obs::snr::exposure_time(2.0_f64, 4.0, 0.0, 0.0, 0.0, 1.0)?;
/// assert_eq!(time, 1.0);
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
///
/// # How it fits
///
/// This inverts [`signal_to_noise`] for t. To solve for the source
/// rate instead, use [`limiting_source_rate`]. Read about
/// [signal-to-noise](https://en.wikipedia.org/wiki/Signal-to-noise_ratio).
///
/// # See also
///
/// - [`signal_to_noise`]: the forward equation; its inverse in the exposure.
/// - [`limiting_source_rate`]: solves for the source rate instead of the time.
/// # References
/// - Method: `docs/methods/snr.md#exposure_time` (kind: derived).
/// - No source text was read for this function.
pub fn exposure_time<T: Float>(
    snr: T,
    source_rate: T,
    sky_rate: T,
    dark_rate: T,
    read_noise: T,
    pixels: T,
) -> Result<T, Error> {
    check_positive("snr", snr)?;
    check_positive("source_rate", source_rate)?;
    check_noise(sky_rate, dark_rate, read_noise)?;
    check_positive("pixels", pixels)?;

    let a = snr * snr * (source_rate + pixels * (sky_rate + dark_rate));
    let b = T::TWO * source_rate * snr * read_noise * pixels.sqrt();
    value((a + a.hypot(b)) / (T::TWO * source_rate * source_rate))
}

/// Returns the faintest source rate that reaches the requested ratio in an exposure.
///
/// The signal-to-noise ratio is the signal divided by the typical size of its random noise.
///
/// Computes `snr (snr + hypot(snr, 2 sqrt(N))) / (2 t)`, where
/// `N = n ((B + D) t + R^2)`. All inputs must be finite. The ratio,
/// exposure and pixels must be greater than zero; sky and dark rates and
/// read noise must be at least zero.
/// # Usage
///
/// Use this to find the faintest source rate that reaches a ratio in a fixed exposure. To find
/// the exposure for a given source use [`exposure_time`]. `snr` and `exposure` must be greater
/// than 0; sky and dark rates are per pixel per time unit, and read noise is electrons rms per
/// pixel. The result is in electrons per time unit from the whole source. Works for `f32` and
/// `f64`. Common mistakes: mixing the time unit of `exposure` with that of the rates, and
/// passing a zero `snr`.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The CCD equation follows Howell, Handbook of CCD Astronomy, as a usual source; that text was not read and no page, equation or DOI is cited. The code is written from the equation in the spec.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, or
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// With no background or read noise, a ratio of two in one time unit requires exactly four.
/// ```
/// let rate = ricemath_astro_obs::snr::limiting_source_rate(2.0_f64, 1.0, 0.0, 0.0, 0.0, 1.0)?;
/// assert_eq!(rate, 4.0);
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
///
/// # How it fits
///
/// This inverts [`signal_to_noise`] for the source rate. To solve for
/// the time instead, use [`exposure_time`]. Read about [quadratic
/// equation](https://en.wikipedia.org/wiki/Quadratic_equation).
///
/// # See also
///
/// - [`signal_to_noise`]: the forward equation; its inverse in the source rate.
/// - [`exposure_time`]: solves for the exposure instead of the source rate.
/// # References
/// - Method: `docs/methods/snr.md#limiting_source_rate` (kind: derived).
/// - No source text was read for this function.
pub fn limiting_source_rate<T: Float>(
    snr: T,
    exposure: T,
    sky_rate: T,
    dark_rate: T,
    read_noise: T,
    pixels: T,
) -> Result<T, Error> {
    check_positive("snr", snr)?;
    check_positive("exposure", exposure)?;
    check_noise(sky_rate, dark_rate, read_noise)?;
    check_positive("pixels", pixels)?;

    let noise = pixels * ((sky_rate + dark_rate) * exposure + read_noise * read_noise);
    value(snr * (snr + snr.hypot(T::TWO * noise.sqrt())) / (T::TWO * exposure))
}

fn ccd_noise<T: Float>(read: T, digit: T, pixels: T, sky_pixels: T) -> Result<(T, T), Error> {
    Ok((
        value(pixels * (T::ONE + pixels / sky_pixels))?,
        value(read.hypot(digit))?,
    ))
}

/// Returns how clean a measurement is on a camera, when the sky level is itself measured with noise
/// and the count is rounded to whole numbers.
///
/// CCD means charge-coupled device, a camera sensor. Signal-to-noise ratio compares the signal with
/// the typical size of its random noise.
///
/// Returns the CCD ratio including sky-estimate and digitization noise.
/// # Usage
/// Uses [`signal_to_noise`] with the effective noise in the module model.
/// `digitization_noise` is electrons rms (gain times ADU rounding rms);
/// `sky_pixels` is positive. Inputs are checked in argument order.
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The CCD equation follows Howell, Handbook of CCD Astronomy, as a usual source; that text was not read and no page, equation or DOI is cited. The code is written from the equation in the spec.
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid or nonfinite argument;
/// [`Error::NoValue`] for zero variance or a nonfinite effective noise or result.
/// # Examples
/// ```
/// let ratio = ricemath_astro_obs::snr::signal_to_noise_ccd(
///     4.0_f64, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0)?;
/// assert_eq!(ratio, 2.0);
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
/// # How it fits
///
/// [`exposure_time_ccd`] and
/// [`limiting_source_rate_ccd`] solve this equation for the
/// time and for the rate.
///
/// # See also
/// [`exposure_time_ccd`] and [`limiting_source_rate_ccd`] invert this equation.
/// # References
/// - Method: `docs/methods/snr.md#signal_to_noise_ccd` (kind: derived).
/// - No source text was read for this function.
pub fn signal_to_noise_ccd<T: Float>(
    source_rate: T,
    sky_rate: T,
    dark_rate: T,
    read_noise: T,
    digitization_noise: T,
    pixels: T,
    sky_pixels: T,
    exposure: T,
) -> Result<T, Error> {
    nonnegative("source_rate", source_rate)?;
    check_noise(sky_rate, dark_rate, read_noise)?;
    nonnegative("digitization_noise", digitization_noise)?;
    check_positive("pixels", pixels)?;
    check_positive("sky_pixels", sky_pixels)?;
    check_positive("exposure", exposure)?;
    let (n, r) = ccd_noise(read_noise, digitization_noise, pixels, sky_pixels)?;
    signal_to_noise(source_rate, sky_rate, dark_rate, r, n, exposure)
}

/// Returns how long to expose a camera to reach a wanted ratio, when the sky level is measured with
/// noise and the count is rounded.
///
/// CCD means charge-coupled device, a camera sensor. Signal-to-noise ratio compares the signal with
/// the typical size of its random noise.
///
/// Returns the exposure for a CCD ratio including sky and digitization errors.
/// # Usage
/// Uses [`exposure_time`] with `n (1 + n/n_B)` and `hypot(R, G)`.
/// `snr`, `source_rate`, `pixels`, and `sky_pixels` must be positive.
/// Other input rules and units follow [`signal_to_noise_ccd`].
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The CCD equation follows Howell, Handbook of CCD Astronomy, as a usual source; that text was not read and no page, equation or DOI is cited. The code is written from the equation in the spec.
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument, or
/// [`Error::NoValue`] for nonfinite effective noise or a nonfinite result.
/// # Examples
/// ```
/// let time = ricemath_astro_obs::snr::exposure_time_ccd(
///     2.0_f64, 4.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0)?;
/// assert_eq!(time, 1.0);
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
/// # How it fits
///
/// It is the inverse of [`signal_to_noise_ccd`] for the time.
///
/// # See also
/// [`signal_to_noise_ccd`] predicts the ratio; [`limiting_source_rate_ccd`] solves for rate.
/// # References
/// - Method: `docs/methods/snr.md#exposure_time_ccd` (kind: derived).
/// - No source text was read for this function.
pub fn exposure_time_ccd<T: Float>(
    snr: T,
    source_rate: T,
    sky_rate: T,
    dark_rate: T,
    read_noise: T,
    digitization_noise: T,
    pixels: T,
    sky_pixels: T,
) -> Result<T, Error> {
    check_positive("snr", snr)?;
    check_positive("source_rate", source_rate)?;
    check_noise(sky_rate, dark_rate, read_noise)?;
    nonnegative("digitization_noise", digitization_noise)?;
    check_positive("pixels", pixels)?;
    check_positive("sky_pixels", sky_pixels)?;
    let (n, r) = ccd_noise(read_noise, digitization_noise, pixels, sky_pixels)?;
    exposure_time(snr, source_rate, sky_rate, dark_rate, r, n)
}

/// Returns the faintest source that you can measure at the wanted ratio in a fixed time, when the
/// sky level is measured with noise and the count is rounded.
///
/// CCD means charge-coupled device, a camera sensor. Signal-to-noise ratio compares the signal with
/// the typical size of its random noise.
///
/// Returns the faintest CCD source rate including sky and digitization errors.
/// # Usage
/// Uses [`limiting_source_rate`] with `n (1 + n/n_B)` and `hypot(R, G)`.
/// The ratio, exposure, pixels and sky pixels must be positive.
/// Other rules follow [`signal_to_noise_ccd`]; the result is electrons per time unit.
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The CCD equation follows Howell, Handbook of CCD Astronomy, as a usual source; that text was not read and no page, equation or DOI is cited. The code is written from the equation in the spec.
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument, or
/// [`Error::NoValue`] for nonfinite effective noise or a nonfinite result.
/// # Examples
/// ```
/// let rate = ricemath_astro_obs::snr::limiting_source_rate_ccd(
///     2.0_f64, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0)?;
/// assert_eq!(rate, 4.0);
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
/// # How it fits
///
/// It is the inverse of [`signal_to_noise_ccd`] for the rate.
///
/// # See also
/// [`signal_to_noise_ccd`] predicts the ratio; [`exposure_time_ccd`] solves for time.
/// # References
/// - Method: `docs/methods/snr.md#limiting_source_rate_ccd` (kind: derived).
/// - No source text was read for this function.
pub fn limiting_source_rate_ccd<T: Float>(
    snr: T,
    exposure: T,
    sky_rate: T,
    dark_rate: T,
    read_noise: T,
    digitization_noise: T,
    pixels: T,
    sky_pixels: T,
) -> Result<T, Error> {
    check_positive("snr", snr)?;
    check_positive("exposure", exposure)?;
    check_noise(sky_rate, dark_rate, read_noise)?;
    nonnegative("digitization_noise", digitization_noise)?;
    check_positive("pixels", pixels)?;
    check_positive("sky_pixels", sky_pixels)?;
    let (n, r) = ccd_noise(read_noise, digitization_noise, pixels, sky_pixels)?;
    limiting_source_rate(snr, exposure, sky_rate, dark_rate, r, n)
}

use crate::uncertain::{
    Limit, Measured, Propagated, PropagationPolicy, Uncertain, UncertainError, narrow,
    propagate_with,
};

/// Derivatives of the signal to noise with respect to the source rate, the sky rate, the dark
/// rate, the squared read noise, the pixels and the exposure.
fn snr_derivatives(s: f64, sky: f64, dark: f64, q: f64, p: f64, t: f64) -> [f64; 6] {
    let var = s * t + p * ((sky + dark) * t + q);
    let w = var * libm::sqrt(var);
    let e = s * t * p * t / (2.0 * w);
    [
        t * (2.0 * var - s * t) / (2.0 * w),
        -e,
        -e,
        -s * t * p / (2.0 * w),
        -s * t * ((sky + dark) * t + q) / (2.0 * w),
        s * (2.0 * var - t * (s + p * (sky + dark))) / (2.0 * w),
    ]
}

/// Derivatives of the exposure time with respect to the ratio, the source rate, the sky rate, the
/// dark rate, the squared read noise and the pixels.
fn exposure_derivatives(r: f64, s: f64, sky: f64, dark: f64, q: f64, p: f64, t: f64) -> [f64; 6] {
    let a = r * r * (s + p * (sky + dark));
    let h = libm::hypot(a, 2.0 * s * r * libm::sqrt(p * q));
    let r2 = r * r;
    [
        (2.0 * r * (s + p * (sky + dark)) * t + 2.0 * r * p * q) / h,
        -(2.0 * s * t * t - r2 * t) / h,
        r2 * p * t / h,
        r2 * p * t / h,
        r2 * p / h,
        (r2 * (sky + dark) * t + r2 * q) / h,
    ]
}

/// Derivatives of the limiting source rate with respect to the ratio, the exposure, the sky
/// rate, the dark rate, the squared read noise and the pixels.
fn limiting_derivatives(r: f64, t: f64, sky: f64, dark: f64, q: f64, p: f64, x: f64) -> [f64; 6] {
    let big_n = p * ((sky + dark) * t + q);
    let h = libm::hypot(r, 2.0 * libm::sqrt(big_n));
    let kk = r / (h * t);
    [
        (2.0 * r + h + r * r / h) / (2.0 * t),
        -x / t + kk * p * (sky + dark),
        kk * p * t,
        kk * p * t,
        kk * p,
        kk * ((sky + dark) * t + q),
    ]
}
fn signal_to_noise_gradient(v: [f64; 6], _x: f64) -> [f64; 6] {
    let [s, sky, dark, rd, p, t] = v;
    let [g0, g1, g2, g3, g4, g5] = snr_derivatives(s, sky, dark, rd * rd, p, t);
    [g0, g1, g2, 2.0 * rd * g3, g4, g5]
}

fn signal_to_noise_core(
    value: [f64; 6],
    std_dev: [f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
    tolerant: bool,
) -> Result<Propagated<f64, 6>, UncertainError> {
    const LIMITS: [Limit; 6] = [
        Limit {
            name: "source_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "sky_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "dark_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "read_noise",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "pixels",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "exposure",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 6] = [
        "no single finite slope with respect to source_rate",
        "no single finite slope with respect to sky_rate",
        "no single finite slope with respect to dark_rate",
        "no single finite slope with respect to read_noise",
        "no single finite slope with respect to pixels",
        "no single finite slope with respect to exposure",
    ];
    let v = value;
    let x = signal_to_noise(v[0], v[1], v[2], v[3], v[4], v[5])?;
    let g = signal_to_noise_gradient(v, x);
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

/// The signal to noise of a source, with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`signal_to_noise`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::signal_to_noise_propagate;
/// let p = signal_to_noise_propagate([100.0, 5.0, 0.1, 10.0, 25.0, 60.0], [1.0, 0.05, 0.001, 0.1, 0.25, 0.6], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 6);
/// ```
///
/// # How it fits
///
/// This form of [`signal_to_noise`] carries a standard deviation with each number.
///
/// # See also
///
/// [`signal_to_noise`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`signal_to_noise`].
pub fn signal_to_noise_propagate(
    value: [f64; 6],
    std_dev: [f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<f64, 6>, UncertainError> {
    signal_to_noise_core(value, std_dev, correlation, false)
}

/// The signal to noise of a source, with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`signal_to_noise`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::signal_to_noise_u;
/// let y = signal_to_noise_u(
/// Measured::new(100.0, 1.0).unwrap(),
/// Measured::new(5.0, 0.05).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(25.0, 0.25).unwrap(),
/// Measured::new(60.0, 0.6).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`signal_to_noise`] carries a standard deviation with each number.
///
/// # See also
///
/// [`signal_to_noise`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`signal_to_noise`].
pub fn signal_to_noise_u(
    source_rate: Measured<f64>,
    sky_rate: Measured<f64>,
    dark_rate: Measured<f64>,
    read_noise: Measured<f64>,
    pixels: Measured<f64>,
    exposure: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    signal_to_noise_core(
        [
            source_rate.value(),
            sky_rate.value(),
            dark_rate.value(),
            read_noise.value(),
            pixels.value(),
            exposure.value(),
        ],
        [
            source_rate.std_dev(),
            sky_rate.std_dev(),
            dark_rate.std_dev(),
            read_noise.std_dev(),
            pixels.std_dev(),
            exposure.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The signal to noise of a source, with its standard deviation (`f32` form: the derivatives run in `f64`, the value is the
/// plain `f32` result).
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`signal_to_noise`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::signal_to_noise_u_f32;
/// let y = signal_to_noise_u_f32(
/// Measured::new(100.0, 1.0).unwrap(),
/// Measured::new(5.0, 0.05).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(25.0, 0.25).unwrap(),
/// Measured::new(60.0, 0.6).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`signal_to_noise`] carries a standard deviation with each number.
///
/// # See also
///
/// [`signal_to_noise`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`signal_to_noise`].
pub fn signal_to_noise_u_f32(
    source_rate: Measured<f32>,
    sky_rate: Measured<f32>,
    dark_rate: Measured<f32>,
    read_noise: Measured<f32>,
    pixels: Measured<f32>,
    exposure: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = signal_to_noise(
        source_rate.value(),
        sky_rate.value(),
        dark_rate.value(),
        read_noise.value(),
        pixels.value(),
        exposure.value(),
    )?;
    let p = signal_to_noise_core(
        [
            f64::from(source_rate.value()),
            f64::from(sky_rate.value()),
            f64::from(dark_rate.value()),
            f64::from(read_noise.value()),
            f64::from(pixels.value()),
            f64::from(exposure.value()),
        ],
        [
            f64::from(source_rate.std_dev()),
            f64::from(sky_rate.std_dev()),
            f64::from(dark_rate.std_dev()),
            f64::from(read_noise.std_dev()),
            f64::from(pixels.std_dev()),
            f64::from(exposure.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn exposure_time_gradient(v: [f64; 6], x: f64) -> [f64; 6] {
    let [r, s, sky, dark, rd, p] = v;
    let [g0, g1, g2, g3, g4, g5] = exposure_derivatives(r, s, sky, dark, rd * rd, p, x);
    [g0, g1, g2, g3, 2.0 * rd * g4, g5]
}

fn exposure_time_core(
    value: [f64; 6],
    std_dev: [f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
    tolerant: bool,
) -> Result<Propagated<f64, 6>, UncertainError> {
    const LIMITS: [Limit; 6] = [
        Limit {
            name: "snr",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "source_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "sky_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "dark_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "read_noise",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "pixels",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 6] = [
        "no single finite slope with respect to snr",
        "no single finite slope with respect to source_rate",
        "no single finite slope with respect to sky_rate",
        "no single finite slope with respect to dark_rate",
        "no single finite slope with respect to read_noise",
        "no single finite slope with respect to pixels",
    ];
    let v = value;
    let x = exposure_time(v[0], v[1], v[2], v[3], v[4], v[5])?;
    let g = exposure_time_gradient(v, x);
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

/// The exposure time for a signal to noise, with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`exposure_time`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::exposure_time_propagate;
/// let p = exposure_time_propagate([10.0, 100.0, 5.0, 0.1, 10.0, 25.0], [0.1, 1.0, 0.05, 0.001, 0.1, 0.25], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 6);
/// ```
///
/// # How it fits
///
/// This form of [`exposure_time`] carries a standard deviation with each number.
///
/// # See also
///
/// [`exposure_time`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`exposure_time`].
pub fn exposure_time_propagate(
    value: [f64; 6],
    std_dev: [f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<f64, 6>, UncertainError> {
    exposure_time_core(value, std_dev, correlation, false)
}

/// The exposure time for a signal to noise, with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`exposure_time`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::exposure_time_u;
/// let y = exposure_time_u(
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(100.0, 1.0).unwrap(),
/// Measured::new(5.0, 0.05).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(25.0, 0.25).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`exposure_time`] carries a standard deviation with each number.
///
/// # See also
///
/// [`exposure_time`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`exposure_time`].
pub fn exposure_time_u(
    snr: Measured<f64>,
    source_rate: Measured<f64>,
    sky_rate: Measured<f64>,
    dark_rate: Measured<f64>,
    read_noise: Measured<f64>,
    pixels: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    exposure_time_core(
        [
            snr.value(),
            source_rate.value(),
            sky_rate.value(),
            dark_rate.value(),
            read_noise.value(),
            pixels.value(),
        ],
        [
            snr.std_dev(),
            source_rate.std_dev(),
            sky_rate.std_dev(),
            dark_rate.std_dev(),
            read_noise.std_dev(),
            pixels.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The exposure time for a signal to noise, with its standard deviation (`f32` form: the derivatives run in `f64`, the value is the
/// plain `f32` result).
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`exposure_time`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::exposure_time_u_f32;
/// let y = exposure_time_u_f32(
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(100.0, 1.0).unwrap(),
/// Measured::new(5.0, 0.05).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(25.0, 0.25).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`exposure_time`] carries a standard deviation with each number.
///
/// # See also
///
/// [`exposure_time`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`exposure_time`].
pub fn exposure_time_u_f32(
    snr: Measured<f32>,
    source_rate: Measured<f32>,
    sky_rate: Measured<f32>,
    dark_rate: Measured<f32>,
    read_noise: Measured<f32>,
    pixels: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = exposure_time(
        snr.value(),
        source_rate.value(),
        sky_rate.value(),
        dark_rate.value(),
        read_noise.value(),
        pixels.value(),
    )?;
    let p = exposure_time_core(
        [
            f64::from(snr.value()),
            f64::from(source_rate.value()),
            f64::from(sky_rate.value()),
            f64::from(dark_rate.value()),
            f64::from(read_noise.value()),
            f64::from(pixels.value()),
        ],
        [
            f64::from(snr.std_dev()),
            f64::from(source_rate.std_dev()),
            f64::from(sky_rate.std_dev()),
            f64::from(dark_rate.std_dev()),
            f64::from(read_noise.std_dev()),
            f64::from(pixels.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn limiting_source_rate_gradient(v: [f64; 6], x: f64) -> [f64; 6] {
    let [r, t, sky, dark, rd, p] = v;
    let [g0, g1, g2, g3, g4, g5] = limiting_derivatives(r, t, sky, dark, rd * rd, p, x);
    [g0, g1, g2, g3, 2.0 * rd * g4, g5]
}

fn limiting_source_rate_core(
    value: [f64; 6],
    std_dev: [f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
    tolerant: bool,
) -> Result<Propagated<f64, 6>, UncertainError> {
    const LIMITS: [Limit; 6] = [
        Limit {
            name: "snr",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "exposure",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "sky_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "dark_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "read_noise",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "pixels",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 6] = [
        "no single finite slope with respect to snr",
        "no single finite slope with respect to exposure",
        "no single finite slope with respect to sky_rate",
        "no single finite slope with respect to dark_rate",
        "no single finite slope with respect to read_noise",
        "no single finite slope with respect to pixels",
    ];
    let v = value;
    let x = limiting_source_rate(v[0], v[1], v[2], v[3], v[4], v[5])?;
    let g = limiting_source_rate_gradient(v, x);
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

/// The faintest source rate for a signal to noise, with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`limiting_source_rate`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::limiting_source_rate_propagate;
/// let p = limiting_source_rate_propagate([10.0, 60.0, 5.0, 0.1, 10.0, 25.0], [0.1, 0.6, 0.05, 0.001, 0.1, 0.25], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 6);
/// ```
///
/// # How it fits
///
/// This form of [`limiting_source_rate`] carries a standard deviation with each number.
///
/// # See also
///
/// [`limiting_source_rate`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`limiting_source_rate`].
pub fn limiting_source_rate_propagate(
    value: [f64; 6],
    std_dev: [f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<f64, 6>, UncertainError> {
    limiting_source_rate_core(value, std_dev, correlation, false)
}

/// The faintest source rate for a signal to noise, with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`limiting_source_rate`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::limiting_source_rate_u;
/// let y = limiting_source_rate_u(
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(60.0, 0.6).unwrap(),
/// Measured::new(5.0, 0.05).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(25.0, 0.25).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`limiting_source_rate`] carries a standard deviation with each number.
///
/// # See also
///
/// [`limiting_source_rate`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`limiting_source_rate`].
pub fn limiting_source_rate_u(
    snr: Measured<f64>,
    exposure: Measured<f64>,
    sky_rate: Measured<f64>,
    dark_rate: Measured<f64>,
    read_noise: Measured<f64>,
    pixels: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    limiting_source_rate_core(
        [
            snr.value(),
            exposure.value(),
            sky_rate.value(),
            dark_rate.value(),
            read_noise.value(),
            pixels.value(),
        ],
        [
            snr.std_dev(),
            exposure.std_dev(),
            sky_rate.std_dev(),
            dark_rate.std_dev(),
            read_noise.std_dev(),
            pixels.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The faintest source rate for a signal to noise, with its standard deviation (`f32` form: the derivatives run in `f64`, the value is the
/// plain `f32` result).
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`limiting_source_rate`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::limiting_source_rate_u_f32;
/// let y = limiting_source_rate_u_f32(
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(60.0, 0.6).unwrap(),
/// Measured::new(5.0, 0.05).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(25.0, 0.25).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`limiting_source_rate`] carries a standard deviation with each number.
///
/// # See also
///
/// [`limiting_source_rate`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`limiting_source_rate`].
pub fn limiting_source_rate_u_f32(
    snr: Measured<f32>,
    exposure: Measured<f32>,
    sky_rate: Measured<f32>,
    dark_rate: Measured<f32>,
    read_noise: Measured<f32>,
    pixels: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = limiting_source_rate(
        snr.value(),
        exposure.value(),
        sky_rate.value(),
        dark_rate.value(),
        read_noise.value(),
        pixels.value(),
    )?;
    let p = limiting_source_rate_core(
        [
            f64::from(snr.value()),
            f64::from(exposure.value()),
            f64::from(sky_rate.value()),
            f64::from(dark_rate.value()),
            f64::from(read_noise.value()),
            f64::from(pixels.value()),
        ],
        [
            f64::from(snr.std_dev()),
            f64::from(exposure.std_dev()),
            f64::from(sky_rate.std_dev()),
            f64::from(dark_rate.std_dev()),
            f64::from(read_noise.std_dev()),
            f64::from(pixels.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn signal_to_noise_ccd_gradient(v: [f64; 8], _x: f64) -> [f64; 8] {
    let [s, sky, dark, rd, dg, p, sp, t] = v;
    let n = p * (1.0 + p / sp);
    let [g0, g1, g2, g3, g4, g5] = snr_derivatives(s, sky, dark, rd * rd + dg * dg, n, t);
    let m = 1.0 + 2.0 * p / sp;
    let m2 = -p * p / (sp * sp);
    [
        g0,
        g1,
        g2,
        2.0 * rd * g3,
        2.0 * dg * g3,
        g4 * m,
        g4 * m2,
        g5,
    ]
}

fn signal_to_noise_ccd_core(
    value: [f64; 8],
    std_dev: [f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
    tolerant: bool,
) -> Result<Propagated<f64, 8>, UncertainError> {
    const LIMITS: [Limit; 8] = [
        Limit {
            name: "source_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "sky_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "dark_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "read_noise",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "digitization_noise",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "pixels",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "sky_pixels",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "exposure",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 8] = [
        "no single finite slope with respect to source_rate",
        "no single finite slope with respect to sky_rate",
        "no single finite slope with respect to dark_rate",
        "no single finite slope with respect to read_noise",
        "no single finite slope with respect to digitization_noise",
        "no single finite slope with respect to pixels",
        "no single finite slope with respect to sky_pixels",
        "no single finite slope with respect to exposure",
    ];
    let v = value;
    let x = signal_to_noise_ccd(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])?;
    let g = signal_to_noise_ccd_gradient(v, x);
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

/// The signal to noise of a source on a CCD, with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`signal_to_noise_ccd`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::signal_to_noise_ccd_propagate;
/// let p = signal_to_noise_ccd_propagate([100.0, 5.0, 0.1, 10.0, 0.3, 25.0, 400.0, 60.0], [1.0, 0.05, 0.001, 0.1, 0.003, 0.25, 4.0, 0.6], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 8);
/// ```
///
/// # How it fits
///
/// This form of [`signal_to_noise_ccd`] carries a standard deviation with each number.
///
/// # See also
///
/// [`signal_to_noise_ccd`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`signal_to_noise_ccd`].
pub fn signal_to_noise_ccd_propagate(
    value: [f64; 8],
    std_dev: [f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
) -> Result<Propagated<f64, 8>, UncertainError> {
    signal_to_noise_ccd_core(value, std_dev, correlation, false)
}

/// The signal to noise of a source on a CCD, with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`signal_to_noise_ccd`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::signal_to_noise_ccd_u;
/// let y = signal_to_noise_ccd_u(
/// Measured::new(100.0, 1.0).unwrap(),
/// Measured::new(5.0, 0.05).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(0.3, 0.003).unwrap(),
/// Measured::new(25.0, 0.25).unwrap(),
/// Measured::new(400.0, 4.0).unwrap(),
/// Measured::new(60.0, 0.6).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`signal_to_noise_ccd`] carries a standard deviation with each number.
///
/// # See also
///
/// [`signal_to_noise_ccd`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`signal_to_noise_ccd`].
pub fn signal_to_noise_ccd_u(
    source_rate: Measured<f64>,
    sky_rate: Measured<f64>,
    dark_rate: Measured<f64>,
    read_noise: Measured<f64>,
    digitization_noise: Measured<f64>,
    pixels: Measured<f64>,
    sky_pixels: Measured<f64>,
    exposure: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    signal_to_noise_ccd_core(
        [
            source_rate.value(),
            sky_rate.value(),
            dark_rate.value(),
            read_noise.value(),
            digitization_noise.value(),
            pixels.value(),
            sky_pixels.value(),
            exposure.value(),
        ],
        [
            source_rate.std_dev(),
            sky_rate.std_dev(),
            dark_rate.std_dev(),
            read_noise.std_dev(),
            digitization_noise.std_dev(),
            pixels.std_dev(),
            sky_pixels.std_dev(),
            exposure.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The signal to noise of a source on a CCD, with its standard deviation (`f32` form: the derivatives run in `f64`, the value is the
/// plain `f32` result).
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`signal_to_noise_ccd`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::signal_to_noise_ccd_u_f32;
/// let y = signal_to_noise_ccd_u_f32(
/// Measured::new(100.0, 1.0).unwrap(),
/// Measured::new(5.0, 0.05).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(0.3, 0.003).unwrap(),
/// Measured::new(25.0, 0.25).unwrap(),
/// Measured::new(400.0, 4.0).unwrap(),
/// Measured::new(60.0, 0.6).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`signal_to_noise_ccd`] carries a standard deviation with each number.
///
/// # See also
///
/// [`signal_to_noise_ccd`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`signal_to_noise_ccd`].
pub fn signal_to_noise_ccd_u_f32(
    source_rate: Measured<f32>,
    sky_rate: Measured<f32>,
    dark_rate: Measured<f32>,
    read_noise: Measured<f32>,
    digitization_noise: Measured<f32>,
    pixels: Measured<f32>,
    sky_pixels: Measured<f32>,
    exposure: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = signal_to_noise_ccd(
        source_rate.value(),
        sky_rate.value(),
        dark_rate.value(),
        read_noise.value(),
        digitization_noise.value(),
        pixels.value(),
        sky_pixels.value(),
        exposure.value(),
    )?;
    let p = signal_to_noise_ccd_core(
        [
            f64::from(source_rate.value()),
            f64::from(sky_rate.value()),
            f64::from(dark_rate.value()),
            f64::from(read_noise.value()),
            f64::from(digitization_noise.value()),
            f64::from(pixels.value()),
            f64::from(sky_pixels.value()),
            f64::from(exposure.value()),
        ],
        [
            f64::from(source_rate.std_dev()),
            f64::from(sky_rate.std_dev()),
            f64::from(dark_rate.std_dev()),
            f64::from(read_noise.std_dev()),
            f64::from(digitization_noise.std_dev()),
            f64::from(pixels.std_dev()),
            f64::from(sky_pixels.std_dev()),
            f64::from(exposure.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn exposure_time_ccd_gradient(v: [f64; 8], x: f64) -> [f64; 8] {
    let [r, s, sky, dark, rd, dg, p, sp] = v;
    let n = p * (1.0 + p / sp);
    let [g0, g1, g2, g3, g4, g5] = exposure_derivatives(r, s, sky, dark, rd * rd + dg * dg, n, x);
    let m = 1.0 + 2.0 * p / sp;
    let m2 = -p * p / (sp * sp);
    [
        g0,
        g1,
        g2,
        g3,
        2.0 * rd * g4,
        2.0 * dg * g4,
        g5 * m,
        g5 * m2,
    ]
}

fn exposure_time_ccd_core(
    value: [f64; 8],
    std_dev: [f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
    tolerant: bool,
) -> Result<Propagated<f64, 8>, UncertainError> {
    const LIMITS: [Limit; 8] = [
        Limit {
            name: "snr",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "source_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "sky_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "dark_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "read_noise",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "digitization_noise",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "pixels",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "sky_pixels",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 8] = [
        "no single finite slope with respect to snr",
        "no single finite slope with respect to source_rate",
        "no single finite slope with respect to sky_rate",
        "no single finite slope with respect to dark_rate",
        "no single finite slope with respect to read_noise",
        "no single finite slope with respect to digitization_noise",
        "no single finite slope with respect to pixels",
        "no single finite slope with respect to sky_pixels",
    ];
    let v = value;
    let x = exposure_time_ccd(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])?;
    let g = exposure_time_ccd_gradient(v, x);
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

/// The exposure time for a signal to noise on a CCD, with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`exposure_time_ccd`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::exposure_time_ccd_propagate;
/// let p = exposure_time_ccd_propagate([10.0, 100.0, 5.0, 0.1, 10.0, 0.3, 25.0, 400.0], [0.1, 1.0, 0.05, 0.001, 0.1, 0.003, 0.25, 4.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 8);
/// ```
///
/// # How it fits
///
/// This form of [`exposure_time_ccd`] carries a standard deviation with each number.
///
/// # See also
///
/// [`exposure_time_ccd`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`exposure_time_ccd`].
pub fn exposure_time_ccd_propagate(
    value: [f64; 8],
    std_dev: [f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
) -> Result<Propagated<f64, 8>, UncertainError> {
    exposure_time_ccd_core(value, std_dev, correlation, false)
}

/// The exposure time for a signal to noise on a CCD, with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`exposure_time_ccd`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::exposure_time_ccd_u;
/// let y = exposure_time_ccd_u(
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(100.0, 1.0).unwrap(),
/// Measured::new(5.0, 0.05).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(0.3, 0.003).unwrap(),
/// Measured::new(25.0, 0.25).unwrap(),
/// Measured::new(400.0, 4.0).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`exposure_time_ccd`] carries a standard deviation with each number.
///
/// # See also
///
/// [`exposure_time_ccd`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`exposure_time_ccd`].
pub fn exposure_time_ccd_u(
    snr: Measured<f64>,
    source_rate: Measured<f64>,
    sky_rate: Measured<f64>,
    dark_rate: Measured<f64>,
    read_noise: Measured<f64>,
    digitization_noise: Measured<f64>,
    pixels: Measured<f64>,
    sky_pixels: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    exposure_time_ccd_core(
        [
            snr.value(),
            source_rate.value(),
            sky_rate.value(),
            dark_rate.value(),
            read_noise.value(),
            digitization_noise.value(),
            pixels.value(),
            sky_pixels.value(),
        ],
        [
            snr.std_dev(),
            source_rate.std_dev(),
            sky_rate.std_dev(),
            dark_rate.std_dev(),
            read_noise.std_dev(),
            digitization_noise.std_dev(),
            pixels.std_dev(),
            sky_pixels.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The exposure time for a signal to noise on a CCD, with its standard deviation (`f32` form: the derivatives run in `f64`, the value is the
/// plain `f32` result).
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`exposure_time_ccd`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::exposure_time_ccd_u_f32;
/// let y = exposure_time_ccd_u_f32(
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(100.0, 1.0).unwrap(),
/// Measured::new(5.0, 0.05).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(0.3, 0.003).unwrap(),
/// Measured::new(25.0, 0.25).unwrap(),
/// Measured::new(400.0, 4.0).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`exposure_time_ccd`] carries a standard deviation with each number.
///
/// # See also
///
/// [`exposure_time_ccd`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`exposure_time_ccd`].
pub fn exposure_time_ccd_u_f32(
    snr: Measured<f32>,
    source_rate: Measured<f32>,
    sky_rate: Measured<f32>,
    dark_rate: Measured<f32>,
    read_noise: Measured<f32>,
    digitization_noise: Measured<f32>,
    pixels: Measured<f32>,
    sky_pixels: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = exposure_time_ccd(
        snr.value(),
        source_rate.value(),
        sky_rate.value(),
        dark_rate.value(),
        read_noise.value(),
        digitization_noise.value(),
        pixels.value(),
        sky_pixels.value(),
    )?;
    let p = exposure_time_ccd_core(
        [
            f64::from(snr.value()),
            f64::from(source_rate.value()),
            f64::from(sky_rate.value()),
            f64::from(dark_rate.value()),
            f64::from(read_noise.value()),
            f64::from(digitization_noise.value()),
            f64::from(pixels.value()),
            f64::from(sky_pixels.value()),
        ],
        [
            f64::from(snr.std_dev()),
            f64::from(source_rate.std_dev()),
            f64::from(sky_rate.std_dev()),
            f64::from(dark_rate.std_dev()),
            f64::from(read_noise.std_dev()),
            f64::from(digitization_noise.std_dev()),
            f64::from(pixels.std_dev()),
            f64::from(sky_pixels.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn limiting_source_rate_ccd_gradient(v: [f64; 8], x: f64) -> [f64; 8] {
    let [r, t, sky, dark, rd, dg, p, sp] = v;
    let n = p * (1.0 + p / sp);
    let [g0, g1, g2, g3, g4, g5] = limiting_derivatives(r, t, sky, dark, rd * rd + dg * dg, n, x);
    let m = 1.0 + 2.0 * p / sp;
    let m2 = -p * p / (sp * sp);
    [
        g0,
        g1,
        g2,
        g3,
        2.0 * rd * g4,
        2.0 * dg * g4,
        g5 * m,
        g5 * m2,
    ]
}

fn limiting_source_rate_ccd_core(
    value: [f64; 8],
    std_dev: [f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
    tolerant: bool,
) -> Result<Propagated<f64, 8>, UncertainError> {
    const LIMITS: [Limit; 8] = [
        Limit {
            name: "snr",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "exposure",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "sky_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "dark_rate",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "read_noise",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "digitization_noise",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "pixels",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "sky_pixels",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 8] = [
        "no single finite slope with respect to snr",
        "no single finite slope with respect to exposure",
        "no single finite slope with respect to sky_rate",
        "no single finite slope with respect to dark_rate",
        "no single finite slope with respect to read_noise",
        "no single finite slope with respect to digitization_noise",
        "no single finite slope with respect to pixels",
        "no single finite slope with respect to sky_pixels",
    ];
    let v = value;
    let x = limiting_source_rate_ccd(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])?;
    let g = limiting_source_rate_ccd_gradient(v, x);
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

/// The faintest source rate for a signal to noise on a CCD, with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`limiting_source_rate_ccd`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::limiting_source_rate_ccd_propagate;
/// let p = limiting_source_rate_ccd_propagate([10.0, 60.0, 5.0, 0.1, 10.0, 0.3, 25.0, 400.0], [0.1, 0.6, 0.05, 0.001, 0.1, 0.003, 0.25, 4.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 8);
/// ```
///
/// # How it fits
///
/// This form of [`limiting_source_rate_ccd`] carries a standard deviation with each number.
///
/// # See also
///
/// [`limiting_source_rate_ccd`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`limiting_source_rate_ccd`].
pub fn limiting_source_rate_ccd_propagate(
    value: [f64; 8],
    std_dev: [f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
) -> Result<Propagated<f64, 8>, UncertainError> {
    limiting_source_rate_ccd_core(value, std_dev, correlation, false)
}

/// The faintest source rate for a signal to noise on a CCD, with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`limiting_source_rate_ccd`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::limiting_source_rate_ccd_u;
/// let y = limiting_source_rate_ccd_u(
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(60.0, 0.6).unwrap(),
/// Measured::new(5.0, 0.05).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(0.3, 0.003).unwrap(),
/// Measured::new(25.0, 0.25).unwrap(),
/// Measured::new(400.0, 4.0).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`limiting_source_rate_ccd`] carries a standard deviation with each number.
///
/// # See also
///
/// [`limiting_source_rate_ccd`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`limiting_source_rate_ccd`].
pub fn limiting_source_rate_ccd_u(
    snr: Measured<f64>,
    exposure: Measured<f64>,
    sky_rate: Measured<f64>,
    dark_rate: Measured<f64>,
    read_noise: Measured<f64>,
    digitization_noise: Measured<f64>,
    pixels: Measured<f64>,
    sky_pixels: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    limiting_source_rate_ccd_core(
        [
            snr.value(),
            exposure.value(),
            sky_rate.value(),
            dark_rate.value(),
            read_noise.value(),
            digitization_noise.value(),
            pixels.value(),
            sky_pixels.value(),
        ],
        [
            snr.std_dev(),
            exposure.std_dev(),
            sky_rate.std_dev(),
            dark_rate.std_dev(),
            read_noise.std_dev(),
            digitization_noise.std_dev(),
            pixels.std_dev(),
            sky_pixels.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The faintest source rate for a signal to noise on a CCD, with its standard deviation (`f32` form: the derivatives run in `f64`, the value is the
/// plain `f32` result).
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`limiting_source_rate_ccd`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::snr::limiting_source_rate_ccd_u_f32;
/// let y = limiting_source_rate_ccd_u_f32(
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(60.0, 0.6).unwrap(),
/// Measured::new(5.0, 0.05).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// Measured::new(10.0, 0.1).unwrap(),
/// Measured::new(0.3, 0.003).unwrap(),
/// Measured::new(25.0, 0.25).unwrap(),
/// Measured::new(400.0, 4.0).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`limiting_source_rate_ccd`] carries a standard deviation with each number.
///
/// # See also
///
/// [`limiting_source_rate_ccd`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`limiting_source_rate_ccd`].
pub fn limiting_source_rate_ccd_u_f32(
    snr: Measured<f32>,
    exposure: Measured<f32>,
    sky_rate: Measured<f32>,
    dark_rate: Measured<f32>,
    read_noise: Measured<f32>,
    digitization_noise: Measured<f32>,
    pixels: Measured<f32>,
    sky_pixels: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = limiting_source_rate_ccd(
        snr.value(),
        exposure.value(),
        sky_rate.value(),
        dark_rate.value(),
        read_noise.value(),
        digitization_noise.value(),
        pixels.value(),
        sky_pixels.value(),
    )?;
    let p = limiting_source_rate_ccd_core(
        [
            f64::from(snr.value()),
            f64::from(exposure.value()),
            f64::from(sky_rate.value()),
            f64::from(dark_rate.value()),
            f64::from(read_noise.value()),
            f64::from(digitization_noise.value()),
            f64::from(pixels.value()),
            f64::from(sky_pixels.value()),
        ],
        [
            f64::from(snr.std_dev()),
            f64::from(exposure.std_dev()),
            f64::from(sky_rate.std_dev()),
            f64::from(dark_rate.std_dev()),
            f64::from(read_noise.std_dev()),
            f64::from(digitization_noise.std_dev()),
            f64::from(pixels.std_dev()),
            f64::from(sky_pixels.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

#[rustfmt::skip]
#[path = "generated/snr.rs"]
mod forms;
pub use forms::*;
