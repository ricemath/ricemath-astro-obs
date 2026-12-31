//! Conventions of spectra: air and vacuum wavelengths, velocity conventions, line widths, the
//! K-correction of a power law and the luminosity `nu L_nu`.
//!
//! A wavelength is in angstrom, as in the module `fluxdensity`. A velocity is in km/s and a
//! positive velocity is a receding source. The functions work in `f64`. The AB and ST
//! magnitudes, the `f_nu` / `f_lambda` conversion, the distance modulus and the refraction
//! functions are in other modules.
//!
//! Citations (`AGENTS.md` section 5):
//!
//! - Shetrone et al. 2015 (APOGEE H-band line list), arXiv:1502.04080, Appendix A, Eq. A1 and
//!   Table 10: the Ciddor, Peck and Reeder and Edlen 1953 sets (`read: direct`).
//! - Greisen, Calabretta, Valdes and Allen 2006 (FITS spectral coordinates),
//!   arXiv:astro-ph/0507293, Eq. 65 (the IUGG 1999 set) and Tables 3 and 4 (the definitions
//!   of the three velocities) (`read: direct`).
//! - The astronomical unit, 149597870700 m exactly (IAU 2012 Resolution B2): the planner
//!   record of Mamajek et al. 2015, arXiv:1510.07674; that document was not fetched, so the
//!   value is `read: via` the planner record.
//! - The line widths, the K-correction of a power law and `nu L_nu` follow from their
//!   definitions: `read: none`, `locator: missing`.
//!
//! # Examples
//!
//! ```
//! use ricemath_astro_obs::spectrum::*;
//! // A vacuum wavelength to the air wavelength of the same set, and back.
//! let air = air_wavelength_from_vacuum(&AIR_CIDDOR_1996, 5000.0).unwrap();
//! let vac = vacuum_wavelength_from_air(&AIR_CIDDOR_1996, air).unwrap();
//! assert!((vac - 5000.0).abs() < 1e-9);
//! // The optical velocity of a redshift of 0.1.
//! let v = velocity_from_redshift(VelocityConvention::Optical, 0.1).unwrap();
//! assert!((v - 29979.2458).abs() < 1e-3);
//! ```

use crate::Error;
use crate::error::{check_finite, check_positive, invalid, no_value, value};

/// The speed of light in km/s (exact: 299792458 m/s divided by 1000).
pub const SPEED_OF_LIGHT_KM_S: f64 = 299_792_458.0 / 1000.0;

/// The speed of light in m/s.
const C_M_S: f64 = 299_792_458.0;
/// One astronomical unit in m (exact, IAU 2012 Resolution B2).
const AU_M: f64 = 149_597_870_700.0;
/// Smallest wavelength (angstrom) that the air functions take.
const MIN_WAVELENGTH: f64 = 2000.0;
/// Largest number of iteration steps.
const MAX_STEPS: u32 = 20;

/// The form of the refractivity n - 1 of a set, with its coefficients.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AirFormula {
    /// n - 1 = a + b1/(c1 - s) + b2/(c2 - s), s = 1/L^2, L = the VACUUM wavelength in
    /// micrometres.
    VacuumTwoTerm {
        /// The constant term.
        a: f64,
        /// First numerator.
        b1: f64,
        /// First denominator constant (micrometre^-2).
        c1: f64,
        /// Second numerator.
        b2: f64,
        /// Second denominator constant (micrometre^-2).
        c2: f64,
    },
    /// n - 1 = a0 + a2/L^2 + a4/L^4, L = the AIR wavelength in micrometres. The factor 1e-6
    /// of the record is part of the stored coefficients.
    AirInversePowers {
        /// The constant term.
        a0: f64,
        /// The coefficient of 1/L^2.
        a2: f64,
        /// The coefficient of 1/L^4.
        a4: f64,
    },
}

/// A named set of coefficients for the refractive index of air.
///
/// The sets do not all describe the same air: convert a spectrum back with the set that
/// converted it. A result outside `valid_min` to `valid_max` is an extrapolation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirIndexSet {
    /// A short key of the set.
    pub key: &'static str,
    /// The document of the set.
    pub citation: &'static str,
    /// Lower limit of validity in angstrom (negative infinity when the document gives none).
    pub valid_min: f64,
    /// Upper limit of validity in angstrom (infinity when the document gives none).
    pub valid_max: f64,
    /// The formula and its coefficients.
    pub formula: AirFormula,
}

