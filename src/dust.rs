//! Dust between the stars: extinction curves and the Balmer decrement.
//!
//! The module `extinction` is for the air of the Earth and does not change. Here the wavelength
//! is in micron, `x = 1 / wavelength_um` is in micron^-1, and `R_V = A(V) / E(B-V)` is always an
//! argument (above 0); pass `CCM89.r_v` for the diffuse-medium value. The functions work in `f64`.
//!
//! Citations (`AGENTS.md` section 5):
//!
//! - Calzetti et al. 2000, `ApJ`, arXiv:astro-ph/9911459, Eq. 3 to 5 (`read: direct`).
//! - Cardelli, Clayton & Mathis 1989, `ApJ`, 345, 245, Eq. 1 to 5 (`read: via` the planner record of
//!   the journal page scan; the route is the planner record, not a text read here).
//! - O'Donnell 1994, `ApJ`, 422, 158, Section 2 (`read: via` the planner record).
//! - The derived functions follow from the definitions; the method is named, `read: none`,
//!   `locator: missing`.
//!
//! - Gordon, Clayton, Misselt, Landolt & Wolff 2003, `ApJ`, arXiv:astro-ph/0305257, Eq. 1 to 3 and
//!   Table A3 (`read: direct`). The `UvCurve` form holds for 3.3 <= x < 8.4 per micron; the lower
//!   limit 3.3 (from the CCM curve) is a choice of this library, the record gives none.
//!
//! # Examples
//!
//! ```
//! use ricemath_astro_obs::dust::*;
//! // Two Balmer fluxes to a corrected flux.
//! let curve = DustCurve::from(CCM89);
//! let r_v = CCM89.r_v;
//! let k_a = dust_extinction_coefficient(&curve, 0.6563, r_v).unwrap();
//! let k_b = dust_extinction_coefficient(&curve, 0.4861, r_v).unwrap();
//! let ebv = colour_excess_from_line_ratio(3.5, 2.86, k_a, k_b).unwrap();
//! let a_mag = dust_extinction_magnitude(&curve, 0.6563, r_v, ebv).unwrap();
//! let corrected = flux_corrected_for_extinction(1.0, a_mag).unwrap();
//! assert!(corrected > 1.0);
//! ```

use crate::Error;
use crate::error::{check_finite, check_positive, invalid, no_value, value};

/// Coefficients of the CCM form `a(x) + b(x) / R_V` (all parts).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CcmCurve {
    /// Infrared: a = `ir_a * x^ir_power`.
    pub ir_a: f64,
    /// Infrared: b = `ir_b * x^ir_power`.
    pub ir_b: f64,
    /// Infrared exponent.
    pub ir_power: f64,
    /// Optical a(x): powers 0 to 8 of y = x - 1.82.
    pub opt_a: [f64; 9],
    /// Optical b(x): powers 0 to 8 of y = x - 1.82.
    pub opt_b: [f64; 9],
    /// Ultraviolet a: `[c0, c1, amp, x0, w2, f2, f3]` for
    /// c0 + c1 x + amp/((x-x0)^2+w2) + f2 (x-5.9)^2 + f3 (x-5.9)^3 (the last two for x >= 5.9).
    pub uv_a: [f64; 7],
    /// Ultraviolet b, the same layout as `uv_a`.
    pub uv_b: [f64; 7],
    /// Far ultraviolet a: powers 0 to 3 of (x - 8).
    pub fuv_a: [f64; 4],
    /// Far ultraviolet b: powers 0 to 3 of (x - 8).
    pub fuv_b: [f64; 4],
    /// The `R_V` of the source (3.1 for the diffuse medium).
    pub r_v: f64,
    /// Standard deviation of `r_v` (0: the source gives none).
    pub r_v_std_dev: f64,
}

/// Coefficients of the Calzetti et al. 2000 obscuration curve k'(lambda).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalzettiCurve {
    /// The factor 2.659 of both parts.
    pub scale: f64,
    /// Red part (0.63 to 2.20 micron): powers 0 and 1 of 1/lambda.
    pub red: [f64; 2],
    /// Blue part (0.12 to 0.63 micron): powers 0 to 3 of 1/lambda.
    pub blue: [f64; 4],
    /// Smallest wavelength (micron).
    pub lambda_min: f64,
    /// The join (micron).
    pub lambda_join: f64,
    /// Largest wavelength (micron).
    pub lambda_max: f64,
    /// The `R_V'` of the source.
    pub r_v: f64,
    /// Standard deviation of `r_v`.
    pub r_v_std_dev: f64,
}

