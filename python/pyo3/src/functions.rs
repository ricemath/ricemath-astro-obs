//! The public functions of the module, grouped by source module, each in f64 and f32 forms.
//!
//! Each function has the name, parameter names and order of the function of the ctypes layer
//! (`python/pyrmathastroobs/_functions.py`). The status code of an error uses the C parameter list
//! (inputs, lengths and `out`), as the C library does. The math runs with the GIL released.

use core::panic::AssertUnwindSafe;

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use ricemath_astro_obs::{
    Error, airmass, chapman, dust, extinction, fluxdensity, horizon, magnitude, ozone, platescale,
    refraction, snr, spectrum,
};

use crate::{PANIC, status_error, to_py_err};
use ricemath_astro_obs::seeing;

/// Run `f` with the GIL released; a core error or a panic becomes the exception of its status.
fn run<T: Send>(
    py: Python<'_>,
    params: &[&str],
    f: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<T> {
    match py.detach(|| std::panic::catch_unwind(AssertUnwindSafe(f))) {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(e)) => Err(to_py_err(py, &e, params)),
        Err(_) => Err(status_error(
            py,
            PANIC,
            "",
            "the library had an internal error",
        )),
    }
}

/// Values of a slice input: through the buffer protocol when the item type is `f64`, else each
/// item as a float (the same conversion as the ctypes layer).
fn values_f64(obj: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
    match PyBuffer::<f64>::get(obj) {
        Ok(buffer) => buffer.to_vec(obj.py()),
        Err(_) => obj.extract::<Vec<f64>>(),
    }
}

/// Values of a slice input: through the buffer protocol when the item type is `f32`, else each
/// item as a float (the same conversion as the ctypes layer).
fn values_f32(obj: &Bound<'_, PyAny>) -> PyResult<Vec<f32>> {
    match PyBuffer::<f32>::get(obj) {
        Ok(buffer) => buffer.to_vec(obj.py()),
        Err(_) => obj.extract::<Vec<f32>>(),
    }
}

/// The `LineFit` class of the package.
fn line_fit(py: Python<'_>, slope: f64, intercept: f64) -> PyResult<Py<PyAny>> {
    let class = py.import("pyrmathastroobs._types")?.getattr("LineFit")?;
    Ok(class.call1((slope, intercept))?.unbind())
}

/// One scalar function of `$module` in f64 (`$name`) and f32 (`$name32`) forms.
macro_rules! scalar {
    ($module:ident, $name:ident, $name32:ident, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($module), "::", stringify!($name), "` in f64.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        pub(crate) fn $name(py: Python<'_>, $($arg: f64),+) -> PyResult<f64> {
            run(py, &[$(stringify!($arg),)+ "out"], move || $module::$name($($arg),+))
        }

        #[doc = concat!("`", stringify!($module), "::", stringify!($name), "` in f32.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        pub(crate) fn $name32(py: Python<'_>, $($arg: f32),+) -> PyResult<f32> {
            run(py, &[$(stringify!($arg),)+ "out"], move || $module::$name($($arg),+))
        }
    };
}

/// The arguments of a call bound to `names` by the positional-or-keyword rule of Python.
fn bind<'py, const N: usize>(
    names: [&str; N],
    args: &Bound<'py, PyTuple>,
    kwargs: Option<&Bound<'py, PyDict>>,
) -> PyResult<[Bound<'py, PyAny>; N]> {
    if args.len() > N {
        let given = args.len();
        return Err(PyTypeError::new_err(format!(
            "takes {N} arguments but {given} were given"
        )));
    }
    let mut slots: Vec<Option<Bound<'py, PyAny>>> = vec![None; N];
    for (slot, value) in slots.iter_mut().zip(args.iter()) {
        *slot = Some(value);
    }
    if let Some(kwargs) = kwargs {
        for (key, value) in kwargs.iter() {
            let key: String = key.extract()?;
            let position = names.iter().position(|n| *n == key);
            match position.and_then(|p| slots.get_mut(p)) {
                None => {
                    return Err(PyTypeError::new_err(format!(
                        "got an unexpected keyword argument '{key}'"
                    )));
                }
                Some(Some(_)) => {
                    return Err(PyTypeError::new_err(format!(
                        "got multiple values for argument '{key}'"
                    )));
                }
                Some(empty) => *empty = Some(value),
            }
        }
    }
    let mut bound = Vec::with_capacity(N);
    for (name, slot) in names.iter().zip(slots) {
        bound.push(slot.ok_or_else(|| {
            PyTypeError::new_err(format!("missing a required argument: '{name}'"))
        })?);
    }
    bound
        .try_into()
        .map_err(|_| PyTypeError::new_err("wrong number of arguments"))
}

