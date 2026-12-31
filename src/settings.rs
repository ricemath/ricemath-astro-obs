//! The settings of the library: one record with cited defaults.
//!
//! A researcher can have another opinion about a number or a choice. The record [`Settings`] holds
//! them in one place; a user changes a value as an attribute, with `.yml` text
//! ([`Settings::apply_yaml`]) or with `.env` text and environment variables
//! ([`Settings::apply_env_text`], [`Settings::apply_env_var`]). The functions that use the
//! settings are the `_with` functions of the modules `dust`, `spectrum`, `fluxdensity`, `seeing`
//! and `extinction`. With [`Settings::DEFAULT`] each of them gives the bits of the plain function.
//!
//! Each default is a choice of the library and no judgment about the papers. The citations
//! follow `AGENTS.md` section 5: the ones of the modules `dust` and `spectrum` keep their `read`
//! value; the numbers of the other modules have `read: none` and `locator: missing`.
//!
//! The functions work in `f64` and allocate nothing.
//!
//! # Examples
//!
//! ```
//! use ricemath_astro_obs::settings::Settings;
//! let mut s = Settings::DEFAULT;
//! s.ab_zero_point = 48.5;
//! let t = Settings::from_yaml("astroobs:\n  ab_zero_point: 48.5\n").unwrap();
//! assert_eq!(s, t);
//! ```

use core::fmt;

use crate::config::{ConfigError, ConfigErrorKind};
use crate::dust::{
    CALZETTI00, CCM89, CCM89_ODONNELL94, CalzettiCurve, CcmCurve, DustCurve, SMC_BAR_G03,
    STELLAR_TO_NEBULAR_CALZETTI00, STELLAR_TO_NEBULAR_CALZETTI00_STD_DEV, UvCurve,
};
use crate::spectrum::{
    AIR_CIDDOR_1996, AIR_EDLEN_1953, AIR_IUGG_1999, AIR_PECK_REEDER, AirFormula, AirIndexSet,
    VelocityConvention,
};
use crate::uncertain::Measured;

/// The present zero point of the AB system, for a flux density per frequency in erg/s/cm^2/Hz.
pub(crate) const AB_ZERO_POINT: f64 = 243.0 / 5.0; // 48.60 = 243/5, the zero point of the AB system as the module fluxdensity gives it
/// The present zero point of the ST system, for a flux density per wavelength in erg/s/cm^2/A.
pub(crate) const ST_ZERO_POINT: f64 = 211.0 / 10.0; // 21.10 = 211/10, the zero point of the ST system as the module fluxdensity gives it
/// The present number of `seeing_fwhm_power`: the exponent -1/5.
pub(crate) const SEEING_EXPONENT: f64 = -1.0 / 5.0;

/// The settings of the library. Change a field as an attribute, or with config text.
///
/// Each default is a choice of the library and no judgment about the papers; the documentation of
/// each field names its source.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// The dust curve, with its `R_V` and the standard deviation of `R_V`. Default
    /// `CCM89_ODONNELL94`. Sources: Cardelli, Clayton & Mathis 1989; O'Donnell 1994; Calzetti et
    /// al. 2000; Gordon et al. 2003 (see the module `dust`).
    pub dust_curve: DustCurve,
    /// Stellar to nebular colour excess and its standard deviation. Default 0.44 and 0.03:
    /// Calzetti et al. 2000, Eq. 3.
    pub stellar_to_nebular: Measured<f64>,
    /// The air index set. Default `AIR_CIDDOR_1996`. Sources: Shetrone et al. 2015 and Greisen et
    /// al. 2006 (see the module `spectrum`).
    pub air_index: AirIndexSet,
    /// The velocity convention. Default optical. Source: Greisen et al. 2006 (module `spectrum`).
    pub velocity_convention: VelocityConvention,
    /// AB zero point for a flux density in erg/s/cm^2/Hz, default 48.60 (the definition of the
    /// crate; `read: none`, `locator: missing`).
    pub ab_zero_point: f64,
    /// ST zero point for a flux density in erg/s/cm^2/A, default 21.10 (`read: none`).
    pub st_zero_point: f64,
    /// Factor of the Fried form of the seeing FWHM, default 0.98 (`read: none`).
    pub seeing_fried_factor: f64,
    /// Exponent of the wavelength in the power form of the seeing FWHM, default -1/5 (`read: none`).
    pub seeing_wavelength_exponent: f64,
    /// Coefficient of the Dawes limit in arcsecond times millimetre, default 116 (`read: none`).
    pub dawes_coefficient: f64,
    /// Exponent of the wavelength in the Rayleigh optical depth, default 4 (`read: none`).
    pub rayleigh_exponent: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// What a key holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum KeyKind {
    /// A number (with a standard deviation line `key_sd` for the keys that have one).
    Number,
    /// A choice of a named set; the key can also have coefficient keys `key.name`.
    Set,
}

