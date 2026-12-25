//! Atmospheric extinction: Bouguer's law in magnitudes, the transmission, the conversion
//! between the extinction coefficient and the optical depth, and the Langley (Bouguer) line fit
//! of magnitudes against the airmass.
//!
//! `LineFit` is `crate::LineFit` (seed, `src/types.rs`). Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv`; `langley_fit` has the variants `slope`
//! and `intercept`, and its arguments `a1 ..` are the airmass values followed by the same
//! number of magnitudes (the test closure splits the argument list in half).
//!
//! Inputs, checked first in the order of the arguments: `magnitude`, `coefficient` finite;
//! `airmass` (scalar) finite and at least 0; `optical_depth` of `transmission` finite and at
//! least 0, of `extinction_from_optical_depth` finite (any sign); `coefficient` of
//! `optical_depth_from_extinction` finite. `langley_fit`: the slices have the same length (else
//! `InvalidInput` `"magnitude"`), at least 2 points (else `InvalidInput` `"airmass"`), every
//! value finite (the first non-finite value names its slice: `"airmass"` or `"magnitude"`,
//! airmass values checked first); all airmass values equal gives `Error::NoValue`.
//!
//! Methods (`c = 0.4 ln 10 = T::from(2) / T::from(5) * T::LN_10`):
//!
//! ```text
//! observed_magnitude           m + k X
//! extra_atmospheric_magnitude  m - k X
//! transmission                 exp(-(tau X))
//! extinction_from_optical_depth  2.5 log10(e) tau      (T::from(5) * T::HALF * T::LOG10_E * tau)
//! optical_depth_from_extinction  c k
//! langley_fit: two passes (no allocation): the means mx, my; then sxx = sum (x - mx)^2,
//!   sxy = sum (x - mx)(y - my); slope = sxy / sxx; intercept = my - slope mx
//! ```
//!
//! A float64 and a float32 mirror of these methods met the bounds with a factor of 50 to spare.
//! Tolerance: `k = 32` (`langley_fit`: 64) times `eps` times the condition scale. Results
//! below the smallest normal value of the type are left out of the fixtures (`transmission`
//! of a large `tau X` underflows to 0).

use crate::error::{check_closed, check_finite, check_positive, invalid, no_value, value};
use crate::{Error, Float, LineFit};

/// Returns how faint a star looks from the ground, when you know its brightness above the air.
///
/// Extinction is the loss of starlight in the air. Optical depth measures how opaque the air is.
///
/// Observed magnitude `m + k X` for a finite magnitude and coefficient, and finite
/// nonnegative airmass. The coefficient may have either sign.
///
/// # Usage
///
/// Use to add atmospheric extinction to an extra-atmospheric magnitude; use
/// [`extra_atmospheric_magnitude`] to remove it instead.
/// `magnitude` (mag) and `coefficient` (mag per unit airmass) must be finite;
/// `airmass` is finite, dimensionless, and at least zero. The result is in magnitudes.
/// A negative coefficient is accepted. Do not pass optical depth as the coefficient.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for non-finite `magnitude` or `coefficient`,
/// or non-finite or negative `airmass`, checked in argument order.
/// Returns [`Error::NoValue`] if the magnitude calculation overflows or is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::observed_magnitude;
/// assert_eq!(observed_magnitude(12.0_f64, 0.5, 2.0), Ok(13.0));
/// ```
///
/// # How it fits
///
/// Find the airmass with [`airmass_plane_parallel`](crate::airmass::airmass_plane_parallel),
/// [`airmass_spherical`](crate::airmass::airmass_spherical) or
/// [`airmass_exponential`](crate::chapman::airmass_exponential). Find k with
/// [`langley_fit`]. Read about
/// [Extinction](https://en.wikipedia.org/wiki/Extinction_(astronomy)).
///
/// # See also
///
/// [`extra_atmospheric_magnitude`]: inverse correction; [`langley_fit`]: estimate the coefficient;
/// [`transmission`]: attenuation as a flux fraction.
///
/// # References
///
/// - Method: `docs/methods/extinction.md#observed_magnitude` (kind: definition).
/// - No source text was read for this function.
pub fn observed_magnitude<T: Float>(magnitude: T, coefficient: T, airmass: T) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_finite("coefficient", coefficient)?;
    check_airmass(airmass)?;
    value(magnitude + coefficient * airmass)
}

/// Returns how bright a star is above the air, when you measured it from the ground.
///
/// Extinction is the loss of starlight in the air. Optical depth measures how opaque the air is.
///
/// Extra-atmospheric magnitude `m - k X` for a finite magnitude and coefficient,
/// and finite nonnegative airmass. The coefficient may have either sign.
///
/// # Usage
///
/// Use to remove atmospheric extinction from an observed magnitude; use
/// [`observed_magnitude`] to apply it instead.
/// `magnitude` (mag) and `coefficient` (mag per unit airmass) must be finite;
/// `airmass` is finite, dimensionless, and at least zero. The result is in magnitudes.
/// A negative coefficient is accepted. Do not subtract the extinction twice.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for non-finite `magnitude` or `coefficient`,
/// or non-finite or negative `airmass`, checked in argument order.
/// Returns [`Error::NoValue`] if the magnitude calculation overflows or is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::extra_atmospheric_magnitude;
/// assert_eq!(extra_atmospheric_magnitude(13.0_f64, 0.5, 2.0), Ok(12.0));
/// ```
///
/// # How it fits
///
/// Find k with [`langley_fit`]. Find the airmass with
/// [`airmass_exponential`](crate::chapman::airmass_exponential) or the other airmass functions.
/// Read about [magnitude](https://en.wikipedia.org/wiki/Apparent_magnitude).
///
/// # See also
///
/// [`observed_magnitude`]: inverse correction; [`langley_fit`]: fit the extra-atmospheric intercept.
///
/// # References
///
/// - Method: `docs/methods/extinction.md#extra_atmospheric_magnitude` (kind: definition).
/// - No source text was read for this function.
pub fn extra_atmospheric_magnitude<T: Float>(
    magnitude: T,
    coefficient: T,
    airmass: T,
) -> Result<T, Error> {
    check_finite("magnitude", magnitude)?;
    check_finite("coefficient", coefficient)?;
    check_airmass(airmass)?;
    value(magnitude - coefficient * airmass)
}