/// Coefficients of the FM90 form of Gordon et al. 2003, Eq. 1 to 3:
/// `E(x-V)/E(B-V) = c1 + c2 x + c3 D(x) + c4 F(x)`, with `x` in micron^-1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UvCurve {
    /// Constant term C1.
    pub c1: f64,
    /// Linear term C2 (per micron^-1).
    pub c2: f64,
    /// Bump strength C3.
    pub c3: f64,
    /// Far-UV curvature strength C4.
    pub c4: f64,
    /// Bump centre x0 (micron^-1).
    pub x0: f64,
    /// Bump width gamma (micron^-1).
    pub gamma: f64,
    /// The three numbers of F(x): `[0.5392, 0.05644, 5.9]` (square term, cube term, start in micron^-1).
    pub f_form: [f64; 3],
    /// The `R_V` of the source.
    pub r_v: f64,
    /// Standard deviation of `r_v`.
    pub r_v_std_dev: f64,
}

/// Gordon et al. 2003, `ApJ`, arXiv:astro-ph/0305257, Table A3 row "SMC Bar average"; F(x) from
/// Eq. 3; `R_V` from Section 3.3 (`read: direct`).
// cited-begin: Gordon et al. 2003, Table A3 row SMC Bar average, and Section 3.3
pub const SMC_BAR_G03: UvCurve = UvCurve {
    c1: -4.959,
    c2: 2.264,
    c3: 0.389,
    c4: 0.461,
    x0: 4.600,
    gamma: 1.000,
    f_form: [0.5392, 0.05644, 5.9],
    r_v: 2.74,
    r_v_std_dev: 0.13,
};
// cited-end

/// Cardelli, Clayton & Mathis 1989, Eq. 1 to 5 (`read: via` the planner record, ADS scan).
// cited-begin: Cardelli, Clayton & Mathis 1989, Eq. 1 to 5
pub const CCM89: CcmCurve = CcmCurve {
    ir_a: 0.574,
    ir_b: -0.527,
    ir_power: 1.61,
    opt_a: [
        1.0, 0.17699, -0.50447, -0.02427, 0.72085, 0.01979, -0.77530, 0.32999, 0.0,
    ],
    opt_b: [
        0.0, 1.41338, 2.28305, 1.07233, -5.38434, -0.62251, 5.30260, -2.09002, 0.0,
    ],
    uv_a: [1.752, -0.316, -0.104, 4.67, 0.341, -0.04473, -0.009_779],
    uv_b: [-3.090, 1.825, 1.206, 4.62, 0.263, 0.2130, 0.1207],
    fuv_a: [-1.073, -0.628, 0.137, -0.070],
    fuv_b: [13.670, 4.257, -0.420, 0.374],
    r_v: 3.1,
    r_v_std_dev: 0.0,
};
// cited-end

/// `CCM89` with the optical part of O'Donnell 1994, Section 2 (`read: via` the planner record).
// cited-begin: O'Donnell 1994, Section 2, as the doc of the item gives
pub const CCM89_ODONNELL94: CcmCurve = CcmCurve {
    opt_a: [
        1.0, 0.104, -0.609, 0.701, 1.137, -1.718, -0.827, 1.647, -0.505,
    ],
    opt_b: [
        0.0, 1.952, 2.908, -3.989, -7.985, 11.102, 5.491, -10.805, 3.347,
    ],
    ..CCM89
};
// cited-end

/// Calzetti et al. 2000, `ApJ`, arXiv:astro-ph/9911459, Eq. 4 and 5 (`read: direct`).
// cited-begin: Calzetti et al. 2000, Eq. 4 and 5
pub const CALZETTI00: CalzettiCurve = CalzettiCurve {
    scale: 2.659,
    red: [-1.857, 1.040],
    blue: [-2.156, 1.509, -0.198, 0.011],
    lambda_min: 0.12,
    lambda_join: 0.63,
    lambda_max: 2.20,
    r_v: 4.05,
    r_v_std_dev: 0.80,
};
// cited-end