/// One scalar function with more than six parameters. The arguments are bound by [`bind`], so
/// the Rust function has three parameters, and `$text` is the Python signature.
macro_rules! scalar_wide {
    ($module:ident, $name:ident, $name32:ident, $text:literal, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($module), "::", stringify!($name), "` in f64.")]
        #[pyfunction]
        #[pyo3(signature = (*args, **kwargs), text_signature = $text)]
        pub(crate) fn $name(
            py: Python<'_>,
            args: &Bound<'_, PyTuple>,
            kwargs: Option<&Bound<'_, PyDict>>,
        ) -> PyResult<f64> {
            let [$($arg),+] = bind([$(stringify!($arg)),+], args, kwargs)?;
            $(let $arg: f64 = $arg.extract()?;)+
            run(py, &[$(stringify!($arg),)+ "out"], move || $module::$name($($arg),+))
        }

        #[doc = concat!("`", stringify!($module), "::", stringify!($name), "` in f32.")]
        #[pyfunction]
        #[pyo3(signature = (*args, **kwargs), text_signature = $text)]
        pub(crate) fn $name32(
            py: Python<'_>,
            args: &Bound<'_, PyTuple>,
            kwargs: Option<&Bound<'_, PyDict>>,
        ) -> PyResult<f32> {
            let [$($arg),+] = bind([$(stringify!($arg)),+], args, kwargs)?;
            $(let $arg: f32 = $arg.extract()?;)+
            run(py, &[$(stringify!($arg),)+ "out"], move || $module::$name($($arg),+))
        }
    };
}

// airmass and chapman
scalar!(
    airmass,
    airmass_plane_parallel,
    airmass_plane_parallel_f32,
    zenith
);
scalar!(
    airmass,
    airmass_spherical,
    airmass_spherical_f32,
    zenith,
    radius_ratio
);
scalar!(
    airmass,
    airmass_young_irvine,
    airmass_young_irvine_f32,
    zenith
);
scalar!(
    airmass,
    airmass_hardie,
    airmass_hardie_f32,
    zenith
);
scalar!(
    airmass,
    airmass_rozenberg,
    airmass_rozenberg_f32,
    zenith
);
scalar!(
    airmass,
    airmass_kasten_young,
    airmass_kasten_young_f32,
    zenith
);
scalar!(
    airmass,
    airmass_young,
    airmass_young_f32,
    zenith
);
scalar!(
    airmass,
    airmass_pickering,
    airmass_pickering_f32,
    zenith
);
scalar!(
    chapman,
    airmass_exponential,
    airmass_exponential_f32,
    zenith,
    radius_ratio
);

// extinction
scalar!(
    extinction,
    observed_magnitude,
    observed_magnitude_f32,
    magnitude,
    coefficient,
    airmass
);
scalar!(
    extinction,
    extra_atmospheric_magnitude,
    extra_atmospheric_magnitude_f32,
    magnitude,
    coefficient,
    airmass
);
scalar!(
    extinction,
    transmission,
    transmission_f32,
    optical_depth,
    airmass
);
scalar!(
    extinction,
    extinction_from_optical_depth,
    extinction_from_optical_depth_f32,
    optical_depth
);
scalar!(
    extinction,
    optical_depth_from_extinction,
    optical_depth_from_extinction_f32,
    coefficient
);
scalar!(
    extinction,
    optical_depth_power_law,
    optical_depth_power_law_f32,
    tau_ref,
    wavelength,
    wavelength_ref,
    exponent
);
scalar!(
    extinction,
    angstrom_exponent,
    angstrom_exponent_f32,
    tau_1,
    wavelength_1,
    tau_2,
    wavelength_2
);
scalar!(
    extinction,
    rayleigh_optical_depth,
    rayleigh_optical_depth_f32,
    tau_ref,
    wavelength,
    wavelength_ref,
    pressure,
    pressure_ref
);

scalar!(
    ozone,
    ozone_column_from_dobson,
    ozone_column_from_dobson_f32,
    dobson
);
scalar!(
    ozone,
    ozone_optical_depth,
    ozone_optical_depth_f32,
    cross_section,
    dobson
);
scalar!(
    ozone,
    ozone_extinction_magnitude,
    ozone_extinction_magnitude_f32,
    optical_depth,
    airmass
);