/// The facts about one key of the table of keys.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyInfo {
    /// The key as it is written in a `.yml` file (lower case).
    pub key: &'static str,
    /// Number or set.
    pub kind: KeyKind,
    /// The unit; `""` for a set.
    pub unit: &'static str,
    /// The citation of the default.
    pub citation: &'static str,
    /// The locator in the citation; `missing` when no source text was read.
    pub locator: &'static str,
    /// The default number (`NaN` for a set; see `default_name`).
    pub default: f64,
    /// The default name of a set; `""` for a number.
    pub default_name: &'static str,
    /// The smallest value (a wide limit against a typing error, not a measured limit).
    pub min: f64,
    /// The largest value.
    pub max: f64,
    /// One line of text.
    pub text: &'static str,
}

const NONE_READ: &str = "library choice; no source text was read";

const KEYS: [KeyInfo; 11] = [
    KeyInfo {
        key: "dust_curve",
        kind: KeyKind::Set,
        unit: "",
        citation: "Cardelli, Clayton & Mathis 1989; O'Donnell 1994; Calzetti et al. 2000; Gordon et al. 2003",
        locator: "Eq. 1 to 5; Section 2; Eq. 4 and 5; Table A3 (as in the module dust)",
        default: f64::NAN,
        default_name: "ccm89_odonnell94",
        min: f64::NAN,
        max: f64::NAN,
        text: "The dust curve: ccm89, ccm89_odonnell94, calzetti00 or smc_bar_g03.",
    },
    KeyInfo {
        key: "dust_curve.r_v",
        kind: KeyKind::Number,
        unit: "magnitude per magnitude",
        citation: "the source of the selected curve",
        locator: "as in the module dust",
        default: 3.1, // cited: the R_V of the CCM89 set, see module dust
        default_name: "",
        min: 0.0,
        max: f64::INFINITY,
        text: "R_V = A(V) / E(B-V) of the selected curve; above 0. Selecting a curve sets it.",
    },
    KeyInfo {
        key: "stellar_to_nebular",
        kind: KeyKind::Number,
        unit: "ratio",
        citation: "Calzetti et al. 2000",
        locator: "Eq. 3",
        default: STELLAR_TO_NEBULAR_CALZETTI00,
        default_name: "",
        min: 0.0,
        max: f64::INFINITY,
        text: "Stellar to nebular colour excess; above 0.",
    },
    KeyInfo {
        key: "air_index",
        kind: KeyKind::Set,
        unit: "",
        citation: "Shetrone et al. 2015; Greisen et al. 2006",
        locator: "Appendix A, Eq. A1, Table 10; Eq. 65",
        default: f64::NAN,
        default_name: "ciddor1996",
        min: f64::NAN,
        max: f64::NAN,
        text: "The air index set: ciddor1996, peck_reeder1972, edlen1953 or iugg1999.",
    },
    KeyInfo {
        key: "velocity_convention",
        kind: KeyKind::Set,
        unit: "",
        citation: "Greisen et al. 2006",
        locator: "Tables 3 and 4",
        default: f64::NAN,
        default_name: "optical",
        min: f64::NAN,
        max: f64::NAN,
        text: "The velocity convention: radio, optical or relativistic.",
    },
    KeyInfo {
        key: "ab_zero_point",
        kind: KeyKind::Number,
        unit: "magnitude, for erg/s/cm^2/Hz",
        citation: NONE_READ,
        locator: "missing",
        default: AB_ZERO_POINT,
        default_name: "",
        min: 40.0,
        max: 60.0,
        text: "Zero point of the AB magnitude for a flux density per frequency.",
    },
    KeyInfo {
        key: "st_zero_point",
        kind: KeyKind::Number,
        unit: "magnitude, for erg/s/cm^2/A",
        citation: NONE_READ,
        locator: "missing",
        default: ST_ZERO_POINT,
        default_name: "",
        min: 10.0,
        max: 30.0,
        text: "Zero point of the ST magnitude for a flux density per wavelength.",
    },
    KeyInfo {
        key: "seeing_fried_factor",
        kind: KeyKind::Number,
        unit: "ratio",
        citation: NONE_READ,
        locator: "missing",
        default: 0.98, // cited: the present constant of seeing_fwhm_power, see module seeing
        default_name: "",
        min: 0.0,
        max: 2.0,
        text: "Factor of the Fried form of the seeing FWHM; above 0.",
    },
    KeyInfo {
        key: "seeing_wavelength_exponent",
        kind: KeyKind::Number,
        unit: "ratio",
        citation: NONE_READ,
        locator: "missing",
        default: SEEING_EXPONENT,
        default_name: "",
        min: -2.0,
        max: 2.0,
        text: "Exponent of the wavelength in the power form of the seeing FWHM.",
    },
    KeyInfo {
        key: "dawes_coefficient",
        kind: KeyKind::Number,
        unit: "arcsecond times millimetre",
        citation: NONE_READ,
        locator: "missing",
        default: 116.0,
        default_name: "",
        min: 50.0,
        max: 300.0,
        text: "Coefficient of the Dawes limit.",
    },
    KeyInfo {
        key: "rayleigh_exponent",
        kind: KeyKind::Number,
        unit: "ratio",
        citation: NONE_READ,
        locator: "missing",
        default: 4.0,
        default_name: "",
        min: 3.0,
        max: 5.0,
        text: "Exponent of the wavelength in the Rayleigh optical depth.",
    },
];

