//! Batch calls: one plain function over the rows of a table.
//!
//! Each `<name>_batch` takes one slice for each input and writes into a result slice of the
//! caller. It does not allocate. Every element is the plain function applied to the inputs of
//! the same index, so it has the same bits. An element with an invalid input gets `NaN`; the
//! call returns the index of the first such element with the error of the plain function.
//!
//! The call returns `Err` when the slices have different lengths; it then writes nothing.
//! Otherwise it returns `Ok(None)` when every element is valid, or `Ok(Some((index, error)))`.
//!
//! # Examples
//!
//! ```
//! use ricemath_astro_obs::batch::airmass_plane_parallel_batch;
//! let zenith = [0.0, 0.5, 2.0];
//! let mut out = [0.0; 3];
//! let bad = airmass_plane_parallel_batch(&zenith, &mut out).unwrap();
//! assert_eq!(bad.map(|(i, _)| i), Some(2));
//! assert_eq!(out[0], 1.0);
//! assert!(out[2].is_nan());
//! ```

use crate::airmass::airmass_plane_parallel;
use crate::error::Error;
use crate::extinction::observed_magnitude;
use crate::snr::signal_to_noise;

/// The result of a batch call: the first invalid element with its error, or `None`.
pub type BatchResult = Result<Option<(usize, Error)>, Error>;

const LENGTH: Error = Error::InvalidInput {
    name: "length",
    reason: "the slices must have the same length",
};

fn note(first: &mut Option<(usize, Error)>, index: usize, e: Error) -> f64 {
    if first.is_none() {
        *first = Some((index, e));
    }
    f64::NAN
}

/// Applies [`airmass_plane_parallel`] to each element of `zenith`.
///
/// # Usage
///
/// One slice for each input and a result slice of the same length; each element has the bits of the
/// plain call.
///
/// # Errors
///
/// `zenith` and `out` have different lengths. An invalid element is not an `Err`: see the module doc.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::batch::airmass_plane_parallel_batch;
/// let mut out = [0.0; 2];
/// assert_eq!(airmass_plane_parallel_batch(&[0.0, 0.5], &mut out), Ok(None));
/// assert!(out[0].is_finite());
/// ```
///
/// # How it fits
///
/// Use it to fill a table at once instead of calling [`airmass_plane_parallel`] for each row.
///
/// # See also
///
/// [`airmass_plane_parallel`], the plain call that defines each element.
/// # References
/// - Same method and sources as [`airmass_plane_parallel`].
pub fn airmass_plane_parallel_batch(zenith: &[f64], out: &mut [f64]) -> BatchResult {
    if zenith.len() != out.len() {
        return Err(LENGTH);
    }
    let mut first = None;
    for (i, (z, o)) in zenith.iter().zip(out.iter_mut()).enumerate() {
        *o = airmass_plane_parallel(*z).unwrap_or_else(|e| note(&mut first, i, e));
    }
    Ok(first)
}

/// Applies [`observed_magnitude`] to each row of the three input slices.
///
/// # Usage
///
/// One slice for each input and a result slice of the same length; each element has the bits of the
/// plain call.
///
/// # Errors
///
/// The slices have different lengths. An invalid element is not an `Err`: see the module doc.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::batch::observed_magnitude_batch;
/// let mut out = [0.0; 2];
/// assert_eq!(observed_magnitude_batch(&[12.0, 13.0], &[0.2, 0.2], &[1.0, 2.0], &mut out), Ok(None));
/// assert!(out[0].is_finite());
/// ```
///
/// # How it fits
///
/// Use it to fill a table at once instead of calling [`observed_magnitude`] for each row.
///
/// # See also
///
/// [`observed_magnitude`], the plain call that defines each element.
/// # References
/// - Same method and sources as [`observed_magnitude`].
pub fn observed_magnitude_batch(
    magnitude: &[f64],
    coefficient: &[f64],
    airmass: &[f64],
    out: &mut [f64],
) -> BatchResult {
    let n = out.len();
    if magnitude.len() != n || coefficient.len() != n || airmass.len() != n {
        return Err(LENGTH);
    }
    let mut first = None;
    for (i, (((m, k), x), o)) in magnitude
        .iter()
        .zip(coefficient)
        .zip(airmass)
        .zip(out.iter_mut())
        .enumerate()
    {
        *o = observed_magnitude(*m, *k, *x).unwrap_or_else(|e| note(&mut first, i, e));
    }
    Ok(first)
}

/// Applies [`signal_to_noise`] to each row of the six input slices.
///
/// # Usage
///
/// One slice for each input and a result slice of the same length; each element has the bits of the
/// plain call.
///
/// # Errors
///
/// The slices have different lengths. An invalid element is not an `Err`: see the module doc.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::batch::signal_to_noise_batch;
/// let mut out = [0.0; 1];
/// assert_eq!(signal_to_noise_batch(&[10.0], &[1.0], &[0.1], &[3.0], &[9.0], &[60.0], &mut out), Ok(None));
/// assert!(out[0].is_finite());
/// ```
///
/// # How it fits
///
/// Use it to fill a table at once instead of calling [`signal_to_noise`] for each row.
///
/// # See also
///
/// [`signal_to_noise`], the plain call that defines each element.
/// # References
/// - Same method and sources as [`signal_to_noise`].
pub fn signal_to_noise_batch(
    source_rate: &[f64],
    sky_rate: &[f64],
    dark_rate: &[f64],
    read_noise: &[f64],
    pixels: &[f64],
    exposure: &[f64],
    out: &mut [f64],
) -> BatchResult {
    let n = out.len();
    if [
        source_rate,
        sky_rate,
        dark_rate,
        read_noise,
        pixels,
        exposure,
    ]
    .iter()
    .any(|s| s.len() != n)
    {
        return Err(LENGTH);
    }
    let mut first = None;
    for (i, o) in out.iter_mut().enumerate() {
        let (Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)) = (
            source_rate.get(i),
            sky_rate.get(i),
            dark_rate.get(i),
            read_noise.get(i),
            pixels.get(i),
            exposure.get(i),
        ) else {
            return Err(LENGTH);
        };
        *o = signal_to_noise(*a, *b, *c, *d, *e, *f).unwrap_or_else(|e| note(&mut first, i, e));
    }
    Ok(first)
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