/// Calls the ozone table function in f64 with owned copies of both slices.
#[pyfunction]
#[pyo3(signature = (wavelengths, cross_sections, wavelength))]
pub(crate) fn ozone_cross_section_interpolated(
    py: Python<'_>,
    wavelengths: &Bound<'_, PyAny>,
    cross_sections: &Bound<'_, PyAny>,
    wavelength: f64,
) -> PyResult<f64> {
    let x = values_f64(wavelengths)?;
    let y = values_f64(cross_sections)?;
    run(
        py,
        &[
            "wavelengths",
            "wavelengths_len",
            "cross_sections",
            "cross_sections_len",
            "wavelength",
            "out",
        ],
        move || ozone::ozone_cross_section_interpolated(&x, &y, wavelength),
    )
}

/// Calls the ozone table function in f32 with owned copies of both slices.
#[pyfunction]
#[pyo3(signature = (wavelengths, cross_sections, wavelength))]
pub(crate) fn ozone_cross_section_interpolated_f32(
    py: Python<'_>,
    wavelengths: &Bound<'_, PyAny>,
    cross_sections: &Bound<'_, PyAny>,
    wavelength: f32,
) -> PyResult<f32> {
    let x = values_f32(wavelengths)?;
    let y = values_f32(cross_sections)?;
    run(
        py,
        &[
            "wavelengths",
            "wavelengths_len",
            "cross_sections",
            "cross_sections_len",
            "wavelength",
            "out",
        ],
        move || ozone::ozone_cross_section_interpolated(&x, &y, wavelength),
    )
}

/// Calls the ozone table function in f64 with owned copies of both slices.
#[pyfunction]
#[pyo3(signature = (wavelengths, cross_sections, wavelength, dobson))]
pub(crate) fn ozone_optical_depth_from_table(
    py: Python<'_>,
    wavelengths: &Bound<'_, PyAny>,
    cross_sections: &Bound<'_, PyAny>,
    wavelength: f64,
    dobson: f64,
) -> PyResult<f64> {
    let x = values_f64(wavelengths)?;
    let y = values_f64(cross_sections)?;
    run(
        py,
        &[
            "wavelengths",
            "wavelengths_len",
            "cross_sections",
            "cross_sections_len",
            "wavelength",
            "dobson",
            "out",
        ],
        move || ozone::ozone_optical_depth_from_table(&x, &y, wavelength, dobson),
    )
}

/// Calls the ozone table function in f32 with owned copies of both slices.
#[pyfunction]
#[pyo3(signature = (wavelengths, cross_sections, wavelength, dobson))]
pub(crate) fn ozone_optical_depth_from_table_f32(
    py: Python<'_>,
    wavelengths: &Bound<'_, PyAny>,
    cross_sections: &Bound<'_, PyAny>,
    wavelength: f32,
    dobson: f32,
) -> PyResult<f32> {
    let x = values_f32(wavelengths)?;
    let y = values_f32(cross_sections)?;
    run(
        py,
        &[
            "wavelengths",
            "wavelengths_len",
            "cross_sections",
            "cross_sections_len",
            "wavelength",
            "dobson",
            "out",
        ],
        move || ozone::ozone_optical_depth_from_table(&x, &y, wavelength, dobson),
    )
}

/// C parameter names of `langley_fit`.
const LANGLEY_PARAMS: [&str; 5] = [
    "airmass",
    "airmass_len",
    "magnitude",
    "magnitude_len",
    "out",
];

/// `extinction::langley_fit` in f64.
#[pyfunction]
#[pyo3(signature = (airmass, magnitude))]
pub(crate) fn langley_fit(
    py: Python<'_>,
    airmass: &Bound<'_, PyAny>,
    magnitude: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let a = values_f64(airmass)?;
    let m = values_f64(magnitude)?;
    let fit = run(py, &LANGLEY_PARAMS, move || extinction::langley_fit(&a, &m))?;
    line_fit(py, fit.slope, fit.intercept)
}

/// `extinction::langley_fit` in f32.
#[pyfunction]
#[pyo3(signature = (airmass, magnitude))]
pub(crate) fn langley_fit_f32(
    py: Python<'_>,
    airmass: &Bound<'_, PyAny>,
    magnitude: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let a = values_f32(airmass)?;
    let m = values_f32(magnitude)?;
    let fit = run(py, &LANGLEY_PARAMS, move || extinction::langley_fit(&a, &m))?;
    line_fit(py, f64::from(fit.slope), f64::from(fit.intercept))
}

