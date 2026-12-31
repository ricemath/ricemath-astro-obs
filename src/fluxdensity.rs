//! The AB and ST magnitude systems, and the conversion between the flux density per unit
//! frequency `f_nu` and per unit wavelength `f_lambda`.
//!
//! Row: `FLUX-DENSITY`. Spec: `spec/fluxdensity.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same names,
//! variant `-`.
//!
//! Units: `f_nu` in jansky (1 Jy = 1e-23 erg s^-1 cm^-2 Hz^-1); `f_lambda` in
//! erg s^-1 cm^-2 A^-1; the wavelength in angstrom. Definitions of the systems:
//! `m_AB = -2.5 log10(f_nu / (erg s^-1 cm^-2 Hz^-1)) - 48.60`, so `m_AB = 8.90 - 2.5 log10(f_nu / Jy)`;
//! `m_ST = -2.5 log10(f_lambda / (erg s^-1 cm^-2 A^-1)) - 21.10`. `f_nu = f_lambda lambda^2 / c`.
//!
//! Inputs, checked first in the order of the arguments: `flux_density` of the magnitude
//! functions finite and greater than 0 (`check_positive`); of the conversions finite (any sign:
//! a measured flux can be negative); `magnitude` finite; `wavelength` finite and greater than 0.
//! A result that is not finite gives `Error::NoValue` (`crate::error::value`).
//!
//! Methods (`c = 0.4 ln 10 = T::from(2) / T::from(5) * T::LN_10`, `g = T::from(5) * T::HALF`,
//! `ab = T::from(89) / T::from(10)`, `st = T::from(211) / T::from(10)`, `K = T::JY_PER_FLAMBDA_A2`):
//!
//! ```text
//! ab_magnitude           ab - g log10(f)
//! flux_density_from_ab   exp(c (ab - m))
//! st_magnitude           -(g log10(f) + st)
//! flux_density_from_st   exp(-(((m + st) ln 10) * 2) / 5)
//! flux_nu_from_lambda    f lambda lambda K        (in this order: ((f lambda) lambda) K)
//! flux_lambda_from_nu    f / lambda / lambda / K
//! ```
//!
//! A float64 and a float32 mirror of `c (m + st)` met the bounds (the closest: 0.66 of the
//! bound at `flux_density_from_st` in f64). The function scales the one sum `(m + st)` by
//! `ln 10` and then by `2/5`, which keeps that cancellation and the inverse inside 32 eps.
//! Tolerance: `k = 32` times `eps` times the condition scale.

use crate::error::{Error, check_finite, check_positive, value};
use crate::float::Float;

/// Returns the AB magnitude of a source, when you know how much light it sends for each unit of
/// frequency.
///
/// Flux density is light power per unit area and per unit frequency or wavelength. AB and ST are
/// magnitude systems that tie brightness numbers to flux density.
///
/// The AB magnitude of the flux density `flux_density` in jansky.
///
/// `m_AB = 8.90 - 2.5 log10(f_nu)`, with `8.90 = 89/10` and `2.5 = 5/2`. `flux_density` is
/// finite and greater than 0. Method in the module doc.
///
/// # Usage
///
/// Use for a magnitude from flux density per unit frequency in jansky (Jy);
/// use [`st_magnitude`] for flux density per angstrom instead.
/// `flux_density` must be finite and greater than zero; the result is in AB magnitudes.
/// Do not pass a cgs frequency density without converting to Jy.
/// Zero or negative measured flux has no magnitude.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The AB zero point 48.60 follows Oke and Gunn (1983) as a usual source; that text was not read and no page, equation or DOI is cited. The formula is written from the definition in the module doc.
/// # Errors
///
/// [`Error::InvalidInput`] `"flux_density"` when `flux_density` is not finite or not greater
/// than 0; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::ab_magnitude;
/// // 1 Jy has AB magnitude 8.90 exactly: log10(1) = 0.
/// let m = ab_magnitude(1.0_f64).unwrap();
/// assert_eq!(m.to_bits(), (89.0_f64 / 10.0).to_bits());
/// ```
///
/// # How it fits
///
/// The reverse step is [`flux_density_from_ab`]. For a
/// flux density per unit of wavelength, use [`st_magnitude`], or
/// change it first with [`flux_nu_from_lambda`]. Read
/// about [AB magnitude](https://en.wikipedia.org/wiki/AB_magnitude).
///
/// # See also
///
/// [`flux_density_from_ab`]: inverse in Jy; [`st_magnitude`]: wavelength-based magnitude;
/// [`flux_nu_from_lambda`]: convert wavelength density to Jy.
/// # References
/// - Method: `docs/methods/fluxdensity.md#ab_magnitude` (kind: constants).
/// - Oke, J. B.; Gunn, J. E. (1983), Secondary standard stars for absolute spectrophotometry, The Astrophysical Journal 266, 713, doi 10.1086/160817; locator: missing; not read; only named (constants).
pub fn ab_magnitude<T: Float>(flux_density: T) -> Result<T, Error> {
    check_positive("flux_density", flux_density)?;
    let ab = T::from(89) / T::from(10);
    let g = T::from(5) * T::HALF;
    value(ab - g * flux_density.log10())
}