/// Stellar to nebular colour excess, 0.44: Calzetti et al. 2000, Eq. 3 (`read: direct`).
// cited-begin: Calzetti et al. 2000, Eq. 3
pub const STELLAR_TO_NEBULAR_CALZETTI00: f64 = 0.44;
// cited-end
/// Standard deviation of [`STELLAR_TO_NEBULAR_CALZETTI00`], 0.03 (Eq. 3, `read: direct`).
// cited-begin: Calzetti et al. 2000, Eq. 3
pub const STELLAR_TO_NEBULAR_CALZETTI00_STD_DEV: f64 = 0.03;
// cited-end

/// One dust curve.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
#[expect(
    clippy::large_enum_variant,
    reason = "kept: the crate allocates nothing, so the large variant cannot be boxed, and a curve is passed by reference"
)]
pub enum DustCurve {
    /// A CCM-form curve.
    Ccm(CcmCurve),
    /// The Calzetti et al. 2000 curve.
    Calzetti(CalzettiCurve),
    /// An FM90-form curve (Gordon et al. 2003).
    Uv(UvCurve),
}

impl From<UvCurve> for DustCurve {
    fn from(c: UvCurve) -> Self {
        Self::Uv(c)
    }
}

impl From<CcmCurve> for DustCurve {
    fn from(c: CcmCurve) -> Self {
        Self::Ccm(c)
    }
}

impl From<CalzettiCurve> for DustCurve {
    fn from(c: CalzettiCurve) -> Self {
        Self::Calzetti(c)
    }
}

fn horner(c: &[f64], t: f64) -> f64 {
    c.iter().rev().fold(0.0, |acc, &k| acc * t + k)
}

/// The UV part: `[c0, c1, amp, x0, w2, f2, f3]`.
fn uv_part(c: &[f64; 7], x: f64) -> f64 {
    let [c0, c1, amp, x0, w2, f2, f3] = *c;
    let d = x - x0;
    let base = c0 + c1 * x + amp / (d * d + w2);
    // cited-begin: Cardelli, Clayton & Mathis 1989, Eq. 1 to 5 (as the doc of CCM89)
    if x >= 5.9 {
        // cited-end
        let u = x - 5.9; // cited: Cardelli, Clayton & Mathis 1989, Eq. 1 to 5 (as the doc of CCM89)
        base + u * u * (f2 + f3 * u)
    } else {
        base
    }
}

fn ccm_ratio(c: &CcmCurve, x: f64, r_v: f64) -> Result<f64, Error> {
    // cited-begin: Cardelli, Clayton & Mathis 1989, Eq. 1 to 5 (as the doc of CCM89)
    if !(0.3..=10.0).contains(&x) {
        // cited-end
        return Err(invalid(
            "wavelength_um",
            "must give x = 1/wavelength in 0.3 to 10 per micron",
        ));
    }
    // cited-begin: Cardelli, Clayton & Mathis 1989, Eq. 1 to 5 (as the doc of CCM89)
    let (a, b) = if x < 1.1 {
        // cited-end
        let p = libm::pow(x, c.ir_power);
        (c.ir_a * p, c.ir_b * p)
        // cited-begin: Cardelli, Clayton & Mathis 1989, Eq. 1 to 5 (as the doc of CCM89)
    } else if x <= 3.3 {
        // cited-end
        let y = x - 1.82; // cited: Cardelli, Clayton & Mathis 1989, Eq. 1 to 5 (as the doc of CCM89)
        (horner(&c.opt_a, y), horner(&c.opt_b, y))
    } else if x <= 8.0 {
        (uv_part(&c.uv_a, x), uv_part(&c.uv_b, x))
    } else {
        let u = x - 8.0;
        (horner(&c.fuv_a, u), horner(&c.fuv_b, u))
    };
    Ok(a + b / r_v)
}