/// Ciddor 1996 as given by Shetrone et al. 2015, Table 10, for standard air; the document
/// gives 0.23 to 1.7 micrometre as the valid range. The state of the air is that of the
/// document's standard air; the sets do not all describe the same air.
// cited-begin: Shetrone et al. 2015, Table 10 (Ciddor 1996), as the doc of the item gives
pub const AIR_CIDDOR_1996: AirIndexSet = AirIndexSet {
    key: "ciddor1996",
    citation: "Shetrone et al. 2015, arXiv:1502.04080, Appendix A, Eq. A1, Table 10 (Ciddor 1996)",
    valid_min: 2300.0,
    valid_max: 17000.0,
    formula: AirFormula::VacuumTwoTerm {
        a: 0.0,
        b1: 5.792_105e-2,
        c1: 238.0185,
        b2: 1.67917e-3,
        c2: 57.362,
    },
};
// cited-end

/// Peck and Reeder 1972 as given by Shetrone et al. 2015, Table 10. The data reach 1.7
/// micrometre; the lower limit 0.23 micrometre is that of the Ciddor set in the same document.
// cited-begin: Shetrone et al. 2015, Table 10 (Peck & Reeder 1972), as the doc of the item gives
pub const AIR_PECK_REEDER: AirIndexSet = AirIndexSet {
    key: "peck_reeder1972",
    citation: "Shetrone et al. 2015, arXiv:1502.04080, Appendix A, Eq. A1, Table 10 (Peck & Reeder 1972)",
    valid_min: 2300.0,
    valid_max: 17000.0,
    formula: AirFormula::VacuumTwoTerm {
        a: 0.0,
        b1: 5.791_817e-2,
        c1: 238.0185,
        b2: 1.67909e-3,
        c2: 57.362,
    },
};
// cited-end

/// The IAU 1991 standard (Edlen 1953) vacuum to standard air, Shetrone et al. 2015, Table 10,
/// first row. The document gives no limit of validity.
// cited-begin: Shetrone et al. 2015, Table 10 (Edlen 1953), as the doc of the item gives
pub const AIR_EDLEN_1953: AirIndexSet = AirIndexSet {
    key: "edlen1953",
    citation: "Shetrone et al. 2015, arXiv:1502.04080, Appendix A, Eq. A1, Table 10 (Edlen 1953)",
    valid_min: f64::NEG_INFINITY,
    valid_max: f64::INFINITY,
    formula: AirFormula::VacuumTwoTerm {
        a: 6.4328e-5,
        b1: 2.94981e-2,
        c1: 146.0,
        b2: 2.5540e-4,
        c2: 41.0,
    },
};
// cited-end

/// The refractive index of dry air of IUGG 1999 as used by the FITS spectral coordinates
/// (Greisen et al. 2006, Eq. 65), a function of the air wavelength. The air wavelengths are
/// used above 200 nm; the accuracy is 0.25 parts per million. The function limit of this
/// library is 2000 angstrom; there is no upper limit.
// cited-begin: Greisen et al. 2006, Eq. 65 (IUGG 1999), as the doc of the item gives
pub const AIR_IUGG_1999: AirIndexSet = AirIndexSet {
    key: "iugg1999",
    citation: "Greisen et al. 2006, arXiv:astro-ph/0507293, Eq. 65 (IUGG 1999)",
    valid_min: 2000.0,
    valid_max: f64::INFINITY,
    formula: AirFormula::AirInversePowers {
        a0: 287.6155e-6,
        a2: 1.62887e-6,
        a4: 0.01360e-6,
    },
};
// cited-end

/// The velocity convention of a redshift. A positive velocity is a receding source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VelocityConvention {
    /// Radio velocity: `C (nu0 - nu)/nu0` in frequency.
    Radio,
    /// Optical velocity: `C (lambda - lambda0)/lambda0`.
    Optical,
    /// Relativistic velocity of the Doppler formula.
    Relativistic,
}