// fluxdensity
scalar!(fluxdensity, ab_magnitude, ab_magnitude_f32, flux_density);
scalar!(
    fluxdensity,
    flux_density_from_ab,
    flux_density_from_ab_f32,
    magnitude
);
scalar!(fluxdensity, st_magnitude, st_magnitude_f32, flux_density);
scalar!(
    fluxdensity,
    flux_density_from_st,
    flux_density_from_st_f32,
    magnitude
);
scalar!(
    fluxdensity,
    flux_nu_from_lambda,
    flux_nu_from_lambda_f32,
    flux_density,
    wavelength
);
scalar!(
    fluxdensity,
    flux_lambda_from_nu,
    flux_lambda_from_nu_f32,
    flux_density,
    wavelength
);

// horizon
scalar!(
    horizon,
    zenith_distance,
    zenith_distance_f32,
    hour_angle,
    declination,
    latitude
);
scalar!(
    horizon,
    parallactic_angle,
    parallactic_angle_f32,
    hour_angle,
    declination,
    latitude
);
scalar!(
    horizon,
    hour_angle_at_zenith_distance,
    hour_angle_at_zenith_distance_f32,
    zenith,
    declination,
    latitude
);
scalar!(
    horizon,
    zenith_distance_rate,
    zenith_distance_rate_f32,
    hour_angle,
    declination,
    latitude
);
scalar!(
    horizon,
    parallactic_angle_rate,
    parallactic_angle_rate_f32,
    hour_angle,
    declination,
    latitude
);

// magnitude
scalar!(
    magnitude,
    magnitude_from_flux_ratio,
    magnitude_from_flux_ratio_f32,
    ratio
);
scalar!(
    magnitude,
    flux_ratio_from_magnitude,
    flux_ratio_from_magnitude_f32,
    magnitude_difference
);
scalar!(
    magnitude,
    magnitude_sum,
    magnitude_sum_f32,
    magnitude_1,
    magnitude_2
);
scalar!(
    magnitude,
    distance_modulus,
    distance_modulus_f32,
    distance_pc
);
scalar!(
    magnitude,
    distance_from_modulus,
    distance_from_modulus_f32,
    modulus
);
scalar!(
    magnitude,
    absolute_magnitude,
    absolute_magnitude_f32,
    magnitude,
    distance_pc
);
scalar!(
    magnitude,
    magnitude_per_pixel,
    magnitude_per_pixel_f32,
    surface_brightness,
    pixel_area
);
scalar!(magnitude, count_rate, count_rate_f32, magnitude, zero_point);
scalar!(
    magnitude,
    surface_brightness,
    surface_brightness_f32,
    magnitude,
    pixel_area
);
scalar!(
    magnitude,
    apparent_magnitude,
    apparent_magnitude_f32,
    absolute,
    distance_pc
);
scalar!(
    magnitude,
    magnitude_error_from_snr,
    magnitude_error_from_snr_f32,
    snr
);

/// C parameter names of `magnitude_total`.
const TOTAL_PARAMS: [&str; 3] = ["magnitudes", "magnitudes_len", "out"];

/// `magnitude::magnitude_total` in f64.
#[pyfunction]
#[pyo3(signature = (magnitudes))]
pub(crate) fn magnitude_total(py: Python<'_>, magnitudes: &Bound<'_, PyAny>) -> PyResult<f64> {
    let m = values_f64(magnitudes)?;
    run(py, &TOTAL_PARAMS, move || magnitude::magnitude_total(&m))
}

/// `magnitude::magnitude_total` in f32.
#[pyfunction]
#[pyo3(signature = (magnitudes))]
pub(crate) fn magnitude_total_f32(py: Python<'_>, magnitudes: &Bound<'_, PyAny>) -> PyResult<f32> {
    let m = values_f32(magnitudes)?;
    run(py, &TOTAL_PARAMS, move || magnitude::magnitude_total(&m))
}