/// Returns the flux density in jansky of a source, when you know its AB magnitude.
///
/// Flux density is light power per unit area and per unit frequency or wavelength. AB and ST are
/// magnitude systems that tie brightness numbers to flux density.
///
/// The flux density in jansky of the AB magnitude `magnitude`.
///
/// `f_nu = exp(c (8.90 - m))` with `c = 0.4 ln 10`, as one product. `magnitude` is finite.
/// Method in the module doc.
///
/// # Usage
///
/// Use to convert an AB magnitude to flux density per unit frequency in Jy;
/// use [`flux_density_from_st`] for an ST magnitude and density per angstrom.
/// `magnitude` must be finite. Do not interpret the result as cgs frequency density.
/// Very bright sources can overflow; very faint sources can underflow to zero.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The AB zero point 48.60 follows Oke and Gunn (1983) as a usual source; that text was not read and no page, equation or DOI is cited. The formula is written from the definition in the module doc.
/// # Errors
///
/// [`Error::InvalidInput`] `"magnitude"` when `magnitude` is not finite; [`Error::NoValue`]
/// when the result is not finite (a very bright magnitude overflows the type).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::flux_density_from_ab;
/// // AB magnitude 8.90 is 1 Jy exactly.
/// let f = flux_density_from_ab(89.0_f64 / 10.0).unwrap();
/// assert_eq!(f.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Use [`ab_magnitude`] to go the other way. To get the flux
/// density per unit of wavelength, pass the result and the wavelength to
/// [`flux_lambda_from_nu`]. Read about
/// [jansky](https://en.wikipedia.org/wiki/Jansky).
///
/// # See also
///
/// [`ab_magnitude`]: inverse conversion; [`flux_density_from_st`]: ST-system density;
/// [`flux_lambda_from_nu`]: convert Jy to wavelength density.
/// # References
/// - Method: `docs/methods/fluxdensity.md#flux_density_from_ab` (kind: constants).
/// - Oke, J. B.; Gunn, J. E. (1983), Secondary standard stars for absolute spectrophotometry, The Astrophysical Journal 266, 713, doi 10.1086/160817; locator: missing; not read; only named (constants).
pub fn flux_density_from_ab<T: Float>(magnitude: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    let c = T::from(2) / T::from(5) * T::LN_10;
    let ab = T::from(89) / T::from(10);
    value((c * (ab - magnitude)).exp())
}