/// n - 1 of a set at a wavelength in micrometre (`vac` for the vacuum form, the air
/// wavelength for the inverse-power form).
fn refractivity_at(formula: &AirFormula, l_um: f64) -> f64 {
    let s = 1.0 / (l_um * l_um);
    match *formula {
        AirFormula::VacuumTwoTerm { a, b1, c1, b2, c2 } => a + b1 / (c1 - s) + b2 / (c2 - s),
        AirFormula::AirInversePowers { a0, a2, a4 } => a0 + a2 * s + a4 * s * s,
    }
}

/// Checks a wavelength argument for the air functions.
fn check_air_wavelength(name: &'static str, w: f64) -> Result<(), Error> {
    check_finite(name, w)?;
    if w >= MIN_WAVELENGTH {
        Ok(())
    } else {
        Err(invalid(name, "must be at least 2000 angstrom"))
    }
}

/// n - 1 at a wavelength, checked to be finite and at least 0.
fn checked_refractivity(set: &AirIndexSet, l_angstrom: f64) -> Result<f64, Error> {
    let r = refractivity_at(&set.formula, l_angstrom / 1e4);
    if r.is_finite() && r >= 0.0 {
        Ok(r)
    } else {
        Err(no_value(
            "the refractivity of the set is not finite or is below 0",
        ))
    }
}

/// Fixed point: `x = f(x)` from `start`, until the relative change is at most 4 epsilon.
fn iterate(start: f64, f: impl Fn(f64) -> Result<f64, Error>) -> Result<f64, Error> {
    let mut x = start;
    for _ in 0..MAX_STEPS {
        let next = f(x)?;
        let done = (next - x).abs() <= 4.0 * f64::EPSILON * next.abs();
        x = next;
        if done {
            return value(x);
        }
    }
    Err(no_value("the iteration did not converge in 20 steps"))
}

/// The refractivity n - 1 of air at a vacuum wavelength.
///
/// # Usage
///
/// `vacuum_wavelength` is in angstrom, finite and at least 2000. The result is n - 1, not n,
/// so that `f32` keeps the digits; 1 plus the result is the `index` argument of
/// `refraction_from_true` and `differential_refraction`. For [`AirFormula::AirInversePowers`]
/// the air wavelength is found first with [`air_wavelength_from_vacuum`]. A result outside
/// `valid_min` to `valid_max` of the set is an extrapolation.
///
/// # How it fits
///
/// Related functions of this module:
/// [`air_wavelength_from_vacuum`], [`vacuum_wavelength_from_air`].
///
/// # See also
///
/// [`air_wavelength_from_vacuum`], [`vacuum_wavelength_from_air`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a wavelength that is not finite or below 2000 angstrom;
/// [`Error::NoValue`] when n - 1 is not finite or is below 0, or the iteration fails.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::spectrum::*;
/// let r = air_refractivity(&AIR_CIDDOR_1996, 5000.0).unwrap();
/// assert!(r > 2.78e-4 && r < 2.80e-4);
/// ```
/// # References
/// - Method: `docs/methods/spectrum.md#air_refractivity` (kind: published).
/// - No source text was read for this function.
pub fn air_refractivity(set: &AirIndexSet, vacuum_wavelength: f64) -> Result<f64, Error> {
    check_air_wavelength("vacuum_wavelength", vacuum_wavelength)?;
    match set.formula {
        AirFormula::VacuumTwoTerm { .. } => checked_refractivity(set, vacuum_wavelength),
        AirFormula::AirInversePowers { .. } => {
            let air = air_wavelength_from_vacuum(set, vacuum_wavelength)?;
            checked_refractivity(set, air)
        }
    }
}

