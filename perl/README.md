# Math::RiceMath::AstroObs

Calculate airmass, refraction, extinction, magnitudes, flux densities, camera exposure times,
plate scales and observer geometry from Perl. Angles are in radians.
The module needs Perl 5.20, FFI::Platypus 2.00 and the RiceMath C library.

Download and extract a native C archive from the [release page](https://github.com/ricemath/ricemath-astro-obs/releases).
Install the Perl module when it is available on CPAN:

```sh
cpanm Math::RiceMath::AstroObs
export RICEMATH_ASTRO_OBS_LIB=/absolute/path/libricemath_astro_obs_capi.so
```

Use `.so` on Linux, `.dylib` on macOS, or `.dll` on Windows. No native library is bundled.

```perl
use strict;
use warnings;
use Math::RiceMath::AstroObs qw(airmass_plane_parallel);
printf "Zenith airmass: %.1f\n", airmass_plane_parallel(0);
```

See the [Perl guide](https://github.com/ricemath/ricemath-astro-obs/blob/HEAD/docs/perl.md) for function details.
See `LICENSE` for the MIT OR Apache-2.0 terms.

## Settings

The class `Math::RiceMath::AstroObs::Settings` holds the settings: `new`, `from_file`, `from_env`, `get`, `set`, `set_named`, `apply_yaml`, `apply_env_text`, `apply_env_var`, `yaml` (the written text), `fingerprint`, `validate`, `describe` and `copy`. `settings_from_process()` gives the settings of the process.

Each function that has a settings form in the library takes a last argument `{ settings => $settings }`. Then give only the numbers of the settings form: the selector arguments (curve, air set, convention) are not given, because the settings hold them. For example `dawes_limit( 100, { settings => $s } )`.

The layers, from the first to the last: the defaults, the file that the variable `RICEMATH_CONFIG` names, the variables `RICEMATH_ASTROOBS_*`, the calls of your program, and the settings argument of a call. The package does not look for a file in any folder. The C library reads the config text (`.yml` or `.env`); the package only reads the file and the variables. A call without the settings argument gives the same bits as before. A refused text stops with the error type of the package; the error holds the key and the line. The error is a `Math::RiceMath::AstroObs::Error`: `field` is the key and `index` is the line.

The settings option covers these C `_with` forms under their plain Perl names:
`ab_magnitude`, `flux_density_from_ab`, `st_magnitude`, `flux_density_from_st`,
`air_refractivity`, `air_wavelength_from_vacuum`, `vacuum_wavelength_from_air`,
`velocity_from_redshift`, `redshift_from_velocity`, `velocity_from_wavelength`,
`dust_extinction_ratio`, `dust_extinction_coefficient`, `dust_extinction_magnitude`,
`stellar_colour_excess`, `rayleigh_optical_depth`, `dawes_limit`,
`seeing_fwhm_fried` and `seeing_fwhm_power`.

For the `_with_u` and `_with_propagate` forms, pass the colour excess as
`{ value => $value, std_dev => $sd }` to `dust_extinction_magnitude` or
`stellar_colour_excess`, followed by `{ settings => $settings }`.
The result is a hash with `value`, `std_dev`, `gradient`, `warnings` and
`unavailable`, like the other measured calls. Wavelength stays a plain number.
The gradient has one entry for the colour excess; uncertainty of constants in
settings adds to the output deviation. There is only one measured input, so no
correlation argument is needed. Plain numeric calls still return a number.

`Math::RiceMath::AstroObs::Settings->align` reports the native block alignment
in bytes. `Math::RiceMath::AstroObs::Settings->key_count` reports the number of
settings keys. Both methods also work on an instance.