const AIR_SETS: [AirIndexSet; 4] = [
    AIR_CIDDOR_1996,
    AIR_PECK_REEDER,
    AIR_EDLEN_1953,
    AIR_IUGG_1999,
];

const CCM_LAYOUT: [(&str, usize); 9] = [
    ("ir_a", 0),
    ("ir_b", 0),
    ("ir_power", 0),
    ("opt_a", 9),
    ("opt_b", 9),
    ("uv_a", 7),
    ("uv_b", 7),
    ("fuv_a", 4),
    ("fuv_b", 4),
];
const CALZETTI_LAYOUT: [(&str, usize); 6] = [
    ("scale", 0),
    ("red", 2),
    ("blue", 4),
    ("lambda_min", 0),
    ("lambda_join", 0),
    ("lambda_max", 0),
];
const UV_LAYOUT: [(&str, usize); 7] = [
    ("c1", 0),
    ("c2", 0),
    ("c3", 0),
    ("c4", 0),
    ("x0", 0),
    ("gamma", 0),
    ("f_form", 3),
];

fn dust_layout(c: &DustCurve) -> &'static [(&'static str, usize)] {
    match c {
        DustCurve::Ccm(_) => &CCM_LAYOUT,
        DustCurve::Calzetti(_) => &CALZETTI_LAYOUT,
        DustCurve::Uv(_) => &UV_LAYOUT,
    }
}

fn ccm_mut<'a>(c: &'a mut CcmCurve, stem: &str, i: Option<usize>) -> Option<&'a mut f64> {
    match (stem, i) {
        ("ir_a", None) => Some(&mut c.ir_a),
        ("ir_b", None) => Some(&mut c.ir_b),
        ("ir_power", None) => Some(&mut c.ir_power),
        ("opt_a", Some(i)) => c.opt_a.get_mut(i),
        ("opt_b", Some(i)) => c.opt_b.get_mut(i),
        ("uv_a", Some(i)) => c.uv_a.get_mut(i),
        ("uv_b", Some(i)) => c.uv_b.get_mut(i),
        ("fuv_a", Some(i)) => c.fuv_a.get_mut(i),
        ("fuv_b", Some(i)) => c.fuv_b.get_mut(i),
        _ => None,
    }
}

fn calzetti_mut<'a>(c: &'a mut CalzettiCurve, stem: &str, i: Option<usize>) -> Option<&'a mut f64> {
    match (stem, i) {
        ("scale", None) => Some(&mut c.scale),
        ("red", Some(i)) => c.red.get_mut(i),
        ("blue", Some(i)) => c.blue.get_mut(i),
        ("lambda_min", None) => Some(&mut c.lambda_min),
        ("lambda_join", None) => Some(&mut c.lambda_join),
        ("lambda_max", None) => Some(&mut c.lambda_max),
        _ => None,
    }
}

fn uv_mut<'a>(c: &'a mut UvCurve, stem: &str, i: Option<usize>) -> Option<&'a mut f64> {
    match (stem, i) {
        ("c1", None) => Some(&mut c.c1),
        ("c2", None) => Some(&mut c.c2),
        ("c3", None) => Some(&mut c.c3),
        ("c4", None) => Some(&mut c.c4),
        ("x0", None) => Some(&mut c.x0),
        ("gamma", None) => Some(&mut c.gamma),
        ("f_form", Some(i)) => c.f_form.get_mut(i),
        _ => None,
    }
}

fn dust_coef_mut<'a>(c: &'a mut DustCurve, stem: &str, i: Option<usize>) -> Option<&'a mut f64> {
    match c {
        DustCurve::Ccm(k) => ccm_mut(k, stem, i),
        DustCurve::Calzetti(k) => calzetti_mut(k, stem, i),
        DustCurve::Uv(k) => uv_mut(k, stem, i),
    }
}

fn r_v_mut(c: &mut DustCurve) -> (&mut f64, &mut f64) {
    match c {
        DustCurve::Ccm(k) => (&mut k.r_v, &mut k.r_v_std_dev),
        DustCurve::Calzetti(k) => (&mut k.r_v, &mut k.r_v_std_dev),
        DustCurve::Uv(k) => (&mut k.r_v, &mut k.r_v_std_dev),
    }
}

fn air_coef_mut<'a>(f: &'a mut AirFormula, name: &str) -> Option<&'a mut f64> {
    match f {
        AirFormula::VacuumTwoTerm { a, b1, c1, b2, c2 } => match name {
            "a" => Some(a),
            "b1" => Some(b1),
            "c1" => Some(c1),
            "b2" => Some(b2),
            "c2" => Some(c2),
            _ => None,
        },
        AirFormula::AirInversePowers { a0, a2, a4 } => match name {
            "a0" => Some(a0),
            "a2" => Some(a2),
            "a4" => Some(a4),
            _ => None,
        },
    }
}

