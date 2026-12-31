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
/// # References
/// - Method: `docs/methods/seeing.md#dawes_limit` (kind: published).
/// - No source text was read for this function.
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
/// # References
/// - Method: `docs/methods/seeing.md#seeing_fwhm_fried` (kind: published).
/// - Fried, D. L. (1966), Optical Resolution Through a Randomly Inhomogeneous Medium for Very Long and Very Short Exposures, Journal of the Optical Society of America 56(10), 1372, doi 10.1364/josa.56.001372; locator: missing; not read; only named (formula).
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
/// # References
/// - Method: `docs/methods/seeing.md#seeing_fwhm_power` (kind: textbook).
/// - No source text was read for this function.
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

use crate::settings::{SEEING_EXPONENT, Settings};

/// [`dawes_limit`] with the coefficient of the settings.
///
/// # Usage
///
/// The settings and the aperture in millimetres; the result is in radians.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`dawes_limit`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`dawes_limit`]: the plain function.
///
/// # Errors
///
/// As [`dawes_limit`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{seeing::dawes_limit_with, settings::Settings};
/// assert!(dawes_limit_with(&Settings::DEFAULT, 100.0).unwrap() > 0.0);
/// ```
/// # References
/// - Same method and sources as [`dawes_limit`].
pub fn dawes_limit_with(settings: &Settings, aperture: f64) -> Result<f64, Error> {
    check_positive("aperture", aperture)?;
    let arcsec = settings.dawes_coefficient / aperture;
    value(arcsec * <f64 as Float>::PI / (f64::from(180_u16) * f64::from(3600_u16)))
}

/// [`seeing_fwhm_fried`] with the factor of the settings.
///
/// # Usage
///
/// The settings, the wavelength and `r0` (the same length unit); the result is in radians.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`seeing_fwhm_fried`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`seeing_fwhm_fried`]: the plain function.
///
/// # Errors
///
/// As [`seeing_fwhm_fried`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{seeing::seeing_fwhm_fried_with, settings::Settings};
/// assert!(seeing_fwhm_fried_with(&Settings::DEFAULT, 5.0e-7, 0.1).unwrap() > 0.0);
/// ```
/// # References
/// - Same method and sources as [`seeing_fwhm_fried`].
pub fn seeing_fwhm_fried_with(settings: &Settings, wavelength: f64, r0: f64) -> Result<f64, Error> {
    check_positive("wavelength", wavelength)?;
    check_positive("r0", r0)?;
    value(settings.seeing_fried_factor * (wavelength / r0))
}

/// [`seeing_fwhm_power`] with the wavelength exponent of the settings.
///
/// # Usage
///
/// The settings and the arguments of the plain call. For the default exponent -1/5 the
/// expression of the plain call is used, so the bits are the same; another exponent `e` gives
/// `fwhm_ref exp(e ln(wavelength / reference_wavelength))`.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`seeing_fwhm_power`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`seeing_fwhm_power`]: the plain function.
///
/// # Errors
///
/// As [`seeing_fwhm_power`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{seeing::seeing_fwhm_power_with, settings::Settings};
/// assert!(seeing_fwhm_power_with(&Settings::DEFAULT, 1.0, 1.0, 1.0).unwrap() == 1.0);
/// ```
/// # References
/// - Same method and sources as [`seeing_fwhm_power`].
pub fn seeing_fwhm_power_with(
    settings: &Settings,
    fwhm_ref: f64,
    wavelength: f64,
    reference_wavelength: f64,
) -> Result<f64, Error> {
    check_positive("fwhm_ref", fwhm_ref)?;
    check_positive("wavelength", wavelength)?;
    check_positive("reference_wavelength", reference_wavelength)?;
    let ln = Float::ln(wavelength / reference_wavelength);
    let e = settings.seeing_wavelength_exponent;
    let exponent = if e.to_bits() == SEEING_EXPONENT.to_bits() {
        -ln / f64::from(5_u16)
    } else {
        e * ln
    };
    value(fwhm_ref * Float::exp(exponent))
}

use crate::uncertain::{
    Limit, Measured, Propagated, PropagationPolicy, Uncertain, UncertainError, narrow,
    propagate_with,
};
fn dawes_limit_gradient(v: [f64; 1], x: f64) -> [f64; 1] {
    let [d] = v;
    [-x / d]
}

