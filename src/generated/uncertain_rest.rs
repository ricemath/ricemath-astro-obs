// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Forms with uncertainty that are written from the plain functions by a tool.
use crate::dust::DustCurve;
use crate::numeric_slope::std_devs;
use crate::settings::Settings;
use crate::spectrum::AirIndexSet;
use crate::spectrum::VelocityConvention;
use crate::uncertain::UncertainError;
use crate::uncertain::{Measured, Uncertain};

/// [`airmass_young_irvine`](crate::airmass::airmass_young_irvine) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::airmass_young_irvine_u(m(1.0, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn airmass_young_irvine_u(zenith: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::airmass::airmass_young_irvine::<f64>(zenith.value())?;
    let (spread, warning) = std_devs(
        |[zenith]: &[f64; 1]| {
            crate::airmass::airmass_young_irvine::<f64>(*zenith)
                .ok()
                .map(|r| [r])
        },
        &["zenith"],
        &[zenith.value()],
        &[zenith.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`airmass_hardie`](crate::airmass::airmass_hardie) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::airmass_hardie_u(m(1.0, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn airmass_hardie_u(zenith: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::airmass::airmass_hardie::<f64>(zenith.value())?;
    let (spread, warning) = std_devs(
        |[zenith]: &[f64; 1]| {
            crate::airmass::airmass_hardie::<f64>(*zenith)
                .ok()
                .map(|r| [r])
        },
        &["zenith"],
        &[zenith.value()],
        &[zenith.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`airmass_rozenberg`](crate::airmass::airmass_rozenberg) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::airmass_rozenberg_u(m(1.0, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn airmass_rozenberg_u(zenith: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::airmass::airmass_rozenberg::<f64>(zenith.value())?;
    let (spread, warning) = std_devs(
        |[zenith]: &[f64; 1]| {
            crate::airmass::airmass_rozenberg::<f64>(*zenith)
                .ok()
                .map(|r| [r])
        },
        &["zenith"],
        &[zenith.value()],
        &[zenith.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`airmass_kasten_young`](crate::airmass::airmass_kasten_young) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::airmass_kasten_young_u(m(1.0, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn airmass_kasten_young_u(zenith: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::airmass::airmass_kasten_young::<f64>(zenith.value())?;
    let (spread, warning) = std_devs(
        |[zenith]: &[f64; 1]| {
            crate::airmass::airmass_kasten_young::<f64>(*zenith)
                .ok()
                .map(|r| [r])
        },
        &["zenith"],
        &[zenith.value()],
        &[zenith.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`airmass_young`](crate::airmass::airmass_young) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::airmass_young_u(m(1.0, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn airmass_young_u(zenith: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::airmass::airmass_young::<f64>(zenith.value())?;
    let (spread, warning) = std_devs(
        |[zenith]: &[f64; 1]| {
            crate::airmass::airmass_young::<f64>(*zenith)
                .ok()
                .map(|r| [r])
        },
        &["zenith"],
        &[zenith.value()],
        &[zenith.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`airmass_pickering`](crate::airmass::airmass_pickering) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::airmass_pickering_u(m(1.0, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn airmass_pickering_u(zenith: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::airmass::airmass_pickering::<f64>(zenith.value())?;
    let (spread, warning) = std_devs(
        |[zenith]: &[f64; 1]| {
            crate::airmass::airmass_pickering::<f64>(*zenith)
                .ok()
                .map(|r| [r])
        },
        &["zenith"],
        &[zenith.value()],
        &[zenith.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`dust_extinction_ratio`](crate::dust::dust_extinction_ratio) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::dust_extinction_ratio_u(&ricemath_astro_obs::dust::DustCurve::from(ricemath_astro_obs::dust::CCM89), m(0.55, 0.002), m(3.1, 0.01)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn dust_extinction_ratio_u(
    curve: &DustCurve,
    wavelength_um: Measured<f64>,
    r_v: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::dust::dust_extinction_ratio(curve, wavelength_um.value(), r_v.value())?;
    let (spread, warning) = std_devs(
        |[wavelength_um, r_v]: &[f64; 2]| {
            crate::dust::dust_extinction_ratio(curve, *wavelength_um, *r_v)
                .ok()
                .map(|r| [r])
        },
        &["wavelength_um", "r_v"],
        &[wavelength_um.value(), r_v.value()],
        &[wavelength_um.std_dev(), r_v.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`dust_extinction_coefficient`](crate::dust::dust_extinction_coefficient) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::dust_extinction_coefficient_u(&ricemath_astro_obs::dust::DustCurve::from(ricemath_astro_obs::dust::CCM89), m(0.55, 0.002), m(3.1, 0.01)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn dust_extinction_coefficient_u(
    curve: &DustCurve,
    wavelength_um: Measured<f64>,
    r_v: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::dust::dust_extinction_coefficient(curve, wavelength_um.value(), r_v.value())?;
    let (spread, warning) = std_devs(
        |[wavelength_um, r_v]: &[f64; 2]| {
            crate::dust::dust_extinction_coefficient(curve, *wavelength_um, *r_v)
                .ok()
                .map(|r| [r])
        },
        &["wavelength_um", "r_v"],
        &[wavelength_um.value(), r_v.value()],
        &[wavelength_um.std_dev(), r_v.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`dust_extinction_magnitude`](crate::dust::dust_extinction_magnitude) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::dust_extinction_magnitude_u(&ricemath_astro_obs::dust::DustCurve::from(ricemath_astro_obs::dust::CCM89), m(0.55, 0.002), m(3.1, 0.01), m(0.3, 0.001)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn dust_extinction_magnitude_u(
    curve: &DustCurve,
    wavelength_um: Measured<f64>,
    r_v: Measured<f64>,
    colour_excess: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::dust::dust_extinction_magnitude(
        curve,
        wavelength_um.value(),
        r_v.value(),
        colour_excess.value(),
    )?;
    let (spread, warning) = std_devs(
        |[wavelength_um, r_v, colour_excess]: &[f64; 3]| {
            crate::dust::dust_extinction_magnitude(curve, *wavelength_um, *r_v, *colour_excess)
                .ok()
                .map(|r| [r])
        },
        &["wavelength_um", "r_v", "colour_excess"],
        &[wavelength_um.value(), r_v.value(), colour_excess.value()],
        &[
            wavelength_um.std_dev(),
            r_v.std_dev(),
            colour_excess.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`flux_corrected_for_extinction`](crate::dust::flux_corrected_for_extinction) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::flux_corrected_for_extinction_u(m(2.5, 0.005), m(0.5, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn flux_corrected_for_extinction_u(
    flux: Measured<f64>,
    extinction_magnitude: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::dust::flux_corrected_for_extinction(flux.value(), extinction_magnitude.value())?;
    let (spread, warning) = std_devs(
        |[flux, extinction_magnitude]: &[f64; 2]| {
            crate::dust::flux_corrected_for_extinction(*flux, *extinction_magnitude)
                .ok()
                .map(|r| [r])
        },
        &["flux", "extinction_magnitude"],
        &[flux.value(), extinction_magnitude.value()],
        &[flux.std_dev(), extinction_magnitude.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`colour_excess_from_line_ratio`](crate::dust::colour_excess_from_line_ratio) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::colour_excess_from_line_ratio_u(m(3.4, 0.01), m(2.86, 0.01), m(2.53, 0.01), m(3.61, 0.01)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn colour_excess_from_line_ratio_u(
    observed_ratio: Measured<f64>,
    intrinsic_ratio: Measured<f64>,
    k_numerator: Measured<f64>,
    k_denominator: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::dust::colour_excess_from_line_ratio(
        observed_ratio.value(),
        intrinsic_ratio.value(),
        k_numerator.value(),
        k_denominator.value(),
    )?;
    let (spread, warning) = std_devs(
        |[observed_ratio, intrinsic_ratio, k_numerator, k_denominator]: &[f64; 4]| {
            crate::dust::colour_excess_from_line_ratio(
                *observed_ratio,
                *intrinsic_ratio,
                *k_numerator,
                *k_denominator,
            )
            .ok()
            .map(|r| [r])
        },
        &[
            "observed_ratio",
            "intrinsic_ratio",
            "k_numerator",
            "k_denominator",
        ],
        &[
            observed_ratio.value(),
            intrinsic_ratio.value(),
            k_numerator.value(),
            k_denominator.value(),
        ],
        &[
            observed_ratio.std_dev(),
            intrinsic_ratio.std_dev(),
            k_numerator.std_dev(),
            k_denominator.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`stellar_colour_excess`](crate::dust::stellar_colour_excess) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::stellar_colour_excess_u(m(0.3, 0.001), m(0.44, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn stellar_colour_excess_u(
    nebular_colour_excess: Measured<f64>,
    stellar_to_nebular: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::dust::stellar_colour_excess(
        nebular_colour_excess.value(),
        stellar_to_nebular.value(),
    )?;
    let (spread, warning) = std_devs(
        |[nebular_colour_excess, stellar_to_nebular]: &[f64; 2]| {
            crate::dust::stellar_colour_excess(*nebular_colour_excess, *stellar_to_nebular)
                .ok()
                .map(|r| [r])
        },
        &["nebular_colour_excess", "stellar_to_nebular"],
        &[nebular_colour_excess.value(), stellar_to_nebular.value()],
        &[
            nebular_colour_excess.std_dev(),
            stellar_to_nebular.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`dust_extinction_ratio_with`](crate::dust::dust_extinction_ratio_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::dust_extinction_ratio_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(0.55, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn dust_extinction_ratio_with_u(
    settings: &Settings,
    wavelength_um: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::dust::dust_extinction_ratio_with(settings, wavelength_um.value())?;
    let (spread, warning) = std_devs(
        |[wavelength_um]: &[f64; 1]| {
            crate::dust::dust_extinction_ratio_with(settings, *wavelength_um)
                .ok()
                .map(|r| [r])
        },
        &["wavelength_um"],
        &[wavelength_um.value()],
        &[wavelength_um.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`dust_extinction_coefficient_with`](crate::dust::dust_extinction_coefficient_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::dust_extinction_coefficient_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(0.55, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn dust_extinction_coefficient_with_u(
    settings: &Settings,
    wavelength_um: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::dust::dust_extinction_coefficient_with(settings, wavelength_um.value())?;
    let (spread, warning) = std_devs(
        |[wavelength_um]: &[f64; 1]| {
            crate::dust::dust_extinction_coefficient_with(settings, *wavelength_um)
                .ok()
                .map(|r| [r])
        },
        &["wavelength_um"],
        &[wavelength_um.value()],
        &[wavelength_um.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`rayleigh_optical_depth_with`](crate::extinction::rayleigh_optical_depth_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::rayleigh_optical_depth_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(0.1, 0.0005), m(400.0, 0.5), m(550.0, 0.5), m(900.0, 2.0), m(1013.25, 2.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn rayleigh_optical_depth_with_u(
    settings: &Settings,
    tau_ref: Measured<f64>,
    wavelength: Measured<f64>,
    wavelength_ref: Measured<f64>,
    pressure: Measured<f64>,
    pressure_ref: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::extinction::rayleigh_optical_depth_with(
        settings,
        tau_ref.value(),
        wavelength.value(),
        wavelength_ref.value(),
        pressure.value(),
        pressure_ref.value(),
    )?;
    let (spread, warning) = std_devs(
        |[tau_ref, wavelength, wavelength_ref, pressure, pressure_ref]: &[f64; 5]| {
            crate::extinction::rayleigh_optical_depth_with(
                settings,
                *tau_ref,
                *wavelength,
                *wavelength_ref,
                *pressure,
                *pressure_ref,
            )
            .ok()
            .map(|r| [r])
        },
        &[
            "tau_ref",
            "wavelength",
            "wavelength_ref",
            "pressure",
            "pressure_ref",
        ],
        &[
            tau_ref.value(),
            wavelength.value(),
            wavelength_ref.value(),
            pressure.value(),
            pressure_ref.value(),
        ],
        &[
            tau_ref.std_dev(),
            wavelength.std_dev(),
            wavelength_ref.std_dev(),
            pressure.std_dev(),
            pressure_ref.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`ab_magnitude_with`](crate::fluxdensity::ab_magnitude_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::ab_magnitude_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(3631.0, 5.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn ab_magnitude_with_u(
    settings: &Settings,
    flux_density: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::fluxdensity::ab_magnitude_with(settings, flux_density.value())?;
    let (spread, warning) = std_devs(
        |[flux_density]: &[f64; 1]| {
            crate::fluxdensity::ab_magnitude_with(settings, *flux_density)
                .ok()
                .map(|r| [r])
        },
        &["flux_density"],
        &[flux_density.value()],
        &[flux_density.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`flux_density_from_ab_with`](crate::fluxdensity::flux_density_from_ab_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::flux_density_from_ab_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(20.0, 0.02)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn flux_density_from_ab_with_u(
    settings: &Settings,
    magnitude: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::fluxdensity::flux_density_from_ab_with(settings, magnitude.value())?;
    let (spread, warning) = std_devs(
        |[magnitude]: &[f64; 1]| {
            crate::fluxdensity::flux_density_from_ab_with(settings, *magnitude)
                .ok()
                .map(|r| [r])
        },
        &["magnitude"],
        &[magnitude.value()],
        &[magnitude.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`st_magnitude_with`](crate::fluxdensity::st_magnitude_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::st_magnitude_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(3.63e-9, 5e-12)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn st_magnitude_with_u(
    settings: &Settings,
    flux_density: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::fluxdensity::st_magnitude_with(settings, flux_density.value())?;
    let (spread, warning) = std_devs(
        |[flux_density]: &[f64; 1]| {
            crate::fluxdensity::st_magnitude_with(settings, *flux_density)
                .ok()
                .map(|r| [r])
        },
        &["flux_density"],
        &[flux_density.value()],
        &[flux_density.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`flux_density_from_st_with`](crate::fluxdensity::flux_density_from_st_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::flux_density_from_st_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(20.0, 0.02)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn flux_density_from_st_with_u(
    settings: &Settings,
    magnitude: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::fluxdensity::flux_density_from_st_with(settings, magnitude.value())?;
    let (spread, warning) = std_devs(
        |[magnitude]: &[f64; 1]| {
            crate::fluxdensity::flux_density_from_st_with(settings, *magnitude)
                .ok()
                .map(|r| [r])
        },
        &["magnitude"],
        &[magnitude.value()],
        &[magnitude.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`dawes_limit_with`](crate::seeing::dawes_limit_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::dawes_limit_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(100.0, 0.3)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn dawes_limit_with_u(
    settings: &Settings,
    aperture: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::seeing::dawes_limit_with(settings, aperture.value())?;
    let (spread, warning) = std_devs(
        |[aperture]: &[f64; 1]| {
            crate::seeing::dawes_limit_with(settings, *aperture)
                .ok()
                .map(|r| [r])
        },
        &["aperture"],
        &[aperture.value()],
        &[aperture.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`seeing_fwhm_fried_with`](crate::seeing::seeing_fwhm_fried_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::seeing_fwhm_fried_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(5.0e-7, 2.5e-10), m(0.1, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn seeing_fwhm_fried_with_u(
    settings: &Settings,
    wavelength: Measured<f64>,
    r0: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::seeing::seeing_fwhm_fried_with(settings, wavelength.value(), r0.value())?;
    let (spread, warning) = std_devs(
        |[wavelength, r0]: &[f64; 2]| {
            crate::seeing::seeing_fwhm_fried_with(settings, *wavelength, *r0)
                .ok()
                .map(|r| [r])
        },
        &["wavelength", "r0"],
        &[wavelength.value(), r0.value()],
        &[wavelength.std_dev(), r0.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`seeing_fwhm_power_with`](crate::seeing::seeing_fwhm_power_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::seeing_fwhm_power_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(1.0, 0.005), m(6.5e-7, 3e-10), m(5.5e-7, 3e-10)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn seeing_fwhm_power_with_u(
    settings: &Settings,
    fwhm_ref: Measured<f64>,
    wavelength: Measured<f64>,
    reference_wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::seeing::seeing_fwhm_power_with(
        settings,
        fwhm_ref.value(),
        wavelength.value(),
        reference_wavelength.value(),
    )?;
    let (spread, warning) = std_devs(
        |[fwhm_ref, wavelength, reference_wavelength]: &[f64; 3]| {
            crate::seeing::seeing_fwhm_power_with(
                settings,
                *fwhm_ref,
                *wavelength,
                *reference_wavelength,
            )
            .ok()
            .map(|r| [r])
        },
        &["fwhm_ref", "wavelength", "reference_wavelength"],
        &[
            fwhm_ref.value(),
            wavelength.value(),
            reference_wavelength.value(),
        ],
        &[
            fwhm_ref.std_dev(),
            wavelength.std_dev(),
            reference_wavelength.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`air_refractivity`](crate::spectrum::air_refractivity) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::air_refractivity_u(&ricemath_astro_obs::spectrum::AIR_CIDDOR_1996, m(5000.0, 10.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn air_refractivity_u(
    set: &AirIndexSet,
    vacuum_wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::spectrum::air_refractivity(set, vacuum_wavelength.value())?;
    let (spread, warning) = std_devs(
        |[vacuum_wavelength]: &[f64; 1]| {
            crate::spectrum::air_refractivity(set, *vacuum_wavelength)
                .ok()
                .map(|r| [r])
        },
        &["vacuum_wavelength"],
        &[vacuum_wavelength.value()],
        &[vacuum_wavelength.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`air_wavelength_from_vacuum`](crate::spectrum::air_wavelength_from_vacuum) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::air_wavelength_from_vacuum_u(&ricemath_astro_obs::spectrum::AIR_CIDDOR_1996, m(5000.0, 10.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn air_wavelength_from_vacuum_u(
    set: &AirIndexSet,
    vacuum_wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::spectrum::air_wavelength_from_vacuum(set, vacuum_wavelength.value())?;
    let (spread, warning) = std_devs(
        |[vacuum_wavelength]: &[f64; 1]| {
            crate::spectrum::air_wavelength_from_vacuum(set, *vacuum_wavelength)
                .ok()
                .map(|r| [r])
        },
        &["vacuum_wavelength"],
        &[vacuum_wavelength.value()],
        &[vacuum_wavelength.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`vacuum_wavelength_from_air`](crate::spectrum::vacuum_wavelength_from_air) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::vacuum_wavelength_from_air_u(&ricemath_astro_obs::spectrum::AIR_CIDDOR_1996, m(5000.0, 10.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn vacuum_wavelength_from_air_u(
    set: &AirIndexSet,
    air_wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::spectrum::vacuum_wavelength_from_air(set, air_wavelength.value())?;
    let (spread, warning) = std_devs(
        |[air_wavelength]: &[f64; 1]| {
            crate::spectrum::vacuum_wavelength_from_air(set, *air_wavelength)
                .ok()
                .map(|r| [r])
        },
        &["air_wavelength"],
        &[air_wavelength.value()],
        &[air_wavelength.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`velocity_from_redshift`](crate::spectrum::velocity_from_redshift) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::velocity_from_redshift_u(ricemath_astro_obs::spectrum::VelocityConvention::Optical, m(0.1, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn velocity_from_redshift_u(
    convention: VelocityConvention,
    redshift: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::spectrum::velocity_from_redshift(convention, redshift.value())?;
    let (spread, warning) = std_devs(
        |[redshift]: &[f64; 1]| {
            crate::spectrum::velocity_from_redshift(convention, *redshift)
                .ok()
                .map(|r| [r])
        },
        &["redshift"],
        &[redshift.value()],
        &[redshift.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`redshift_from_velocity`](crate::spectrum::redshift_from_velocity) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::redshift_from_velocity_u(ricemath_astro_obs::spectrum::VelocityConvention::Optical, m(30_000.0, 50.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn redshift_from_velocity_u(
    convention: VelocityConvention,
    velocity_km_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::spectrum::redshift_from_velocity(convention, velocity_km_s.value())?;
    let (spread, warning) = std_devs(
        |[velocity_km_s]: &[f64; 1]| {
            crate::spectrum::redshift_from_velocity(convention, *velocity_km_s)
                .ok()
                .map(|r| [r])
        },
        &["velocity_km_s"],
        &[velocity_km_s.value()],
        &[velocity_km_s.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`velocity_from_wavelength`](crate::spectrum::velocity_from_wavelength) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::velocity_from_wavelength_u(ricemath_astro_obs::spectrum::VelocityConvention::Optical, m(6600.0, 0.5), m(6563.0, 0.05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn velocity_from_wavelength_u(
    convention: VelocityConvention,
    wavelength: Measured<f64>,
    rest_wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::spectrum::velocity_from_wavelength(
        convention,
        wavelength.value(),
        rest_wavelength.value(),
    )?;
    let (spread, warning) = std_devs(
        |[wavelength, rest_wavelength]: &[f64; 2]| {
            crate::spectrum::velocity_from_wavelength(convention, *wavelength, *rest_wavelength)
                .ok()
                .map(|r| [r])
        },
        &["wavelength", "rest_wavelength"],
        &[wavelength.value(), rest_wavelength.value()],
        &[wavelength.std_dev(), rest_wavelength.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`line_width_km_s`](crate::spectrum::line_width_km_s) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::line_width_km_s_u(m(2.0, 0.01), m(6563.0, 0.05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn line_width_km_s_u(
    width: Measured<f64>,
    wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::spectrum::line_width_km_s(width.value(), wavelength.value())?;
    let (spread, warning) = std_devs(
        |[width, wavelength]: &[f64; 2]| {
            crate::spectrum::line_width_km_s(*width, *wavelength)
                .ok()
                .map(|r| [r])
        },
        &["width", "wavelength"],
        &[width.value(), wavelength.value()],
        &[width.std_dev(), wavelength.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`line_width_intrinsic`](crate::spectrum::line_width_intrinsic) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::line_width_intrinsic_u(m(3.0, 0.01), m(1.0, 0.005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn line_width_intrinsic_u(
    observed_width: Measured<f64>,
    instrumental_width: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::spectrum::line_width_intrinsic(observed_width.value(), instrumental_width.value())?;
    let (spread, warning) = std_devs(
        |[observed_width, instrumental_width]: &[f64; 2]| {
            crate::spectrum::line_width_intrinsic(*observed_width, *instrumental_width)
                .ok()
                .map(|r| [r])
        },
        &["observed_width", "instrumental_width"],
        &[observed_width.value(), instrumental_width.value()],
        &[observed_width.std_dev(), instrumental_width.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`k_correction_power_law`](crate::spectrum::k_correction_power_law) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::k_correction_power_law_u(m(0.5, 0.002), m(0.7, 0.01)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn k_correction_power_law_u(
    redshift: Measured<f64>,
    spectral_index: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::spectrum::k_correction_power_law(redshift.value(), spectral_index.value())?;
    let (spread, warning) = std_devs(
        |[redshift, spectral_index]: &[f64; 2]| {
            crate::spectrum::k_correction_power_law(*redshift, *spectral_index)
                .ok()
                .map(|r| [r])
        },
        &["redshift", "spectral_index"],
        &[redshift.value(), spectral_index.value()],
        &[redshift.std_dev(), spectral_index.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`log10_nu_l_nu`](crate::spectrum::log10_nu_l_nu) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::log10_nu_l_nu_u(m(1e-3, 3e-6), m(5500.0, 10.0), m(100_000.0, 300.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn log10_nu_l_nu_u(
    flux_density_jy: Measured<f64>,
    wavelength: Measured<f64>,
    luminosity_distance_pc: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::spectrum::log10_nu_l_nu(
        flux_density_jy.value(),
        wavelength.value(),
        luminosity_distance_pc.value(),
    )?;
    let (spread, warning) = std_devs(
        |[flux_density_jy, wavelength, luminosity_distance_pc]: &[f64; 3]| {
            crate::spectrum::log10_nu_l_nu(*flux_density_jy, *wavelength, *luminosity_distance_pc)
                .ok()
                .map(|r| [r])
        },
        &["flux_density_jy", "wavelength", "luminosity_distance_pc"],
        &[
            flux_density_jy.value(),
            wavelength.value(),
            luminosity_distance_pc.value(),
        ],
        &[
            flux_density_jy.std_dev(),
            wavelength.std_dev(),
            luminosity_distance_pc.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`air_refractivity_with`](crate::spectrum::air_refractivity_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::air_refractivity_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(5000.0, 10.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn air_refractivity_with_u(
    settings: &Settings,
    vacuum_wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::spectrum::air_refractivity_with(settings, vacuum_wavelength.value())?;
    let (spread, warning) = std_devs(
        |[vacuum_wavelength]: &[f64; 1]| {
            crate::spectrum::air_refractivity_with(settings, *vacuum_wavelength)
                .ok()
                .map(|r| [r])
        },
        &["vacuum_wavelength"],
        &[vacuum_wavelength.value()],
        &[vacuum_wavelength.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`air_wavelength_from_vacuum_with`](crate::spectrum::air_wavelength_from_vacuum_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::air_wavelength_from_vacuum_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(5000.0, 10.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn air_wavelength_from_vacuum_with_u(
    settings: &Settings,
    vacuum_wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::spectrum::air_wavelength_from_vacuum_with(settings, vacuum_wavelength.value())?;
    let (spread, warning) = std_devs(
        |[vacuum_wavelength]: &[f64; 1]| {
            crate::spectrum::air_wavelength_from_vacuum_with(settings, *vacuum_wavelength)
                .ok()
                .map(|r| [r])
        },
        &["vacuum_wavelength"],
        &[vacuum_wavelength.value()],
        &[vacuum_wavelength.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`vacuum_wavelength_from_air_with`](crate::spectrum::vacuum_wavelength_from_air_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::vacuum_wavelength_from_air_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(5000.0, 10.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn vacuum_wavelength_from_air_with_u(
    settings: &Settings,
    air_wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::spectrum::vacuum_wavelength_from_air_with(settings, air_wavelength.value())?;
    let (spread, warning) = std_devs(
        |[air_wavelength]: &[f64; 1]| {
            crate::spectrum::vacuum_wavelength_from_air_with(settings, *air_wavelength)
                .ok()
                .map(|r| [r])
        },
        &["air_wavelength"],
        &[air_wavelength.value()],
        &[air_wavelength.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`velocity_from_redshift_with`](crate::spectrum::velocity_from_redshift_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::velocity_from_redshift_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(0.1, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn velocity_from_redshift_with_u(
    settings: &Settings,
    redshift: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::spectrum::velocity_from_redshift_with(settings, redshift.value())?;
    let (spread, warning) = std_devs(
        |[redshift]: &[f64; 1]| {
            crate::spectrum::velocity_from_redshift_with(settings, *redshift)
                .ok()
                .map(|r| [r])
        },
        &["redshift"],
        &[redshift.value()],
        &[redshift.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`redshift_from_velocity_with`](crate::spectrum::redshift_from_velocity_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::redshift_from_velocity_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(30_000.0, 50.0)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn redshift_from_velocity_with_u(
    settings: &Settings,
    velocity_km_s: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::spectrum::redshift_from_velocity_with(settings, velocity_km_s.value())?;
    let (spread, warning) = std_devs(
        |[velocity_km_s]: &[f64; 1]| {
            crate::spectrum::redshift_from_velocity_with(settings, *velocity_km_s)
                .ok()
                .map(|r| [r])
        },
        &["velocity_km_s"],
        &[velocity_km_s.value()],
        &[velocity_km_s.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`velocity_from_wavelength_with`](crate::spectrum::velocity_from_wavelength_with) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_astro_obs::uncertain_rest::velocity_from_wavelength_with_u(&ricemath_astro_obs::settings::Settings::DEFAULT, m(6600.0, 0.5), m(6563.0, 0.05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn velocity_from_wavelength_with_u(
    settings: &Settings,
    wavelength: Measured<f64>,
    rest_wavelength: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::spectrum::velocity_from_wavelength_with(
        settings,
        wavelength.value(),
        rest_wavelength.value(),
    )?;
    let (spread, warning) = std_devs(
        |[wavelength, rest_wavelength]: &[f64; 2]| {
            crate::spectrum::velocity_from_wavelength_with(settings, *wavelength, *rest_wavelength)
                .ok()
                .map(|r| [r])
        },
        &["wavelength", "rest_wavelength"],
        &[wavelength.value(), rest_wavelength.value()],
        &[wavelength.std_dev(), rest_wavelength.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}