fn air_names(f: &AirFormula) -> &'static [&'static str] {
    match f {
        AirFormula::VacuumTwoTerm { .. } => &["a", "b1", "c1", "b2", "c2"],
        AirFormula::AirInversePowers { .. } => &["a0", "a2", "a4"],
    }
}

fn split_index(name: &str) -> (&str, Option<usize>) {
    match name.rsplit_once('_') {
        Some((stem, tail)) if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) => {
            (stem, tail.parse().ok())
        }
        _ => (name, None),
    }
}

fn dust_name(c: &DustCurve) -> &'static str {
    match c {
        DustCurve::Ccm(k) if k.opt_a.map(f64::to_bits) == CCM89.opt_a.map(f64::to_bits) => "ccm89",
        DustCurve::Ccm(_) => "ccm89_odonnell94",
        DustCurve::Calzetti(_) => "calzetti00",
        DustCurve::Uv(_) => "smc_bar_g03",
    }
}

fn dust_cite(c: &DustCurve) -> &'static str {
    match c {
        DustCurve::Ccm(_) => "ccm89, odonnell94",
        DustCurve::Calzetti(_) => "calzetti00",
        DustCurve::Uv(_) => "gordon03",
    }
}

fn dust_by_name(name: &str) -> Option<DustCurve> {
    match name {
        "ccm89" => Some(DustCurve::Ccm(CCM89)),
        "ccm89_odonnell94" => Some(DustCurve::Ccm(CCM89_ODONNELL94)),
        "calzetti00" => Some(DustCurve::Calzetti(CALZETTI00)),
        "smc_bar_g03" => Some(DustCurve::Uv(SMC_BAR_G03)),
        _ => None,
    }
}

fn velocity_name(v: VelocityConvention) -> &'static str {
    match v {
        VelocityConvention::Radio => "radio",
        VelocityConvention::Optical => "optical",
        VelocityConvention::Relativistic => "relativistic",
    }
}

fn limits(base: &str) -> (f64, f64, bool) {
    match base {
        "dust_curve.r_v" | "stellar_to_nebular" => (0.0, f64::INFINITY, true),
        "seeing_fried_factor" => (0.0, 2.0, true),
        _ => KEYS
            .iter()
            .find(|k| k.key == base)
            .map_or((f64::NEG_INFINITY, f64::INFINITY, false), |k| {
                (k.min, k.max, false)
            }),
    }
}

impl Settings {
    /// The defaults: every field has the value that is written in its documentation.
    pub const DEFAULT: Self = Self {
        dust_curve: DustCurve::Ccm(CCM89_ODONNELL94),
        stellar_to_nebular: Measured::<f64>::constant(
            STELLAR_TO_NEBULAR_CALZETTI00,
            STELLAR_TO_NEBULAR_CALZETTI00_STD_DEV,
        ),
        air_index: AIR_CIDDOR_1996,
        velocity_convention: VelocityConvention::Optical,
        ab_zero_point: AB_ZERO_POINT,
        st_zero_point: ST_ZERO_POINT,
        seeing_fried_factor: 0.98, // cited: the present constant of seeing_fwhm_power, see module seeing
        seeing_wavelength_exponent: SEEING_EXPONENT,
        dawes_coefficient: 116.0,
        rayleigh_exponent: 4.0,
    };