/// Lower limit of the FM90 form: 3.3 per micron is a choice of this library (the record gives none;
/// it is the start of the CCM ultraviolet part). Upper limit 8.4: Gordon et al. 2003, Section 3.3.
fn uv_ratio(c: &UvCurve, x: f64, r_v: f64) -> Result<f64, Error> {
    // cited-begin: lower limit 3.3 is a choice of this library (see the comment above); upper limit 8.4 Gordon et al. 2003, Section 3.3
    if !(3.3..8.4).contains(&x) {
        // cited-end
        return Err(invalid(
            "wavelength_um",
            "must give x = 1/wavelength in 3.3 to 8.4 per micron",
        ));
    }
    let [f2, f3, start] = c.f_form;
    let x2 = x * x;
    let d = x2 / ((x2 - c.x0 * c.x0) * (x2 - c.x0 * c.x0) + x2 * c.gamma * c.gamma);
    let f = if x >= start {
        let u = x - start;
        u * u * (f2 + f3 * u)
    } else {
        0.0
    };
    let e = c.c1 + c.c2 * x + c.c3 * d + c.c4 * f;
    Ok(1.0 + e / r_v)
}

fn calzetti_ratio(c: &CalzettiCurve, wl: f64, r_v: f64) -> Result<f64, Error> {
    if !(c.lambda_min..=c.lambda_max).contains(&wl) {
        return Err(invalid("wavelength_um", "must be in 0.12 to 2.20 micron"));
    }
    let inv = 1.0 / wl;
    let poly = if wl >= c.lambda_join {
        horner(&c.red, inv)
    } else {
        horner(&c.blue, inv)
    };
    Ok((c.scale * poly + r_v) / r_v)
}

/// A(lambda) / A(V) of a curve.
///
/// Units: `wavelength_um` in micron; `r_v` above 0 (pass `CCM89.r_v` for 3.1). Ratio, no unit.
/// CCM: a(x) + b(x)/`R_V` for 0.3 <= x <= 10 (parts at x = 1.1, 3.3, 8). Calzetti: `k'`/`R_V` with the
/// argument in the place of `R_V'`, for 0.12 to 2.20 micron. Uv: 1 + (E(x-V)/E(B-V))/`R_V` for
/// 3.3 <= x < 8.4 (the lower limit is a choice of this library).
///
/// # Usage
///
/// Pass a curve, the wavelength in micron and `R_V`. Build a curve with `CCM89.into()`.
///
/// # How it fits
///
/// The dust chain is [`dust_extinction_ratio`], [`dust_extinction_coefficient`], [`dust_extinction_magnitude`] and [`flux_corrected_for_extinction`]; [`colour_excess_from_line_ratio`] finds the colour excess for them.
///
/// # See also
///
/// [`dust_extinction_coefficient`]: `R_V` times this ratio.
///
/// # Errors
///
/// A wavelength or `r_v` not finite or not above 0, or a wavelength outside the range of the
/// curve, gives [`Error::InvalidInput`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::dust::*;
/// let r = dust_extinction_ratio(&CCM89.into(), 1.0 / 1.82, 3.1).unwrap();
/// assert!((r - 1.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// - Method: `docs/methods/dust.md#dust_extinction_ratio` (kind: published).
/// - No source text was read for this function.
pub fn dust_extinction_ratio(
    curve: &DustCurve,
    wavelength_um: f64,
    r_v: f64,
) -> Result<f64, Error> {
    check_positive("wavelength_um", wavelength_um)?;
    check_positive("r_v", r_v)?;
    let r = match curve {
        DustCurve::Ccm(c) => ccm_ratio(c, 1.0 / wavelength_um, r_v)?,
        DustCurve::Calzetti(c) => calzetti_ratio(c, wavelength_um, r_v)?,
        DustCurve::Uv(c) => uv_ratio(c, 1.0 / wavelength_um, r_v)?,
    };
    value(r)
}

/// k(lambda) = A(lambda) / E(B-V) = `r_v` times [`dust_extinction_ratio`].
///
/// # Usage
///
/// The arguments of [`dust_extinction_ratio`]; the result is in magnitude per magnitude of E(B-V).
///
/// # How it fits
///
/// The dust chain is [`dust_extinction_ratio`], [`dust_extinction_coefficient`], [`dust_extinction_magnitude`] and [`flux_corrected_for_extinction`]; [`colour_excess_from_line_ratio`] finds the colour excess for them.
///
/// # See also
///
/// [`dust_extinction_ratio`]: the ratio to A(V); [`dust_extinction_magnitude`]: times E(B-V).
///
/// # Errors
///
/// As [`dust_extinction_ratio`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::dust::*;
/// let k = dust_extinction_coefficient(&CCM89.into(), 0.55, 3.1).unwrap();
/// assert!((k - 3.1).abs() < 0.1);
/// ```
///
/// # References
///
/// - Method: `docs/methods/dust.md#dust_extinction_coefficient` (kind: definition).
/// - No source text was read for this function.
pub fn dust_extinction_coefficient(
    curve: &DustCurve,
    wavelength_um: f64,
    r_v: f64,
) -> Result<f64, Error> {
    value(r_v * dust_extinction_ratio(curve, wavelength_um, r_v)?)
}

