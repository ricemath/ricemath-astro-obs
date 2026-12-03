"""Print the C example's results through the Python binding."""

import sys

import ricemath_astro_obs as astro

sys.stdout.write(f"airmass_spherical: {astro.airmass_spherical(1.2, 758):.12g}\n")
sys.stdout.write(f"airmass_exponential: {astro.airmass_exponential(1.2, 758):.12g}\n")
sys.stdout.write(
    f"refraction_from_apparent: {astro.refraction_from_apparent(0.5, 1.000293):.12g}\n"
)
line = astro.langley_fit([1.0, 1.5, 2.0, 2.5], [10.15, 10.225, 10.3, 10.375])
sys.stdout.write(f"langley_fit: slope {line.slope:.12g} intercept {line.intercept:.12g}\n")
sys.stdout.write(f"ab_magnitude: {astro.ab_magnitude(3631):.12g}\n")
sys.stdout.write(f"exposure_time: {astro.exposure_time(10, 100, 20, 0.01, 5, 25):.12g}\n")
sys.stdout.write(f"airmass_spherical_f32: {astro.airmass_spherical_f32(1.2, 758):.6g}\n")
try:
    astro.airmass_spherical(0.5, 0)
except astro.InvalidInputError as error:
    sys.stdout.write(
        f"error: code {error.status} kind {error.kind} {error.kind_name} "
        f"position {error.position} ({error.name})\n"
    )
