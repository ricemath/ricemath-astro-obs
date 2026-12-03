"""The public functions, built from one table by one factory."""

import ctypes
import dataclasses
import inspect
from collections.abc import Callable, Sequence

from ._errors import check
from ._native import LANES, LIB, Detail

# Public function: parameter names in C order.
_TABLE = """
airmass_plane_parallel: zenith
airmass_spherical: zenith radius_ratio
airmass_exponential: zenith radius_ratio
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
"""


@dataclasses.dataclass(frozen=True)
class LineFit:
    """Fitted line, magnitude = intercept + slope * airmass."""

    slope: float
    intercept: float


def _make(name: str, params: list[str], lane: int) -> Callable[..., float | LineFit]:
    scalar, line, suffix = LANES[lane]
    function = getattr(LIB, f"rm_astroobs_{name}{suffix}")
    array = name == "langley_fit"
    kinds = Sequence[float] if array else float
    signature = inspect.Signature(
        [
            inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=kinds)
            for p in params
        ],
        return_annotation=LineFit if array else float,
    )

    def call(*args: object, **kwargs: object) -> float | LineFit:
        values = signature.bind(*args, **kwargs).arguments.values()
        detail = Detail()
        if array:
            arrays = [(scalar * len(v))(*v) for v in values]  # type: ignore[call-overload]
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
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


FUNCTIONS: dict[str, Callable[..., float | LineFit]] = {}
for _row in _TABLE.strip().splitlines():
    _name, _params = _row.split(":")
    for _lane in range(len(LANES)):
        _function = _make(_name, _params.split(), _lane)
        FUNCTIONS[_function.__name__] = _function