    /// The table of keys: unit, citation, locator, default, range and one line of text.
    ///
    /// Coefficient keys (`dust_curve.<name>`, `air_index.<name>`) and the `_sd` keys of
    /// `dust_curve.r_v` and `stellar_to_nebular` are not rows of this table.
    ///
    /// # Usage
    ///
    /// Read the table to show or check the keys.
    ///
    /// # See also
    ///
    /// [`Settings::get`]: the value of a key.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// assert_eq!(Settings::info().len(), 11);
    /// ```
    /// # References
    /// - Method: `docs/methods/settings.md#settingsinfo` (kind: definition).
    /// - No source text was read for this function.
    #[must_use]
    pub const fn info() -> &'static [KeyInfo] {
        &KEYS
    }

    /// The `R_V` of the selected dust curve.
    ///
    /// # Usage
    ///
    /// Read the `R_V` that the `_with` functions of the dust module use.
    ///
    /// # See also
    ///
    /// [`Settings::r_v_std_dev`]: its standard deviation.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// assert_eq!(Settings::DEFAULT.r_v(), 3.1);
    /// ```
    /// # References
    /// - Method: `docs/methods/settings.md#settingsr_v` (kind: definition).
    /// - No source text was read for this function.
    #[must_use]
    pub fn r_v(&self) -> f64 {
        let mut c = self.dust_curve;
        *r_v_mut(&mut c).0
    }

    /// The standard deviation of the `R_V` of the selected dust curve.
    ///
    /// # Usage
    ///
    /// Read the standard deviation of `R_V`.
    ///
    /// # See also
    ///
    /// [`Settings::r_v`]: the value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// assert_eq!(Settings::DEFAULT.r_v_std_dev(), 0.0);
    /// ```
    /// # References
    /// - Method: `docs/methods/settings.md#settingsr_v_std_dev` (kind: definition).
    /// - No source text was read for this function.
    #[must_use]
    pub fn r_v_std_dev(&self) -> f64 {
        let mut c = self.dust_curve;
        *r_v_mut(&mut c).1
    }

    fn slot_mut(&mut self, base: &str, sd: bool) -> Option<&mut f64> {
        if let Some(rest) = base.strip_prefix("dust_curve.") {
            if rest == "r_v" {
                let (v, s) = r_v_mut(&mut self.dust_curve);
                return Some(if sd { s } else { v });
            }
            let (stem, i) = split_index(rest);
            return if sd {
                None
            } else {
                dust_coef_mut(&mut self.dust_curve, stem, i)
            };
        }
        if let Some(rest) = base.strip_prefix("air_index.") {
            return if sd {
                None
            } else {
                air_coef_mut(&mut self.air_index.formula, rest)
            };
        }
        if sd {
            return None;
        }
        match base {
            "ab_zero_point" => Some(&mut self.ab_zero_point),
            "st_zero_point" => Some(&mut self.st_zero_point),
            "seeing_fried_factor" => Some(&mut self.seeing_fried_factor),
            "seeing_wavelength_exponent" => Some(&mut self.seeing_wavelength_exponent),
            "dawes_coefficient" => Some(&mut self.dawes_coefficient),
            "rayleigh_exponent" => Some(&mut self.rayleigh_exponent),
            _ => None,
        }
    }

    pub(crate) fn is_set_key(key: &str) -> bool {
        matches!(key, "dust_curve" | "air_index" | "velocity_convention")
    }

    pub(crate) fn get_kind(&self, key: &str) -> Result<f64, ConfigErrorKind> {
        let (base, sd) = key.strip_suffix("_sd").map_or((key, false), |b| (b, true));
        if base == "stellar_to_nebular" {
            return Ok(if sd {
                self.stellar_to_nebular.std_dev()
            } else {
                self.stellar_to_nebular.value()
            });
        }
        let mut c = *self;
        c.slot_mut(base, sd)
            .map(|r| *r)
            .ok_or(ConfigErrorKind::UnknownKey)
    }

    pub(crate) fn set_num_kind(&mut self, key: &str, v: f64) -> Result<(), ConfigErrorKind> {
        let (base, sd) = key.strip_suffix("_sd").map_or((key, false), |b| (b, true));
        let known = base == "stellar_to_nebular" || {
            let mut c = *self;
            c.slot_mut(base, sd).is_some()
        };
        if !known {
            return Err(ConfigErrorKind::UnknownKey);
        }
        let (lo, hi, open) = limits(base);
        if sd {
            if v < 0.0 {
                return Err(ConfigErrorKind::NegativeStdDev);
            }
            if !v.is_finite() {
                return Err(ConfigErrorKind::OutOfRange);
            }
        } else if !v.is_finite() || v < lo || v > hi || (open && v <= lo) {
            return Err(ConfigErrorKind::OutOfRange);
        }
        if base == "stellar_to_nebular" {
            let (val, s) = if sd {
                (self.stellar_to_nebular.value(), v)
            } else {
                (v, 0.0)
            };
            self.stellar_to_nebular =
                Measured::new(val, s).map_err(|_| ConfigErrorKind::OutOfRange)?;
            return Ok(());
        }
        let r_v_value = base == "dust_curve.r_v" && !sd;
        if let Some(r) = self.slot_mut(base, sd) {
            *r = v;
        }
        if r_v_value {
            // Rule 5: a number that the text sets has no standard deviation until it gives one.
            *r_v_mut(&mut self.dust_curve).1 = 0.0;
        }
        Ok(())
    }

    pub(crate) fn set_named_kind(&mut self, key: &str, name: &str) -> Result<(), ConfigErrorKind> {
        match key {
            "dust_curve" => {
                self.dust_curve = dust_by_name(name).ok_or(ConfigErrorKind::UnknownSet)?;
            }
            "air_index" => {
                self.air_index = *AIR_SETS
                    .iter()
                    .find(|s| s.key == name)
                    .ok_or(ConfigErrorKind::UnknownSet)?;
            }
            "velocity_convention" => {
                self.velocity_convention = match name {
                    "radio" => VelocityConvention::Radio,
                    "optical" => VelocityConvention::Optical,
                    "relativistic" => VelocityConvention::Relativistic,
                    _ => return Err(ConfigErrorKind::UnknownSet),
                };
            }
            _ => return Err(ConfigErrorKind::UnknownKey),
        }
        Ok(())
    }

    /// The number of a key: a numeric key of the table, a coefficient key such as
    /// `dust_curve.opt_a_3` or `air_index.b1`, or the `_sd` key of `dust_curve.r_v` or
    /// `stellar_to_nebular`.
    ///
    /// # Errors
    ///
    /// [`ConfigErrorKind::UnknownKey`] (line 0) for any other key, also for a key of a set.
    ///
    /// # Usage
    ///
    /// Pass a key of the table, a coefficient key or an `_sd` key.
    ///
    /// # See also
    ///
    /// [`Settings::set`]: the write.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// assert_eq!(Settings::DEFAULT.get("ab_zero_point"), Ok(48.60));
    /// ```
    /// # References
    /// - Method: `docs/methods/settings.md#settingsget` (kind: definition).
    /// - No source text was read for this function.
    pub fn get(&self, key: &str) -> Result<f64, ConfigError> {
        self.get_kind(key).map_err(ConfigError::call)
    }

    /// Sets a number: the same rules as the text `key: value` (a value without its `_sd` key
    /// makes the standard deviation 0).
    ///
    /// # Errors
    ///
    /// `UnknownKey`, `OutOfRange` or `NegativeStdDev`, with line 0. The settings do not change.
    ///
    /// # Usage
    ///
    /// Pass a key and a number.
    ///
    /// # See also
    ///
    /// [`Settings::get`]: the read.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.set("st_zero_point", 21.2).unwrap();
    /// assert_eq!(s.st_zero_point, 21.2);
    /// ```
    /// # References
    /// - Method: `docs/methods/settings.md#settingsset` (kind: definition).
    /// - No source text was read for this function.
    pub fn set(&mut self, key: &str, value: f64) -> Result<(), ConfigError> {
        self.set_num_kind(key, value).map_err(ConfigError::call)
    }

    /// Sets a numeric key to the fraction `num / den`, the `f64` nearest to it. A key with a
    /// standard deviation gets the standard deviation 0, as with [`Settings::set`].
    ///
    /// # Errors
    ///
    /// `BadNumber` for a refused fraction (see [`fraction`]); `UnknownKey` and `OutOfRange` as
    /// with [`Settings::set`]. The settings do not change.
    ///
    /// # Usage
    ///
    /// Pass an exact value as two integers instead of rounded decimal text.
    ///
    /// # See also
    ///
    /// [`fraction`]: the value of the fraction.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.set_fraction("stellar_to_nebular", 1, 3).unwrap();
    /// assert_eq!(s.get("stellar_to_nebular"), Ok(1.0 / 3.0));
    /// ```
    /// # References
    /// - Method: `docs/methods/settings.md#settingsset_fraction` (kind: definition).
    /// - No source text was read for this function.
    pub fn set_fraction(&mut self, key: &str, num: i64, den: i64) -> Result<(), ConfigError> {
        let v = fraction(num, den).ok_or(ConfigError::call(ConfigErrorKind::BadNumber))?;
        self.set(key, v)
    }

    /// Selects a named set of a set field (`dust_curve`, `air_index`, `velocity_convention`).
    /// Selecting a dust curve sets `r_v` and its standard deviation to the values of the curve.
    ///
    /// # Errors
    ///
    /// `UnknownSet` for a name that the field does not have; `UnknownKey` for a key that is not a
    /// set field. The settings do not change.
    ///
    /// # Usage
    ///
    /// Pass a set field and the name of a set.
    ///
    /// # See also
    ///
    /// [`Settings::get_named`]: the read.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.set_named("velocity_convention", "radio").unwrap();
    /// assert_eq!(s.get_named("velocity_convention"), Ok("radio"));
    /// ```
    /// # References
    /// - Method: `docs/methods/settings.md#settingsset_named` (kind: definition).
    /// - No source text was read for this function.
    pub fn set_named(&mut self, key: &str, name: &str) -> Result<(), ConfigError> {
        self.set_named_kind(key, name).map_err(ConfigError::call)
    }

    /// The name of the selected set of a set field.
    ///
    /// For `dust_curve` the name is `ccm89` when the optical part of the curve is that of
    /// `CCM89`, else `ccm89_odonnell94`, for a Ccm form; a changed coefficient is not part of the
    /// name.
    ///
    /// # Errors
    ///
    /// `UnknownKey` (line 0) when the key is not a set field.
    ///
    /// # Usage
    ///
    /// Pass a set field.
    ///
    /// # See also
    ///
    /// [`Settings::set_named`]: the write.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// assert_eq!(Settings::DEFAULT.get_named("air_index"), Ok("ciddor1996"));
    /// ```
    /// # References
    /// - Method: `docs/methods/settings.md#settingsget_named` (kind: definition).
    /// - No source text was read for this function.
    pub fn get_named(&self, key: &str) -> Result<&'static str, ConfigError> {
        match key {
            "dust_curve" => Ok(dust_name(&self.dust_curve)),
            "air_index" => Ok(self.air_index.key),
            "velocity_convention" => Ok(velocity_name(self.velocity_convention)),
            _ => Err(ConfigError::call(ConfigErrorKind::UnknownKey)),
        }
    }

    /// Checks every number against the range of its key (a record that a user changed as an
    /// attribute can break a range).
    ///
    /// # Errors
    ///
    /// `OutOfRange` or `NegativeStdDev` with line 0; the first key that fails, in the order of the
    /// table of keys.
    ///
    /// # Usage
    ///
    /// Call it after a change by attribute.
    ///
    /// # See also
    ///
    /// [`Settings::set`]: checks one number when it writes it.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// assert!(Settings::DEFAULT.validate().is_ok());
    /// ```
    /// # References
    /// - Method: `docs/methods/settings.md#settingsvalidate` (kind: definition).
    /// - No source text was read for this function.
    pub fn validate(&self) -> Result<(), ConfigError> {
        let mut c = *self;
        for info in &KEYS {
            if info.kind == KeyKind::Number {
                c.set_num_kind(
                    info.key,
                    self.get_kind(info.key).map_err(ConfigError::call)?,
                )
                .map_err(ConfigError::call)?;
            }
        }
        for sd in ["dust_curve.r_v_sd", "stellar_to_nebular_sd"] {
            let v = self.get_kind(sd).map_err(ConfigError::call)?;
            c.set_num_kind(sd, v).map_err(ConfigError::call)?;
        }
        let mut cc = self.dust_curve;
        for &(stem, len) in dust_layout(&cc) {
            for j in 0..len.max(1) {
                let idx = if len == 0 { None } else { Some(j) };
                if let Some(r) = dust_coef_mut(&mut cc, stem, idx) {
                    if !r.is_finite() {
                        return Err(ConfigError::call(ConfigErrorKind::OutOfRange));
                    }
                }
            }
        }
        Ok(())
    }

    /// The full settings as config text; see [`Settings::from_yaml`].
    ///
    /// The section `astroobs` has every numeric field (and its `_sd` line when it is not 0) and
    /// every set field as a nested block with `set:` and all coefficients, in the order of the
    /// table of keys. Each line ends with a comment that holds the citation key.
    ///
    /// # Usage
    ///
    /// Format the result with `to_string()` or `write!`.
    ///
    /// # See also
    ///
    /// [`Settings::from_yaml`]: reads the text back.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// assert!(Settings::DEFAULT.yaml().to_string().starts_with("astroobs:"));
    /// ```
    /// # References
    /// - Method: `docs/methods/settings.md#settingsyaml` (kind: definition).
    /// - No source text was read for this function.
    #[must_use]
    pub fn yaml(&self) -> impl fmt::Display + '_ {
        YamlText(self)
    }

    /// FNV-1a (64 bit) of the bytes of [`Settings::yaml`]. It identifies a set of settings in a
    /// paper or a log. It is not a security hash.
    ///
    /// # Usage
    ///
    /// Log it with a result, so that the settings can be found again.
    ///
    /// # See also
    ///
    /// [`Settings::yaml`]: the text that it hashes.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// assert_eq!(Settings::DEFAULT.fingerprint(), Settings::default().fingerprint());
    /// ```
    /// # References
    /// - Method: `docs/methods/settings.md#settingsfingerprint` (kind: algorithm).
    /// - No source text was read for this function.
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        use core::fmt::Write;
        let mut h = Fnv(0xcbf2_9ce4_8422_2325);
        // The writer never fails.
        let _ = write!(h, "{}", self.yaml());
        h.0
    }
}