/// k(lambda) E(B-V) in magnitudes; `colour_excess` is any finite number.
///
/// # Usage
///
/// The arguments of [`dust_extinction_coefficient`] and the colour excess E(B-V) in magnitudes.
///
/// # How it fits
///
/// The dust chain is [`dust_extinction_ratio`], [`dust_extinction_coefficient`], [`dust_extinction_magnitude`] and [`flux_corrected_for_extinction`]; [`colour_excess_from_line_ratio`] finds the colour excess for them.
///
/// # See also
///
/// [`flux_corrected_for_extinction`]: use the result to correct a flux.
///
/// # Errors
///
/// As [`dust_extinction_ratio`]; `colour_excess` not finite is an error.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::dust::*;
/// let a = dust_extinction_magnitude(&CCM89.into(), 0.55, 3.1, 0.1).unwrap();
/// assert!(a > 0.0);
/// ```
///
/// # References
///
/// - Method: `docs/methods/dust.md#dust_extinction_magnitude` (kind: definition).
/// - No source text was read for this function.
pub fn dust_extinction_magnitude(
    curve: &DustCurve,
    wavelength_um: f64,
    r_v: f64,
    colour_excess: f64,
) -> Result<f64, Error> {
    let k = dust_extinction_coefficient(curve, wavelength_um, r_v)?;
    check_finite("colour_excess", colour_excess)?;
    value(k * colour_excess)
}

/// The flux times 10^(0.4 A): the flux before the dust. Any flux unit; flux and A finite.
///
/// # Usage
///
/// A flux in any unit and the extinction in magnitudes; the result has the unit of the flux.
///
/// # How it fits
///
/// The dust chain is [`dust_extinction_ratio`], [`dust_extinction_coefficient`], [`dust_extinction_magnitude`] and [`flux_corrected_for_extinction`]; [`colour_excess_from_line_ratio`] finds the colour excess for them.
///
/// # See also
///
/// [`dust_extinction_magnitude`]: gives the extinction.
///
/// # Errors
///
/// Input that is not finite, or a result that is not finite, is an error.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::dust::flux_corrected_for_extinction;
/// let f = flux_corrected_for_extinction(1.0, 2.5).unwrap();
/// assert!((f - 10.0).abs() < 1e-12);
/// ```
///
/// # References
///
/// - Method: `docs/methods/dust.md#flux_corrected_for_extinction` (kind: derived).
/// - No source text was read for this function.
pub fn flux_corrected_for_extinction(flux: f64, extinction_magnitude: f64) -> Result<f64, Error> {
    check_finite("flux", flux)?;
    check_finite("extinction_magnitude", extinction_magnitude)?;
    value(flux * libm::pow(10.0, (2.0 / 5.0) * extinction_magnitude))
}

/// E(B-V) = 2.5 log10(observed / intrinsic) / (`k_denominator - k_numerator`).
///
/// From observed = intrinsic 10^(-0.4 E (`k_num` - `k_den`)). For the Balmer decrement the numerator
/// is H-alpha and the denominator H-beta. A negative result is returned as it is. The intrinsic
/// ratio has no default.
///
/// # Usage
///
/// The observed and intrinsic ratio of two lines and the k values of the lines, from [`dust_extinction_coefficient`].
///
/// # How it fits
///
/// The dust chain is [`dust_extinction_ratio`], [`dust_extinction_coefficient`], [`dust_extinction_magnitude`] and [`flux_corrected_for_extinction`]; [`colour_excess_from_line_ratio`] finds the colour excess for them.
///
/// # See also
///
/// [`dust_extinction_coefficient`]: gives the k values.
///
/// # Errors
///
/// A ratio not above 0, a k not finite, or equal k values is an error.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::dust::colour_excess_from_line_ratio;
/// let e = colour_excess_from_line_ratio(2.86, 2.86, 2.5, 3.6).unwrap();
/// assert_eq!(e, 0.0);
/// ```
///
/// # References
///
/// - Method: `docs/methods/dust.md#colour_excess_from_line_ratio` (kind: derived).
/// - No source text was read for this function.
pub fn colour_excess_from_line_ratio(
    observed_ratio: f64,
    intrinsic_ratio: f64,
    k_numerator: f64,
    k_denominator: f64,
) -> Result<f64, Error> {
    check_positive("observed_ratio", observed_ratio)?;
    check_positive("intrinsic_ratio", intrinsic_ratio)?;
    check_finite("k_numerator", k_numerator)?;
    check_finite("k_denominator", k_denominator)?;
    let dk = k_denominator - k_numerator;
    if dk == 0.0 {
        return Err(no_value("k_numerator equals k_denominator"));
    }
    value(2.5 * libm::log10(observed_ratio / intrinsic_ratio) / dk)
}