/// Returns what part of the light gets through the air.
///
/// Extinction is the loss of starlight in the air. Optical depth measures how opaque the air is.
///
/// Transmission `exp(-tau X)` for finite nonnegative optical depth and airmass.
/// Underflow at large optical depth times airmass gives zero transmission.
///
/// # Usage
///
/// Use for the fraction of flux transmitted, rather than a change in magnitudes.
/// `optical_depth` and `airmass` are finite, dimensionless, and at least zero.
/// Convert a magnitude coefficient with [`optical_depth_from_extinction`] first.
/// Large products can underflow to zero; this is a valid opaque limit.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for non-finite or negative `optical_depth` or
/// `airmass`, checked in that order, or [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::transmission;
/// assert_eq!(transmission(0.0_f64, 2.0), Ok(1.0));
/// ```
///
/// # How it fits
///
/// Get the airmass from [`airmass_exponential`](crate::chapman::airmass_exponential) or the other
/// airmass functions. Get tau from
/// [`optical_depth_from_extinction`] or
/// [`ozone_optical_depth`](crate::ozone::ozone_optical_depth). Read about [Beer–Lambert
/// law](https://en.wikipedia.org/wiki/Beer–Lambert_law).
///
/// # See also
///
/// [`optical_depth_from_extinction`]: convert a magnitude coefficient to optical depth;
/// [`observed_magnitude`]: attenuation expressed in magnitudes.
///
/// # References
///
/// - Method: `docs/methods/extinction.md#transmission` (kind: definition).
/// - No source text was read for this function.
pub fn transmission<T: Float>(optical_depth: T, airmass: T) -> Result<T, Error> {
    check_closed(
        "optical_depth",
        optical_depth,
        T::ZERO,
        T::MAX,
        "must be at least 0",
    )?;
    check_airmass(airmass)?;
    value((-(optical_depth * airmass)).exp())
}

/// Changes the opaqueness of the air into the extinction in magnitudes.
///
/// Extinction is the loss of starlight in the air. Optical depth measures how opaque the air is.
///
/// Extinction coefficient `2.5 log10(e) tau` from a finite optical depth of either sign.
///
/// # Usage
///
/// Use to express dimensionless `optical_depth` as magnitudes per unit airmass;
/// use [`optical_depth_from_extinction`] for the inverse conversion.
/// The input must be finite; either sign is accepted.
/// Negative optical depth is accepted here but rejected by [`transmission`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for non-finite optical depth, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::extinction_from_optical_depth;
/// let k = extinction_from_optical_depth(1.0_f64).unwrap();
/// assert!((k - 2.5 / core::f64::consts::LN_10).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// Use it with [`observed_magnitude`] or
/// [`extra_atmospheric_magnitude`]. The reverse
/// step is [`optical_depth_from_extinction`].
/// Read about [extinction](https://en.wikipedia.org/wiki/Extinction_(astronomy)).
///
/// # See also
///
/// [`optical_depth_from_extinction`]: inverse conversion; [`observed_magnitude`]: apply the coefficient.
///
/// # References
///
/// - Method: `docs/methods/extinction.md#extinction_from_optical_depth` (kind: derived).
/// - No source text was read for this function.
pub fn extinction_from_optical_depth<T: Float>(optical_depth: T) -> Result<T, Error> {
    check_finite("optical_depth", optical_depth)?;
    value(T::from(5) * T::HALF * T::LOG10_E * optical_depth)
}

/// Changes the extinction in magnitudes into the opaqueness of the air.
///
/// Extinction is the loss of starlight in the air. Optical depth measures how opaque the air is.
///
/// Optical depth `0.4 ln(10) k` from a finite extinction coefficient of either sign.
///
/// # Usage
///
/// Use to express `coefficient` in magnitudes per unit airmass as dimensionless
/// optical depth; use [`extinction_from_optical_depth`] for the inverse conversion.
/// The input must be finite; either sign is accepted.
/// Negative optical depths are rejected by [`transmission`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a non-finite coefficient, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::optical_depth_from_extinction;
/// let tau = optical_depth_from_extinction(2.5_f64).unwrap();
/// assert!((tau - core::f64::consts::LN_10).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// Use the result with [`transmission`] to find the part of the
/// light that arrives. Get k from [`langley_fit`]. Read about
/// [optical depth](https://en.wikipedia.org/wiki/Optical_depth).
///
/// # See also
///
/// [`extinction_from_optical_depth`]: inverse conversion; [`transmission`]: apply optical depth.
///
/// # References
///
/// - Method: `docs/methods/extinction.md#optical_depth_from_extinction` (kind: derived).
/// - No source text was read for this function.
pub fn optical_depth_from_extinction<T: Float>(coefficient: T) -> Result<T, Error> {
    check_finite("coefficient", coefficient)?;
    value(T::from(2) / T::from(5) * T::LN_10 * coefficient)
}