fn dawes_limit_core(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
    tolerant: bool,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "aperture",
        lo: 0.0,
        hi: f64::INFINITY,
    }];
    const REASONS: [&str; 1] = ["no single finite slope with respect to aperture"];
    let v = value;
    let x = dawes_limit(v[0])?;
    let g = dawes_limit_gradient(v, x);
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

/// The Dawes limit of an aperture, with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`dawes_limit`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::seeing::dawes_limit_propagate;
/// let p = dawes_limit_propagate([100.0], [1.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`dawes_limit`] carries a standard deviation with each number.
///
/// # See also
///
/// [`dawes_limit`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`dawes_limit`].
pub fn dawes_limit_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    dawes_limit_core(value, std_dev, correlation, false)
}

/// The Dawes limit of an aperture, with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`dawes_limit`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::seeing::dawes_limit_u;
/// let y = dawes_limit_u(
/// Measured::new(100.0, 1.0).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`dawes_limit`] carries a standard deviation with each number.
///
/// # See also
///
/// [`dawes_limit`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`dawes_limit`].
pub fn dawes_limit_u(aperture: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    dawes_limit_core([aperture.value()], [aperture.std_dev()], None, true).map(|p| p.output)
}

/// The Dawes limit of an aperture, with its standard deviation (`f32` form: the derivatives run in `f64`, the value is the
/// plain `f32` result).
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`dawes_limit`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::seeing::dawes_limit_u_f32;
/// let y = dawes_limit_u_f32(
/// Measured::new(100.0, 1.0).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`dawes_limit`] carries a standard deviation with each number.
///
/// # See also
///
/// [`dawes_limit`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`dawes_limit`].
pub fn dawes_limit_u_f32(aperture: Measured<f32>) -> Result<Uncertain<f32>, UncertainError> {
    let x = dawes_limit(aperture.value())?;
    let p = dawes_limit_core(
        [f64::from(aperture.value())],
        [f64::from(aperture.std_dev())],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn seeing_fwhm_fried_gradient(v: [f64; 2], _x: f64) -> [f64; 2] {
    let [l, r0] = v;
    [0.98 / r0, -0.98 * l / (r0 * r0)]
}

fn seeing_fwhm_fried_core(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
    tolerant: bool,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "wavelength",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "r0",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 2] = [
        "no single finite slope with respect to wavelength",
        "no single finite slope with respect to r0",
    ];
    let v = value;
    let x = seeing_fwhm_fried(v[0], v[1])?;
    let g = seeing_fwhm_fried_gradient(v, x);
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

/// The Fried-form seeing FWHM, with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`seeing_fwhm_fried`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::seeing::seeing_fwhm_fried_propagate;
/// let p = seeing_fwhm_fried_propagate([5.5e-07, 0.1], [5.5000000000000004e-09, 0.001], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`seeing_fwhm_fried`] carries a standard deviation with each number.
///
/// # See also
///
/// [`seeing_fwhm_fried`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`seeing_fwhm_fried`].
pub fn seeing_fwhm_fried_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    seeing_fwhm_fried_core(value, std_dev, correlation, false)
}

/// The Fried-form seeing FWHM, with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`seeing_fwhm_fried`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::seeing::seeing_fwhm_fried_u;
/// let y = seeing_fwhm_fried_u(
/// Measured::new(5.5e-07, 5.5000000000000004e-09).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`seeing_fwhm_fried`] carries a standard deviation with each number.
///
/// # See also
///
/// [`seeing_fwhm_fried`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`seeing_fwhm_fried`].
pub fn seeing_fwhm_fried_u(
    wavelength: Measured<f64>,
    r0: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    seeing_fwhm_fried_core(
        [wavelength.value(), r0.value()],
        [wavelength.std_dev(), r0.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The Fried-form seeing FWHM, with its standard deviation (`f32` form: the derivatives run in `f64`, the value is the
/// plain `f32` result).
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`seeing_fwhm_fried`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::seeing::seeing_fwhm_fried_u_f32;
/// let y = seeing_fwhm_fried_u_f32(
/// Measured::new(5.5e-07, 5.5000000000000004e-09).unwrap(),
/// Measured::new(0.1, 0.001).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`seeing_fwhm_fried`] carries a standard deviation with each number.
///
/// # See also
///
/// [`seeing_fwhm_fried`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`seeing_fwhm_fried`].
pub fn seeing_fwhm_fried_u_f32(
    wavelength: Measured<f32>,
    r0: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = seeing_fwhm_fried(wavelength.value(), r0.value())?;
    let p = seeing_fwhm_fried_core(
        [f64::from(wavelength.value()), f64::from(r0.value())],
        [f64::from(wavelength.std_dev()), f64::from(r0.std_dev())],
        None,
        true,
    )?;
    narrow(x, p.output)
}

fn seeing_fwhm_power_gradient(v: [f64; 3], x: f64) -> [f64; 3] {
    let [f, l, lr] = v;
    [x / f, -x / (5.0 * l), x / (5.0 * lr)]
}

fn seeing_fwhm_power_core(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
    tolerant: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    const LIMITS: [Limit; 3] = [
        Limit {
            name: "fwhm_ref",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "wavelength",
            lo: 0.0,
            hi: f64::INFINITY,
        },
        Limit {
            name: "reference_wavelength",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    const REASONS: [&str; 3] = [
        "no single finite slope with respect to fwhm_ref",
        "no single finite slope with respect to wavelength",
        "no single finite slope with respect to reference_wavelength",
    ];
    let v = value;
    let x = seeing_fwhm_power(v[0], v[1], v[2])?;
    let g = seeing_fwhm_power_gradient(v, x);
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

/// The seeing FWHM scaled to another wavelength, with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`seeing_fwhm_power`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::seeing::seeing_fwhm_power_propagate;
/// let p = seeing_fwhm_power_propagate([4.8e-06, 700.0, 500.0], [4.8e-08, 7.0, 5.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 3);
/// ```
///
/// # How it fits
///
/// This form of [`seeing_fwhm_power`] carries a standard deviation with each number.
///
/// # See also
///
/// [`seeing_fwhm_power`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`seeing_fwhm_power`].
pub fn seeing_fwhm_power_propagate(
    value: [f64; 3],
    std_dev: [f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    seeing_fwhm_power_core(value, std_dev, correlation, false)
}

/// The seeing FWHM scaled to another wavelength, with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`seeing_fwhm_power`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::seeing::seeing_fwhm_power_u;
/// let y = seeing_fwhm_power_u(
/// Measured::new(4.8e-06, 4.8e-08).unwrap(),
/// Measured::new(700.0, 7.0).unwrap(),
/// Measured::new(500.0, 5.0).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`seeing_fwhm_power`] carries a standard deviation with each number.
///
/// # See also
///
/// [`seeing_fwhm_power`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`seeing_fwhm_power`].
pub fn seeing_fwhm_power_u(
    fwhm_ref: Measured<f64>,
    wavelength: Measured<f64>,
    reference_wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    seeing_fwhm_power_core(
        [
            fwhm_ref.value(),
            wavelength.value(),
            reference_wavelength.value(),
        ],
        [
            fwhm_ref.std_dev(),
            wavelength.std_dev(),
            reference_wavelength.std_dev(),
        ],
        None,
        true,
    )
    .map(|p| p.output)
}

/// The seeing FWHM scaled to another wavelength, with its standard deviation (`f32` form: the derivatives run in `f64`, the value is the
/// plain `f32` result).
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`seeing_fwhm_power`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::seeing::seeing_fwhm_power_u_f32;
/// let y = seeing_fwhm_power_u_f32(
/// Measured::new(4.8e-06, 4.8e-08).unwrap(),
/// Measured::new(700.0, 7.0).unwrap(),
/// Measured::new(500.0, 5.0).unwrap(),
/// ).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`seeing_fwhm_power`] carries a standard deviation with each number.
///
/// # See also
///
/// [`seeing_fwhm_power`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`seeing_fwhm_power`].
pub fn seeing_fwhm_power_u_f32(
    fwhm_ref: Measured<f32>,
    wavelength: Measured<f32>,
    reference_wavelength: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = seeing_fwhm_power(
        fwhm_ref.value(),
        wavelength.value(),
        reference_wavelength.value(),
    )?;
    let p = seeing_fwhm_power_core(
        [
            f64::from(fwhm_ref.value()),
            f64::from(wavelength.value()),
            f64::from(reference_wavelength.value()),
        ],
        [
            f64::from(fwhm_ref.std_dev()),
            f64::from(wavelength.std_dev()),
            f64::from(reference_wavelength.std_dev()),
        ],
        None,
        true,
    )?;
    narrow(x, p.output)
}

#[rustfmt::skip]
#[path = "generated/seeing.rs"]
mod forms;
pub use forms::*;