/// The air wavelength of a vacuum wavelength: vacuum wavelength / n.
///
/// # Usage
///
/// Angstrom in and out; the wavelength is finite and at least 2000. Direct for
/// [`AirFormula::VacuumTwoTerm`]. For [`AirFormula::AirInversePowers`] the equation
/// air = vacuum / n(air) is solved by iteration from the vacuum wavelength, until the
/// relative change is at most 4 times the `f64` epsilon (more than 20 steps gives
/// `NoValue`). The record puts the vacuum wavelength into n; that is an approximation, and
/// this function does not. Convert a spectrum back with the set that converted it.
///
/// # How it fits
///
/// Related functions of this module:
/// [`vacuum_wavelength_from_air`], [`air_refractivity`].
///
/// # See also
///
/// [`vacuum_wavelength_from_air`], [`air_refractivity`].
///
/// # Errors
///
/// As [`air_refractivity`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::spectrum::*;
/// let air = air_wavelength_from_vacuum(&AIR_IUGG_1999, 5000.0).unwrap();
/// assert!(air < 5000.0 && air > 4998.0);
/// ```
/// # References
/// - Method: `docs/methods/spectrum.md#air_wavelength_from_vacuum` (kind: published).
/// - No source text was read for this function.
pub fn air_wavelength_from_vacuum(set: &AirIndexSet, vacuum_wavelength: f64) -> Result<f64, Error> {
    check_air_wavelength("vacuum_wavelength", vacuum_wavelength)?;
    match set.formula {
        AirFormula::VacuumTwoTerm { .. } => {
            let r = checked_refractivity(set, vacuum_wavelength)?;
            value(vacuum_wavelength / (1.0 + r))
        }
        AirFormula::AirInversePowers { .. } => iterate(vacuum_wavelength, |air| {
            Ok(vacuum_wavelength / (1.0 + checked_refractivity(set, air)?))
        }),
    }
}

/// The vacuum wavelength of an air wavelength: air wavelength * n.
///
/// # Usage
///
/// Angstrom in and out; the wavelength is finite and at least 2000. Direct for
/// [`AirFormula::AirInversePowers`]. For [`AirFormula::VacuumTwoTerm`] the equation
/// vacuum = air * n(vacuum) is solved by iteration from the air wavelength (same stop rule
/// as [`air_wavelength_from_vacuum`]). Use the set that made the air wavelength.
///
/// # How it fits
///
/// Related functions of this module:
/// [`air_wavelength_from_vacuum`], [`air_refractivity`].
///
/// # See also
///
/// [`air_wavelength_from_vacuum`], [`air_refractivity`].
///
/// # Errors
///
/// As [`air_refractivity`], with the argument named `air_wavelength`.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::spectrum::*;
/// let vac = vacuum_wavelength_from_air(&AIR_EDLEN_1953, 6562.8).unwrap();
/// assert!(vac > 6562.8 && vac < 6565.0);
/// ```
/// # References
/// - Method: `docs/methods/spectrum.md#vacuum_wavelength_from_air` (kind: published).
/// - No source text was read for this function.
pub fn vacuum_wavelength_from_air(set: &AirIndexSet, air_wavelength: f64) -> Result<f64, Error> {
    check_air_wavelength("air_wavelength", air_wavelength)?;
    match set.formula {
        AirFormula::AirInversePowers { .. } => {
            let r = checked_refractivity(set, air_wavelength)?;
            value(air_wavelength * (1.0 + r))
        }
        AirFormula::VacuumTwoTerm { .. } => iterate(air_wavelength, |vac| {
            Ok(air_wavelength * (1.0 + checked_refractivity(set, vac)?))
        }),
    }
}

/// The velocity of a redshift in km/s.
///
/// # Usage
///
/// z is above -1; 1 + z = observed wavelength / rest wavelength = rest frequency / observed
/// frequency. Radio: C z/(1 + z). Optical: C z. Relativistic: C z (2 + z)/((1 + z)^2 + 1).
/// These are the definitions of Greisen et al. 2006, Tables 3 and 4 (`read: direct`). A
/// positive velocity is a receding source.
///
/// # How it fits
///
/// Related functions of this module:
/// [`redshift_from_velocity`]; [`velocity_from_wavelength`].
///
/// # See also
///
/// [`redshift_from_velocity`]; [`velocity_from_wavelength`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for `redshift` not finite or not above -1; [`Error::NoValue`] for
/// a result above the largest `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::spectrum::*;
/// let v = velocity_from_redshift(VelocityConvention::Radio, 1.0).unwrap();
/// assert!((v - SPEED_OF_LIGHT_KM_S / 2.0).abs() < 1e-9);
/// ```
/// # References
/// - Method: `docs/methods/spectrum.md#velocity_from_redshift` (kind: derived).
/// - No source text was read for this function.
pub fn velocity_from_redshift(convention: VelocityConvention, redshift: f64) -> Result<f64, Error> {
    check_finite("redshift", redshift)?;
    if redshift <= -1.0 {
        return Err(invalid("redshift", "must be above -1"));
    }
    let z = redshift;
    let beta = match convention {
        VelocityConvention::Radio => z / (1.0 + z),
        VelocityConvention::Optical => z,
        VelocityConvention::Relativistic => {
            let u = 1.0 + z;
            if u > 2.0 {
                let w = 1.0 / (u * u);
                (1.0 - w) / (1.0 + w)
            } else {
                z * (2.0 + z) / (u * u + 1.0)
            }
        }
    };
    value(SPEED_OF_LIGHT_KM_S * beta)
}