/// The stellar colour excess: `nebular_colour_excess * stellar_to_nebular` (magnitudes).
///
/// # Usage
///
/// The nebular E(B-V) in magnitudes and the factor, for example [`STELLAR_TO_NEBULAR_CALZETTI00`].
///
/// # How it fits
///
/// The dust chain is [`dust_extinction_ratio`], [`dust_extinction_coefficient`], [`dust_extinction_magnitude`] and [`flux_corrected_for_extinction`]; [`colour_excess_from_line_ratio`] finds the colour excess for them.
///
/// # See also
///
/// [`colour_excess_from_line_ratio`]: gives the nebular E(B-V).
///
/// # Errors
///
/// `nebular_colour_excess` not finite, or `stellar_to_nebular` not above 0.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::dust::*;
/// let e = stellar_colour_excess(1.0, STELLAR_TO_NEBULAR_CALZETTI00).unwrap();
/// assert_eq!(e, 0.44);
/// ```
///
/// # References
///
/// - Method: `docs/methods/dust.md#stellar_colour_excess` (kind: definition).
/// - No source text was read for this function.
pub fn stellar_colour_excess(
    nebular_colour_excess: f64,
    stellar_to_nebular: f64,
) -> Result<f64, Error> {
    check_finite("nebular_colour_excess", nebular_colour_excess)?;
    check_positive("stellar_to_nebular", stellar_to_nebular)?;
    value(nebular_colour_excess * stellar_to_nebular)
}

use crate::settings::Settings;
use crate::uncertain::{Limit, Measured, Propagated, Uncertain, UncertainError, propagate};

/// [`dust_extinction_ratio`] with the curve and `R_V` of the settings.
///
/// # Usage
///
/// Pass the settings and the wavelength in micron. With `Settings::DEFAULT` the result has the
/// bits of the plain call with `CCM89_ODONNELL94` and its `R_V`.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`dust_extinction_ratio`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`dust_extinction_ratio`]: the plain function.
///
/// # Errors
///
/// As [`dust_extinction_ratio`]; a curve that a user set as an attribute may be out of range.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{dust::dust_extinction_ratio_with, settings::Settings};
/// assert!(dust_extinction_ratio_with(&Settings::DEFAULT, 0.55).unwrap() > 0.9);
/// ```
///
/// # References
///
/// - Same method and sources as [`dust_extinction_ratio`].
pub fn dust_extinction_ratio_with(settings: &Settings, wavelength_um: f64) -> Result<f64, Error> {
    dust_extinction_ratio(&settings.dust_curve, wavelength_um, settings.r_v())
}

/// [`dust_extinction_coefficient`] with the curve and `R_V` of the settings.
///
/// # Usage
///
/// As [`dust_extinction_ratio_with`]; the result is k(lambda) in magnitude per magnitude.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`dust_extinction_coefficient`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`dust_extinction_coefficient`]: the plain function.
///
/// # Errors
///
/// As [`dust_extinction_coefficient`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{dust::dust_extinction_coefficient_with, settings::Settings};
/// assert!(dust_extinction_coefficient_with(&Settings::DEFAULT, 0.55).unwrap() > 2.5);
/// ```
///
/// # References
///
/// - Same method and sources as [`dust_extinction_coefficient`].
pub fn dust_extinction_coefficient_with(
    settings: &Settings,
    wavelength_um: f64,
) -> Result<f64, Error> {
    dust_extinction_coefficient(&settings.dust_curve, wavelength_um, settings.r_v())
}

