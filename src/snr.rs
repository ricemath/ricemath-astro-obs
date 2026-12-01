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
//! Gaussian read noise, no gain or digitization term and no error of the sky estimate:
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

/// Returns `S t / sqrt(S t + n ((B + D) t + R^2))` for the CCD noise model.
///
/// All inputs must be finite. Source, sky and dark rates and read noise must be
/// at least zero; pixels and exposure must be greater than zero. Units are
/// electrons and a consistent time unit, as described in the module documentation.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, or
/// [`Error::NoValue`] for zero variance or a nonfinite result.
///
/// # Example
///
/// With no background or read noise, four electrons give a ratio of exactly two.
/// ```
/// let ratio = ricemath_astro_obs::snr::signal_to_noise(4.0_f64, 0.0, 0.0, 0.0, 1.0, 1.0)?;
/// assert_eq!(ratio, 2.0);
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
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
/// Computes `(a + hypot(a, b)) / (2 S^2)`, where
/// `a = snr^2 (S + n (B + D))` and `b = 2 S snr R sqrt(n)`.
/// All inputs must be finite. The ratio, source rate and pixels must be greater
/// than zero; sky and dark rates and read noise must be at least zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, or
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Example
///
/// A noiseless source of four electrons per time unit reaches two in exactly one time unit.
/// ```
/// let time = ricemath_astro_obs::snr::exposure_time(2.0_f64, 4.0, 0.0, 0.0, 0.0, 1.0)?;
/// assert_eq!(time, 1.0);
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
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
/// Computes `snr (snr + hypot(snr, 2 sqrt(N))) / (2 t)`, where
/// `N = n ((B + D) t + R^2)`. All inputs must be finite. The ratio,
/// exposure and pixels must be greater than zero; sky and dark rates and
/// read noise must be at least zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, or
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Example
///
/// With no background or read noise, a ratio of two in one time unit requires exactly four.
/// ```
/// let rate = ricemath_astro_obs::snr::limiting_source_rate(2.0_f64, 1.0, 0.0, 0.0, 0.0, 1.0)?;
/// assert_eq!(rate, 4.0);
/// # Ok::<(), ricemath_astro_obs::Error>(())
/// ```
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