/// The redshift of a velocity in km/s: the inverse of [`velocity_from_redshift`].
///
/// # Usage
///
/// With b = velocity/C: Radio b/(1 - b), b below 1; Optical b, b above -1; Relativistic
/// `exp_m1((ln_1p(b) - ln_1p(-b))/2)`, b above -1 and below 1. To change one convention to
/// another, call this function with the first and then [`velocity_from_redshift`] with the
/// second.
///
/// # How it fits
///
/// Related functions of this module:
/// [`velocity_from_redshift`].
///
/// # See also
///
/// [`velocity_from_redshift`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a velocity not finite or outside the range of the convention;
/// [`Error::NoValue`] for a result above the largest `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::spectrum::*;
/// let v = 30000.0;
/// let z = redshift_from_velocity(VelocityConvention::Relativistic, v).unwrap();
/// let back = velocity_from_redshift(VelocityConvention::Relativistic, z).unwrap();
/// assert!((back - v).abs() < 1e-8);
/// ```
/// # References
/// - Method: `docs/methods/spectrum.md#redshift_from_velocity` (kind: derived).
/// - No source text was read for this function.
pub fn redshift_from_velocity(
    convention: VelocityConvention,
    velocity_km_s: f64,
) -> Result<f64, Error> {
    check_finite("velocity_km_s", velocity_km_s)?;
    let b = velocity_km_s / SPEED_OF_LIGHT_KM_S;
    let z = match convention {
        VelocityConvention::Radio => {
            if b >= 1.0 {
                return Err(invalid("velocity_km_s", "must be below the speed of light"));
            }
            b / (1.0 - b)
        }
        VelocityConvention::Optical => {
            if b <= -1.0 {
                return Err(invalid(
                    "velocity_km_s",
                    "must be above minus the speed of light",
                ));
            }
            b
        }
        VelocityConvention::Relativistic => {
            if b.abs() >= 1.0 {
                return Err(invalid(
                    "velocity_km_s",
                    "must be smaller than the speed of light in size",
                ));
            }
            libm::expm1((libm::log1p(b) - libm::log1p(-b)) / 2.0)
        }
    };
    value(z)
}

/// The velocity in km/s of an observed wavelength against a rest wavelength.
///
/// # Usage
///
/// w = wavelength, r = rest wavelength, both above 0, in the same unit and in vacuum (use
/// [`vacuum_wavelength_from_air`] first for an air wavelength). Radio C (w - r)/w; Optical
/// C (w - r)/r; Relativistic C (w - r)(w + r)/(w^2 + r^2), scaled so that no square
/// overflows. The result equals [`velocity_from_redshift`] at z = w/r - 1.
///
/// # How it fits
///
/// Related functions of this module:
/// [`velocity_from_redshift`].
///
/// # See also
///
/// [`velocity_from_redshift`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a wavelength or rest wavelength not finite or not above 0;
/// [`Error::NoValue`] for a result above the largest `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::spectrum::*;
/// let v = velocity_from_wavelength(VelocityConvention::Optical, 6600.0, 6562.8).unwrap();
/// assert!((v - 1699.2).abs() < 1.0);
/// ```
/// # References
/// - Method: `docs/methods/spectrum.md#velocity_from_wavelength` (kind: derived).
/// - No source text was read for this function.
pub fn velocity_from_wavelength(
    convention: VelocityConvention,
    wavelength: f64,
    rest_wavelength: f64,
) -> Result<f64, Error> {
    check_positive("wavelength", wavelength)?;
    check_positive("rest_wavelength", rest_wavelength)?;
    let (w, r) = (wavelength, rest_wavelength);
    let d = w - r;
    let beta = match convention {
        VelocityConvention::Radio => d / w,
        VelocityConvention::Optical => d / r,
        VelocityConvention::Relativistic => {
            let m = if w > r { w } else { r };
            let (a, b) = (w / m, r / m);
            (d / m) * (a + b) / (a * a + b * b)
        }
    };
    value(SPEED_OF_LIGHT_KM_S * beta)
}

