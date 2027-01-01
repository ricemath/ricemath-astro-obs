# MATLAB and Octave

The package `ricemath.astroobs` calls the C library through MEX gateways. See the
[MATLAB and Octave guide](../docs/matlab.md) for building, installation, units,
plain functions, measured structs, and error handling.

Build the settings gateway alongside the main gateway before making a package:

```sh
CFLAGS="-std=c99 -O2 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include matlab/src/mex_settings.c target/release/libricemath_astro_obs_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_astroobs_settings_mex.mex
```

## Settings calls

Create a caller-owned settings value with
`[~, s] = ricemath_astroobs_settings('default', [])`. Change it with `set` or
`set_named`; each change returns a new value. Settings calls accept scalar real
doubles. The function name is passed without the C `_with` suffix:

| C function suffix | MATLAB call |
| --- | --- |
| `ab_magnitude_with` | `ricemath_astroobs_settings('with', s, 'ab_magnitude', ...)` |
| `air_refractivity_with` | `ricemath_astroobs_settings('with', s, 'air_refractivity', ...)` |
| `air_wavelength_from_vacuum_with` | `ricemath_astroobs_settings('with', s, 'air_wavelength_from_vacuum', ...)` |
| `dawes_limit_with` | `ricemath_astroobs_settings('with', s, 'dawes_limit', ...)` |
| `dust_extinction_coefficient_with` | `ricemath_astroobs_settings('with', s, 'dust_extinction_coefficient', ...)` |
| `dust_extinction_magnitude_with` | `ricemath_astroobs_settings('with', s, 'dust_extinction_magnitude', ...)` |
| `dust_extinction_ratio_with` | `ricemath_astroobs_settings('with', s, 'dust_extinction_ratio', ...)` |
| `flux_density_from_ab_with` | `ricemath_astroobs_settings('with', s, 'flux_density_from_ab', ...)` |
| `flux_density_from_st_with` | `ricemath_astroobs_settings('with', s, 'flux_density_from_st', ...)` |
| `rayleigh_optical_depth_with` | `ricemath_astroobs_settings('with', s, 'rayleigh_optical_depth', ...)` |
| `redshift_from_velocity_with` | `ricemath_astroobs_settings('with', s, 'redshift_from_velocity', ...)` |
| `seeing_fwhm_fried_with` | `ricemath_astroobs_settings('with', s, 'seeing_fwhm_fried', ...)` |
| `seeing_fwhm_power_with` | `ricemath_astroobs_settings('with', s, 'seeing_fwhm_power', ...)` |
| `st_magnitude_with` | `ricemath_astroobs_settings('with', s, 'st_magnitude', ...)` |
| `stellar_colour_excess_with` | `ricemath_astroobs_settings('with', s, 'stellar_colour_excess', ...)` |
| `vacuum_wavelength_from_air_with` | `ricemath_astroobs_settings('with', s, 'vacuum_wavelength_from_air', ...)` |
| `velocity_from_redshift_with` | `ricemath_astroobs_settings('with', s, 'velocity_from_redshift', ...)` |
| `velocity_from_wavelength_with` | `ricemath_astroobs_settings('with', s, 'velocity_from_wavelength', ...)` |

The AB settings calls and the plain package functions use flux density in
jansky. ST flux density is in erg/s/cm^2/angstrom. Air wavelengths
are in angstrom, dust wavelengths in micrometres, and velocities in km/s.

## Settings metadata

| C function suffix | MATLAB call | Result |
| --- | --- | --- |
| `align` | `ricemath_astroobs_settings('align', [])` | Required byte alignment of the opaque C block |
| `key_count` | `ricemath_astroobs_settings('key_count', [])` | Number of settings keys |
| `info` | `ricemath_astroobs_settings('info', [], index)` | Key metadata struct; index starts at zero |

The metadata fields are `kind`, `default_value`, `min`, `max`, `key`,
`default_name`, `unit`, `citation`, `locator`, and `text`. Kind 0 means numeric,
and kind 1 means a named set. The C API supplies all metadata. Invalid indices
raise `ricemath:astroobs:argument` or the C invalid-input error.

## Measured settings calls

Use a scalar struct `struct('value', v, 'std_dev', sd)` for the colour excess,
or a plain double for an exact input. The wavelength is exact. Both forms add
the uncertainty of the constants in `s` to the result.

| C function suffix | MATLAB call |
| --- | --- |
| `dust_extinction_magnitude_with_u` | `ricemath_astroobs_settings('with_u', s, 'dust_extinction_magnitude', wavelength_um, excess)` |
| `dust_extinction_magnitude_with_propagate` | `ricemath_astroobs_settings('with_propagate', s, 'dust_extinction_magnitude', wavelength_um, excess)` |
| `stellar_colour_excess_with_u` | `ricemath_astroobs_settings('with_u', s, 'stellar_colour_excess', excess)` |
| `stellar_colour_excess_with_propagate` | `ricemath_astroobs_settings('with_propagate', s, 'stellar_colour_excess', excess)` |

The `with_u` result has `value` and `std_dev`. The `with_propagate` result also
has `gradient` and `unavailable`, as in the package's measured calls. There is
one measured input, so correlation is the identity. A negative or nonfinite
standard deviation raises the C error. The nominal value has the bits of the
plain settings call.

The replay tests are in `tests/test_language_gaps.m`. They use the generated
spectrum data and native fixture stream; the existing settings and measured
suites run alongside them through `tests/run_tests.m`.
