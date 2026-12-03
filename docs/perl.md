# Perl binding

## Status

`Math::RiceMath::AstroObs` lives in `perl/lib/`. Version 0.1.0 is not on CPAN.
No native library is bundled. Runtime requirements are Perl 5.20 or newer and
FFI::Platypus 2.00 or newer. Tests use Test2::V0; distribution checks otherwise
use Perl core modules. Nothing is published by the build or tests.

## Why this route

FFI::Platypus calls the existing C library without a compiled Perl extension or
another implementation of the formulas. The Rust core computes every result.
The binding declares argument types, owns output and error buffers, and converts
nonzero status codes to error objects. See [the C API guide](c-api.md).

## Setup

From the repository root, with runtime dependencies already installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-astro-obs-capi
perl -Iperl/lib perl/examples/example.pl
```

The default library is `target/release/libricemath_astro_obs_capi.so` on Linux
or `target/release/libricemath_astro_obs_capi.dylib` on macOS, relative to the
checkout. Set `RICEMATH_ASTRO_OBS_LIB` before the first computing call to select
another build. Use an absolute path, especially for installed Perl modules:

```sh
RICEMATH_ASTRO_OBS_LIB=/absolute/path/libricemath_astro_obs_capi.so perl -Iperl/lib perl/examples/example.pl
```

`-Iperl/lib` locates Perl modules; the environment variable selects the native
library. Loading is lazy: importing the module alone does not load the library.
To install Perl modules locally, run `perl Makefile.PL`, `make`, `make test`,
and `make install` from `perl/`. Set the native-library override for tests.
These steps do not build or package the C library.

## API

Functions are optional exports. Import the required names with
`use Math::RiceMath::AstroObs qw(airmass_spherical langley_fit);`.
Arguments are positional. Plain names call f64; `_f32` names round inputs to
C float and widen the f32 result to a Perl number. Use a Perl with double-precision
numeric storage to preserve all f64 result bits.

Scalar functions return a number. `langley_fit` and `langley_fit_f32` take two
array references of equal length with at least two points, and return a hash
reference with `slope` and `intercept`. `magnitude_total` and `magnitude_total_f32`
take one nonempty array reference. The binding supplies C lengths and pointers.

Angles are radians; magnitudes are mag. Airmass and radius ratios are dimensionless.
AB flux densities use Jy; ST flux densities use erg s^-1 cm^-2 Å^-1.
Flux-conversion wavelengths use Å; extinction wavelength and pressure ratios use
consistent caller units. Distances use parsecs. Pixel area matches the solid-angle
unit of surface brightness, usually arcsec². Geometry lengths share one unit;
diffraction wavelength and aperture share one unit. Plate scale is rad/length.
CCD source rate is total electrons/time; sky and dark rates are electrons/pixel/time;
noise is rms electrons/pixel. Exposure uses the chosen time unit; pixel counts are
dimensionless. Angular rates are radians per radian of westward hour angle;
multiply by the hour-angle rate to obtain radians/time.
See [the C function units](c-api.md#functions-and-units) and
[the Rust input rules](../README.md#errors-input-rules-and-float-types) for domains.

The table names every member of `@EXPORT_OK`. Arguments apply to both precisions.

| Perl functions | Arguments in order | Result |
|---|---|---|
| `airmass_plane_parallel`, `airmass_plane_parallel_f32` | `zenith` | Number |
| `airmass_spherical`, `airmass_spherical_f32` | `zenith, radius_ratio` | Number |
| `airmass_exponential`, `airmass_exponential_f32` | `zenith, radius_ratio` | Number |
| `observed_magnitude`, `observed_magnitude_f32` | `magnitude, coefficient, airmass` | Number |
| `extra_atmospheric_magnitude`, `extra_atmospheric_magnitude_f32` | `magnitude, coefficient, airmass` | Number |
| `transmission`, `transmission_f32` | `optical_depth, airmass` | Number |
| `extinction_from_optical_depth`, `extinction_from_optical_depth_f32` | `optical_depth` | Number |
| `optical_depth_from_extinction`, `optical_depth_from_extinction_f32` | `coefficient` | Number |
| `langley_fit`, `langley_fit_f32` | `airmass, magnitude` | Hash reference: `slope`, `intercept` |
| `optical_depth_power_law`, `optical_depth_power_law_f32` | `tau_ref, wavelength, wavelength_ref, exponent` | Number |
| `angstrom_exponent`, `angstrom_exponent_f32` | `tau_1, wavelength_1, tau_2, wavelength_2` | Number |
| `rayleigh_optical_depth`, `rayleigh_optical_depth_f32` | `tau_ref, wavelength, wavelength_ref, pressure, pressure_ref` | Number |
| `ab_magnitude`, `ab_magnitude_f32` | `flux_density` | Number |
| `flux_density_from_ab`, `flux_density_from_ab_f32` | `magnitude` | Number |
| `st_magnitude`, `st_magnitude_f32` | `flux_density` | Number |
| `flux_density_from_st`, `flux_density_from_st_f32` | `magnitude` | Number |
| `flux_nu_from_lambda`, `flux_nu_from_lambda_f32` | `flux_density, wavelength` | Number |
| `flux_lambda_from_nu`, `flux_lambda_from_nu_f32` | `flux_density, wavelength` | Number |
| `zenith_distance`, `zenith_distance_f32` | `hour_angle, declination, latitude` | Number |
| `parallactic_angle`, `parallactic_angle_f32` | `hour_angle, declination, latitude` | Number |
| `hour_angle_at_zenith_distance`, `hour_angle_at_zenith_distance_f32` | `zenith, declination, latitude` | Number |
| `zenith_distance_rate`, `zenith_distance_rate_f32` | `hour_angle, declination, latitude` | Number |
| `parallactic_angle_rate`, `parallactic_angle_rate_f32` | `hour_angle, declination, latitude` | Number |
| `magnitude_from_flux_ratio`, `magnitude_from_flux_ratio_f32` | `ratio` | Number |
| `flux_ratio_from_magnitude`, `flux_ratio_from_magnitude_f32` | `magnitude_difference` | Number |
| `magnitude_sum`, `magnitude_sum_f32` | `magnitude_1, magnitude_2` | Number |
| `distance_modulus`, `distance_modulus_f32` | `distance_pc` | Number |
| `distance_from_modulus`, `distance_from_modulus_f32` | `modulus` | Number |
| `absolute_magnitude`, `absolute_magnitude_f32` | `magnitude, distance_pc` | Number |
| `magnitude_per_pixel`, `magnitude_per_pixel_f32` | `surface_brightness, pixel_area` | Number |
| `count_rate`, `count_rate_f32` | `magnitude, zero_point` | Number |
| `magnitude_total`, `magnitude_total_f32` | `magnitudes` | Number |
| `surface_brightness`, `surface_brightness_f32` | `magnitude, pixel_area` | Number |
| `apparent_magnitude`, `apparent_magnitude_f32` | `absolute, distance_pc` | Number |
| `magnitude_error_from_snr`, `magnitude_error_from_snr_f32` | `snr` | Number |
| `plate_scale`, `plate_scale_f32` | `focal_length` | Number |
| `angular_size`, `angular_size_f32` | `size, focal_length` | Number |
| `size_from_angle`, `size_from_angle_f32` | `angle, focal_length` | Number |
| `focal_plane_angle`, `focal_plane_angle_f32` | `offset, focal_length` | Number |
| `focal_plane_offset`, `focal_plane_offset_f32` | `angle, focal_length` | Number |
| `diffraction_limit`, `diffraction_limit_f32` | `wavelength, aperture` | Number |
| `refraction_from_apparent`, `refraction_from_apparent_f32` | `apparent_zenith, index` | Number |
| `refraction_from_true`, `refraction_from_true_f32` | `true_zenith, index` | Number |
| `differential_refraction`, `differential_refraction_f32` | `true_zenith, index_1, index_2` | Number |
| `refraction_tan_series`, `refraction_tan_series_f32` | `apparent_zenith, a, b` | Number |
| `refraction_shell_from_apparent`, `refraction_shell_from_apparent_f32` | `apparent_zenith, index, radius_ratio` | Number |
| `refraction_shell_from_true`, `refraction_shell_from_true_f32` | `true_zenith, index, radius_ratio` | Number |
| `signal_to_noise`, `signal_to_noise_f32` | `source_rate, sky_rate, dark_rate, read_noise, pixels, exposure` | Number |
| `exposure_time`, `exposure_time_f32` | `snr, source_rate, sky_rate, dark_rate, read_noise, pixels` | Number |
| `limiting_source_rate`, `limiting_source_rate_f32` | `snr, exposure, sky_rate, dark_rate, read_noise, pixels` | Number |
| `signal_to_noise_ccd`, `signal_to_noise_ccd_f32` | `source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure` | Number |
| `exposure_time_ccd`, `exposure_time_ccd_f32` | `snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels` | Number |
| `limiting_source_rate_ccd`, `limiting_source_rate_ccd_f32` | `snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels` | Number |

## Errors

Catch a call with `eval`, save `$@` immediately, and check `ref` and `->isa`
before using accessors, as the example shows. Native-call errors inherit from
`Math::RiceMath::AstroObs::Error` and stringify to a message.

| Subclass under `Math::RiceMath::AstroObs::Error::` | Meaning |
|---|---|
| `InvalidInput` | Non-finite input or a violated domain rule. |
| `NoValue` | Valid inputs have no finite result or no solution. |
| `NullPointer` | Required C pointer is null. |
| `Panic` | Native library caught an unwinding panic. |
| `UnknownError` | Other native failure. |
| `LibraryNotFound` | Selected shared-library file does not exist. |

Native error accessors are `status`, `kind`, `kind_name`, `field`, `reason`,
`position`, `set`, `expected`, `found`, `index`, `expected_value`, and `found_value`.
`position` is zero-based in the C parameter list, including array lengths;
`field` is the core input name. Position is undef when no argument is identified.
Numeric details are undef unless their bit in `set` is present. For example, an
invalid second argument of `airmass_spherical` gives status 513, kind 1, kind name
`invalid_input`, position 1 and field `radius_ratio`.
See [C status and detail rules](c-api.md#status-codes-and-memory-rules).
`LibraryNotFound` reports the override and fallback paths in its message; it has
no native-call details. Wrong argument counts and non-array inputs to array
functions throw usage strings. Other loader failures can also throw strings;
not every exception is an error object.

## Lint and tests

Run the complete gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

A passing gate ends with `GATE GREEN`. Its Perl steps are:

- `perl -Iperl/lib -c` for each `.pm`, `.t`, `.pl` and `Makefile.PL`, and
  `podchecker -warnings -warnings` for modules.
- `perlcritic --profile perl/.perlcriticrc` at severity 3. Exceptions use exactly
  `## no critic (Policy::Name) -- reason`, with a named policy and reason.
