"""The public functions, built from one table by one factory."""

import ctypes
import inspect
from collections.abc import Callable, Sequence

from ._errors import check
from ._native import DOUBLE_ONLY, LANES, LIB, Detail
from ._types import LineFit

# Public function: parameter names in C order.
_TABLE = """
ozone_column_from_dobson: dobson
ozone_optical_depth: cross_section dobson
ozone_extinction_magnitude: optical_depth airmass
ozone_cross_section_interpolated: wavelengths cross_sections wavelength
ozone_optical_depth_from_table: wavelengths cross_sections wavelength dobson
airmass_plane_parallel: zenith
airmass_spherical: zenith radius_ratio
airmass_exponential: zenith radius_ratio
airmass_young_irvine: zenith
airmass_hardie: zenith
airmass_rozenberg: zenith
airmass_kasten_young: zenith
airmass_young: zenith
airmass_pickering: zenith
observed_magnitude: magnitude coefficient airmass
extra_atmospheric_magnitude: magnitude coefficient airmass
transmission: optical_depth airmass
extinction_from_optical_depth: optical_depth
optical_depth_from_extinction: coefficient
langley_fit: airmass magnitude
optical_depth_power_law: tau_ref wavelength wavelength_ref exponent
angstrom_exponent: tau_1 wavelength_1 tau_2 wavelength_2
rayleigh_optical_depth: tau_ref wavelength wavelength_ref pressure pressure_ref
ab_magnitude: flux_density
flux_density_from_ab: magnitude
st_magnitude: flux_density
flux_density_from_st: magnitude
flux_nu_from_lambda: flux_density wavelength
flux_lambda_from_nu: flux_density wavelength
zenith_distance: hour_angle declination latitude
parallactic_angle: hour_angle declination latitude
hour_angle_at_zenith_distance: zenith declination latitude
zenith_distance_rate: hour_angle declination latitude
parallactic_angle_rate: hour_angle declination latitude
magnitude_from_flux_ratio: ratio
flux_ratio_from_magnitude: magnitude_difference
magnitude_sum: magnitude_1 magnitude_2
distance_modulus: distance_pc
distance_from_modulus: modulus
absolute_magnitude: magnitude distance_pc
magnitude_per_pixel: surface_brightness pixel_area
count_rate: magnitude zero_point
magnitude_total: magnitudes
surface_brightness: magnitude pixel_area
apparent_magnitude: absolute distance_pc
magnitude_error_from_snr: snr
plate_scale: focal_length
angular_size: size focal_length
size_from_angle: angle focal_length
focal_plane_angle: offset focal_length
focal_plane_offset: angle focal_length
diffraction_limit: wavelength aperture
dawes_limit: aperture
seeing_fwhm_fried: wavelength r0
seeing_fwhm_power: fwhm_ref wavelength reference_wavelength
refraction_from_apparent: apparent_zenith index
refraction_from_true: true_zenith index
differential_refraction: true_zenith index_1 index_2
refraction_tan_series: apparent_zenith a b
refraction_shell_from_apparent: apparent_zenith index radius_ratio
refraction_shell_from_true: true_zenith index radius_ratio
signal_to_noise: source_rate sky_rate dark_rate read_noise pixels exposure
exposure_time: snr source_rate sky_rate dark_rate read_noise pixels
limiting_source_rate: snr exposure sky_rate dark_rate read_noise pixels
signal_to_noise_ccd: source_rate sky_rate dark_rate read_noise \
digitization_noise pixels sky_pixels exposure
exposure_time_ccd: snr source_rate sky_rate dark_rate read_noise \
digitization_noise pixels sky_pixels
limiting_source_rate_ccd: snr exposure sky_rate dark_rate read_noise \
digitization_noise pixels sky_pixels
"""

# Dust and spectrum functions: parameter names in C order; the selectors are whole numbers.
_DOUBLE_ONLY_TABLE = """
dust_extinction_ratio: curve wavelength_um r_v
dust_extinction_coefficient: curve wavelength_um r_v
dust_extinction_magnitude: curve wavelength_um r_v colour_excess
flux_corrected_for_extinction: flux extinction_magnitude
colour_excess_from_line_ratio: observed_ratio intrinsic_ratio k_numerator k_denominator
stellar_colour_excess: nebular_colour_excess stellar_to_nebular
air_refractivity: air_set vacuum_wavelength
air_wavelength_from_vacuum: air_set vacuum_wavelength
vacuum_wavelength_from_air: air_set air_wavelength
velocity_from_redshift: convention redshift
redshift_from_velocity: convention velocity_km_s
velocity_from_wavelength: convention wavelength rest_wavelength
line_width_km_s: width wavelength
line_width_intrinsic: observed_width instrumental_width
k_correction_power_law: redshift spectral_index
log10_nu_l_nu: flux_density_jy wavelength luminosity_distance_pc
"""
_SELECTORS = {"curve", "air_set", "convention"}


def _make(name: str, params: Sequence[str], lane: int) -> Callable[..., float | LineFit]:
    scalar, line, suffix = LANES[lane]
    function = getattr(LIB, f"rm_astroobs_{name}{suffix}")
    array = name in {"langley_fit", "magnitude_total"}
    fit = name == "langley_fit"
    kinds = Sequence[float] if array else float
    signature = inspect.Signature(
        [
            inspect.Parameter(
                p,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=int
                if p in _SELECTORS
                else Sequence[float]
                if p in {"wavelengths", "cross_sections"}
                else kinds,
            )
            for p in params
        ],
        return_annotation=LineFit if fit else float,
    )

    def call(*args: object, **kwargs: object) -> float | LineFit:
        values = signature.bind(*args, **kwargs).arguments.values()
        detail = Detail()
        if name in {
            "ozone_cross_section_interpolated",
            "ozone_optical_depth_from_table",
        }:
            x, y, *tail = values
            x = (scalar * len(x))(*x)
            y = (scalar * len(y))(*y)
            out = scalar()
            check(
                function(x, len(x), y, len(y), *tail, ctypes.byref(out), ctypes.byref(detail)),
                detail,
            )
            return out.value
        if array:
            arrays = [(scalar * len(v))(*v) for v in values]  # type: ignore[call-overload]
            if not fit:
                out = scalar()
                check(
                    function(
                        arrays[0],
                        len(arrays[0]),
                        ctypes.byref(out),
                        ctypes.byref(detail),
                    ),
                    detail,
                )
                return out.value
            out = line()
            code = function(
                arrays[0],
                len(arrays[0]),
                arrays[1],
                len(arrays[1]),
                ctypes.byref(out),
                ctypes.byref(detail),
            )
            check(code, detail)
            return LineFit(out.slope, out.intercept)
        out = scalar()
        check(function(*values, ctypes.byref(out), ctypes.byref(detail)), detail)
        return out.value

    call.__name__ = call.__qualname__ = name + suffix
    call.__doc__ = f"C function rm_astroobs_{name}{suffix}; see docs/c-api.md."
    vars(call)["__signature__"] = signature
    return call


FUNCTIONS: dict[str, Callable[..., float | LineFit]] = {}
for _row in _TABLE.strip().splitlines():
    _name, _params = _row.split(":")
    for _lane in range(len(LANES)):
        _function = _make(_name, _params.split(), _lane)
        FUNCTIONS[_function.__name__] = _function
for _row in _DOUBLE_ONLY_TABLE.strip().splitlines():
    _name, _params = _row.split(":")
    assert _name in DOUBLE_ONLY
    _function = _make(_name, _params.split(), 0)
    FUNCTIONS[_function.__name__] = _function