/// Finds how much the air dims starlight, from a set of measurements of one star at different
/// heights in the sky.
///
/// Extinction is the loss of starlight in the air. Optical depth measures how opaque the air is.
///
/// Least-squares line `m = intercept + slope X`, using two-pass centered sums:
/// `slope = sum((X - mx)(m - my)) / sum((X - mx)^2)` and
/// `intercept = my - slope mx`. No allocation is needed.
///
/// Both slices must have the same length and at least two finite points. Airmass
/// values in this fit may have either sign. All airmass values are validated before
/// any magnitude value.
///
/// # Usage
///
/// Use to estimate extinction (the slope, mag per unit airmass) and the
/// extra-atmospheric magnitude (the intercept) from paired observations.
/// `airmass` is dimensionless and `magnitude` is in mag; both slices must have equal
/// length, at least two points, and finite values. Either sign of airmass is accepted.
/// Keep the pairs aligned and use distinct airmass values; a constant airmass cannot
/// constrain the slope. Use [`observed_magnitude`] to evaluate the fitted relation.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"magnitude"` for unequal lengths,
/// `"airmass"` for fewer than two points, or the slice name for a non-finite value.
/// Returns [`Error::NoValue`] for equal airmass values, zero centered variance,
/// or a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::langley_fit;
/// let line = langley_fit(&[1.0_f64, 2.0], &[12.5, 13.0]).unwrap();
/// assert_eq!(line.slope, 0.5);
/// assert_eq!(line.intercept, 12.0);
/// ```
///
/// # How it fits
///
/// Get the airmass values from [`airmass_plane_parallel`](crate::airmass::airmass_plane_parallel)
/// or [`airmass_exponential`](crate::chapman::airmass_exponential), with zenith distances from
/// [`zenith_distance`](crate::horizon::zenith_distance). Pass the slope to
/// [`observed_magnitude`] or
/// [`extra_atmospheric_magnitude`]. Read about
/// [Langley extrapolation](https://en.wikipedia.org/wiki/Langley_extrapolation).
///
/// # See also
///
/// [`observed_magnitude`]: predict an observed magnitude;
/// [`extra_atmospheric_magnitude`]: correct one observation with a known coefficient.
///
/// # References
///
/// - Method: `docs/methods/extinction.md#langley_fit` (kind: derived).
/// - No source text was read for this function.
pub fn langley_fit<T: Float>(airmass: &[T], magnitude: &[T]) -> Result<LineFit<T>, Error> {
    if airmass.len() != magnitude.len() {
        return Err(invalid("magnitude", "must have the same length as airmass"));
    }
    if airmass.len() < 2 {
        return Err(invalid("airmass", "must contain at least two points"));
    }
    for &x in airmass {
        check_finite("airmass", x)?;
    }
    for &y in magnitude {
        check_finite("magnitude", y)?;
    }
    let (sx, sy, n, varying) = airmass.iter().zip(magnitude).fold(
        (T::ZERO, T::ZERO, T::ZERO, false),
        |(sx, sy, n, varying), (&x, &y)| {
            let differs = airmass
                .first()
                .is_some_and(|&first| (x - first).abs() > T::ZERO);
            (sx + x, sy + y, n + T::ONE, varying || differs)
        },
    );
    let mx = sx / n;
    let my = sy / n;
    let (sxx, sxy) =
        airmass
            .iter()
            .zip(magnitude)
            .fold((T::ZERO, T::ZERO), |(sxx, sxy), (&x, &y)| {
                let dx = x - mx;
                (sxx + dx * dx, sxy + dx * (y - my))
            });
    if !varying || sxx <= T::ZERO {
        return Err(no_value("airmass must have nonzero centered variance"));
    }
    let slope = value(sxy / sxx)?;
    let intercept = value(my - slope * mx)?;
    Ok(LineFit { slope, intercept })
}

/// Checks a scalar airmass before evaluating an extinction relation.
fn check_airmass<T: Float>(airmass: T) -> Result<(), Error> {
    check_closed("airmass", airmass, T::ZERO, T::MAX, "must be at least 0")
}

/// Checks an optical depth: finite and at least 0.
fn check_tau<T: Float>(name: &'static str, tau: T) -> Result<(), Error> {
    check_closed(name, tau, T::ZERO, T::MAX, "must be at least 0")
}

/// Returns how thick the haze is at one color of light, when you know how thick it is at another
/// color.
///
/// Extinction is the loss of starlight in the air. Optical depth measures how opaque the air is.
///
/// Optical depth by wavelength, `tau = tau_ref (lambda / lambda_ref)^(-alpha)`, for a power-law
/// (aerosol) extinction.
///
/// # Usage
///
/// Use to scale an optical depth `tau_ref` measured at `wavelength_ref` to `wavelength`.
/// `wavelength` and `wavelength_ref` use one unit and must be finite and above 0. `exponent`
/// (the Angstrom exponent, dimensionless) is finite and may have either sign.
/// `tau_ref` is finite and at least 0. The method is `tau_ref exp(-(alpha ln(lambda / lambda_ref)))`.
/// Use [`rayleigh_optical_depth`] for molecular scattering.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `tau_ref` not finite or below 0, `wavelength` or
/// `wavelength_ref` not finite or not above 0, or `exponent` not finite, checked in that order.
/// Returns [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::extinction::optical_depth_power_law;
/// assert_eq!(optical_depth_power_law(0.25_f64, 0.55, 0.55, 1.3), Ok(0.25));
/// ```
///
/// # How it fits
///
/// [`angstrom_exponent`] gives the exponent from two measured
/// depths. [`rayleigh_optical_depth`] covers the air
/// itself.
///
/// # See also
///
/// [`angstrom_exponent`]: the inverse, find the exponent from two depths;
/// [`rayleigh_optical_depth`]: the fixed exponent 4 with pressure.
///
/// # References
///
/// - Method: `docs/methods/extinction.md#optical_depth_power_law` (kind: definition).
/// - No source text was read for this function.
pub fn optical_depth_power_law<T: Float>(
    tau_ref: T,
    wavelength: T,
    wavelength_ref: T,
    exponent: T,
) -> Result<T, Error> {
    check_tau("tau_ref", tau_ref)?;
    check_positive("wavelength", wavelength)?;
    check_positive("wavelength_ref", wavelength_ref)?;
    check_finite("exponent", exponent)?;
    value(tau_ref * (-(exponent * (wavelength / wavelength_ref).ln())).exp())
}