- `perltidy --profile=perl/.perltidyrc -st` compared with each source: no changes.
- Release C-library build and native fixture-result generation, followed by
  `prove -I perl/lib -r perl/t`, with `RICEMATH_ASTRO_OBS_LIB` and
  `RICEMATH_ASTRO_OBS_RESULTS` set to the generated native paths.

The gate reports missing optional tools or Perl runtime/test modules as skips.
`perl/t/20-docs.t` checks every export name, compares the Perl block with the
script, and runs the example to compare output line by line.
`perl/t/21-dist.t` copies MANIFEST files into a temporary directory outside the
checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks
that the archive contains every MANIFEST entry. It skips with a reason if `make`
is missing. Temporary build and archive files are cleaned up automatically.
These commands create a local tarball only; no CPAN upload occurs.

## Example

Run [perl/examples/example.pl](../perl/examples/example.pl) with the setup command.
These inputs illustrate the API; they are not calibration data or fixtures.

```perl
package main;
use strict;
use warnings;
use Carp                     qw(croak);
use Math::RiceMath::AstroObs qw(
    airmass_spherical observed_magnitude langley_fit ab_magnitude exposure_time
);

my $airmass = airmass_spherical( 1.2, 758 );
printf "airmass_spherical: %.8f\n",  $airmass;
printf "observed_magnitude: %.8f\n", observed_magnitude( 12, 0.2, $airmass );
my $fit = langley_fit( [ 1, 2, 3 ], [ 10.15, 10.30, 10.45 ] );
printf "langley_fit: slope %.8f intercept %.8f\n", $fit->{slope}, $fit->{intercept};
printf "ab_magnitude: %.8f\n",  ab_magnitude(3631);
printf "exposure_time: %.8f\n", exposure_time( 20, 100, 5, 0.1, 3, 9 );

my $success = eval { airmass_spherical( 0.5, 0 ); 1 };
if ( !$success ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::AstroObs::Error::InvalidInput');
    printf "error: %s status %d position %d field %s\n", $error->kind_name,
        $error->status, $error->position, $error->field;
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
airmass_spherical: 2.74777955
observed_magnitude: 12.54955591
langley_fit: slope 0.15000000 intercept 10.00000000
ab_magnitude: -0.00006562
exposure_time: 6.34651630
error: invalid_input status 513 position 1 field radius_ratio
```