// platescale
scalar!(platescale, plate_scale, plate_scale_f32, focal_length);
scalar!(
    platescale,
    angular_size,
    angular_size_f32,
    size,
    focal_length
);
scalar!(
    platescale,
    size_from_angle,
    size_from_angle_f32,
    angle,
    focal_length
);
scalar!(
    platescale,
    focal_plane_angle,
    focal_plane_angle_f32,
    offset,
    focal_length
);
scalar!(
    platescale,
    focal_plane_offset,
    focal_plane_offset_f32,
    angle,
    focal_length
);
scalar!(
    platescale,
    diffraction_limit,
    diffraction_limit_f32,
    wavelength,
    aperture
);

// seeing and the Dawes limit (docs/expansion/x15-seeing-dawes-limit.md)
scalar!(seeing, dawes_limit, dawes_limit_f32, aperture);
scalar!(
    seeing,
    seeing_fwhm_fried,
    seeing_fwhm_fried_f32,
    wavelength,
    r0
);
scalar!(
    seeing,
    seeing_fwhm_power,
    seeing_fwhm_power_f32,
    fwhm_ref,
    wavelength,
    reference_wavelength
);

// refraction
scalar!(
    refraction,
    refraction_from_apparent,
    refraction_from_apparent_f32,
    apparent_zenith,
    index
);
scalar!(
    refraction,
    refraction_from_true,
    refraction_from_true_f32,
    true_zenith,
    index
);
scalar!(
    refraction,
    differential_refraction,
    differential_refraction_f32,
    true_zenith,
    index_1,
    index_2
);
scalar!(
    refraction,
    refraction_tan_series,
    refraction_tan_series_f32,
    apparent_zenith,
    a,
    b
);
scalar!(
    refraction,
    refraction_shell_from_apparent,
    refraction_shell_from_apparent_f32,
    apparent_zenith,
    index,
    radius_ratio
);
scalar!(
    refraction,
    refraction_shell_from_true,
    refraction_shell_from_true_f32,
    true_zenith,
    index,
    radius_ratio
);

// snr
scalar!(
    snr,
    signal_to_noise,
    signal_to_noise_f32,
    source_rate,
    sky_rate,
    dark_rate,
    read_noise,
    pixels,
    exposure
);
scalar!(
    snr,
    exposure_time,
    exposure_time_f32,
    snr,
    source_rate,
    sky_rate,
    dark_rate,
    read_noise,
    pixels
);
scalar!(
    snr,
    limiting_source_rate,
    limiting_source_rate_f32,
    snr,
    exposure,
    sky_rate,
    dark_rate,
    read_noise,
    pixels
);
scalar_wide!(
    snr,
    signal_to_noise_ccd,
    signal_to_noise_ccd_f32,
    "(source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure)",
    source_rate,
    sky_rate,
    dark_rate,
    read_noise,
    digitization_noise,
    pixels,
    sky_pixels,
    exposure
);
scalar_wide!(
    snr,
    exposure_time_ccd,
    exposure_time_ccd_f32,
    "(snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)",
    snr,
    source_rate,
    sky_rate,
    dark_rate,
    read_noise,
    digitization_noise,
    pixels,
    sky_pixels
);
scalar_wide!(
    snr,
    limiting_source_rate_ccd,
    limiting_source_rate_ccd_f32,
    "(snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)",
    snr,
    exposure,
    sky_rate,
    dark_rate,
    read_noise,
    digitization_noise,
    pixels,
    sky_pixels
);

/// Add every function of this file to the module `m`.
macro_rules! add_all {
    ($m:ident, $($f:ident),+ $(,)?) => {
        $( $m.add_function(wrap_pyfunction!($f, $m)?)?; )+
    };
}