/// Returns how fast the haze changes with color, from two optical depths measured at two colors.
///
/// Extinction is the loss of starlight in the air. Optical depth measures how opaque the air is.
///
/// Angstrom exponent `alpha = ln(tau_1 / tau_2) / ln(lambda_2 / lambda_1)` from two optical
/// depths at two wavelengths.
///
/// # Usage
///
/// Use to find the power-law exponent of aerosol extinction from two measured optical depths.
/// `tau_1` and `tau_2` are finite and above 0. `wavelength_1` and `wavelength_2` use one unit
/// and are finite and above 0. The result is dimensionless and may have either sign.
/// Equal wavelengths have no exponent. Use [`optical_depth_power_law`] to apply the result.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a depth or wavelength that is not finite or not above 0,
/// checked in argument order. Returns [`Error::NoValue`] for equal wavelengths or a result
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::extinction::angstrom_exponent;
/// assert_eq!(angstrom_exponent(1.0_f64, 1.0, 0.5, 2.0), Ok(1.0));
/// ```
///
/// # How it fits
///
/// It is the inverse of [`optical_depth_power_law`]. A
/// fit of the exponent from two colors lets you predict a third color.
///
/// # See also
///
/// [`optical_depth_power_law`]: the forward relation; [`rayleigh_optical_depth`]: exponent 4.
///
/// # References
///
/// - Method: `docs/methods/extinction.md#angstrom_exponent` (kind: derived).
/// - No source text was read for this function.
pub fn angstrom_exponent<T: Float>(
    tau_1: T,
    wavelength_1: T,
    tau_2: T,
    wavelength_2: T,
) -> Result<T, Error> {
    check_positive("tau_1", tau_1)?;
    check_positive("wavelength_1", wavelength_1)?;
    check_positive("tau_2", tau_2)?;
    check_positive("wavelength_2", wavelength_2)?;
    value((tau_1 / tau_2).ln() / (wavelength_2 / wavelength_1).ln())
}

/// Returns how much the air molecules themselves dim the light at one color, scaled from a known
/// value for a given air pressure.
///
/// Extinction is the loss of starlight in the air. Optical depth measures how opaque the air is.
///
/// Rayleigh optical depth `tau_ref (p / p_ref) (lambda_ref / lambda)^4`.
///
/// # Usage
///
/// Use for molecular scattering scaled from `tau_ref` at `wavelength_ref` and `pressure_ref`
/// to `wavelength` and `pressure`. Wavelengths use one unit and pressures use one unit.
/// `tau_ref` is finite and at least 0; wavelengths and `pressure_ref` are finite and above 0;
/// `pressure` is finite and at least 0. Zero pressure gives zero depth.
/// Use [`optical_depth_power_law`] for aerosols.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an argument outside these rules, checked in argument
/// order. Returns [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::extinction::rayleigh_optical_depth;
/// assert_eq!(rayleigh_optical_depth(0.1_f64, 0.5, 1.0, 900.0, 900.0), Ok(1.6));
/// ```
///
/// # How it fits
///
/// [`optical_depth_power_law`] is the same law with a
/// free exponent, used for dust. [`transmission`] turns a depth
/// into a light fraction.
///
/// # See also
///
/// [`optical_depth_power_law`]: the same law with a free exponent;
/// [`transmission`]: the flux fraction for an optical depth.
///
/// # References
///
/// - Method: `docs/methods/extinction.md#rayleigh_optical_depth` (kind: textbook).
/// - No source text was read for this function.
pub fn rayleigh_optical_depth<T: Float>(
    tau_ref: T,
    wavelength: T,
    wavelength_ref: T,
    pressure: T,
    pressure_ref: T,
) -> Result<T, Error> {
    check_tau("tau_ref", tau_ref)?;
    check_positive("wavelength", wavelength)?;
    check_positive("wavelength_ref", wavelength_ref)?;
    check_tau("pressure", pressure)?;
    check_positive("pressure_ref", pressure_ref)?;
    let r = wavelength_ref / wavelength;
    value((tau_ref * (pressure / pressure_ref)) * ((r * r) * (r * r)))
}

use crate::settings::Settings;

