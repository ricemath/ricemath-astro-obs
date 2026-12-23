//! Seeing and the Dawes limit of a telescope aperture.
//!
//! Fixture rows: none. The reference values are in `tests/seeing.rs` (route O, mpmath at 60
//! digits, mpmath 1.3.0).
//!
//! Units: angles in radians; `aperture` in millimetres; `wavelength`, `reference_wavelength`
//! and `r0` in one length unit of the caller (the same unit for all three).
//!
//! Methods:
//!
//! ```text
//! dawes_limit          (116 / D) arcsec, D in mm, converted to radians
//! seeing_fwhm_fried    0.98 lambda / r0            (long-exposure seeing FWHM, radians)
//! seeing_fwhm_power    fwhm_ref (lambda / lambda_ref)^(-1/5)   (scaling of seeing with wavelength)
//! ```
//!
//! Inputs, checked first in the order of the arguments: each input finite and greater than 0.
//! `dawes_limit` gives the empirical limit; `seeing_fwhm_fried` and `seeing_fwhm_power` are two
//! published forms of the seeing FWHM. They differ for a wavelength far from the one at which
//! `r0` or the seeing is known, so both are provided.

use crate::error::{Error, check_positive, value};
use crate::float::Float;

/// Returns the smallest pair of stars a telescope can just split, from the size of its opening
/// (Dawes' empirical rule).
///
/// Seeing is the blur that moving air gives to a star.
///
/// Returns the Dawes limit `116 / aperture` arcseconds, converted to radians.
///
/// The aperture (diameter) must be finite and greater than zero, in millimetres.
///
/// # Usage
///
/// Use for the empirical resolving limit (radians) of a telescope of diameter `aperture` in
/// millimetres. Units: `aperture` in mm (not inches, where the limit is `4.56 / D`); the result
/// is in radians. Common mistake: giving the aperture in centimetres or metres.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`; the constants 116, 180 and 3600 are exact in `T`.
/// Provenance: The Dawes limit `116 / D` arcseconds with `D` in millimetres is the empirical
/// rule of W. R. Dawes (1867). Source text not read (citation read: none, locator missing).
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `aperture` is not finite or not above zero.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::dawes_limit;
/// // A 100 mm aperture: 116 / 100 = 1.16 arcsec, which is 5.62383870087e-6 radians.
/// let limit = dawes_limit(100.0_f64).unwrap();
/// assert!((limit - 5.623_838_700_870_617e-6).abs() < 1e-18);
/// ```
///
/// # How it fits
///
/// Compare it with [`diffraction_limit`](crate::platescale::diffraction_limit), which comes from
/// wave theory, and with [`seeing_fwhm_fried`], which gives the
/// blur of the air. Read about [Dawes limit](https://en.wikipedia.org/wiki/Dawes'_limit).
///
/// # See also
///
/// - [`diffraction_limit`](crate::diffraction_limit): the Airy first-dark-ring radius.
pub fn dawes_limit<T: Float>(aperture: T) -> Result<T, Error> {
    check_positive("aperture", aperture)?;
    let arcsec = T::from(116_u16) / aperture;
    value(arcsec * T::PI / (T::from(180_u16) * T::from(3600_u16)))
}