/// [`dust_extinction_magnitude`] with the curve and `R_V` of the settings.
///
/// # Usage
///
/// The settings, the wavelength in micron and the colour excess E(B-V) in magnitudes.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`dust_extinction_magnitude`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`dust_extinction_magnitude`]: the plain function; [`dust_extinction_magnitude_with_u`]: with
/// the standard deviation of `R_V`.
///
/// # Errors
///
/// As [`dust_extinction_magnitude`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{dust::dust_extinction_magnitude_with, settings::Settings};
/// assert!(dust_extinction_magnitude_with(&Settings::DEFAULT, 0.55, 0.1).unwrap() > 0.0);
/// ```
///
/// # References
///
/// - Same method and sources as [`dust_extinction_magnitude`].
pub fn dust_extinction_magnitude_with(
    settings: &Settings,
    wavelength_um: f64,
    colour_excess: f64,
) -> Result<f64, Error> {
    dust_extinction_magnitude(
        &settings.dust_curve,
        wavelength_um,
        settings.r_v(),
        colour_excess,
    )
}

/// [`stellar_colour_excess`] with the factor of the settings.
///
/// # Usage
///
/// The settings and the nebular E(B-V) in magnitudes.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`stellar_colour_excess`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`stellar_colour_excess`]: the plain function; [`stellar_colour_excess_with_u`]: with the
/// standard deviation of the factor.
///
/// # Errors
///
/// As [`stellar_colour_excess`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{dust::stellar_colour_excess_with, settings::Settings};
/// assert_eq!(stellar_colour_excess_with(&Settings::DEFAULT, 1.0).unwrap(), 0.44);
/// ```
///
/// # References
///
/// - Same method and sources as [`stellar_colour_excess`].
pub fn stellar_colour_excess_with(
    settings: &Settings,
    nebular_colour_excess: f64,
) -> Result<f64, Error> {
    stellar_colour_excess(nebular_colour_excess, settings.stellar_to_nebular.value())
}

fn quadrature(a: f64, b: f64) -> Result<f64, UncertainError> {
    let s = libm::sqrt(a * a + b * b);
    if s.is_finite() {
        Ok(s)
    } else {
        Err(UncertainError::from(no_value(
            "the standard deviation is not finite",
        )))
    }
}

/// [`dust_extinction_magnitude_with`] with a colour excess that has a standard deviation, and the
/// standard deviation of `R_V` from the settings.
///
/// # Usage
///
/// First-order rule: `A = k E`, `k` is linear in `R_V` for every curve form, so
/// `dk/dR_V = k(R_V + 1) - k(R_V)` exactly up to rounding; the two standard deviations
/// `k s_E` and `E (dk/dR_V) s_RV` add in quadrature. The wavelength has no standard deviation. The
/// value has the bits of [`dust_extinction_magnitude_with`].
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`dust_extinction_magnitude_with`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`dust_extinction_magnitude_with`]: the plain form.
///
/// # Errors
///
/// The error of the plain form, or a standard deviation that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{dust::dust_extinction_magnitude_with_u, settings::Settings, uncertain::Measured};
/// let e = Measured::new(0.1, 0.01).unwrap();
/// let a = dust_extinction_magnitude_with_u(&Settings::DEFAULT, 0.55, e).unwrap();
/// assert!(a.std_dev > 0.0);
/// ```
///
/// # References
///
/// - Same method and sources as [`dust_extinction_magnitude`].
pub fn dust_extinction_magnitude_with_u(
    settings: &Settings,
    wavelength_um: f64,
    colour_excess: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let r_v = settings.r_v();
    let k = dust_extinction_coefficient(&settings.dust_curve, wavelength_um, r_v)?;
    let k_up = dust_extinction_coefficient(&settings.dust_curve, wavelength_um, r_v + 1.0)?;
    let x = dust_extinction_magnitude_with(settings, wavelength_um, colour_excess.value())?;
    let sd = quadrature(
        k * colour_excess.std_dev(),
        colour_excess.value() * (k_up - k) * settings.r_v_std_dev(),
    )?;
    Ok(Uncertain {
        value: x,
        std_dev: sd,
        warning: None,
    })
}

