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