struct Fnv(u64);

impl fmt::Write for Fnv {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
        Ok(())
    }
}

struct YamlText<'a>(&'a Settings);

impl fmt::Display for YamlText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.0;
        writeln!(f, "astroobs:")?;
        let cite = dust_cite(&s.dust_curve);
        writeln!(f, "  dust_curve:   # {cite}")?;
        writeln!(f, "    set: {}   # {cite}", dust_name(&s.dust_curve))?;
        writeln!(
            f,
            "    r_v: {}   # {cite}",
            Num::with_sd(s.r_v(), s.r_v_std_dev())
        )?;
        if s.r_v_std_dev() != 0.0 {
            writeln!(f, "    r_v_sd: {}   # {cite}", s.r_v_std_dev())?;
        }
        let mut cc = s.dust_curve;
        for &(stem, len) in dust_layout(&cc) {
            for j in 0..len.max(1) {
                let (idx, tail) = if len == 0 { (None, "") } else { (Some(j), "_") };
                if let Some(r) = dust_coef_mut(&mut cc, stem, idx) {
                    if len == 0 {
                        writeln!(f, "    {stem}: {}   # {cite}", Num::new(*r))?;
                    } else {
                        writeln!(f, "    {stem}{tail}{j}: {}   # {cite}", Num::new(*r))?;
                    }
                }
            }
        }
        let n = s.stellar_to_nebular;
        writeln!(
            f,
            "  stellar_to_nebular: {}   # calzetti00",
            Num::with_sd(n.value(), n.std_dev())
        )?;
        if n.std_dev() != 0.0 {
            writeln!(f, "  stellar_to_nebular_sd: {}   # calzetti00", n.std_dev())?;
        }
        let air_cite = match s.air_index.formula {
            AirFormula::VacuumTwoTerm { .. } => "shetrone2015",
            AirFormula::AirInversePowers { .. } => "greisen2006",
        };
        writeln!(f, "  air_index:   # {air_cite}")?;
        writeln!(f, "    set: {}   # {air_cite}", s.air_index.key)?;
        let mut formula = s.air_index.formula;
        for &name in air_names(&formula) {
            if let Some(r) = air_coef_mut(&mut formula, name) {
                writeln!(f, "    {name}: {}   # {air_cite}", Num::new(*r))?;
            }
        }
        writeln!(
            f,
            "  velocity_convention: {}   # greisen2006",
            velocity_name(s.velocity_convention)
        )?;
        let numbers = [
            ("ab_zero_point", s.ab_zero_point),
            ("st_zero_point", s.st_zero_point),
            ("seeing_fried_factor", s.seeing_fried_factor),
            ("seeing_wavelength_exponent", s.seeing_wavelength_exponent),
            ("dawes_coefficient", s.dawes_coefficient),
            ("rayleigh_exponent", s.rayleigh_exponent),
        ];
        for (key, v) in numbers {
            writeln!(f, "  {key}: {}   # library_choice", Num::new(v))?;
        }
        Ok(())
    }
}