/// Add the public functions to the module `m`.
fn add_group_0(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_all!(
        m,
        ozone_column_from_dobson,
        ozone_column_from_dobson_f32,
        ozone_optical_depth,
        ozone_optical_depth_f32,
        ozone_extinction_magnitude,
        ozone_extinction_magnitude_f32,
        ozone_cross_section_interpolated,
        ozone_cross_section_interpolated_f32,
        ozone_optical_depth_from_table,
        ozone_optical_depth_from_table_f32,
        airmass_plane_parallel,
        airmass_plane_parallel_f32,
        airmass_spherical,
        airmass_spherical_f32,
        airmass_exponential,
        airmass_exponential_f32,
        airmass_young_irvine,
        airmass_young_irvine_f32,
        airmass_hardie,
        airmass_hardie_f32,
        airmass_rozenberg,
        airmass_rozenberg_f32,
        airmass_kasten_young,
        airmass_kasten_young_f32,
        airmass_young,
        airmass_young_f32,
        airmass_pickering,
        airmass_pickering_f32,
        observed_magnitude,
        observed_magnitude_f32,
        extra_atmospheric_magnitude,
        extra_atmospheric_magnitude_f32,
        transmission,
        transmission_f32,
        extinction_from_optical_depth,
        extinction_from_optical_depth_f32,
        optical_depth_from_extinction,
        optical_depth_from_extinction_f32,
        langley_fit,
        langley_fit_f32,
        optical_depth_power_law,
        optical_depth_power_law_f32,
        angstrom_exponent,
        angstrom_exponent_f32,
        rayleigh_optical_depth,
        rayleigh_optical_depth_f32,
        ab_magnitude,
        ab_magnitude_f32,
        flux_density_from_ab,
        flux_density_from_ab_f32,
        st_magnitude,
        st_magnitude_f32,
        flux_density_from_st,
        flux_density_from_st_f32,
        flux_nu_from_lambda,
        flux_nu_from_lambda_f32,
        flux_lambda_from_nu,
        flux_lambda_from_nu_f32,
        zenith_distance,
        zenith_distance_f32,
        parallactic_angle,
        parallactic_angle_f32,
        hour_angle_at_zenith_distance,
        hour_angle_at_zenith_distance_f32,
        zenith_distance_rate,
        zenith_distance_rate_f32,
        parallactic_angle_rate,
        parallactic_angle_rate_f32,
        magnitude_from_flux_ratio,
        magnitude_from_flux_ratio_f32,
        flux_ratio_from_magnitude,
        flux_ratio_from_magnitude_f32,
        magnitude_sum
    );
    Ok(())
}

fn add_group_1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_all!(
        m,
        magnitude_sum_f32,
        distance_modulus,
        distance_modulus_f32,
        distance_from_modulus,
        distance_from_modulus_f32,
        absolute_magnitude,
        absolute_magnitude_f32,
        magnitude_per_pixel,
        magnitude_per_pixel_f32,
        count_rate,
        count_rate_f32,
        magnitude_total,
        magnitude_total_f32,
        surface_brightness,
        surface_brightness_f32,
        apparent_magnitude,
        apparent_magnitude_f32,
        magnitude_error_from_snr,
        magnitude_error_from_snr_f32,
        plate_scale,
        plate_scale_f32,
        angular_size,
        angular_size_f32,
        size_from_angle,
        size_from_angle_f32,
        focal_plane_angle,
        focal_plane_angle_f32,
        focal_plane_offset,
        focal_plane_offset_f32,
        diffraction_limit,
        diffraction_limit_f32,
        refraction_from_apparent,
        refraction_from_apparent_f32,
        refraction_from_true,
        refraction_from_true_f32,
        differential_refraction,
        differential_refraction_f32,
        refraction_tan_series,
        refraction_tan_series_f32,
        refraction_shell_from_apparent,
        refraction_shell_from_apparent_f32,
        refraction_shell_from_true,
        refraction_shell_from_true_f32,
        signal_to_noise,
        signal_to_noise_f32,
        exposure_time,
        exposure_time_f32,
        limiting_source_rate,
        limiting_source_rate_f32,
        signal_to_noise_ccd,
        signal_to_noise_ccd_f32,
        exposure_time_ccd,
        exposure_time_ccd_f32,
        limiting_source_rate_ccd,
        limiting_source_rate_ccd_f32,
        dawes_limit,
        dawes_limit_f32,
        seeing_fwhm_fried,
        seeing_fwhm_fried_f32,
        seeing_fwhm_power,
        seeing_fwhm_power_f32
    );
    Ok(())
}

/// Error of a selector (curve, air set or convention) that names nothing.
fn unknown_selector(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "is not a known identifier",
    }
}

/// Curve of an identifier: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003).
fn curve_of(id: i32) -> Result<dust::DustCurve, Error> {
    match id {
        0 => Ok(dust::CCM89.into()),
        1 => Ok(dust::CCM89_ODONNELL94.into()),
        2 => Ok(dust::CALZETTI00.into()),
        3 => Ok(dust::SMC_BAR_G03.into()),
        _ => Err(unknown_selector("curve")),
    }
}

