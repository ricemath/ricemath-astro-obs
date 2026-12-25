"""Load the C library and declare its functions for ctypes."""

import ctypes
import importlib.util
import os
import sys
from pathlib import Path

from ._types import LibraryNotFoundError

ENV = "RICEMATH_ASTRO_OBS_LIB"
ROOT = Path(__file__).resolve().parents[2]
SUFFIX = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
NAME = {
    "darwin": "libricemath_astro_obs_capi.dylib",
    "win32": "ricemath_astro_obs_capi.dll",
}.get(sys.platform, f"libricemath_astro_obs_capi{SUFFIX}")
BUNDLED = Path(__file__).resolve().parent / "_lib" / NAME
DEFAULT = ROOT / "target" / "release" / NAME

# Argument kinds: d scalar of the lane type, p const array pointer, n size_t length,
# o scalar output pointer, l line fit output pointer, e detail pointer. In export order.
_COUNTS = """
airmass_plane_parallel:1 airmass_spherical:2 airmass_exponential:2
airmass_young_irvine:1 airmass_hardie:1 airmass_rozenberg:1 airmass_kasten_young:1 airmass_young:1 airmass_pickering:1
refraction_from_apparent:2 refraction_from_true:2 differential_refraction:3
refraction_tan_series:3 zenith_distance:3 parallactic_angle:3
hour_angle_at_zenith_distance:3 observed_magnitude:3 extra_atmospheric_magnitude:3
transmission:2 extinction_from_optical_depth:1 optical_depth_from_extinction:1
magnitude_from_flux_ratio:1 flux_ratio_from_magnitude:1 magnitude_sum:2 distance_modulus:1
distance_from_modulus:1 absolute_magnitude:2 magnitude_per_pixel:2 count_rate:2
ab_magnitude:1 flux_density_from_ab:1 st_magnitude:1 flux_density_from_st:1
flux_nu_from_lambda:2 flux_lambda_from_nu:2 plate_scale:1 angular_size:2 size_from_angle:2
focal_plane_angle:2 focal_plane_offset:2 diffraction_limit:2 signal_to_noise:6
exposure_time:6 limiting_source_rate:6
"""
_LATER = "optical_depth_power_law:4 angstrom_exponent:4 rayleigh_optical_depth:5"
_RATES = "zenith_distance_rate:3 parallactic_angle_rate:3"
_SEEING = "dawes_limit:1 seeing_fwhm_fried:2 seeing_fwhm_power:3"


def _scalars(text: str) -> dict[str, str]:
    pairs = (item.split(":") for item in text.split())
    return {name: "d" * int(count) + "oe" for name, count in pairs}


PROTOTYPES: dict[str, str] = {
    **_scalars("ozone_column_from_dobson:1 ozone_optical_depth:2 ozone_extinction_magnitude:2"),
    "ozone_cross_section_interpolated": "pnpndoe",
    "ozone_optical_depth_from_table": "pnpnddoe",
    **_scalars(_COUNTS),
    "langley_fit": "pnpnle",
    "magnitude_total": "pnoe",
    **_scalars(
        "surface_brightness:2 apparent_magnitude:2 magnitude_error_from_snr:1 "
        "refraction_shell_from_apparent:3 refraction_shell_from_true:3 "
        "signal_to_noise_ccd:8 exposure_time_ccd:8 limiting_source_rate_ccd:8"
    ),
    **_scalars(_LATER),
    **_scalars(_RATES),
    **_scalars(_SEEING),
}


# Dust and spectrum exports: double only. `i` is the int32 selector (curve, air set or convention).
DOUBLE_ONLY: dict[str, str] = {
    "dust_extinction_ratio": "iddoe",
    "dust_extinction_coefficient": "iddoe",
    "dust_extinction_magnitude": "idddoe",
    "flux_corrected_for_extinction": "ddoe",
    "colour_excess_from_line_ratio": "ddddoe",
    "stellar_colour_excess": "ddoe",
    "air_refractivity": "idoe",
    "air_wavelength_from_vacuum": "idoe",
    "vacuum_wavelength_from_air": "idoe",
    "velocity_from_redshift": "idoe",
    "redshift_from_velocity": "idoe",
    "velocity_from_wavelength": "iddoe",
    "line_width_km_s": "ddoe",
    "line_width_intrinsic": "ddoe",
    "k_correction_power_law": "ddoe",
    "log10_nu_l_nu": "dddoe",
}


class Detail(ctypes.Structure):
    """Mirror of rm_astroobs_error_detail."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


class LineFit64(ctypes.Structure):
    """Mirror of rm_astroobs_line_fit."""

    _fields_ = (("slope", ctypes.c_double), ("intercept", ctypes.c_double))


class LineFit32(ctypes.Structure):
    """Mirror of rm_astroobs_line_fit_f32."""

    _fields_ = (("slope", ctypes.c_float), ("intercept", ctypes.c_float))


LANES = ((ctypes.c_double, LineFit64, ""), (ctypes.c_float, LineFit32, "_f32"))


def _module_file() -> Path | None:
    """Return the file of the pyo3 module without importing it, or None when there is none."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> ctypes.CDLL:
    """Open the C library: environment, wheel copy, release build, then the pyo3 module file."""
    given = os.environ.get(ENV)
    module = _module_file()
    if given:
        path = Path(given)
    elif BUNDLED.is_file():
        path = BUNDLED
    elif DEFAULT.is_file():
        path = DEFAULT
    else:
        path = module if module is not None else DEFAULT
    if not path.is_file():
        message = (
            f"C library not found: {ENV}={given!r}, installed wheel copy {BUNDLED}, "
            f"default {DEFAULT}, pyo3 module file {module}"
        )
        raise LibraryNotFoundError(message)
    return ctypes.CDLL(str(path))


def _declare(lib: ctypes.CDLL) -> None:
    """Set the argument and result types of every function of PROTOTYPES, and the fixed ones."""
    for scalar, line, suffix in LANES:
        kinds = {
            "d": scalar,
            "p": ctypes.POINTER(scalar),
            "n": ctypes.c_size_t,
            "o": ctypes.POINTER(scalar),
            "l": ctypes.POINTER(line),
            "e": ctypes.POINTER(Detail),
        }
        for name, letters in PROTOTYPES.items():
            function = getattr(lib, f"rm_astroobs_{name}{suffix}")
            function.argtypes = [kinds[letter] for letter in letters]
            function.restype = ctypes.c_int32
    scalar = ctypes.c_double
    for name, letters in DOUBLE_ONLY.items():
        function = getattr(lib, f"rm_astroobs_{name}")
        function.argtypes = [
            ctypes.c_int32
            if letter == "i"
            else ctypes.POINTER(scalar)
            if letter == "o"
            else ctypes.POINTER(Detail)
            if letter == "e"
            else scalar
            for letter in letters
        ]
        function.restype = ctypes.c_int32
    lib.rm_astroobs_error_kind.argtypes = [ctypes.c_int32]
    lib.rm_astroobs_error_kind.restype = ctypes.c_int32
    lib.rm_astroobs_error_kind_name.argtypes = [ctypes.c_int32]
    lib.rm_astroobs_error_kind_name.restype = ctypes.c_char_p
    lib.rm_astroobs_version.argtypes = []
    lib.rm_astroobs_version.restype = ctypes.c_char_p


LIB = load()
_declare(LIB)


def version() -> str:
    """Return the version string of the C library."""
    return (LIB.rm_astroobs_version() or b"").decode("ascii")