/// Returns the ST magnitude of a source, when you know how much light it sends for each unit of
/// wavelength.
///
/// Flux density is light power per unit area and per unit frequency or wavelength. AB and ST are
/// magnitude systems that tie brightness numbers to flux density.
///
/// The ST magnitude of the flux density `flux_density` in erg s^-1 cm^-2 A^-1.
///
/// `m_ST = -(2.5 log10(f_lambda) + 21.10)`, with `21.10 = 211/10` and `2.5 = 5/2`.
/// `flux_density` is finite and greater than 0. Method in the module doc.
///
/// # Usage
///
/// Use for a magnitude from flux density per unit wavelength in erg s^-1 cm^-2 A^-1;
/// use [`ab_magnitude`] for a density in Jy instead.
/// `flux_density` must be finite and greater than zero; the result is in ST magnitudes.
/// Do not pass density per nanometre without converting to density per angstrom.
/// Zero or negative measured flux has no magnitude.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The AB zero point 48.60 follows Oke and Gunn (1983) as a usual source; that text was not read and no page, equation or DOI is cited. The formula is written from the definition in the module doc.
/// # Errors
///
/// [`Error::InvalidInput`] `"flux_density"` when `flux_density` is not finite or not greater
/// than 0; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::st_magnitude;
/// let flux = 1e-17_f64; // erg s^-1 cm^-2 A^-1
/// let m = st_magnitude(flux).unwrap();
/// let expected = -(2.5 * flux.log10() + 21.10);
/// assert!((m - expected).abs() <= 32.0 * f64::EPSILON * expected.abs());
/// ```
///
/// # How it fits
///
/// The reverse step is [`flux_density_from_st`]. For a
/// flux density per unit of frequency, use [`ab_magnitude`], or
/// change it first with [`flux_lambda_from_nu`]. Read
/// about [flux density](https://en.wikipedia.org/wiki/Spectral_flux_density).
///
/// # See also
///
/// [`flux_density_from_st`]: inverse wavelength density; [`ab_magnitude`]: frequency-based magnitude;
/// [`flux_lambda_from_nu`]: convert Jy to wavelength density.
/// # References
/// - Method: `docs/methods/fluxdensity.md#st_magnitude` (kind: constants).
/// - No source text was read for this function.
pub fn st_magnitude<T: Float>(flux_density: T) -> Result<T, Error> {
    check_positive("flux_density", flux_density)?;
    let g = T::from(5) * T::HALF;
    let st = T::from(211) / T::from(10);
    value(-(g * flux_density.log10() + st))
}

/// Returns the flux density per angstrom of a source, when you know its ST magnitude.
///
/// Flux density is light power per unit area and per unit frequency or wavelength. AB and ST are
/// magnitude systems that tie brightness numbers to flux density.
///
/// The flux density in erg s^-1 cm^-2 A^-1 of the ST magnitude `magnitude`.
///
/// `f_lambda = exp(-(((m + 21.10) ln 10) * 2) / 5)`. The sum `m + 21.10` is one sum, so a
/// magnitude of -21.10 cancels before the scaling. `magnitude` is finite. Method in the
/// module doc.
///
/// # Usage
///
/// Use to convert an ST magnitude to flux density in erg s^-1 cm^-2 A^-1;
/// use [`flux_density_from_ab`] for an AB magnitude and density in Jy.
/// `magnitude` must be finite. The result is per angstrom, not per nanometre.
/// Very bright sources can overflow; very faint sources can underflow to zero.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The AB zero point 48.60 follows Oke and Gunn (1983) as a usual source; that text was not read and no page, equation or DOI is cited. The formula is written from the definition in the module doc.
/// # Errors
///
/// [`Error::InvalidInput`] `"magnitude"` when `magnitude` is not finite; [`Error::NoValue`]
/// when the result is not finite (a very bright magnitude overflows the type).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::flux_density_from_st;
/// let magnitude = -(2.5 * 1e-17_f64.log10() + 21.10);
/// let f = flux_density_from_st(magnitude).unwrap();
/// assert!((f - 1e-17).abs() <= 32.0 * f64::EPSILON * 1e-17);
/// ```
///
/// # How it fits
///
/// Use [`st_magnitude`] to go the other way. To get the flux
/// density per unit of frequency, pass the result and the wavelength to
/// [`flux_nu_from_lambda`]. Read about [spectral flux
/// density](https://en.wikipedia.org/wiki/Spectral_flux_density).
///
/// # See also
///
/// [`st_magnitude`]: inverse conversion; [`flux_density_from_ab`]: AB-system density;
/// [`flux_nu_from_lambda`]: convert wavelength density to Jy.
/// # References
/// - Method: `docs/methods/fluxdensity.md#flux_density_from_st` (kind: constants).
/// - No source text was read for this function.
pub fn flux_density_from_st<T: Float>(magnitude: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    let st = T::from(211) / T::from(10);
    // One sum, then ((sum * ln 10) * 2) / 5. A pre-rounded `0.4 ln 10` times that sum
    // misses the inverse bound at 1e-17 erg s^-1 cm^-2 A^-1.
    let sum = magnitude + st;
    value((-(sum * T::LN_10 * T::from(2) / T::from(5))).exp())
}