/// Returns how wide a star looks in a long exposure through turbulent air, from the air's coherence
/// length (Fried's form).
///
/// Seeing is the blur that moving air gives to a star. The Fried length is the width of a patch of
/// air over which the light wave stays nearly flat. FWHM means full width at half maximum of the
/// star image.
///
/// Returns the long-exposure seeing FWHM `0.98 wavelength / r0` in radians.
///
/// The wavelength and the Fried parameter `r0` must be finite and greater than zero, in the
/// same unit.
///
/// # Usage
///
/// Use for the full width at half maximum (radians) of a long-exposure seeing disc from the
/// Fried parameter `r0` at the observing wavelength. Units: `wavelength` and `r0` in one unit
/// (for example metres, not wavelength in nm with `r0` in m). The result is in radians.
/// For seeing known at another wavelength, use [`seeing_fwhm_power`].
///
/// # Precision and provenance
/// Evaluation: the constant `0.98` is `49 / 50` in `T`; the steps run in `T`.
/// Provenance: The factor 0.98 of the long-exposure seeing is from D. L. Fried (1966), the
/// relation of the seeing disc to the coherence length `r0`. Source text not read (citation
/// read: none, locator missing).
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `wavelength` or `r0` is not finite or not above zero.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::seeing_fwhm_fried;
/// // Wavelength 0.55 um, r0 = 0.1 m: 0.98 * 5.5e-7 / 0.1 = 5.39e-6 radians.
/// let fwhm = seeing_fwhm_fried(5.5e-7_f64, 0.1).unwrap();
/// assert!((fwhm - 5.39e-6).abs() < 1e-18);
/// ```
///
/// # How it fits
///
/// Compare the result with [`diffraction_limit`](crate::platescale::diffraction_limit). To move a
/// measured width to another wavelength, use
/// [`seeing_fwhm_power`]. Read about [Fried
/// parameter](https://en.wikipedia.org/wiki/Fried_parameter).
///
/// # See also
///
/// - [`seeing_fwhm_power`]: the seeing at another wavelength.
pub fn seeing_fwhm_fried<T: Float>(wavelength: T, r0: T) -> Result<T, Error> {
    check_positive("wavelength", wavelength)?;
    check_positive("r0", r0)?;
    value(T::from(49_u16) / T::from(50_u16) * (wavelength / r0))
}

/// Returns how a measured star width at one wavelength changes at another wavelength.
///
/// Seeing is the blur that moving air gives to a star. FWHM means full width at half maximum of the
/// star image.
///
/// Returns the seeing FWHM at `wavelength`, scaled from `fwhm_ref` at `reference_wavelength`,
/// as `fwhm_ref (wavelength / reference_wavelength)^(-1/5)`.
///
/// All three inputs must be finite and greater than zero; `wavelength` and
/// `reference_wavelength` are in one unit.
///
/// # Usage
///
/// Use to move a seeing FWHM (radians) measured at one wavelength to another, using the
/// Kolmogorov turbulence scaling of the seeing with wavelength (exponent `-1/5`). Units: the
/// two wavelengths in one unit; `fwhm_ref` in radians. Common mistake: `fwhm_ref` given in
/// arcseconds.
///
/// # Precision and provenance
/// Evaluation: `(wavelength / reference_wavelength)^(-1/5)` is computed as
/// `exp(-ln(ratio) / 5)` in `T`.
/// Provenance: the exponent `-1/5` of the seeing with wavelength follows from the Kolmogorov
/// spectrum; the form is the textbook relation (Fried 1966; Roddier 1981). Source text not read
/// (citation read: none, locator missing).
/// # Errors
///
/// Returns [`Error::InvalidInput`] if an input is not finite or not above zero, or
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::seeing_fwhm_power;
/// // Seeing 1 arcsec-equivalent at 500 nm scaled to 1000 nm: 2^(-1/5) times the reference.
/// let fwhm = seeing_fwhm_power(1.0_f64, 1000.0, 500.0).unwrap();
/// assert!((fwhm - 0.870_550_563_296_124_1).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`seeing_fwhm_fried`] when you know r0 instead of a width.
/// Compare the result with [`diffraction_limit`](crate::platescale::diffraction_limit). Read about
/// [astronomical seeing](https://en.wikipedia.org/wiki/Astronomical_seeing).
///
/// # See also
///
/// - [`seeing_fwhm_fried`]: the seeing from `r0` at one wavelength.
pub fn seeing_fwhm_power<T: Float>(
    fwhm_ref: T,
    wavelength: T,
    reference_wavelength: T,
) -> Result<T, Error> {
    check_positive("fwhm_ref", fwhm_ref)?;
    check_positive("wavelength", wavelength)?;
    check_positive("reference_wavelength", reference_wavelength)?;
    let exponent = -(wavelength / reference_wavelength).ln() / T::from(5_u16);
    value(fwhm_ref * exponent.exp())
}