/// The width of a line in km/s: C * width / wavelength.
///
/// # Usage
///
/// `width` and `wavelength` are both observed or both at rest, in the same unit. A first-order
/// rule for a width much smaller than the wavelength; a FWHM gives a FWHM and a sigma gives a
/// sigma. Derived from the definition of the optical velocity, `read: none`.
///
/// # How it fits
///
/// Related functions of this module:
/// [`line_width_intrinsic`].
///
/// # See also
///
/// [`line_width_intrinsic`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a width not finite or below 0, or a wavelength not finite or not
/// above 0; [`Error::NoValue`] for a result above the largest `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::spectrum::*;
/// let v = line_width_km_s(1.0, 5000.0).unwrap();
/// assert!((v - 59.9584916).abs() < 1e-6);
/// ```
/// # References
/// - Method: `docs/methods/spectrum.md#line_width_km_s` (kind: definition).
/// - No source text was read for this function.
pub fn line_width_km_s(width: f64, wavelength: f64) -> Result<f64, Error> {
    check_finite("width", width)?;
    if width < 0.0 {
        return Err(invalid("width", "must be 0 or above"));
    }
    check_positive("wavelength", wavelength)?;
    value(SPEED_OF_LIGHT_KM_S * width / wavelength)
}

/// The intrinsic width of a line: the instrument width removed in quadrature.
///
/// # Usage
///
/// sqrt((observed - instrumental) * (observed + instrumental)); exact for Gaussian profiles.
/// Same unit and same kind of width (FWHM or sigma) for both. Equal widths give 0.
/// Derived from the quadrature rule, `read: none`.
///
/// # How it fits
///
/// Related functions of this module:
/// [`line_width_km_s`].
///
/// # See also
///
/// [`line_width_km_s`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for an observed width not above 0 or an instrumental width below 0
/// (or not finite); [`Error::NoValue`] when the instrumental width is above the observed one.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::spectrum::*;
/// assert_eq!(line_width_intrinsic(5.0, 3.0).unwrap(), 4.0);
/// ```
/// # References
/// - Method: `docs/methods/spectrum.md#line_width_intrinsic` (kind: derived).
/// - No source text was read for this function.
pub fn line_width_intrinsic(observed_width: f64, instrumental_width: f64) -> Result<f64, Error> {
    check_positive("observed_width", observed_width)?;
    check_finite("instrumental_width", instrumental_width)?;
    if instrumental_width < 0.0 {
        return Err(invalid("instrumental_width", "must be 0 or above"));
    }
    if instrumental_width > observed_width {
        return Err(no_value(
            "the instrumental width is above the observed width",
        ));
    }
    value(libm::sqrt(
        (observed_width - instrumental_width) * (observed_width + instrumental_width),
    ))
}

/// The K-correction in magnitude of a power-law spectrum: -2.5 (1 + alpha) log10(1 + z).
///
/// # Usage
///
/// For `L_nu` proportional to `nu^alpha`, the same band at rest and observed, in the sense
/// m = M + DM + K. It follows from `K = -2.5 log10((1 + z) L_nu((1 + z) nu) / L_nu(nu))`.
/// alpha = 0 gives the band-pass term alone. Some papers write `nu^(-alpha)`. For `f_lambda`
/// proportional to lambda^beta, alpha = -2 - beta. Derived, `read: none`.
///
/// # How it fits
///
/// Related functions of this module:
/// [`log10_nu_l_nu`]; `distance_modulus`.
///
/// # See also
///
/// [`log10_nu_l_nu`]; `distance_modulus`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for z not finite or not above -1, or a spectral index not finite;
/// [`Error::NoValue`] for a result not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::spectrum::*;
/// assert_eq!(k_correction_power_law(0.0, 0.5).unwrap(), 0.0);
/// let k = k_correction_power_law(1.0, 0.0).unwrap();
/// assert!((k + 0.75257498915995).abs() < 1e-12);
/// ```
/// # References
/// - Method: `docs/methods/spectrum.md#k_correction_power_law` (kind: derived).
/// - No source text was read for this function.
pub fn k_correction_power_law(redshift: f64, spectral_index: f64) -> Result<f64, Error> {
    check_finite("redshift", redshift)?;
    if redshift <= -1.0 {
        return Err(invalid("redshift", "must be above -1"));
    }
    check_finite("spectral_index", spectral_index)?;
    value(-2.5 * (1.0 + spectral_index) * libm::log1p(redshift) * core::f64::consts::LOG10_E)
}