/// Changes a flux density for each unit of wavelength into a flux density for each unit of
/// frequency.
///
/// Flux density is light power per unit area and per unit frequency or wavelength. AB and ST are
/// magnitude systems that tie brightness numbers to flux density.
///
/// The flux density per unit frequency, in jansky, of `flux_density` per unit wavelength.
///
/// `flux_density` is `f_lambda` in erg s^-1 cm^-2 A^-1 and `wavelength` is in angstrom.
/// `f_nu = ((f_lambda * wavelength) * wavelength) * K` with `K = T::JY_PER_FLAMBDA_A2`.
/// `flux_density` is finite (a measured flux may be negative); `wavelength` is finite and
/// greater than 0. Method in the module doc.
///
/// # Usage
///
/// Use to convert density per wavelength to density per frequency at a wavelength;
/// use [`flux_lambda_from_nu`] for the inverse conversion.
/// `flux_density` is finite in erg s^-1 cm^-2 A^-1, with either sign accepted;
/// `wavelength` is finite, greater than zero, and in angstrom. The result is in Jy.
/// Do not pass nanometres as angstrom. Negative flux can be converted but has no AB magnitude.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The AB zero point 48.60 follows Oke and Gunn (1983) as a usual source; that text was not read and no page, equation or DOI is cited. The formula is written from the definition in the module doc.
/// # Errors
///
/// [`Error::InvalidInput`] `"flux_density"` or `"wavelength"` when an input is outside its
/// range (the first failing argument); [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::flux_nu_from_lambda;
/// let flux = 1e-17_f64; // erg s^-1 cm^-2 A^-1
/// let wavelength = 5_500.0; // angstrom
/// let jy = flux_nu_from_lambda(flux, wavelength).unwrap();
/// let k = <f64 as ricemath_astro_obs::Float>::JY_PER_FLAMBDA_A2;
/// let expected = flux * wavelength.powi(2) * k;
/// assert!((jy - expected).abs() <= 32.0 * f64::EPSILON * expected.abs());
/// ```
///
/// # How it fits
///
/// The reverse step is [`flux_lambda_from_nu`]. Pass the
/// result to [`ab_magnitude`]. Read about
/// [spectrum](https://en.wikipedia.org/wiki/Spectral_flux_density).
///
/// # See also
///
/// [`flux_lambda_from_nu`]: inverse conversion; [`ab_magnitude`]: magnitude of a positive Jy density.
/// # References
/// - Method: `docs/methods/fluxdensity.md#flux_nu_from_lambda` (kind: derived).
/// - No source text was read for this function.
pub fn flux_nu_from_lambda<T: Float>(flux_density: T, wavelength: T) -> Result<T, Error> {
    check_finite("flux_density", flux_density)?;
    check_positive("wavelength", wavelength)?;
    value(flux_density * wavelength * wavelength * T::JY_PER_FLAMBDA_A2)
}

/// Changes a flux density for each unit of frequency into a flux density for each unit of
/// wavelength.
///
/// Flux density is light power per unit area and per unit frequency or wavelength. AB and ST are
/// magnitude systems that tie brightness numbers to flux density.
///
/// The flux density per unit wavelength, in erg s^-1 cm^-2 A^-1, of `flux_density` per unit
/// frequency.
///
/// `flux_density` is `f_nu` in jansky and `wavelength` is in angstrom.
/// `f_lambda = ((f_nu / wavelength) / wavelength) / K` with `K = T::JY_PER_FLAMBDA_A2`.
/// `flux_density` is finite (a measured flux may be negative); `wavelength` is finite and
/// greater than 0. Method in the module doc.
///
/// # Usage
///
/// Use to convert density per frequency to density per wavelength at a wavelength;
/// use [`flux_nu_from_lambda`] for the inverse conversion.
/// `flux_density` is finite in Jy, with either sign accepted; `wavelength` is finite,
/// greater than zero, and in angstrom. The result is in erg s^-1 cm^-2 A^-1.
/// Do not pass nanometres as angstrom. Negative flux can be converted but has no ST magnitude.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The AB zero point 48.60 follows Oke and Gunn (1983) as a usual source; that text was not read and no page, equation or DOI is cited. The formula is written from the definition in the module doc.
/// # Errors
///
/// [`Error::InvalidInput`] `"flux_density"` or `"wavelength"` when an input is outside its
/// range (the first failing argument); [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::flux_lambda_from_nu;
/// let jy = 1.0_f64;
/// let wavelength = 5_500.0; // angstrom
/// let f = flux_lambda_from_nu(jy, wavelength).unwrap();
/// let k = <f64 as ricemath_astro_obs::Float>::JY_PER_FLAMBDA_A2;
/// let expected = jy / (wavelength.powi(2) * k);
/// assert!((f - expected).abs() <= 32.0 * f64::EPSILON * expected.abs());
/// ```
///
/// # How it fits
///
/// Use [`flux_nu_from_lambda`] to go the other way. Pass
/// the result to [`st_magnitude`]. Read about [spectral flux
/// density](https://en.wikipedia.org/wiki/Spectral_flux_density).
///
/// # See also
///
/// [`flux_nu_from_lambda`]: inverse conversion; [`st_magnitude`]: magnitude of a positive wavelength density.
/// # References
/// - Method: `docs/methods/fluxdensity.md#flux_lambda_from_nu` (kind: derived).
/// - No source text was read for this function.
pub fn flux_lambda_from_nu<T: Float>(flux_density: T, wavelength: T) -> Result<T, Error> {
    check_finite("flux_density", flux_density)?;
    check_positive("wavelength", wavelength)?;
    value(flux_density / wavelength / wavelength / T::JY_PER_FLAMBDA_A2)
}