/// [`stellar_colour_excess_with`] with a nebular colour excess that has a standard deviation, and
/// the standard deviation of the factor from the settings.
///
/// # Usage
///
/// First-order rule for `product = n f`: the standard deviation is
/// `sqrt((f s_n)^2 + (n s_f)^2)`. The value has the bits of [`stellar_colour_excess_with`].
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`stellar_colour_excess_with`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`stellar_colour_excess_with`]: the plain form.
///
/// # Errors
///
/// The error of the plain form, or a standard deviation that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{dust::stellar_colour_excess_with_u, settings::Settings, uncertain::Measured};
/// let n = Measured::exact(1.0);
/// let e = stellar_colour_excess_with_u(&Settings::DEFAULT, n).unwrap();
/// assert_eq!(e.std_dev, 0.03);
/// ```
///
/// # References
///
/// - Same method and sources as [`stellar_colour_excess`].
pub fn stellar_colour_excess_with_u(
    settings: &Settings,
    nebular_colour_excess: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let f = settings.stellar_to_nebular;
    let x = stellar_colour_excess_with(settings, nebular_colour_excess.value())?;
    let sd = quadrature(
        f.value() * nebular_colour_excess.std_dev(),
        nebular_colour_excess.value() * f.std_dev(),
    )?;
    Ok(Uncertain {
        value: x,
        std_dev: sd,
        warning: None,
    })
}

/// The colour-excess input of the two `_with_propagate` forms: no limit on the value.
const EXCESS_LIMIT: [Limit; 1] = [Limit {
    name: "colour_excess",
    lo: f64::NEG_INFINITY,
    hi: f64::INFINITY,
}];

/// [`dust_extinction_magnitude_with`] with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of one value and one standard deviation (the colour excess) and an optional correlation
/// matrix (1 by 1). The gradient holds `k`, the coefficient of the curve at `R_V`. The standard
/// deviation of `R_V` from the settings adds in quadrature, as in
/// [`dust_extinction_magnitude_with_u`]. The value has the bits of the plain form.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`dust_extinction_magnitude_with`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`dust_extinction_magnitude_with`]: the plain form.
///
/// # Errors
///
/// The error of the plain form, a standard deviation that is negative, infinite or NaN, or a
/// result that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{dust::dust_extinction_magnitude_with_propagate, settings::Settings};
/// let p = dust_extinction_magnitude_with_propagate(&Settings::DEFAULT, 0.55, [0.1], [0.01], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # References
///
/// - Same method and sources as [`dust_extinction_magnitude`].
pub fn dust_extinction_magnitude_with_propagate(
    settings: &Settings,
    wavelength_um: f64,
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let r_v = settings.r_v();
    let k = dust_extinction_coefficient(&settings.dust_curve, wavelength_um, r_v)?;
    let k_up = dust_extinction_coefficient(&settings.dust_curve, wavelength_um, r_v + 1.0)?;
    let x = dust_extinction_magnitude_with(settings, wavelength_um, value[0])?;
    let mut p = propagate(&EXCESS_LIMIT, x, [k], value, std_dev, correlation)?;
    p.output.std_dev = quadrature(
        p.output.std_dev,
        value[0] * (k_up - k) * settings.r_v_std_dev(),
    )?;
    Ok(p)
}

/// [`stellar_colour_excess_with`] with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of one value and one standard deviation (the nebular colour excess) and an optional
/// correlation matrix (1 by 1). The gradient holds the factor `f`. The standard deviation of the
/// factor from the settings adds in quadrature, as in [`stellar_colour_excess_with_u`]. The value
/// has the bits of the plain form.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`stellar_colour_excess_with`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`stellar_colour_excess_with`]: the plain form.
///
/// # Errors
///
/// The error of the plain form, a standard deviation that is negative, infinite or NaN, or a
/// result that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{dust::stellar_colour_excess_with_propagate, settings::Settings};
/// let p = stellar_colour_excess_with_propagate(&Settings::DEFAULT, [1.0], [0.0], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.03);
/// ```
///
/// # References
///
/// - Same method and sources as [`stellar_colour_excess`].
pub fn stellar_colour_excess_with_propagate(
    settings: &Settings,
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let f = settings.stellar_to_nebular;
    let x = stellar_colour_excess_with(settings, value[0])?;
    let mut p = propagate(&EXCESS_LIMIT, x, [f.value()], value, std_dev, correlation)?;
    p.output.std_dev = quadrature(p.output.std_dev, value[0] * f.std_dev())?;
    Ok(p)
}