/// log10 of `nu L_nu` in erg/s at the rest frequency, from the observed `f_nu`.
///
/// # Usage
///
/// `flux_density_jy` in jansky (1 Jy = 1e-23 erg s^-1 cm^-2 Hz^-1), `wavelength` the observed
/// wavelength in angstrom, `luminosity_distance_pc` in parsec (1 pc = 648000/pi au, 1 au =
/// 149597870700 m). With `nu_e = (1 + z) nu_o`, `L_nu(nu_e) = 4 pi D^2 f_nu(nu_o)/(1 + z)`, so
/// `nu_e L_nu(nu_e) = 4 pi D^2 nu_o f_nu(nu_o)`: z cancels and is no argument. The rest
/// wavelength is wavelength / (1 + z). The logarithms are added, because the luminosity of a
/// galaxy is above the largest `f32`. Each argument is above 0.
///
/// # How it fits
///
/// Related functions of this module:
/// [`k_correction_power_law`]; `flux_nu_from_lambda`.
///
/// # See also
///
/// [`k_correction_power_law`]; `flux_nu_from_lambda`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an argument not finite or not above 0; [`Error::NoValue`] for a
/// result not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::spectrum::*;
/// let a = log10_nu_l_nu(1.0, 5000.0, 1.0e6).unwrap();
/// let b = log10_nu_l_nu(10.0, 5000.0, 1.0e6).unwrap();
/// assert!((b - a - 1.0).abs() < 1e-12);
/// ```
/// # References
/// - Method: `docs/methods/spectrum.md#log10_nu_l_nu` (kind: derived).
/// - No source text was read for this function.
pub fn log10_nu_l_nu(
    flux_density_jy: f64,
    wavelength: f64,
    luminosity_distance_pc: f64,
) -> Result<f64, Error> {
    check_positive("flux_density_jy", flux_density_jy)?;
    check_positive("wavelength", wavelength)?;
    check_positive("luminosity_distance_pc", luminosity_distance_pc)?;
    // 1 pc in cm = 648000 / pi * au in m * 100.
    let pc_cm = 648_000.0 / core::f64::consts::PI * AU_M * 100.0;
    // nu in Hz from the wavelength in angstrom (1 angstrom = 1e-10 m).
    let nu_log = libm::log10(C_M_S) + 10.0 - libm::log10(wavelength);
    value(
        libm::log10(4.0 * core::f64::consts::PI)
            + 2.0 * (libm::log10(luminosity_distance_pc) + libm::log10(pc_cm))
            + nu_log
            + libm::log10(flux_density_jy)
            - 23.0,
    )
}

use crate::settings::Settings;

/// [`air_refractivity`] with the air index set of the settings.
///
/// # Usage
///
/// The settings and the vacuum wavelength in angstrom. With `Settings::DEFAULT` the result has the
/// bits of the plain call with `AIR_CIDDOR_1996`.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`air_refractivity`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`air_refractivity`]: the plain function.
///
/// # Errors
///
/// As [`air_refractivity`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{settings::Settings, spectrum::air_refractivity_with};
/// assert!(air_refractivity_with(&Settings::DEFAULT, 5000.0).unwrap() > 0.0);
/// ```
/// # References
/// - Same method and sources as [`air_refractivity`].
pub fn air_refractivity_with(settings: &Settings, vacuum_wavelength: f64) -> Result<f64, Error> {
    air_refractivity(&settings.air_index, vacuum_wavelength)
}