use crate::settings::{AB_ZERO_POINT, Settings};

/// [`ab_magnitude`] with the AB zero point of the settings.
///
/// # Usage
///
/// The settings and `f_nu` in jansky. The zero point is for erg/s/cm^2/Hz; it is converted once
/// (`8.9 + (48.60 - zero point)`), so `Settings::DEFAULT` gives the bits of the plain call.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`ab_magnitude`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`ab_magnitude`]: the plain function.
///
/// # Errors
///
/// As [`ab_magnitude`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{fluxdensity::ab_magnitude_with, settings::Settings};
/// assert!(ab_magnitude_with(&Settings::DEFAULT, 3631.0).unwrap().abs() < 0.001);
/// ```
/// # References
/// - Same method and sources as [`ab_magnitude`].
pub fn ab_magnitude_with(settings: &Settings, flux_density: f64) -> Result<f64, Error> {
    check_positive("flux_density", flux_density)?;
    let ab = f64::from(89_u8) / f64::from(10_u8) + (AB_ZERO_POINT - settings.ab_zero_point);
    let g = f64::from(5_u8) * <f64 as Float>::HALF;
    value(ab - g * Float::log10(flux_density))
}

/// [`flux_density_from_ab`] with the AB zero point of the settings.
///
/// # Usage
///
/// The settings and an AB magnitude; the result is `f_nu` in jansky.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`flux_density_from_ab`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`flux_density_from_ab`]: the plain function.
///
/// # Errors
///
/// As [`flux_density_from_ab`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{fluxdensity::flux_density_from_ab_with, settings::Settings};
/// assert!((flux_density_from_ab_with(&Settings::DEFAULT, 8.9).unwrap() - 1.0).abs() < 1e-12);
/// ```
/// # References
/// - Same method and sources as [`flux_density_from_ab`].
pub fn flux_density_from_ab_with(settings: &Settings, magnitude: f64) -> Result<f64, Error> {
    check_finite("magnitude", magnitude)?;
    let c = f64::from(2_u8) / f64::from(5_u8) * <f64 as Float>::LN_10;
    let ab = f64::from(89_u8) / f64::from(10_u8) + (AB_ZERO_POINT - settings.ab_zero_point);
    value(Float::exp(c * (ab - magnitude)))
}

/// [`st_magnitude`] with the ST zero point of the settings.
///
/// # Usage
///
/// The settings and `f_lambda` in erg/s/cm^2/A.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`st_magnitude`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`st_magnitude`]: the plain function.
///
/// # Errors
///
/// As [`st_magnitude`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{fluxdensity::st_magnitude_with, settings::Settings};
/// assert!(st_magnitude_with(&Settings::DEFAULT, 3.63e-9).unwrap().abs() < 0.01);
/// ```
/// # References
/// - Same method and sources as [`st_magnitude`].
pub fn st_magnitude_with(settings: &Settings, flux_density: f64) -> Result<f64, Error> {
    check_positive("flux_density", flux_density)?;
    let g = f64::from(5_u8) * <f64 as Float>::HALF;
    value(-(g * Float::log10(flux_density) + settings.st_zero_point))
}