/// Air set of an identifier: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999.
fn set_of(id: i32) -> Result<spectrum::AirIndexSet, Error> {
    match id {
        0 => Ok(spectrum::AIR_CIDDOR_1996),
        1 => Ok(spectrum::AIR_PECK_REEDER),
        2 => Ok(spectrum::AIR_EDLEN_1953),
        3 => Ok(spectrum::AIR_IUGG_1999),
        _ => Err(unknown_selector("set")),
    }
}

/// Convention of an identifier: 0 radio, 1 optical, 2 relativistic.
fn convention_of(id: i32) -> Result<spectrum::VelocityConvention, Error> {
    match id {
        0 => Ok(spectrum::VelocityConvention::Radio),
        1 => Ok(spectrum::VelocityConvention::Optical),
        2 => Ok(spectrum::VelocityConvention::Relativistic),
        _ => Err(unknown_selector("convention")),
    }
}

/// `dust_extinction_ratio` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (curve, wavelength_um, r_v))]
pub(crate) fn dust_extinction_ratio(
    py: Python<'_>,
    curve: i32,
    wavelength_um: f64,
    r_v: f64,
) -> PyResult<f64> {
    run(py, &["curve", "wavelength_um", "r_v", "out"], move || {
        dust::dust_extinction_ratio(&curve_of(curve)?, wavelength_um, r_v)
    })
}

/// `dust_extinction_coefficient` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (curve, wavelength_um, r_v))]
pub(crate) fn dust_extinction_coefficient(
    py: Python<'_>,
    curve: i32,
    wavelength_um: f64,
    r_v: f64,
) -> PyResult<f64> {
    run(py, &["curve", "wavelength_um", "r_v", "out"], move || {
        dust::dust_extinction_coefficient(&curve_of(curve)?, wavelength_um, r_v)
    })
}

/// `dust_extinction_magnitude` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (curve, wavelength_um, r_v, colour_excess))]
pub(crate) fn dust_extinction_magnitude(
    py: Python<'_>,
    curve: i32,
    wavelength_um: f64,
    r_v: f64,
    colour_excess: f64,
) -> PyResult<f64> {
    run(
        py,
        &["curve", "wavelength_um", "r_v", "colour_excess", "out"],
        move || {
            dust::dust_extinction_magnitude(&curve_of(curve)?, wavelength_um, r_v, colour_excess)
        },
    )
}

/// `flux_corrected_for_extinction` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (flux, extinction_magnitude))]
pub(crate) fn flux_corrected_for_extinction(
    py: Python<'_>,
    flux: f64,
    extinction_magnitude: f64,
) -> PyResult<f64> {
    run(py, &["flux", "extinction_magnitude", "out"], move || {
        dust::flux_corrected_for_extinction(flux, extinction_magnitude)
    })
}

/// `colour_excess_from_line_ratio` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (observed_ratio, intrinsic_ratio, k_numerator, k_denominator))]
pub(crate) fn colour_excess_from_line_ratio(
    py: Python<'_>,
    observed_ratio: f64,
    intrinsic_ratio: f64,
    k_numerator: f64,
    k_denominator: f64,
) -> PyResult<f64> {
    run(
        py,
        &[
            "observed_ratio",
            "intrinsic_ratio",
            "k_numerator",
            "k_denominator",
            "out",
        ],
        move || {
            dust::colour_excess_from_line_ratio(
                observed_ratio,
                intrinsic_ratio,
                k_numerator,
                k_denominator,
            )
        },
    )
}

/// `stellar_colour_excess` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (nebular_colour_excess, stellar_to_nebular))]
pub(crate) fn stellar_colour_excess(
    py: Python<'_>,
    nebular_colour_excess: f64,
    stellar_to_nebular: f64,
) -> PyResult<f64> {
    run(
        py,
        &["nebular_colour_excess", "stellar_to_nebular", "out"],
        move || dust::stellar_colour_excess(nebular_colour_excess, stellar_to_nebular),
    )
}

/// `air_refractivity` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (air_set, vacuum_wavelength))]
pub(crate) fn air_refractivity(
    py: Python<'_>,
    air_set: i32,
    vacuum_wavelength: f64,
) -> PyResult<f64> {
    run(py, &["air_set", "vacuum_wavelength", "out"], move || {
        spectrum::air_refractivity(&set_of(air_set)?, vacuum_wavelength)
    })
}

/// `air_wavelength_from_vacuum` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (air_set, vacuum_wavelength))]
pub(crate) fn air_wavelength_from_vacuum(
    py: Python<'_>,
    air_set: i32,
    vacuum_wavelength: f64,
) -> PyResult<f64> {
    run(py, &["air_set", "vacuum_wavelength", "out"], move || {
        spectrum::air_wavelength_from_vacuum(&set_of(air_set)?, vacuum_wavelength)
    })
}