/// [`rayleigh_optical_depth`] with the wavelength exponent of the settings.
///
/// # Usage
///
/// The settings and the arguments of the plain call. For the default exponent 4 the expression of
/// the plain call is used, so the bits are the same; another exponent `e` gives
/// `tau_ref (pressure / pressure_ref) (wavelength_ref / wavelength)^e`.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`rayleigh_optical_depth`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`rayleigh_optical_depth`]: the plain function.
///
/// # Errors
///
/// As [`rayleigh_optical_depth`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{extinction::rayleigh_optical_depth_with, settings::Settings};
/// let t = rayleigh_optical_depth_with(&Settings::DEFAULT, 0.1, 0.5, 1.0, 900.0, 900.0);
/// assert_eq!(t, Ok(1.6));
/// ```
///
/// # References
///
/// - Same method and sources as [`rayleigh_optical_depth`].
pub fn rayleigh_optical_depth_with(
    settings: &Settings,
    tau_ref: f64,
    wavelength: f64,
    wavelength_ref: f64,
    pressure: f64,
    pressure_ref: f64,
) -> Result<f64, Error> {
    check_tau("tau_ref", tau_ref)?;
    check_positive("wavelength", wavelength)?;
    check_positive("wavelength_ref", wavelength_ref)?;
    check_tau("pressure", pressure)?;
    check_positive("pressure_ref", pressure_ref)?;
    let r = wavelength_ref / wavelength;
    let e = settings.rayleigh_exponent;
    let shape = if e.to_bits() == 4.0_f64.to_bits() {
        (r * r) * (r * r)
    } else {
        libm::pow(r, e)
    };
    value((tau_ref * (pressure / pressure_ref)) * shape)
}

use crate::uncertain::{Limit, Measured, Propagated, Uncertain, UncertainError, narrow, propagate};