/// [`flux_density_from_st`] with the ST zero point of the settings.
///
/// # Usage
///
/// The settings and an ST magnitude; the result is `f_lambda` in erg/s/cm^2/A.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`flux_density_from_st`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`flux_density_from_st`]: the plain function.
///
/// # Errors
///
/// As [`flux_density_from_st`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{fluxdensity::flux_density_from_st_with, settings::Settings};
/// assert!(flux_density_from_st_with(&Settings::DEFAULT, 0.0).unwrap() > 0.0);
/// ```
/// # References
/// - Same method and sources as [`flux_density_from_st`].
pub fn flux_density_from_st_with(settings: &Settings, magnitude: f64) -> Result<f64, Error> {
    check_finite("magnitude", magnitude)?;
    let sum = magnitude + settings.st_zero_point;
    value(Float::exp(
        -(sum * <f64 as Float>::LN_10 * f64::from(2_u8) / f64::from(5_u8)),
    ))
}

use crate::uncertain::{
    Limit, Measured, Propagated, PropagationPolicy, Uncertain, UncertainError, narrow, propagate,
    propagate_with,
};

/// The AB magnitude of a flux density with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`ab_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::fluxdensity::ab_magnitude_propagate;
/// let p = ab_magnitude_propagate([3631.0], [0.01; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`ab_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`ab_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`ab_magnitude`].
pub fn ab_magnitude_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "flux_density",
        lo: 0.0,
        hi: f64::INFINITY,
    }];
    let v = value;
    let x = ab_magnitude(v[0])?;
    let gradient = { [-2.5 / (v[0] * core::f64::consts::LN_10)] };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The AB magnitude of a flux density with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`ab_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::fluxdensity::ab_magnitude_u;
/// let y = ab_magnitude_u(Measured::new(3631.0, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`ab_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`ab_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`ab_magnitude`].
pub fn ab_magnitude_u(flux_density: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    ab_magnitude_propagate([flux_density.value()], [flux_density.std_dev()], None).map(|p| p.output)
}

/// The AB magnitude of a flux density with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`ab_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::fluxdensity::ab_magnitude_u_f32;
/// let y = ab_magnitude_u_f32(Measured::new(3631.0_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`ab_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`ab_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`ab_magnitude`].
pub fn ab_magnitude_u_f32(flux_density: Measured<f32>) -> Result<Uncertain<f32>, UncertainError> {
    let x = ab_magnitude(flux_density.value())?;
    let p = ab_magnitude_propagate(
        [f64::from(flux_density.value())],
        [f64::from(flux_density.std_dev())],
        None,
    )?;
    narrow(x, p.output)
}

/// The flux density of an AB magnitude with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`flux_density_from_ab`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::fluxdensity::flux_density_from_ab_propagate;
/// let p = flux_density_from_ab_propagate([20.0], [0.01; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`flux_density_from_ab`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_density_from_ab`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_density_from_ab`].
pub fn flux_density_from_ab_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "magnitude",
        lo: f64::NEG_INFINITY,
        hi: f64::INFINITY,
    }];
    let v = value;
    let x = flux_density_from_ab(v[0])?;
    let gradient = { [-0.4 * core::f64::consts::LN_10 * x] };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The flux density of an AB magnitude with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`flux_density_from_ab`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::fluxdensity::flux_density_from_ab_u;
/// let y = flux_density_from_ab_u(Measured::new(20.0, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`flux_density_from_ab`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_density_from_ab`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_density_from_ab`].
pub fn flux_density_from_ab_u(magnitude: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    flux_density_from_ab_propagate([magnitude.value()], [magnitude.std_dev()], None)
        .map(|p| p.output)
}

/// The flux density of an AB magnitude with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`flux_density_from_ab`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::fluxdensity::flux_density_from_ab_u_f32;
/// let y = flux_density_from_ab_u_f32(Measured::new(20.0_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`flux_density_from_ab`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_density_from_ab`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_density_from_ab`].
pub fn flux_density_from_ab_u_f32(
    magnitude: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = flux_density_from_ab(magnitude.value())?;
    let p = flux_density_from_ab_propagate(
        [f64::from(magnitude.value())],
        [f64::from(magnitude.std_dev())],
        None,
    )?;
    narrow(x, p.output)
}