/// `vacuum_wavelength_from_air` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (air_set, air_wavelength))]
pub(crate) fn vacuum_wavelength_from_air(
    py: Python<'_>,
    air_set: i32,
    air_wavelength: f64,
) -> PyResult<f64> {
    run(py, &["air_set", "air_wavelength", "out"], move || {
        spectrum::vacuum_wavelength_from_air(&set_of(air_set)?, air_wavelength)
    })
}

/// `velocity_from_redshift` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (convention, redshift))]
pub(crate) fn velocity_from_redshift(
    py: Python<'_>,
    convention: i32,
    redshift: f64,
) -> PyResult<f64> {
    run(py, &["convention", "redshift", "out"], move || {
        spectrum::velocity_from_redshift(convention_of(convention)?, redshift)
    })
}

/// `redshift_from_velocity` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (convention, velocity_km_s))]
pub(crate) fn redshift_from_velocity(
    py: Python<'_>,
    convention: i32,
    velocity_km_s: f64,
) -> PyResult<f64> {
    run(py, &["convention", "velocity_km_s", "out"], move || {
        spectrum::redshift_from_velocity(convention_of(convention)?, velocity_km_s)
    })
}

/// `velocity_from_wavelength` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (convention, wavelength, rest_wavelength))]
pub(crate) fn velocity_from_wavelength(
    py: Python<'_>,
    convention: i32,
    wavelength: f64,
    rest_wavelength: f64,
) -> PyResult<f64> {
    run(
        py,
        &["convention", "wavelength", "rest_wavelength", "out"],
        move || {
            spectrum::velocity_from_wavelength(
                convention_of(convention)?,
                wavelength,
                rest_wavelength,
            )
        },
    )
}

/// `line_width_km_s` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (width, wavelength))]
pub(crate) fn line_width_km_s(py: Python<'_>, width: f64, wavelength: f64) -> PyResult<f64> {
    run(py, &["width", "wavelength", "out"], move || {
        spectrum::line_width_km_s(width, wavelength)
    })
}

/// `line_width_intrinsic` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (observed_width, instrumental_width))]
pub(crate) fn line_width_intrinsic(
    py: Python<'_>,
    observed_width: f64,
    instrumental_width: f64,
) -> PyResult<f64> {
    run(
        py,
        &["observed_width", "instrumental_width", "out"],
        move || spectrum::line_width_intrinsic(observed_width, instrumental_width),
    )
}

/// `k_correction_power_law` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (redshift, spectral_index))]
pub(crate) fn k_correction_power_law(
    py: Python<'_>,
    redshift: f64,
    spectral_index: f64,
) -> PyResult<f64> {
    run(py, &["redshift", "spectral_index", "out"], move || {
        spectrum::k_correction_power_law(redshift, spectral_index)
    })
}

/// `log10_nu_l_nu` of the dust and spectrum functions (f64 only).
#[pyfunction]
#[pyo3(signature = (flux_density_jy, wavelength, luminosity_distance_pc))]
pub(crate) fn log10_nu_l_nu(
    py: Python<'_>,
    flux_density_jy: f64,
    wavelength: f64,
    luminosity_distance_pc: f64,
) -> PyResult<f64> {
    run(
        py,
        &[
            "flux_density_jy",
            "wavelength",
            "luminosity_distance_pc",
            "out",
        ],
        move || spectrum::log10_nu_l_nu(flux_density_jy, wavelength, luminosity_distance_pc),
    )
}

/// Add the dust and spectrum functions to the module `m`.
fn add_group_2(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_all!(
        m,
        dust_extinction_ratio,
        dust_extinction_coefficient,
        dust_extinction_magnitude,
        flux_corrected_for_extinction,
        colour_excess_from_line_ratio,
        stellar_colour_excess,
        air_refractivity,
        air_wavelength_from_vacuum,
        vacuum_wavelength_from_air,
        velocity_from_redshift,
        redshift_from_velocity,
        velocity_from_wavelength,
        line_width_km_s,
        line_width_intrinsic,
        k_correction_power_law,
        log10_nu_l_nu
    );
    Ok(())
}

pub(crate) fn add(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_group_0(m)?;
    add_group_1(m)?;
    add_group_2(m)
}