/// The observed magnitude: magnitude + coefficient * airmass with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`observed_magnitude`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::observed_magnitude_propagate;
/// let p = observed_magnitude_propagate([10.0, 0.2, 1.5], [0.01; 3], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # How it fits
///
/// This form of [`observed_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`observed_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`observed_magnitude`].
pub fn observed_magnitude_propagate(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    const LIMITS: [Limit; 3] = [
        Limit {
            name: "magnitude",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "coefficient",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "airmass",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    let v = value;
    let x = observed_magnitude(v[0], v[1], v[2])?;
    let gradient = { [1.0, v[2], v[1]] };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The observed magnitude: magnitude + coefficient * airmass with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`observed_magnitude`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::observed_magnitude_u;
/// let y = observed_magnitude_u(Measured::new(10.0, 0.01).unwrap(), Measured::new(0.2, 0.01).unwrap(), Measured::new(1.5, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`observed_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`observed_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`observed_magnitude`].
pub fn observed_magnitude_u(
    magnitude: Measured<f64>,
    coefficient: Measured<f64>,
    airmass: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    observed_magnitude_propagate(
        [magnitude.value(), coefficient.value(), airmass.value()],
        [
            magnitude.std_dev(),
            coefficient.std_dev(),
            airmass.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}

/// The observed magnitude: magnitude + coefficient * airmass with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`observed_magnitude`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::observed_magnitude_u_f32;
/// let y = observed_magnitude_u_f32(Measured::new(10.0_f32, 0.01).unwrap(), Measured::new(0.2_f32, 0.01).unwrap(), Measured::new(1.5_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`observed_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`observed_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`observed_magnitude`].
pub fn observed_magnitude_u_f32(
    magnitude: Measured<f32>,
    coefficient: Measured<f32>,
    airmass: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = observed_magnitude(magnitude.value(), coefficient.value(), airmass.value())?;
    let p = observed_magnitude_propagate(
        [
            f64::from(magnitude.value()),
            f64::from(coefficient.value()),
            f64::from(airmass.value()),
        ],
        [
            f64::from(magnitude.std_dev()),
            f64::from(coefficient.std_dev()),
            f64::from(airmass.std_dev()),
        ],
        None,
    )?;
    narrow(x, p.output)
}

/// The magnitude above the air: magnitude - coefficient * airmass with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`extra_atmospheric_magnitude`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::extra_atmospheric_magnitude_propagate;
/// let p = extra_atmospheric_magnitude_propagate([10.0, 0.2, 1.5], [0.01; 3], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # How it fits
///
/// This form of [`extra_atmospheric_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`extra_atmospheric_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`extra_atmospheric_magnitude`].
pub fn extra_atmospheric_magnitude_propagate(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    const LIMITS: [Limit; 3] = [
        Limit {
            name: "magnitude",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "coefficient",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "airmass",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    let v = value;
    let x = extra_atmospheric_magnitude(v[0], v[1], v[2])?;
    let gradient = { [1.0, -v[2], -v[1]] };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The magnitude above the air: magnitude - coefficient * airmass with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`extra_atmospheric_magnitude`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::extra_atmospheric_magnitude_u;
/// let y = extra_atmospheric_magnitude_u(Measured::new(10.0, 0.01).unwrap(), Measured::new(0.2, 0.01).unwrap(), Measured::new(1.5, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`extra_atmospheric_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`extra_atmospheric_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`extra_atmospheric_magnitude`].
pub fn extra_atmospheric_magnitude_u(
    magnitude: Measured<f64>,
    coefficient: Measured<f64>,
    airmass: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    extra_atmospheric_magnitude_propagate(
        [magnitude.value(), coefficient.value(), airmass.value()],
        [
            magnitude.std_dev(),
            coefficient.std_dev(),
            airmass.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}

/// The magnitude above the air: magnitude - coefficient * airmass with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`extra_atmospheric_magnitude`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::extra_atmospheric_magnitude_u_f32;
/// let y = extra_atmospheric_magnitude_u_f32(Measured::new(10.0_f32, 0.01).unwrap(), Measured::new(0.2_f32, 0.01).unwrap(), Measured::new(1.5_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`extra_atmospheric_magnitude`] carries a standard deviation with each number.
///
/// # See also
///
/// [`extra_atmospheric_magnitude`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`extra_atmospheric_magnitude`].
pub fn extra_atmospheric_magnitude_u_f32(
    magnitude: Measured<f32>,
    coefficient: Measured<f32>,
    airmass: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = extra_atmospheric_magnitude(magnitude.value(), coefficient.value(), airmass.value())?;
    let p = extra_atmospheric_magnitude_propagate(
        [
            f64::from(magnitude.value()),
            f64::from(coefficient.value()),
            f64::from(airmass.value()),
        ],
        [
            f64::from(magnitude.std_dev()),
            f64::from(coefficient.std_dev()),
            f64::from(airmass.std_dev()),
        ],
        None,
    )?;
    narrow(x, p.output)
}

/// The transmission exp(-optical_depth * airmass) with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`transmission`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::transmission_propagate;
/// let p = transmission_propagate([0.2, 1.5], [0.01; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`transmission`] carries a standard deviation with each number.
///
/// # See also
///
/// [`transmission`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`transmission`].
pub fn transmission_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "optical_depth",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "airmass",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    let v = value;
    let x = transmission(v[0], v[1])?;
    let gradient = { [-v[1] * x, -v[0] * x] };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The transmission exp(-optical_depth * airmass) with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`transmission`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::transmission_u;
/// let y = transmission_u(Measured::new(0.2, 0.01).unwrap(), Measured::new(1.5, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`transmission`] carries a standard deviation with each number.
///
/// # See also
///
/// [`transmission`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`transmission`].
pub fn transmission_u(
    optical_depth: Measured<f64>,
    airmass: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    transmission_propagate(
        [optical_depth.value(), airmass.value()],
        [optical_depth.std_dev(), airmass.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The transmission exp(-optical_depth * airmass) with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`transmission`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::transmission_u_f32;
/// let y = transmission_u_f32(Measured::new(0.2_f32, 0.01).unwrap(), Measured::new(1.5_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`transmission`] carries a standard deviation with each number.
///
/// # See also
///
/// [`transmission`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`transmission`].
pub fn transmission_u_f32(
    optical_depth: Measured<f32>,
    airmass: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = transmission(optical_depth.value(), airmass.value())?;
    let p = transmission_propagate(
        [f64::from(optical_depth.value()), f64::from(airmass.value())],
        [
            f64::from(optical_depth.std_dev()),
            f64::from(airmass.std_dev()),
        ],
        None,
    )?;
    narrow(x, p.output)
}

/// The extinction coefficient in magnitudes with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`extinction_from_optical_depth`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::extinction_from_optical_depth_propagate;
/// let p = extinction_from_optical_depth_propagate([0.2], [0.01; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`extinction_from_optical_depth`] carries a standard deviation with each number.
///
/// # See also
///
/// [`extinction_from_optical_depth`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`extinction_from_optical_depth`].
pub fn extinction_from_optical_depth_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "optical_depth",
        lo: f64::NEG_INFINITY,
        hi: f64::INFINITY,
    }];
    let v = value;
    let x = extinction_from_optical_depth(v[0])?;
    let gradient = { [2.5 * core::f64::consts::LOG10_E] };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The extinction coefficient in magnitudes with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`extinction_from_optical_depth`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::extinction_from_optical_depth_u;
/// let y = extinction_from_optical_depth_u(Measured::new(0.2, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`extinction_from_optical_depth`] carries a standard deviation with each number.
///
/// # See also
///
/// [`extinction_from_optical_depth`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`extinction_from_optical_depth`].
pub fn extinction_from_optical_depth_u(
    optical_depth: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    extinction_from_optical_depth_propagate(
        [optical_depth.value()],
        [optical_depth.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The extinction coefficient in magnitudes with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`extinction_from_optical_depth`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::extinction_from_optical_depth_u_f32;
/// let y = extinction_from_optical_depth_u_f32(Measured::new(0.2_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`extinction_from_optical_depth`] carries a standard deviation with each number.
///
/// # See also
///
/// [`extinction_from_optical_depth`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`extinction_from_optical_depth`].
pub fn extinction_from_optical_depth_u_f32(
    optical_depth: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = extinction_from_optical_depth(optical_depth.value())?;
    let p = extinction_from_optical_depth_propagate(
        [f64::from(optical_depth.value())],
        [f64::from(optical_depth.std_dev())],
        None,
    )?;
    narrow(x, p.output)
}

/// The optical depth of an extinction coefficient with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`optical_depth_from_extinction`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::optical_depth_from_extinction_propagate;
/// let p = optical_depth_from_extinction_propagate([0.2], [0.01; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`optical_depth_from_extinction`] carries a standard deviation with each number.
///
/// # See also
///
/// [`optical_depth_from_extinction`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`optical_depth_from_extinction`].
pub fn optical_depth_from_extinction_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "coefficient",
        lo: f64::NEG_INFINITY,
        hi: f64::INFINITY,
    }];
    let v = value;
    let x = optical_depth_from_extinction(v[0])?;
    let gradient = { [0.4 * core::f64::consts::LN_10] };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The optical depth of an extinction coefficient with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`optical_depth_from_extinction`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::optical_depth_from_extinction_u;
/// let y = optical_depth_from_extinction_u(Measured::new(0.2, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`optical_depth_from_extinction`] carries a standard deviation with each number.
///
/// # See also
///
/// [`optical_depth_from_extinction`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`optical_depth_from_extinction`].
pub fn optical_depth_from_extinction_u(
    coefficient: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    optical_depth_from_extinction_propagate([coefficient.value()], [coefficient.std_dev()], None)
        .map(|p| p.output)
}

/// The optical depth of an extinction coefficient with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`optical_depth_from_extinction`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::optical_depth_from_extinction_u_f32;
/// let y = optical_depth_from_extinction_u_f32(Measured::new(0.2_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`optical_depth_from_extinction`] carries a standard deviation with each number.
///
/// # See also
///
/// [`optical_depth_from_extinction`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`optical_depth_from_extinction`].
pub fn optical_depth_from_extinction_u_f32(
    coefficient: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = optical_depth_from_extinction(coefficient.value())?;
    let p = optical_depth_from_extinction_propagate(
        [f64::from(coefficient.value())],
        [f64::from(coefficient.std_dev())],
        None,
    )?;
    narrow(x, p.output)
}

/// The optical depth of a power law in wavelength with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`optical_depth_power_law`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::optical_depth_power_law_propagate;
/// let p = optical_depth_power_law_propagate([0.2, 450.0, 550.0, 1.3], [0.01; 4], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 4);
/// ```
///
/// # How it fits
///
/// This form of [`optical_depth_power_law`] carries a standard deviation with each number.
///
/// # See also
///
/// [`optical_depth_power_law`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`optical_depth_power_law`].
pub fn optical_depth_power_law_propagate(
    value: [f64; 4],
    std_dev: [f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    const LIMITS: [Limit; 4] = [
        Limit {
            name: "tau_ref",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "wavelength",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "wavelength_ref",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "exponent",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
    ];
    let v = value;
    let x = optical_depth_power_law(v[0], v[1], v[2], v[3])?;
    let gradient = {
        let l = libm::log(v[1] / v[2]);
        let e = libm::exp(-(v[3] * l));
        [e, -v[3] * x / v[1], v[3] * x / v[2], -l * x]
    };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The optical depth of a power law in wavelength with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`optical_depth_power_law`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::optical_depth_power_law_u;
/// let y = optical_depth_power_law_u(Measured::new(0.2, 0.01).unwrap(), Measured::new(450.0, 0.01).unwrap(), Measured::new(550.0, 0.01).unwrap(), Measured::new(1.3, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`optical_depth_power_law`] carries a standard deviation with each number.
///
/// # See also
///
/// [`optical_depth_power_law`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`optical_depth_power_law`].
pub fn optical_depth_power_law_u(
    tau_ref: Measured<f64>,
    wavelength: Measured<f64>,
    wavelength_ref: Measured<f64>,
    exponent: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    optical_depth_power_law_propagate(
        [
            tau_ref.value(),
            wavelength.value(),
            wavelength_ref.value(),
            exponent.value(),
        ],
        [
            tau_ref.std_dev(),
            wavelength.std_dev(),
            wavelength_ref.std_dev(),
            exponent.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}

/// The optical depth of a power law in wavelength with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`optical_depth_power_law`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::optical_depth_power_law_u_f32;
/// let y = optical_depth_power_law_u_f32(Measured::new(0.2_f32, 0.01).unwrap(), Measured::new(450.0_f32, 0.01).unwrap(), Measured::new(550.0_f32, 0.01).unwrap(), Measured::new(1.3_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`optical_depth_power_law`] carries a standard deviation with each number.
///
/// # See also
///
/// [`optical_depth_power_law`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`optical_depth_power_law`].
pub fn optical_depth_power_law_u_f32(
    tau_ref: Measured<f32>,
    wavelength: Measured<f32>,
    wavelength_ref: Measured<f32>,
    exponent: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = optical_depth_power_law(
        tau_ref.value(),
        wavelength.value(),
        wavelength_ref.value(),
        exponent.value(),
    )?;
    let p = optical_depth_power_law_propagate(
        [
            f64::from(tau_ref.value()),
            f64::from(wavelength.value()),
            f64::from(wavelength_ref.value()),
            f64::from(exponent.value()),
        ],
        [
            f64::from(tau_ref.std_dev()),
            f64::from(wavelength.std_dev()),
            f64::from(wavelength_ref.std_dev()),
            f64::from(exponent.std_dev()),
        ],
        None,
    )?;
    narrow(x, p.output)
}

/// The Angstrom exponent of two optical depths with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`angstrom_exponent`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::angstrom_exponent_propagate;
/// let p = angstrom_exponent_propagate([0.3, 450.0, 0.2, 550.0], [0.01; 4], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 4);
/// ```
///
/// # How it fits
///
/// This form of [`angstrom_exponent`] carries a standard deviation with each number.
///
/// # See also
///
/// [`angstrom_exponent`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`angstrom_exponent`].
pub fn angstrom_exponent_propagate(
    value: [f64; 4],
    std_dev: [f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    const LIMITS: [Limit; 4] = [
        Limit {
            name: "tau_1",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "wavelength_1",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "tau_2",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "wavelength_2",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    let v = value;
    let x = angstrom_exponent(v[0], v[1], v[2], v[3])?;
    let gradient = {
        let l = libm::log(v[3] / v[1]);
        [
            1.0 / (v[0] * l),
            x / (l * v[1]),
            -1.0 / (v[2] * l),
            -x / (l * v[3]),
        ]
    };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The Angstrom exponent of two optical depths with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`angstrom_exponent`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::angstrom_exponent_u;
/// let y = angstrom_exponent_u(Measured::new(0.3, 0.01).unwrap(), Measured::new(450.0, 0.01).unwrap(), Measured::new(0.2, 0.01).unwrap(), Measured::new(550.0, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`angstrom_exponent`] carries a standard deviation with each number.
///
/// # See also
///
/// [`angstrom_exponent`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`angstrom_exponent`].
pub fn angstrom_exponent_u(
    tau_1: Measured<f64>,
    wavelength_1: Measured<f64>,
    tau_2: Measured<f64>,
    wavelength_2: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    angstrom_exponent_propagate(
        [
            tau_1.value(),
            wavelength_1.value(),
            tau_2.value(),
            wavelength_2.value(),
        ],
        [
            tau_1.std_dev(),
            wavelength_1.std_dev(),
            tau_2.std_dev(),
            wavelength_2.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}

/// The Angstrom exponent of two optical depths with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`angstrom_exponent`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::angstrom_exponent_u_f32;
/// let y = angstrom_exponent_u_f32(Measured::new(0.3_f32, 0.01).unwrap(), Measured::new(450.0_f32, 0.01).unwrap(), Measured::new(0.2_f32, 0.01).unwrap(), Measured::new(550.0_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`angstrom_exponent`] carries a standard deviation with each number.
///
/// # See also
///
/// [`angstrom_exponent`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`angstrom_exponent`].
pub fn angstrom_exponent_u_f32(
    tau_1: Measured<f32>,
    wavelength_1: Measured<f32>,
    tau_2: Measured<f32>,
    wavelength_2: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = angstrom_exponent(
        tau_1.value(),
        wavelength_1.value(),
        tau_2.value(),
        wavelength_2.value(),
    )?;
    let p = angstrom_exponent_propagate(
        [
            f64::from(tau_1.value()),
            f64::from(wavelength_1.value()),
            f64::from(tau_2.value()),
            f64::from(wavelength_2.value()),
        ],
        [
            f64::from(tau_1.std_dev()),
            f64::from(wavelength_1.std_dev()),
            f64::from(tau_2.std_dev()),
            f64::from(wavelength_2.std_dev()),
        ],
        None,
    )?;
    narrow(x, p.output)
}

/// The Rayleigh optical depth with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`rayleigh_optical_depth`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::rayleigh_optical_depth_propagate;
/// let p = rayleigh_optical_depth_propagate([0.1, 450.0, 550.0, 900.0, 1013.0], [0.01; 5], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 5);
/// ```
///
/// # How it fits
///
/// This form of [`rayleigh_optical_depth`] carries a standard deviation with each number.
///
/// # See also
///
/// [`rayleigh_optical_depth`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`rayleigh_optical_depth`].
pub fn rayleigh_optical_depth_propagate(
    value: [f64; 5],
    std_dev: [f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    const LIMITS: [Limit; 5] = [
        Limit {
            name: "tau_ref",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "wavelength",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "wavelength_ref",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "pressure",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "pressure_ref",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    let v = value;
    let x = rayleigh_optical_depth(v[0], v[1], v[2], v[3], v[4])?;
    let gradient = {
        let r = v[2] / v[1];
        let r4 = (r * r) * (r * r);
        [
            (v[3] / v[4]) * r4,
            -4.0 * x / v[1],
            4.0 * x / v[2],
            v[0] * r4 / v[4],
            -x / v[4],
        ]
    };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The Rayleigh optical depth with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`rayleigh_optical_depth`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::rayleigh_optical_depth_u;
/// let y = rayleigh_optical_depth_u(Measured::new(0.1, 0.01).unwrap(), Measured::new(450.0, 0.01).unwrap(), Measured::new(550.0, 0.01).unwrap(), Measured::new(900.0, 0.01).unwrap(), Measured::new(1013.0, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`rayleigh_optical_depth`] carries a standard deviation with each number.
///
/// # See also
///
/// [`rayleigh_optical_depth`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`rayleigh_optical_depth`].
pub fn rayleigh_optical_depth_u(
    tau_ref: Measured<f64>,
    wavelength: Measured<f64>,
    wavelength_ref: Measured<f64>,
    pressure: Measured<f64>,
    pressure_ref: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    rayleigh_optical_depth_propagate(
        [
            tau_ref.value(),
            wavelength.value(),
            wavelength_ref.value(),
            pressure.value(),
            pressure_ref.value(),
        ],
        [
            tau_ref.std_dev(),
            wavelength.std_dev(),
            wavelength_ref.std_dev(),
            pressure.std_dev(),
            pressure_ref.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}

/// The Rayleigh optical depth with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`rayleigh_optical_depth`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::extinction::rayleigh_optical_depth_u_f32;
/// let y = rayleigh_optical_depth_u_f32(Measured::new(0.1_f32, 0.01).unwrap(), Measured::new(450.0_f32, 0.01).unwrap(), Measured::new(550.0_f32, 0.01).unwrap(), Measured::new(900.0_f32, 0.01).unwrap(), Measured::new(1013.0_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`rayleigh_optical_depth`] carries a standard deviation with each number.
///
/// # See also
///
/// [`rayleigh_optical_depth`], the plain call; [`Measured`] and [`Uncertain`].
///
/// # References
///
/// - Same method and sources as [`rayleigh_optical_depth`].
pub fn rayleigh_optical_depth_u_f32(
    tau_ref: Measured<f32>,
    wavelength: Measured<f32>,
    wavelength_ref: Measured<f32>,
    pressure: Measured<f32>,
    pressure_ref: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = rayleigh_optical_depth(
        tau_ref.value(),
        wavelength.value(),
        wavelength_ref.value(),
        pressure.value(),
        pressure_ref.value(),
    )?;
    let p = rayleigh_optical_depth_propagate(
        [
            f64::from(tau_ref.value()),
            f64::from(wavelength.value()),
            f64::from(wavelength_ref.value()),
            f64::from(pressure.value()),
            f64::from(pressure_ref.value()),
        ],
        [
            f64::from(tau_ref.std_dev()),
            f64::from(wavelength.std_dev()),
            f64::from(wavelength_ref.std_dev()),
            f64::from(pressure.std_dev()),
            f64::from(pressure_ref.std_dev()),
        ],
        None,
    )?;
    narrow(x, p.output)
}
