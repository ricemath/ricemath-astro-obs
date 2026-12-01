//! The signal-to-noise equation of a CCD (or CMOS) measurement, and its inverses: the exposure
//! time for a wanted signal-to-noise ratio, and the faintest source rate that reaches it.
//!
//! Status: planned. Row `SIGNAL-TO-NOISE` writes this module and its test file `tests/snr.rs`,
//! and sets `status: implemented` in `spec/snr.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn signal_to_noise<T: Float>(source_rate: T, sky_rate: T, dark_rate: T, read_noise: T, pixels: T, exposure: T) -> Result<T, Error>
//! pub fn exposure_time<T: Float>(snr: T, source_rate: T, sky_rate: T, dark_rate: T, read_noise: T, pixels: T) -> Result<T, Error>
//! pub fn limiting_source_rate<T: Float>(snr: T, exposure: T, sky_rate: T, dark_rate: T, read_noise: T, pixels: T) -> Result<T, Error>
//! ```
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