/// The ST magnitude of a flux density with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`st_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::fluxdensity::st_magnitude_propagate;
/// let p = st_magnitude_propagate([3.6e-09], [0.01; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`st_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`st_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`st_magnitude`].
pub fn st_magnitude_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "flux_density",
        lo: 0.0,
        hi: f64::INFINITY,
    }];
    let v = value;
    let x = st_magnitude(v[0])?;
    let gradient = { [-2.5 / (v[0] * core::f64::consts::LN_10)] };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The ST magnitude of a flux density with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`st_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::fluxdensity::st_magnitude_u;
/// let y = st_magnitude_u(Measured::new(3.6e-09, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`st_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`st_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`st_magnitude`].
pub fn st_magnitude_u(flux_density: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    st_magnitude_propagate([flux_density.value()], [flux_density.std_dev()], None).map(|p| p.output)
}

/// The ST magnitude of a flux density with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`st_magnitude`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::fluxdensity::st_magnitude_u_f32;
/// let y = st_magnitude_u_f32(Measured::new(3.6e-09_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`st_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`st_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`st_magnitude`].
pub fn st_magnitude_u_f32(flux_density: Measured<f32>) -> Result<Uncertain<f32>, UncertainError> {
    let x = st_magnitude(flux_density.value())?;
    let p = st_magnitude_propagate(
        [f64::from(flux_density.value())],
        [f64::from(flux_density.std_dev())],
        None,
    )?;
    narrow(x, p.output)
}

/// The flux density of an ST magnitude with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`flux_density_from_st`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::fluxdensity::flux_density_from_st_propagate;
/// let p = flux_density_from_st_propagate([20.0], [0.01; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`flux_density_from_st`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_density_from_st`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_density_from_st`].
pub fn flux_density_from_st_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "magnitude",
        lo: f64::NEG_INFINITY,
        hi: f64::INFINITY,
    }];
    let v = value;
    let x = flux_density_from_st(v[0])?;
    let gradient = { [-0.4 * core::f64::consts::LN_10 * x] };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The flux density of an ST magnitude with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`flux_density_from_st`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::fluxdensity::flux_density_from_st_u;
/// let y = flux_density_from_st_u(Measured::new(20.0, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`flux_density_from_st`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_density_from_st`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_density_from_st`].
pub fn flux_density_from_st_u(magnitude: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    flux_density_from_st_propagate([magnitude.value()], [magnitude.std_dev()], None)
        .map(|p| p.output)
}

/// The flux density of an ST magnitude with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`flux_density_from_st`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::fluxdensity::flux_density_from_st_u_f32;
/// let y = flux_density_from_st_u_f32(Measured::new(20.0_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`flux_density_from_st`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_density_from_st`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_density_from_st`].
pub fn flux_density_from_st_u_f32(
    magnitude: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = flux_density_from_st(magnitude.value())?;
    let p = flux_density_from_st_propagate(
        [f64::from(magnitude.value())],
        [f64::from(magnitude.std_dev())],
        None,
    )?;
    narrow(x, p.output)
}

fn flux_nu_from_lambda_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "flux_density",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "wavelength",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to flux_density",
        "no single finite slope with respect to wavelength",
    ];
    let v = value;
    let x = flux_nu_from_lambda(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        flux_nu_from_lambda_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn flux_nu_from_lambda_gradient(v: [f64; 2]) -> [f64; 2] {
    let k = <f64 as Float>::JY_PER_FLAMBDA_A2;
    [v[1] * v[1] * k, 2.0 * v[0] * v[1] * k]
}

/// The flux density per unit frequency of a flux density per unit wavelength with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`flux_nu_from_lambda`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::fluxdensity::flux_nu_from_lambda_propagate;
/// let p = flux_nu_from_lambda_propagate([1.0e-17, 5500.0], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`flux_nu_from_lambda`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_nu_from_lambda`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_nu_from_lambda`].
pub fn flux_nu_from_lambda_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    flux_nu_from_lambda_core(value, std_dev, correlation, false)
}

/// The flux density per unit frequency of a flux density per unit wavelength with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`flux_nu_from_lambda`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::fluxdensity::flux_nu_from_lambda_u;
/// let y = flux_nu_from_lambda_u(Measured::new(1.0e-17, 0.001).unwrap(), Measured::new(5500.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`flux_nu_from_lambda`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_nu_from_lambda`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_nu_from_lambda`].
pub fn flux_nu_from_lambda_u(
    flux_density: Measured<f64>,
    wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    flux_nu_from_lambda_core(
        [flux_density.value(), wavelength.value()],
        [flux_density.std_dev(), wavelength.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The flux density per unit frequency of a flux density per unit wavelength with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`flux_nu_from_lambda`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::fluxdensity::flux_nu_from_lambda_u_f32;
/// let y = flux_nu_from_lambda_u_f32(Measured::new(1.0e-17, 0.001).unwrap(), Measured::new(5500.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`flux_nu_from_lambda`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_nu_from_lambda`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_nu_from_lambda`].
pub fn flux_nu_from_lambda_u_f32(
    flux_density: Measured<f32>,
    wavelength: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = flux_nu_from_lambda(flux_density.value(), wavelength.value())?;
    let p = flux_nu_from_lambda_core(
        [
            f64::from(flux_density.value()),
            f64::from(wavelength.value()),
        ],
        [
            f64::from(flux_density.std_dev()),
            f64::from(wavelength.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn flux_lambda_from_nu_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "flux_density",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "wavelength",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to flux_density",
        "no single finite slope with respect to wavelength",
    ];
    let v = value;
    let x = flux_lambda_from_nu(v[0], v[1])?;
    propagate_with(
        &LIMITS,
        PropagationPolicy {
            reasons: &REASONS,
            tolerant,
            extra: None,
        },
        x,
        flux_lambda_from_nu_gradient(v),
        value,
        std_dev,
        correlation,
    )
}

fn flux_lambda_from_nu_gradient(v: [f64; 2]) -> [f64; 2] {
    let k = <f64 as Float>::JY_PER_FLAMBDA_A2;
    [
        1.0 / (v[1] * v[1] * k),
        -2.0 * v[0] / (v[1] * v[1] * v[1] * k),
    ]
}

/// The flux density per unit wavelength of a flux density per unit frequency with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`flux_lambda_from_nu`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::fluxdensity::flux_lambda_from_nu_propagate;
/// let p = flux_lambda_from_nu_propagate([3631.0, 5500.0], [0.001; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`flux_lambda_from_nu`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_lambda_from_nu`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_lambda_from_nu`].
pub fn flux_lambda_from_nu_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    flux_lambda_from_nu_core(value, std_dev, correlation, false)
}

/// The flux density per unit wavelength of a flux density per unit frequency with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`flux_lambda_from_nu`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::fluxdensity::flux_lambda_from_nu_u;
/// let y = flux_lambda_from_nu_u(Measured::new(3631.0, 0.001).unwrap(), Measured::new(5500.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`flux_lambda_from_nu`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_lambda_from_nu`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_lambda_from_nu`].
pub fn flux_lambda_from_nu_u(
    flux_density: Measured<f64>,
    wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    flux_lambda_from_nu_core(
        [flux_density.value(), wavelength.value()],
        [flux_density.std_dev(), wavelength.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The flux density per unit wavelength of a flux density per unit frequency with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`flux_lambda_from_nu`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::fluxdensity::flux_lambda_from_nu_u_f32;
/// let y = flux_lambda_from_nu_u_f32(Measured::new(3631.0, 0.001).unwrap(), Measured::new(5500.0, 0.001).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`flux_lambda_from_nu`] carries a standard deviation with each number.
///
/// # See also
///
/// [`flux_lambda_from_nu`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`flux_lambda_from_nu`].
pub fn flux_lambda_from_nu_u_f32(
    flux_density: Measured<f32>,
    wavelength: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = flux_lambda_from_nu(flux_density.value(), wavelength.value())?;
    let p = flux_lambda_from_nu_core(
        [
            f64::from(flux_density.value()),
            f64::from(wavelength.value()),
        ],
        [
            f64::from(flux_density.std_dev()),
            f64::from(wavelength.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

#[rustfmt::skip]
#[path = "generated/fluxdensity.rs"]
mod forms;
pub use forms::*;