/// The largest size of a numerator or a denominator of [`fraction`]: 2^53.
const FRACTION_LIMIT: u64 = 1 << 53;
/// The largest denominator that the written text of [`Settings::yaml`] looks for.
const WRITTEN_DENOMINATOR_LIMIT: u32 = 100_000;

/// The `f64` of an integer of at most 2^53, built from its bits (exact, no cast).
const fn exact_integer(n: u64) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let mut e: u64 = 0;
    let mut m = n;
    while m > 1 {
        m >>= 1;
        e += 1;
    }
    let mask = (1_u64 << 52) - 1;
    let frac = if e <= 52 {
        (n << (52 - e)) & mask
    } else {
        (n >> (e - 52)) & mask
    };
    f64::from_bits(((1023 + e) << 52) | frac)
}

/// The `f64` nearest to a fraction of two integers, with the sign given apart.
pub(crate) const fn fraction_parts(negative: bool, num: u64, den: u64) -> Option<f64> {
    if den < 1 || num > FRACTION_LIMIT || den > FRACTION_LIMIT {
        return None;
    }
    let v = exact_integer(num) / exact_integer(den);
    Some(if negative { -v } else { v })
}

/// The `f64` nearest to the fraction `num / den`.
///
/// Both integers convert to `f64` without a rounding, and the one division is correctly rounded,
/// so the result is the `f64` nearest to the fraction. A value that a formula defines as a
/// fraction (1/3, 743/336) is never typed as rounded decimal text.
///
/// # Errors
///
/// None; the result is `None` when `den` is below 1, or when `num` or `den` is above 2^53 in
/// size. `fraction(i64::MIN, 1)` is `None`.
///
/// # Usage
///
/// Use it for a fraction of two integers; [`Settings::set_fraction`] and the text `p/q` of the
/// config text use it.
///
/// # See also
///
/// [`Settings::set_fraction`]: sets a key to a fraction.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::settings::fraction;
/// assert_eq!(fraction(1, 3), Some(1.0 / 3.0));
/// assert_eq!(fraction(1, 0), None);
/// ```
/// # References
/// - Method: `docs/methods/settings.md#fraction` (kind: derived).
/// - No source text was read for this function.
#[must_use]
pub const fn fraction(num: i64, den: i64) -> Option<f64> {
    if den < 1 {
        return None;
    }
    fraction_parts(num < 0, num.unsigned_abs(), den.unsigned_abs())
}