/// [`air_wavelength_from_vacuum`] with the air index set of the settings.
///
/// # Usage
///
/// The settings and the vacuum wavelength in angstrom.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`air_wavelength_from_vacuum`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`air_wavelength_from_vacuum`]: the plain function.
///
/// # Errors
///
/// As [`air_wavelength_from_vacuum`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{settings::Settings, spectrum::air_wavelength_from_vacuum_with};
/// assert!(air_wavelength_from_vacuum_with(&Settings::DEFAULT, 5000.0).unwrap() < 5000.0);
/// ```
/// # References
/// - Same method and sources as [`air_wavelength_from_vacuum`].
pub fn air_wavelength_from_vacuum_with(
    settings: &Settings,
    vacuum_wavelength: f64,
) -> Result<f64, Error> {
    air_wavelength_from_vacuum(&settings.air_index, vacuum_wavelength)
}

/// [`vacuum_wavelength_from_air`] with the air index set of the settings.
///
/// # Usage
///
/// The settings and the air wavelength in angstrom.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`vacuum_wavelength_from_air`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`vacuum_wavelength_from_air`]: the plain function.
///
/// # Errors
///
/// As [`vacuum_wavelength_from_air`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{settings::Settings, spectrum::vacuum_wavelength_from_air_with};
/// assert!(vacuum_wavelength_from_air_with(&Settings::DEFAULT, 5000.0).unwrap() > 5000.0);
/// ```
/// # References
/// - Same method and sources as [`vacuum_wavelength_from_air`].
pub fn vacuum_wavelength_from_air_with(
    settings: &Settings,
    air_wavelength: f64,
) -> Result<f64, Error> {
    vacuum_wavelength_from_air(&settings.air_index, air_wavelength)
}

/// [`velocity_from_redshift`] with the velocity convention of the settings.
///
/// # Usage
///
/// The settings and the redshift; the result is in km/s.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`velocity_from_redshift`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`velocity_from_redshift`]: the plain function.
///
/// # Errors
///
/// As [`velocity_from_redshift`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{settings::Settings, spectrum::velocity_from_redshift_with};
/// assert!(velocity_from_redshift_with(&Settings::DEFAULT, 0.1).unwrap() > 29_000.0);
/// ```
/// # References
/// - Same method and sources as [`velocity_from_redshift`].
pub fn velocity_from_redshift_with(settings: &Settings, redshift: f64) -> Result<f64, Error> {
    velocity_from_redshift(settings.velocity_convention, redshift)
}

/// [`redshift_from_velocity`] with the velocity convention of the settings.
///
/// # Usage
///
/// The settings and the velocity in km/s.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`redshift_from_velocity`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`redshift_from_velocity`]: the plain function.
///
/// # Errors
///
/// As [`redshift_from_velocity`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{settings::Settings, spectrum::redshift_from_velocity_with};
/// assert_eq!(redshift_from_velocity_with(&Settings::DEFAULT, 0.0).unwrap(), 0.0);
/// ```
/// # References
/// - Same method and sources as [`redshift_from_velocity`].
pub fn redshift_from_velocity_with(settings: &Settings, velocity_km_s: f64) -> Result<f64, Error> {
    redshift_from_velocity(settings.velocity_convention, velocity_km_s)
}

/// [`velocity_from_wavelength`] with the velocity convention of the settings.
///
/// # Usage
///
/// The settings, the wavelength and the rest wavelength (the same unit); the result is in km/s.
///
/// # How it fits
///
/// The record `Settings` holds the numbers that the function [`velocity_from_wavelength`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.
///
/// # See also
///
/// [`velocity_from_wavelength`]: the plain function.
///
/// # Errors
///
/// As [`velocity_from_wavelength`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{settings::Settings, spectrum::velocity_from_wavelength_with};
/// assert_eq!(velocity_from_wavelength_with(&Settings::DEFAULT, 5000.0, 5000.0).unwrap(), 0.0);
/// ```
/// # References
/// - Same method and sources as [`velocity_from_wavelength`].
pub fn velocity_from_wavelength_with(
    settings: &Settings,
    wavelength: f64,
    rest_wavelength: f64,
) -> Result<f64, Error> {
    velocity_from_wavelength(settings.velocity_convention, wavelength, rest_wavelength)
}

#[rustfmt::skip]
#[path = "generated/spectrum.rs"]
mod forms;
pub use forms::*;
