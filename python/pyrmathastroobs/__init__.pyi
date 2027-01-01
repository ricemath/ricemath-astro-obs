import enum
import os
from collections.abc import Callable, Mapping, Sequence
from typing import Final, Protocol, TypeVar, overload

class _Measured(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_M = TypeVar("_M", bound=_Measured)

__version__: Final[str]
BACKEND: Final[str]

class LibraryNotFoundError(OSError): ...

class Kind(enum.IntEnum):
    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5

class NearLimitWarning(UserWarning): ...

class AstroObsError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None
    line: int | None
    start: int | None
    end: int | None

class InvalidInputError(AstroObsError, ValueError): ...
class NoValueError(AstroObsError, ArithmeticError): ...
class NullPointerError(AstroObsError): ...
class PanicError(AstroObsError): ...
class UnknownError(AstroObsError): ...

class LineFit:
    slope: float
    intercept: float
    def __init__(self, slope: float, intercept: float) -> None: ...

@overload
def airmass_plane_parallel(zenith: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def airmass_plane_parallel(zenith: _M | float) -> _M: ...
def airmass_plane_parallel_f32(zenith: float) -> float: ...
@overload
def airmass_spherical(zenith: float, radius_ratio: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def airmass_spherical(zenith: _M | float, radius_ratio: _M | float) -> _M: ...
def airmass_spherical_f32(zenith: float, radius_ratio: float) -> float: ...
@overload
def airmass_exponential(zenith: float, radius_ratio: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def airmass_exponential(zenith: _M | float, radius_ratio: _M | float) -> _M: ...
def airmass_exponential_f32(zenith: float, radius_ratio: float) -> float: ...
@overload
def airmass_young_irvine(zenith: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def airmass_young_irvine(zenith: _M | float) -> _M: ...
def airmass_young_irvine_f32(zenith: float) -> float: ...
@overload
def airmass_hardie(zenith: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def airmass_hardie(zenith: _M | float) -> _M: ...
def airmass_hardie_f32(zenith: float) -> float: ...
@overload
def airmass_rozenberg(zenith: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def airmass_rozenberg(zenith: _M | float) -> _M: ...
def airmass_rozenberg_f32(zenith: float) -> float: ...
@overload
def airmass_kasten_young(zenith: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def airmass_kasten_young(zenith: _M | float) -> _M: ...
def airmass_kasten_young_f32(zenith: float) -> float: ...
@overload
def airmass_young(zenith: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def airmass_young(zenith: _M | float) -> _M: ...
def airmass_young_f32(zenith: float) -> float: ...
@overload
def airmass_pickering(zenith: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def airmass_pickering(zenith: _M | float) -> _M: ...
def airmass_pickering_f32(zenith: float) -> float: ...
@overload
def observed_magnitude(magnitude: float, coefficient: float, airmass: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def observed_magnitude(
    magnitude: _M | float,
    coefficient: _M | float,
    airmass: _M | float,
) -> _M: ...
def observed_magnitude_f32(magnitude: float, coefficient: float, airmass: float) -> float: ...
@overload
def extra_atmospheric_magnitude(magnitude: float, coefficient: float, airmass: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def extra_atmospheric_magnitude(
    magnitude: _M | float,
    coefficient: _M | float,
    airmass: _M | float,
) -> _M: ...
def extra_atmospheric_magnitude_f32(
    magnitude: float,
    coefficient: float,
    airmass: float,
) -> float: ...
@overload
def transmission(optical_depth: float, airmass: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transmission(optical_depth: _M | float, airmass: _M | float) -> _M: ...
def transmission_f32(optical_depth: float, airmass: float) -> float: ...
@overload
def extinction_from_optical_depth(optical_depth: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def extinction_from_optical_depth(optical_depth: _M | float) -> _M: ...
def extinction_from_optical_depth_f32(optical_depth: float) -> float: ...
@overload
def optical_depth_from_extinction(coefficient: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def optical_depth_from_extinction(coefficient: _M | float) -> _M: ...
def optical_depth_from_extinction_f32(coefficient: float) -> float: ...
def langley_fit(airmass: Sequence[float], magnitude: Sequence[float]) -> LineFit: ...
def langley_fit_f32(airmass: Sequence[float], magnitude: Sequence[float]) -> LineFit: ...
@overload
def optical_depth_power_law(  # pyright: ignore[reportOverlappingOverload]
    tau_ref: float,
    wavelength: float,
    wavelength_ref: float,
    exponent: float,
) -> float: ...
@overload
def optical_depth_power_law(
    tau_ref: _M | float,
    wavelength: _M | float,
    wavelength_ref: _M | float,
    exponent: _M | float,
) -> _M: ...
def optical_depth_power_law_f32(
    tau_ref: float,
    wavelength: float,
    wavelength_ref: float,
    exponent: float,
) -> float: ...
@overload
def angstrom_exponent(  # pyright: ignore[reportOverlappingOverload]
    tau_1: float,
    wavelength_1: float,
    tau_2: float,
    wavelength_2: float,
) -> float: ...
@overload
def angstrom_exponent(
    tau_1: _M | float,
    wavelength_1: _M | float,
    tau_2: _M | float,
    wavelength_2: _M | float,
) -> _M: ...
def angstrom_exponent_f32(
    tau_1: float,
    wavelength_1: float,
    tau_2: float,
    wavelength_2: float,
) -> float: ...
@overload
def rayleigh_optical_depth(  # pyright: ignore[reportOverlappingOverload]
    tau_ref: float,
    wavelength: float,
    wavelength_ref: float,
    pressure: float,
    pressure_ref: float,
) -> float: ...
@overload
def rayleigh_optical_depth(
    tau_ref: _M | float,
    wavelength: _M | float,
    wavelength_ref: _M | float,
    pressure: _M | float,
    pressure_ref: _M | float,
) -> _M: ...
def rayleigh_optical_depth_f32(
    tau_ref: float,
    wavelength: float,
    wavelength_ref: float,
    pressure: float,
    pressure_ref: float,
) -> float: ...
@overload
def ab_magnitude(flux_density: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def ab_magnitude(flux_density: _M | float) -> _M: ...
def ab_magnitude_f32(flux_density: float) -> float: ...
@overload
def flux_density_from_ab(magnitude: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flux_density_from_ab(magnitude: _M | float) -> _M: ...
def flux_density_from_ab_f32(magnitude: float) -> float: ...
@overload
def st_magnitude(flux_density: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def st_magnitude(flux_density: _M | float) -> _M: ...
def st_magnitude_f32(flux_density: float) -> float: ...
@overload
def flux_density_from_st(magnitude: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flux_density_from_st(magnitude: _M | float) -> _M: ...
def flux_density_from_st_f32(magnitude: float) -> float: ...
@overload
def flux_nu_from_lambda(flux_density: float, wavelength: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flux_nu_from_lambda(flux_density: _M | float, wavelength: _M | float) -> _M: ...
def flux_nu_from_lambda_f32(flux_density: float, wavelength: float) -> float: ...
@overload
def flux_lambda_from_nu(flux_density: float, wavelength: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flux_lambda_from_nu(flux_density: _M | float, wavelength: _M | float) -> _M: ...
def flux_lambda_from_nu_f32(flux_density: float, wavelength: float) -> float: ...
@overload
def zenith_distance(hour_angle: float, declination: float, latitude: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def zenith_distance(
    hour_angle: _M | float,
    declination: _M | float,
    latitude: _M | float,
) -> _M: ...
def zenith_distance_f32(hour_angle: float, declination: float, latitude: float) -> float: ...
@overload
def parallactic_angle(hour_angle: float, declination: float, latitude: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def parallactic_angle(
    hour_angle: _M | float,
    declination: _M | float,
    latitude: _M | float,
) -> _M: ...
def parallactic_angle_f32(hour_angle: float, declination: float, latitude: float) -> float: ...
@overload
def hour_angle_at_zenith_distance(zenith: float, declination: float, latitude: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def hour_angle_at_zenith_distance(
    zenith: _M | float,
    declination: _M | float,
    latitude: _M | float,
) -> _M: ...
def hour_angle_at_zenith_distance_f32(
    zenith: float,
    declination: float,
    latitude: float,
) -> float: ...
@overload
def zenith_distance_rate(hour_angle: float, declination: float, latitude: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def zenith_distance_rate(
    hour_angle: _M | float,
    declination: _M | float,
    latitude: _M | float,
) -> _M: ...
def zenith_distance_rate_f32(hour_angle: float, declination: float, latitude: float) -> float: ...
@overload
def parallactic_angle_rate(hour_angle: float, declination: float, latitude: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def parallactic_angle_rate(
    hour_angle: _M | float,
    declination: _M | float,
    latitude: _M | float,
) -> _M: ...
def parallactic_angle_rate_f32(hour_angle: float, declination: float, latitude: float) -> float: ...
@overload
def magnitude_from_flux_ratio(ratio: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def magnitude_from_flux_ratio(ratio: _M | float) -> _M: ...
def magnitude_from_flux_ratio_f32(ratio: float) -> float: ...
@overload
def flux_ratio_from_magnitude(magnitude_difference: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flux_ratio_from_magnitude(magnitude_difference: _M | float) -> _M: ...
def flux_ratio_from_magnitude_f32(magnitude_difference: float) -> float: ...
@overload
def magnitude_sum(magnitude_1: float, magnitude_2: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def magnitude_sum(magnitude_1: _M | float, magnitude_2: _M | float) -> _M: ...
def magnitude_sum_f32(magnitude_1: float, magnitude_2: float) -> float: ...
@overload
def distance_modulus(distance_pc: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def distance_modulus(distance_pc: _M | float) -> _M: ...
def distance_modulus_f32(distance_pc: float) -> float: ...
@overload
def distance_from_modulus(modulus: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def distance_from_modulus(modulus: _M | float) -> _M: ...
def distance_from_modulus_f32(modulus: float) -> float: ...
@overload
def absolute_magnitude(magnitude: float, distance_pc: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def absolute_magnitude(magnitude: _M | float, distance_pc: _M | float) -> _M: ...
def absolute_magnitude_f32(magnitude: float, distance_pc: float) -> float: ...
@overload
def magnitude_per_pixel(surface_brightness: float, pixel_area: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def magnitude_per_pixel(surface_brightness: _M | float, pixel_area: _M | float) -> _M: ...
def magnitude_per_pixel_f32(surface_brightness: float, pixel_area: float) -> float: ...
@overload
def count_rate(magnitude: float, zero_point: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def count_rate(magnitude: _M | float, zero_point: _M | float) -> _M: ...
def count_rate_f32(magnitude: float, zero_point: float) -> float: ...
def magnitude_total(magnitudes: Sequence[float]) -> float: ...
def magnitude_total_f32(magnitudes: Sequence[float]) -> float: ...
@overload
def surface_brightness(magnitude: float, pixel_area: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def surface_brightness(magnitude: _M | float, pixel_area: _M | float) -> _M: ...
def surface_brightness_f32(magnitude: float, pixel_area: float) -> float: ...
@overload
def apparent_magnitude(absolute: float, distance_pc: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def apparent_magnitude(absolute: _M | float, distance_pc: _M | float) -> _M: ...
def apparent_magnitude_f32(absolute: float, distance_pc: float) -> float: ...
@overload
def magnitude_error_from_snr(snr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def magnitude_error_from_snr(snr: _M | float) -> _M: ...
def magnitude_error_from_snr_f32(snr: float) -> float: ...
@overload
def plate_scale(focal_length: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def plate_scale(focal_length: _M | float) -> _M: ...
def plate_scale_f32(focal_length: float) -> float: ...
@overload
def angular_size(size: float, focal_length: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_size(size: _M | float, focal_length: _M | float) -> _M: ...
def angular_size_f32(size: float, focal_length: float) -> float: ...
@overload
def size_from_angle(angle: float, focal_length: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def size_from_angle(angle: _M | float, focal_length: _M | float) -> _M: ...
def size_from_angle_f32(angle: float, focal_length: float) -> float: ...
@overload
def focal_plane_angle(offset: float, focal_length: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def focal_plane_angle(offset: _M | float, focal_length: _M | float) -> _M: ...
def focal_plane_angle_f32(offset: float, focal_length: float) -> float: ...
@overload
def focal_plane_offset(angle: float, focal_length: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def focal_plane_offset(angle: _M | float, focal_length: _M | float) -> _M: ...
def focal_plane_offset_f32(angle: float, focal_length: float) -> float: ...
@overload
def diffraction_limit(wavelength: float, aperture: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def diffraction_limit(wavelength: _M | float, aperture: _M | float) -> _M: ...
def diffraction_limit_f32(wavelength: float, aperture: float) -> float: ...
@overload
def dawes_limit(aperture: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def dawes_limit(aperture: _M | float) -> _M: ...
def dawes_limit_f32(aperture: float) -> float: ...
@overload
def seeing_fwhm_fried(wavelength: float, r0: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def seeing_fwhm_fried(wavelength: _M | float, r0: _M | float) -> _M: ...
def seeing_fwhm_fried_f32(wavelength: float, r0: float) -> float: ...
@overload
def seeing_fwhm_power(fwhm_ref: float, wavelength: float, reference_wavelength: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def seeing_fwhm_power(
    fwhm_ref: _M | float,
    wavelength: _M | float,
    reference_wavelength: _M | float,
) -> _M: ...
def seeing_fwhm_power_f32(
    fwhm_ref: float,
    wavelength: float,
    reference_wavelength: float,
) -> float: ...
@overload
def refraction_from_apparent(apparent_zenith: float, index: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def refraction_from_apparent(apparent_zenith: _M | float, index: _M | float) -> _M: ...
def refraction_from_apparent_f32(apparent_zenith: float, index: float) -> float: ...
@overload
def refraction_from_true(true_zenith: float, index: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def refraction_from_true(true_zenith: _M | float, index: _M | float) -> _M: ...
def refraction_from_true_f32(true_zenith: float, index: float) -> float: ...
@overload
def differential_refraction(true_zenith: float, index_1: float, index_2: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def differential_refraction(
    true_zenith: _M | float,
    index_1: _M | float,
    index_2: _M | float,
) -> _M: ...
def differential_refraction_f32(true_zenith: float, index_1: float, index_2: float) -> float: ...
@overload
def refraction_tan_series(apparent_zenith: float, a: float, b: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def refraction_tan_series(apparent_zenith: _M | float, a: _M | float, b: _M | float) -> _M: ...
def refraction_tan_series_f32(apparent_zenith: float, a: float, b: float) -> float: ...
@overload
def refraction_shell_from_apparent(  # pyright: ignore[reportOverlappingOverload]
    apparent_zenith: float,
    index: float,
    radius_ratio: float,
) -> float: ...
@overload
def refraction_shell_from_apparent(
    apparent_zenith: _M | float,
    index: _M | float,
    radius_ratio: _M | float,
) -> _M: ...
def refraction_shell_from_apparent_f32(
    apparent_zenith: float,
    index: float,
    radius_ratio: float,
) -> float: ...
@overload
def refraction_shell_from_true(true_zenith: float, index: float, radius_ratio: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def refraction_shell_from_true(
    true_zenith: _M | float,
    index: _M | float,
    radius_ratio: _M | float,
) -> _M: ...
def refraction_shell_from_true_f32(
    true_zenith: float,
    index: float,
    radius_ratio: float,
) -> float: ...
@overload
def signal_to_noise(  # pyright: ignore[reportOverlappingOverload]
    source_rate: float,
    sky_rate: float,
    dark_rate: float,
    read_noise: float,
    pixels: float,
    exposure: float,
) -> float: ...
@overload
def signal_to_noise(
    source_rate: _M | float,
    sky_rate: _M | float,
    dark_rate: _M | float,
    read_noise: _M | float,
    pixels: _M | float,
    exposure: _M | float,
) -> _M: ...
def signal_to_noise_f32(
    source_rate: float,
    sky_rate: float,
    dark_rate: float,
    read_noise: float,
    pixels: float,
    exposure: float,
) -> float: ...
@overload
def exposure_time(  # pyright: ignore[reportOverlappingOverload]
    snr: float,
    source_rate: float,
    sky_rate: float,
    dark_rate: float,
    read_noise: float,
    pixels: float,
) -> float: ...
@overload
def exposure_time(
    snr: _M | float,
    source_rate: _M | float,
    sky_rate: _M | float,
    dark_rate: _M | float,
    read_noise: _M | float,
    pixels: _M | float,
) -> _M: ...
def exposure_time_f32(
    snr: float,
    source_rate: float,
    sky_rate: float,
    dark_rate: float,
    read_noise: float,
    pixels: float,
) -> float: ...
@overload
def limiting_source_rate(  # pyright: ignore[reportOverlappingOverload]
    snr: float,
    exposure: float,
    sky_rate: float,
    dark_rate: float,
    read_noise: float,
    pixels: float,
) -> float: ...
@overload
def limiting_source_rate(
    snr: _M | float,
    exposure: _M | float,
    sky_rate: _M | float,
    dark_rate: _M | float,
    read_noise: _M | float,
    pixels: _M | float,
) -> _M: ...
def limiting_source_rate_f32(
    snr: float,
    exposure: float,
    sky_rate: float,
    dark_rate: float,
    read_noise: float,
    pixels: float,
) -> float: ...
@overload
def signal_to_noise_ccd(  # pyright: ignore[reportOverlappingOverload]
    source_rate: float,
    sky_rate: float,
    dark_rate: float,
    read_noise: float,
    digitization_noise: float,
    pixels: float,
    sky_pixels: float,
    exposure: float,
) -> float: ...
@overload
def signal_to_noise_ccd(
    source_rate: _M | float,
    sky_rate: _M | float,
    dark_rate: _M | float,
    read_noise: _M | float,
    digitization_noise: _M | float,
    pixels: _M | float,
    sky_pixels: _M | float,
    exposure: _M | float,
) -> _M: ...
def signal_to_noise_ccd_f32(
    source_rate: float,
    sky_rate: float,
    dark_rate: float,
    read_noise: float,
    digitization_noise: float,
    pixels: float,
    sky_pixels: float,
    exposure: float,
) -> float: ...
@overload
def exposure_time_ccd(  # pyright: ignore[reportOverlappingOverload]
    snr: float,
    source_rate: float,
    sky_rate: float,
    dark_rate: float,
    read_noise: float,
    digitization_noise: float,
    pixels: float,
    sky_pixels: float,
) -> float: ...
@overload
def exposure_time_ccd(
    snr: _M | float,
    source_rate: _M | float,
    sky_rate: _M | float,
    dark_rate: _M | float,
    read_noise: _M | float,
    digitization_noise: _M | float,
    pixels: _M | float,
    sky_pixels: _M | float,
) -> _M: ...
def exposure_time_ccd_f32(
    snr: float,
    source_rate: float,
    sky_rate: float,
    dark_rate: float,
    read_noise: float,
    digitization_noise: float,
    pixels: float,
    sky_pixels: float,
) -> float: ...
@overload
def limiting_source_rate_ccd(  # pyright: ignore[reportOverlappingOverload]
    snr: float,
    exposure: float,
    sky_rate: float,
    dark_rate: float,
    read_noise: float,
    digitization_noise: float,
    pixels: float,
    sky_pixels: float,
) -> float: ...
@overload
def limiting_source_rate_ccd(
    snr: _M | float,
    exposure: _M | float,
    sky_rate: _M | float,
    dark_rate: _M | float,
    read_noise: _M | float,
    digitization_noise: _M | float,
    pixels: _M | float,
    sky_pixels: _M | float,
) -> _M: ...
def limiting_source_rate_ccd_f32(
    snr: float,
    exposure: float,
    sky_rate: float,
    dark_rate: float,
    read_noise: float,
    digitization_noise: float,
    pixels: float,
    sky_pixels: float,
) -> float: ...
@overload
def ozone_column_from_dobson(dobson: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def ozone_column_from_dobson(dobson: _M | float) -> _M: ...
def ozone_column_from_dobson_f32(dobson: float) -> float: ...
@overload
def ozone_optical_depth(cross_section: float, dobson: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def ozone_optical_depth(cross_section: _M | float, dobson: _M | float) -> _M: ...
def ozone_optical_depth_f32(cross_section: float, dobson: float) -> float: ...
@overload
def ozone_extinction_magnitude(optical_depth: float, airmass: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def ozone_extinction_magnitude(optical_depth: _M | float, airmass: _M | float) -> _M: ...
def ozone_extinction_magnitude_f32(optical_depth: float, airmass: float) -> float: ...
def ozone_cross_section_interpolated(
    wavelengths: Sequence[float],
    cross_sections: Sequence[float],
    wavelength: float,
) -> float: ...
def ozone_cross_section_interpolated_f32(
    wavelengths: Sequence[float],
    cross_sections: Sequence[float],
    wavelength: float,
) -> float: ...
def ozone_optical_depth_from_table(
    wavelengths: Sequence[float],
    cross_sections: Sequence[float],
    wavelength: float,
    dobson: float,
) -> float: ...
def ozone_optical_depth_from_table_f32(
    wavelengths: Sequence[float],
    cross_sections: Sequence[float],
    wavelength: float,
    dobson: float,
) -> float: ...
def dust_extinction_ratio(curve: int, wavelength_um: float, r_v: float) -> float: ...
def dust_extinction_coefficient(curve: int, wavelength_um: float, r_v: float) -> float: ...
def dust_extinction_magnitude(
    curve: int,
    wavelength_um: float,
    r_v: float,
    colour_excess: float,
) -> float: ...
@overload
def flux_corrected_for_extinction(flux: float, extinction_magnitude: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def flux_corrected_for_extinction(flux: _M | float, extinction_magnitude: _M | float) -> _M: ...
@overload
def colour_excess_from_line_ratio(  # pyright: ignore[reportOverlappingOverload]
    observed_ratio: float,
    intrinsic_ratio: float,
    k_numerator: float,
    k_denominator: float,
) -> float: ...
@overload
def colour_excess_from_line_ratio(
    observed_ratio: _M | float,
    intrinsic_ratio: _M | float,
    k_numerator: _M | float,
    k_denominator: _M | float,
) -> _M: ...
@overload
def stellar_colour_excess(nebular_colour_excess: float, stellar_to_nebular: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def stellar_colour_excess(
    nebular_colour_excess: _M | float,
    stellar_to_nebular: _M | float,
) -> _M: ...
def air_refractivity(air_set: int, vacuum_wavelength: float) -> float: ...
def air_wavelength_from_vacuum(air_set: int, vacuum_wavelength: float) -> float: ...
def vacuum_wavelength_from_air(air_set: int, air_wavelength: float) -> float: ...
def velocity_from_redshift(convention: int, redshift: float) -> float: ...
def redshift_from_velocity(convention: int, velocity_km_s: float) -> float: ...
def velocity_from_wavelength(
    convention: int,
    wavelength: float,
    rest_wavelength: float,
) -> float: ...
@overload
def line_width_km_s(width: float, wavelength: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def line_width_km_s(width: _M | float, wavelength: _M | float) -> _M: ...
@overload
def line_width_intrinsic(observed_width: float, instrumental_width: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def line_width_intrinsic(observed_width: _M | float, instrumental_width: _M | float) -> _M: ...
@overload
def k_correction_power_law(redshift: float, spectral_index: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def k_correction_power_law(redshift: _M | float, spectral_index: _M | float) -> _M: ...
@overload
def log10_nu_l_nu(  # pyright: ignore[reportOverlappingOverload]
    flux_density_jy: float,
    wavelength: float,
    luminosity_distance_pc: float,
) -> float: ...
@overload
def log10_nu_l_nu(
    flux_density_jy: _M | float,
    wavelength: _M | float,
    luminosity_distance_pc: _M | float,
) -> _M: ...