/// Counts the digits of a mantissa.
struct DigitCount(u32);

impl fmt::Write for DigitCount {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if self.0 < u32::MAX {
            for c in s.chars().take_while(|&c| c != 'e') {
                if c.is_ascii_digit() {
                    self.0 += 1;
                }
            }
        }
        Ok(())
    }
}

/// A number of the written text: a fraction `p/q` for an exact value, else the shortest decimal.
struct Num {
    v: f64,
    fraction_ok: bool,
}

impl Num {
    const fn new(v: f64) -> Self {
        Self {
            v,
            fraction_ok: true,
        }
    }

    fn with_sd(v: f64, sd: f64) -> Self {
        Self {
            v,
            fraction_ok: sd == 0.0,
        }
    }

    /// The smallest `(p, q)` with `q` of at most 100000 and `p / q` equal to the value, when the
    /// value is not an integer and its shortest decimal text has more than 15 digits. `p` is an
    /// integer value of an `f64`: with a size of at most 2^53 the division is the fraction.
    fn found(&self) -> Option<(f64, u32)> {
        use core::fmt::Write;
        let v = self.v;
        if !self.fraction_ok || !v.is_finite() || libm::floor(v).to_bits() == v.to_bits() {
            return None;
        }
        let mut count = DigitCount(0);
        // The counter never fails.
        let _ = write!(count, "{v:e}");
        if count.0 <= 15 {
            return None;
        }
        (1..=WRITTEN_DENOMINATOR_LIMIT).find_map(|q| {
            let qf = f64::from(q);
            let p = libm::round(v * qf);
            (libm::fabs(p) <= 9_007_199_254_740_992.0 && (p / qf).to_bits() == v.to_bits())
                .then_some((p, q))
        })
    }
}

impl fmt::Display for Num {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.found() {
            Some((p, q)) => write!(f, "{p}/{q}"),
            None => write!(f, "{}", self.v),
        }
    }
}

#[rustfmt::skip]
#[path = "generated/settings.rs"]
mod forms;
pub use forms::*;
