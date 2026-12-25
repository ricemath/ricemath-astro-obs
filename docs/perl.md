# Math::RiceMath::AstroObs, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

This library does the sums that an observer of the night sky needs. It answers questions like these: how much of a star's light does the air take away? How long must the camera expose to get a clean picture? How big is one pixel on the sky? Amateur astronomers, students, and people who write software for telescopes use it. For example, you plan to take a picture of a faint galaxy low in the sky. You give the library the angle of the galaxy and the numbers of your camera. It tells you how much light the air takes away and how long you must expose. You can then plan the night before you go outside. Each function takes plain numbers and gives back one number or an error.

## Install

Install the native C library before you install the Perl module. Download a prebuilt C archive from the [release page](https://github.com/ricemath/ricemath-astro-obs/releases). Set `RICEMATH_ASTRO_OBS_LIB` to the absolute path of its library file. You can also install the C library in a system library directory.

Install the module from CPAN with:

```sh
cpanm Math::RiceMath::AstroObs
```

See the [Math::RiceMath::AstroObs module page on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::AstroObs).

- **Perl:** 5.20 or newer.
- **Perl modules:** FFI::Platypus 2.00 or newer. `cpanm` installs it as a dependency.
- **Platforms:** Linux (`.so`), macOS (`.dylib`), and Windows (`.dll`).

For a local checkout, build the C library from the repository root:

```sh
cargo build --release -p ricemath-astro-obs-capi
```

The file is `target/release/libricemath_astro_obs_capi.so` on Linux, or `target/release/libricemath_astro_obs_capi.dylib` on macOS. On Windows, use `ricemath_astro_obs_capi.dll` or `libricemath_astro_obs_capi.dll`.
Set `RICEMATH_ASTRO_OBS_LIB` to its absolute path before the first call that computes:

```sh
RICEMATH_ASTRO_OBS_LIB=/absolute/path/libricemath_astro_obs_capi.so perl -Iperl/lib your_script.pl
```

An explicit path must exist. A missing path throws `LibraryNotFound`.
With no explicit path, discovery checks optional `Alien::RiceMath`, share directories under `@INC`, optional `FFI::CheckLib`, system library paths, standard directories, and `target/release/`, in order.
The discovery modules add no required dependencies.
`-Iperl/lib` tells Perl where the module is. Loading is lazy: the line that imports the module does not load the native library. The first call to a function loads it.

To build and install the Perl module from a checkout, run `perl Makefile.PL`, `make`, `make test` and `make install` in the `perl/` folder. These steps do not build the C library.

The import line is:

```perl
use Math::RiceMath::AstroObs qw(airmass_spherical langley_fit);
```

Each function is an optional export. Import the names that you need.

## Quick start

This program gets a result. The airmass at a zenith distance of 1.2 radians is 2.74777955.

```perl
use strict;
use warnings;
use Math::RiceMath::AstroObs qw(airmass_spherical);

printf "airmass_spherical: %.8f\n", airmass_spherical( 1.2, 758 );
```

```text
airmass_spherical: 2.74777955
```

This program shows an error. The second input is 0, but it must be above 0. The call throws an error object. The program catches it with `eval`, saves `$@` at once, and prints the fields.

```perl
use strict;
use warnings;
use Math::RiceMath::AstroObs qw(airmass_spherical);

my $success = eval { airmass_spherical( 0.5, 0 ); 1 };
if ( !$success ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::AstroObs::Error::InvalidInput');
    printf "error: %s status %d position %d field %s\n", $error->kind_name,
        $error->status, $error->position, $error->field;
}
```

```text
error: invalid_input status 513 position 1 field radius_ratio
```

## Functions

Arguments are positional. Each name below has a plain version (f64, double precision) and an `_f32` version (single precision). The table is the index of all functions. Click a name to go to its section.

| Perl function | Arguments in order | Result |
|---|---|---|
| [`airmass_plane_parallel`](#airmass_plane_parallel), `airmass_plane_parallel_f32` | `zenith` | Number |
| [`airmass_spherical`](#airmass_spherical), `airmass_spherical_f32` | `zenith, radius_ratio` | Number |
| [`airmass_exponential`](#airmass_exponential), `airmass_exponential_f32` | `zenith, radius_ratio` | Number |
| [`airmass_young_irvine`](#airmass_young_irvine), `airmass_young_irvine_f32` | `zenith` | Number |
| [`airmass_hardie`](#airmass_hardie), `airmass_hardie_f32` | `zenith` | Number |
| [`airmass_rozenberg`](#airmass_rozenberg), `airmass_rozenberg_f32` | `zenith` | Number |
| [`airmass_kasten_young`](#airmass_kasten_young), `airmass_kasten_young_f32` | `zenith` | Number |
| [`airmass_young`](#airmass_young), `airmass_young_f32` | `zenith` | Number |
| [`airmass_pickering`](#airmass_pickering), `airmass_pickering_f32` | `zenith` | Number |
| [`observed_magnitude`](#observed_magnitude), `observed_magnitude_f32` | `magnitude, coefficient, airmass` | Number |
| [`extra_atmospheric_magnitude`](#extra_atmospheric_magnitude), `extra_atmospheric_magnitude_f32` | `magnitude, coefficient, airmass` | Number |
| [`transmission`](#transmission), `transmission_f32` | `optical_depth, airmass` | Number |
| [`extinction_from_optical_depth`](#extinction_from_optical_depth), `extinction_from_optical_depth_f32` | `optical_depth` | Number |
| [`optical_depth_from_extinction`](#optical_depth_from_extinction), `optical_depth_from_extinction_f32` | `coefficient` | Number |
| [`langley_fit`](#langley_fit), `langley_fit_f32` | `airmass, magnitude` | Hash reference: `slope`, `intercept` |
| [`optical_depth_power_law`](#optical_depth_power_law), `optical_depth_power_law_f32` | `tau_ref, wavelength, wavelength_ref, exponent` | Number |
| [`angstrom_exponent`](#angstrom_exponent), `angstrom_exponent_f32` | `tau_1, wavelength_1, tau_2, wavelength_2` | Number |
| [`rayleigh_optical_depth`](#rayleigh_optical_depth), `rayleigh_optical_depth_f32` | `tau_ref, wavelength, wavelength_ref, pressure, pressure_ref` | Number |
| [`ab_magnitude`](#ab_magnitude), `ab_magnitude_f32` | `flux_density` | Number |
| [`flux_density_from_ab`](#flux_density_from_ab), `flux_density_from_ab_f32` | `magnitude` | Number |
| [`st_magnitude`](#st_magnitude), `st_magnitude_f32` | `flux_density` | Number |
| [`flux_density_from_st`](#flux_density_from_st), `flux_density_from_st_f32` | `magnitude` | Number |
| [`flux_nu_from_lambda`](#flux_nu_from_lambda), `flux_nu_from_lambda_f32` | `flux_density, wavelength` | Number |
| [`flux_lambda_from_nu`](#flux_lambda_from_nu), `flux_lambda_from_nu_f32` | `flux_density, wavelength` | Number |
| [`zenith_distance`](#zenith_distance), `zenith_distance_f32` | `hour_angle, declination, latitude` | Number |
| [`parallactic_angle`](#parallactic_angle), `parallactic_angle_f32` | `hour_angle, declination, latitude` | Number |
| [`hour_angle_at_zenith_distance`](#hour_angle_at_zenith_distance), `hour_angle_at_zenith_distance_f32` | `zenith, declination, latitude` | Number |
| [`zenith_distance_rate`](#zenith_distance_rate), `zenith_distance_rate_f32` | `hour_angle, declination, latitude` | Number |
| [`parallactic_angle_rate`](#parallactic_angle_rate), `parallactic_angle_rate_f32` | `hour_angle, declination, latitude` | Number |
| [`magnitude_from_flux_ratio`](#magnitude_from_flux_ratio), `magnitude_from_flux_ratio_f32` | `ratio` | Number |
| [`flux_ratio_from_magnitude`](#flux_ratio_from_magnitude), `flux_ratio_from_magnitude_f32` | `magnitude_difference` | Number |
| [`magnitude_sum`](#magnitude_sum), `magnitude_sum_f32` | `magnitude_1, magnitude_2` | Number |
| [`distance_modulus`](#distance_modulus), `distance_modulus_f32` | `distance_pc` | Number |
| [`distance_from_modulus`](#distance_from_modulus), `distance_from_modulus_f32` | `modulus` | Number |
| [`absolute_magnitude`](#absolute_magnitude), `absolute_magnitude_f32` | `magnitude, distance_pc` | Number |
| [`magnitude_per_pixel`](#magnitude_per_pixel), `magnitude_per_pixel_f32` | `surface_brightness, pixel_area` | Number |
| [`count_rate`](#count_rate), `count_rate_f32` | `magnitude, zero_point` | Number |
| [`magnitude_total`](#magnitude_total), `magnitude_total_f32` | `magnitudes` | Number |
| [`surface_brightness`](#surface_brightness), `surface_brightness_f32` | `magnitude, pixel_area` | Number |
| [`apparent_magnitude`](#apparent_magnitude), `apparent_magnitude_f32` | `absolute, distance_pc` | Number |
| [`magnitude_error_from_snr`](#magnitude_error_from_snr), `magnitude_error_from_snr_f32` | `snr` | Number |
| [`plate_scale`](#plate_scale), `plate_scale_f32` | `focal_length` | Number |
| [`angular_size`](#angular_size), `angular_size_f32` | `size, focal_length` | Number |
| [`size_from_angle`](#size_from_angle), `size_from_angle_f32` | `angle, focal_length` | Number |
| [`focal_plane_angle`](#focal_plane_angle), `focal_plane_angle_f32` | `offset, focal_length` | Number |
| [`focal_plane_offset`](#focal_plane_offset), `focal_plane_offset_f32` | `angle, focal_length` | Number |
| [`diffraction_limit`](#diffraction_limit), `diffraction_limit_f32` | `wavelength, aperture` | Number |
| [`refraction_from_apparent`](#refraction_from_apparent), `refraction_from_apparent_f32` | `apparent_zenith, index` | Number |
| [`refraction_from_true`](#refraction_from_true), `refraction_from_true_f32` | `true_zenith, index` | Number |
| [`differential_refraction`](#differential_refraction), `differential_refraction_f32` | `true_zenith, index_1, index_2` | Number |
| [`refraction_tan_series`](#refraction_tan_series), `refraction_tan_series_f32` | `apparent_zenith, a, b` | Number |
| [`refraction_shell_from_apparent`](#refraction_shell_from_apparent), `refraction_shell_from_apparent_f32` | `apparent_zenith, index, radius_ratio` | Number |
| [`refraction_shell_from_true`](#refraction_shell_from_true), `refraction_shell_from_true_f32` | `true_zenith, index, radius_ratio` | Number |
| [`signal_to_noise`](#signal_to_noise), `signal_to_noise_f32` | `source_rate, sky_rate, dark_rate, read_noise, pixels, exposure` | Number |
| [`exposure_time`](#exposure_time), `exposure_time_f32` | `snr, source_rate, sky_rate, dark_rate, read_noise, pixels` | Number |
| [`limiting_source_rate`](#limiting_source_rate), `limiting_source_rate_f32` | `snr, exposure, sky_rate, dark_rate, read_noise, pixels` | Number |
| [`signal_to_noise_ccd`](#signal_to_noise_ccd), `signal_to_noise_ccd_f32` | `source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure` | Number |
| [`exposure_time_ccd`](#exposure_time_ccd), `exposure_time_ccd_f32` | `snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels` | Number |
| [`limiting_source_rate_ccd`](#limiting_source_rate_ccd), `limiting_source_rate_ccd_f32` | `snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels` | Number |
| [`ozone_column_from_dobson`](#ozone_column_from_dobson), `ozone_column_from_dobson_f32` | `dobson` | Number |
| [`ozone_optical_depth`](#ozone_optical_depth), `ozone_optical_depth_f32` | `cross_section, dobson` | Number |
| [`ozone_extinction_magnitude`](#ozone_extinction_magnitude), `ozone_extinction_magnitude_f32` | `optical_depth, airmass` | Number |
| [`ozone_cross_section_interpolated`](#ozone_cross_section_interpolated), `ozone_cross_section_interpolated_f32` | `wavelengths, cross_sections, wavelength` | Number |
| [`ozone_optical_depth_from_table`](#ozone_optical_depth_from_table), `ozone_optical_depth_from_table_f32` | `wavelengths, cross_sections, wavelength, dobson` | Number |
| [`dust_extinction_ratio`](#dust_extinction_ratio) | `curve, wavelength_um, r_v` | Number |
| [`dust_extinction_coefficient`](#dust_extinction_coefficient) | `curve, wavelength_um, r_v` | Number |
| [`dust_extinction_magnitude`](#dust_extinction_magnitude) | `curve, wavelength_um, r_v, colour_excess` | Number |
| [`flux_corrected_for_extinction`](#flux_corrected_for_extinction) | `flux, extinction_magnitude` | Number |
| [`colour_excess_from_line_ratio`](#colour_excess_from_line_ratio) | `observed_ratio, intrinsic_ratio, k_numerator, k_denominator` | Number |
| [`stellar_colour_excess`](#stellar_colour_excess) | `nebular_colour_excess, stellar_to_nebular` | Number |
| [`air_refractivity`](#air_refractivity) | `air_set, vacuum_wavelength` | Number |
| [`air_wavelength_from_vacuum`](#air_wavelength_from_vacuum) | `air_set, vacuum_wavelength` | Number |
| [`vacuum_wavelength_from_air`](#vacuum_wavelength_from_air) | `air_set, air_wavelength` | Number |
| [`velocity_from_redshift`](#velocity_from_redshift) | `convention, redshift` | Number |
| [`redshift_from_velocity`](#redshift_from_velocity) | `convention, velocity_km_s` | Number |
| [`velocity_from_wavelength`](#velocity_from_wavelength) | `convention, wavelength, rest_wavelength` | Number |
| [`line_width_km_s`](#line_width_km_s) | `width, wavelength` | Number |
| [`line_width_intrinsic`](#line_width_intrinsic) | `observed_width, instrumental_width` | Number |
| [`k_correction_power_law`](#k_correction_power_law) | `redshift, spectral_index` | Number |
| [`log10_nu_l_nu`](#log10_nu_l_nu) | `flux_density_jy, wavelength, luminosity_distance_pc` | Number |

Words to know:

- **Zenith:** The point in the sky straight above you.
- **Zenith distance:** The angle between an object and the zenith.
- **Airmass:** The amount of air that light crosses, compared with the amount straight overhead.
- **Magnitude:** A number for the brightness of a star. A lower number means a brighter star.
- **Extinction:** The loss of light in the air.
- **Optical depth:** A number for how opaque the air is.
- **Refraction:** The bend of light in the air.
- **Flux density:** The power of light for each unit of area and each unit of colour.
- **Jansky:** A unit of flux density. 1 jansky is 1e-23 erg per second per square centimetre per hertz.
- **AB and ST magnitude:** Two systems that tie a magnitude to a flux density.
- **Hour angle:** How far an object is west of the north-south line in the sky.
- **Declination:** How far an object is north of the sky equator.
- **Latitude:** How far the observer is north of the Earth equator.
- **Parallactic angle:** The tilt of the up direction of the sky at an object.
- **Plate scale:** The angle of sky for each unit of length on the sensor.
- **Focal length:** The distance from the lens or mirror to the sensor.
- **Signal-to-noise ratio:** The size of the signal divided by the size of the random noise.
- **Read noise:** The random error that the camera adds when it reads a pixel.
- **Dark rate:** The count that the camera makes with no light, from its own heat.
- **Parsec:** A unit of distance. 1 parsec is about 3.26 light years.
- **Radian:** A unit of angle. 1 radian is about 57.3 degrees.
- **InvalidInput:** An error. An input is outside its allowed range.
- **NoValue:** An error. The inputs are valid, but no finite result exists.

Units in short: angles are radians. Magnitudes are mag. Airmass and radius ratios have no unit. AB flux densities use Jy. ST flux densities use erg s^-1 cm^-2 Å^-1. Distances use parsec. Angular rates are radians for each radian of westward hour angle. Multiply them by the hour-angle rate to get radians for each unit of time.

### `airmass_plane_parallel`

**In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

- **Call:** `my $result = airmass_plane_parallel( $zenith );`
  Single precision: `airmass_plane_parallel_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | Number | radians | Angle from straight overhead, in radians. | At least 0 and less than pi/2 (about 1.5708). |

- **Result:** Type: Perl number. The airmass. It has no unit. It is 1 straight overhead.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `zenith` is not a finite number, is below 0, or is pi/2 or more. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is too large for the number type. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(airmass_plane_parallel);
printf "%.8g\n", airmass_plane_parallel( 1.0 );
```

```text
1.8508157
```

- **Method:** It returns 1 divided by the cosine of the zenith angle.

### `airmass_spherical`

**In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

- **Call:** `my $result = airmass_spherical( $zenith, $radius_ratio );`
  Single precision: `airmass_spherical_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | Number | radians | Angle from straight overhead, in radians. | From 0 to pi/2, including pi/2. |
  | `radius_ratio` | Number | none | Planet radius divided by the height of the air shell. It has no unit. Use one length unit for both lengths. | It must be above 0 and at most the largest number of the type divided by 4. |

- **Result:** Type: Perl number. The airmass. It has no unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `zenith` or `radius_ratio` is outside its range. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(airmass_spherical);
printf "%.8g\n", airmass_spherical( 1.2, 758 );
```

```text
2.7477795
```

- **Method:** It finds the length of a straight line through a round shell of air and divides it by the shell height.

### `airmass_exponential`

**In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

- **Call:** `my $result = airmass_exponential( $zenith, $radius_ratio );`
  Single precision: `airmass_exponential_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | Number | radians | Angle from straight overhead, in radians. | From 0 to pi/2, including pi/2. |
  | `radius_ratio` | Number | none | Planet radius divided by the scale height (the height over which the air density falls by a factor of e). It has no unit. | It must be above 0 and at most the largest number of the type divided by 4. |

- **Result:** Type: Perl number. The airmass. It has no unit. It is exactly 1 straight overhead.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `zenith` or `radius_ratio` is outside its range. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(airmass_exponential);
printf "%.8g\n", airmass_exponential( 1.2, 800 );
```

```text
2.7375044
```

- **Method:** It adds up the air density along the ray with a numerical integral.

### `airmass_young_irvine`

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

- **Call:** `my $result = airmass_young_irvine( $zenith );`
  Single precision: `airmass_young_irvine_f32` takes the same input. It rounds the input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | Number | radians | Angle from straight overhead, in radians (true angle). | From 0 to 80 degrees. |

- **Result:** Type: Perl number. The airmass. It has no unit. It is about 1 straight overhead.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `zenith` is not finite or is outside its range. To correct it: Give `zenith` a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use an input that gives a finite result.

- **Example:** The input is an example. It is not calibration data.

```perl
use Math::RiceMath::AstroObs qw(airmass_young_irvine);
printf "%.8g\n", airmass_young_irvine( 1.0 );
```

```text
1.8454287
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_hardie`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

- **Call:** `my $result = airmass_hardie( $zenith );`
  Single precision: `airmass_hardie_f32` takes the same input. It rounds the input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | Number | radians | Angle from straight overhead, in radians (apparent angle). | From 0 to 85 degrees. |

- **Result:** Type: Perl number. The airmass. It has no unit. It is about 1 straight overhead.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `zenith` is not finite or is outside its range. To correct it: Give `zenith` a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use an input that gives a finite result.

- **Example:** The input is an example. It is not calibration data.

```perl
use Math::RiceMath::AstroObs qw(airmass_hardie);
printf "%.8g\n", airmass_hardie( 1.0 );
```

```text
1.846691
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_rozenberg`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

- **Call:** `my $result = airmass_rozenberg( $zenith );`
  Single precision: `airmass_rozenberg_f32` takes the same input. It rounds the input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | Number | radians | Angle from straight overhead, in radians (apparent angle). | From 0 to 90 degrees. |

- **Result:** Type: Perl number. The airmass. It has no unit. It is about 1 straight overhead.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `zenith` is not finite or is outside its range. To correct it: Give `zenith` a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use an input that gives a finite result.

- **Example:** The input is an example. It is not calibration data.

```perl
use Math::RiceMath::AstroObs qw(airmass_rozenberg);
printf "%.8g\n", airmass_rozenberg( 1.0 );
```

```text
1.8505911
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_kasten_young`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

- **Call:** `my $result = airmass_kasten_young( $zenith );`
  Single precision: `airmass_kasten_young_f32` takes the same input. It rounds the input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | Number | radians | Angle from straight overhead, in radians (apparent angle). | From 0 to 90 degrees. |

- **Result:** Type: Perl number. The airmass. It has no unit. It is about 1 straight overhead.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `zenith` is not finite or is outside its range. To correct it: Give `zenith` a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use an input that gives a finite result.

- **Example:** The input is an example. It is not calibration data.

```perl
use Math::RiceMath::AstroObs qw(airmass_kasten_young);
printf "%.8g\n", airmass_kasten_young( 1.0 );
```

```text
1.8464712
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_young`

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

- **Call:** `my $result = airmass_young( $zenith );`
  Single precision: `airmass_young_f32` takes the same input. It rounds the input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | Number | radians | Angle from straight overhead, in radians (true angle). | From 0 to 90 degrees. |

- **Result:** Type: Perl number. The airmass. It has no unit. It is about 1 straight overhead.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `zenith` is not finite or is outside its range. To correct it: Give `zenith` a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use an input that gives a finite result.

- **Example:** The input is an example. It is not calibration data.

```perl
use Math::RiceMath::AstroObs qw(airmass_young);
printf "%.8g\n", airmass_young( 1.0 );
```

```text
1.8445421
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_pickering`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

- **Call:** `my $result = airmass_pickering( $zenith );`
  Single precision: `airmass_pickering_f32` takes the same input. It rounds the input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | Number | radians | Angle from straight overhead, in radians (apparent angle). | From 0 to 90 degrees. |

- **Result:** Type: Perl number. The airmass. It has no unit. It is about 1 straight overhead.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `zenith` is not finite or is outside its range. To correct it: Give `zenith` a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use an input that gives a finite result.

- **Example:** The input is an example. It is not calibration data.

```perl
use Math::RiceMath::AstroObs qw(airmass_pickering);
printf "%.8g\n", airmass_pickering( 1.0 );
```

```text
1.8455956
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `observed_magnitude`

**In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

- **Call:** `my $result = observed_magnitude( $magnitude, $coefficient, $airmass );`
  Single precision: `observed_magnitude_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | Number | mag | Brightness above the air, in magnitudes. | Any finite number. |
  | `coefficient` | Number | mag | Extinction in magnitudes for each unit of airmass. | Any finite number. |
  | `airmass` | Number | none | The airmass, no unit. | Finite and at least 0. |

- **Result:** Type: Perl number. The magnitude seen from the ground, in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite, or `airmass` is below 0. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(observed_magnitude);
printf "%.8g\n", observed_magnitude( 12, 0.2, 1.5 );
```

```text
12.3
```

- **Method:** It adds the coefficient times the airmass to the magnitude.

### `extra_atmospheric_magnitude`

**In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

- **Call:** `my $result = extra_atmospheric_magnitude( $magnitude, $coefficient, $airmass );`
  Single precision: `extra_atmospheric_magnitude_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | Number | mag | Measured brightness, in magnitudes. | Any finite number. |
  | `coefficient` | Number | mag | Extinction in magnitudes for each unit of airmass. | Any finite number. |
  | `airmass` | Number | none | The airmass, no unit. | Finite and at least 0. |

- **Result:** Type: Perl number. The magnitude above the air, in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite, or `airmass` is below 0. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(extra_atmospheric_magnitude);
printf "%.8g\n", extra_atmospheric_magnitude( 12.3, 0.2, 1.5 );
```

```text
12
```

- **Method:** It subtracts the coefficient times the airmass from the magnitude.

### `transmission`

**In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

- **Call:** `my $result = transmission( $optical_depth, $airmass );`
  Single precision: `transmission_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `optical_depth` | Number | none | How opaque the air is. No unit. | Finite and at least 0. |
  | `airmass` | Number | none | The airmass, no unit. | Finite and at least 0. |

- **Result:** Type: Perl number. A number from 0 to 1. It has no unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `optical_depth` or `airmass` is not finite or is below 0. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(transmission);
printf "%.8g\n", transmission( 0.2, 1.5 );
```

```text
0.74081822
```

- **Method:** It returns e raised to minus the optical depth times the airmass.

### `extinction_from_optical_depth`

**In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

- **Call:** `my $result = extinction_from_optical_depth( $optical_depth );`
  Single precision: `extinction_from_optical_depth_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `optical_depth` | Number | none | How opaque the air is. No unit. | Any finite number, also below 0. |

- **Result:** Type: Perl number. The extinction coefficient, in magnitudes for each unit of airmass.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `optical_depth` is not finite. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(extinction_from_optical_depth);
printf "%.8g\n", extinction_from_optical_depth( 0.2 );
```

```text
0.21714724
```

- **Method:** It multiplies the optical depth by 2.5 times the base-10 logarithm of e.

### `optical_depth_from_extinction`

**In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

- **Call:** `my $result = optical_depth_from_extinction( $coefficient );`
  Single precision: `optical_depth_from_extinction_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coefficient` | Number | mag | Extinction in magnitudes for each unit of airmass. | Any finite number. |

- **Result:** Type: Perl number. The optical depth. It has no unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `coefficient` is not finite. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(optical_depth_from_extinction);
printf "%.8g\n", optical_depth_from_extinction( 0.2 );
```

```text
0.18420681
```

- **Method:** It multiplies the coefficient by 0.4 times the natural logarithm of 10.

### `langley_fit`

**In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

- **Call:** `my $result = langley_fit( \@airmass, \@magnitude );`
  Single precision: `langley_fit_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `airmass` | Array reference | none | A list of airmass values. No unit. | Finite. At least 2 values. They must not all be equal. |
  | `magnitude` | Array reference | mag | A list of measured magnitudes, one for each airmass value. | Finite. It must have the same length as `airmass`. |

- **Result:** A hash reference with two fields. `slope` is the extinction, in magnitudes for each unit of airmass. `intercept` is the magnitude above the air, in magnitudes. Both are Perl numbers.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: all airmass values are equal or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(langley_fit);
my @airmass = (1, 2, 3);
my @magnitude = (10.15, 10.3, 10.45);
my $fit = langley_fit( \@airmass, \@magnitude );
printf "slope %.8g intercept %.8g\n", $fit->{slope}, $fit->{intercept};
```

```text
slope 0.15 intercept 10
```

- **Method:** It fits a straight line to the points with least squares.

### `optical_depth_power_law`

**In plain words:** Tells you how opaque the air is at one colour, when you know it at another colour. The opacity of dust and haze changes with the colour as a power law.

- **Call:** `my $result = optical_depth_power_law( $tau_ref, $wavelength, $wavelength_ref, $exponent );`
  Single precision: `optical_depth_power_law_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau_ref` | Number | none | optical depth at the reference wavelength | Finite and at least 0. |
  | `wavelength` | Number | same unit as `wavelength_ref` | wavelength to find the depth at | Finite and above 0. |
  | `wavelength_ref` | Number | same unit as `wavelength` | reference wavelength | Finite and above 0. |
  | `exponent` | Number | none | the Angstrom exponent | Finite. It can be negative. |

- **Result:** Type: Perl number. The optical depth at `wavelength`. It has no unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `tau_ref` is not finite or is below 0, a wavelength is not finite or not above 0, or `exponent` is not finite. The inputs are checked in this order. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(optical_depth_power_law);
printf "%.8g\n", optical_depth_power_law( 0.25, 0.7, 0.55, 1.3 );
```

```text
0.18271914
```

- **Method:** It returns `tau_ref` times the exponential of minus `exponent` times the natural logarithm of `wavelength` divided by `wavelength_ref`.

### `angstrom_exponent`

**In plain words:** Tells you how fast the opacity of the air changes with colour, from two measurements at two colours. It is the reverse of `optical_depth_power_law`.

- **Call:** `my $result = angstrom_exponent( $tau_1, $wavelength_1, $tau_2, $wavelength_2 );`
  Single precision: `angstrom_exponent_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau_1` | Number | none | optical depth at `wavelength_1` | Finite and above 0. |
  | `wavelength_1` | Number | same unit as `wavelength_2` | first wavelength | Finite and above 0. |
  | `tau_2` | Number | none | optical depth at `wavelength_2` | Finite and above 0. |
  | `wavelength_2` | Number | same unit as `wavelength_1` | second wavelength | Finite and above 0. |

- **Result:** Type: Perl number. The Angstrom exponent. It has no unit. It can be negative.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: a depth or a wavelength is not finite or not above 0. The inputs are checked in argument order. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the two wavelengths are equal, or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(angstrom_exponent);
printf "%.8g\n", angstrom_exponent( 0.3, 0.4, 0.2, 0.8 );
```

```text
0.5849625
```

- **Method:** It returns the natural logarithm of `tau_1` divided by `tau_2`, divided by the natural logarithm of `wavelength_2` divided by `wavelength_1`.

### `rayleigh_optical_depth`

**In plain words:** Tells you how opaque the air is because of the scatter of light by air molecules (Rayleigh scattering). Blue light scatters more than red light.

- **Call:** `my $result = rayleigh_optical_depth( $tau_ref, $wavelength, $wavelength_ref, $pressure, $pressure_ref );`
  Single precision: `rayleigh_optical_depth_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau_ref` | Number | none | optical depth at the reference wavelength and pressure | Finite and at least 0. |
  | `wavelength` | Number | same unit as `wavelength_ref` | wavelength to find the depth at | Finite and above 0. |
  | `wavelength_ref` | Number | same unit as `wavelength` | reference wavelength | Finite and above 0. |
  | `pressure` | Number | same unit as `pressure_ref` | air pressure at the site | Finite and at least 0. Zero gives depth 0. |
  | `pressure_ref` | Number | same unit as `pressure` | reference air pressure | Finite and above 0. |

- **Result:** Type: Perl number. The optical depth at `wavelength` and `pressure`. It has no unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is outside its limits. The inputs are checked in argument order. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(rayleigh_optical_depth);
printf "%.8g\n", rayleigh_optical_depth( 0.1, 0.4, 0.55, 900, 1013 );
```

```text
0.31757321
```

- **Method:** It returns `tau_ref` times the pressure ratio times the fourth power of `wavelength_ref` divided by `wavelength`.

### `ab_magnitude`

**In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

- **Call:** `my $result = ab_magnitude( $flux_density );`
  Single precision: `ab_magnitude_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density` | Number | Jy | Flux density per unit of frequency, in jansky. | Finite and above 0. |

- **Result:** Type: Perl number. The AB magnitude, in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `flux_density` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(ab_magnitude);
printf "%.8g\n", ab_magnitude( 3631 );
```

```text
-6.5622282e-05
```

- **Method:** It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.

### `flux_density_from_ab`

**In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

- **Call:** `my $result = flux_density_from_ab( $magnitude );`
  Single precision: `flux_density_from_ab_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | Number | see meaning | AB magnitude. | Any finite number. |

- **Result:** Type: Perl number. The flux density per unit of frequency, in jansky.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `magnitude` is not finite. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is too large or not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(flux_density_from_ab);
printf "%.8g\n", flux_density_from_ab( 10.0 );
```

```text
0.36307805
```

- **Method:** It raises 10 to the power of 0.4 times (8.90 minus the magnitude).

### `st_magnitude`

**In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

- **Call:** `my $result = st_magnitude( $flux_density );`
  Single precision: `st_magnitude_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density` | Number | erg s^-1 cm^-2 Å^-1 | Flux density per unit of wavelength, in erg per second per square centimetre per angstrom. | Finite and above 0. |

- **Result:** Type: Perl number. The ST magnitude, in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `flux_density` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(st_magnitude);
printf "%.8g\n", st_magnitude( 3.63e-09 );
```

```text
0.00023343741
```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.

### `flux_density_from_st`

**In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

- **Call:** `my $result = flux_density_from_st( $magnitude );`
  Single precision: `flux_density_from_st_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | Number | see meaning | ST magnitude. | Any finite number. |

- **Result:** Type: Perl number. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `magnitude` is not finite. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is too large or not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(flux_density_from_st);
printf "%.8g\n", flux_density_from_st( 10.0 );
```

```text
3.6307805e-13
```

- **Method:** It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).

### `flux_nu_from_lambda`

**In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

- **Call:** `my $result = flux_nu_from_lambda( $flux_density, $wavelength );`
  Single precision: `flux_nu_from_lambda_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density` | Number | erg s^-1 cm^-2 Å^-1 | The flux density, per unit of wavelength, in erg per second per square centimetre per angstrom. | Any finite number, also below 0. |
  | `wavelength` | Number | Å | The wavelength, in angstrom. | Finite and above 0. |

- **Result:** Type: Perl number. The flux density per unit of frequency, in jansky.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(flux_nu_from_lambda);
printf "%.8g\n", flux_nu_from_lambda( 3.63e-09, 5500 );
```

```text
3662.7839
```

- **Method:** It multiplies by the wavelength squared and a fixed unit factor.

### `flux_lambda_from_nu`

**In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

- **Call:** `my $result = flux_lambda_from_nu( $flux_density, $wavelength );`
  Single precision: `flux_lambda_from_nu_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density` | Number | Jy | The flux density, per unit of frequency, in jansky. | Any finite number, also below 0. |
  | `wavelength` | Number | Å | The wavelength, in angstrom. | Finite and above 0. |

- **Result:** Type: Perl number. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(flux_lambda_from_nu);
printf "%.8g\n", flux_lambda_from_nu( 3631, 5500 );
```

```text
3.5985005e-09
```

- **Method:** It divides by the wavelength squared and a fixed unit factor.

### `zenith_distance`

**In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

- **Call:** `my $result = zenith_distance( $hour_angle, $declination, $latitude );`
  Single precision: `zenith_distance_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | Number | radians | How far the object is west of the north-south line in the sky, in radians. | Finite. West is positive. |
  | `declination` | Number | radians | The angle of the object north of the sky equator, in radians. | From minus pi/2 to pi/2. |
  | `latitude` | Number | radians | The angle of the observer north of the Earth equator, in radians. | From minus pi/2 to pi/2. |

- **Result:** Type: Perl number. The zenith distance, in radians, from 0 to pi.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite or is outside its range. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(zenith_distance);
printf "%.8g\n", zenith_distance( 0.5, 0.2, 0.6 );
```

```text
0.60581285
```

- **Method:** It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.

### `parallactic_angle`

**In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

- **Call:** `my $result = parallactic_angle( $hour_angle, $declination, $latitude );`
  Single precision: `parallactic_angle_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | Number | radians | How far the object is west of the north-south line in the sky, in radians. | Finite. West is positive. |
  | `declination` | Number | radians | The angle of the object north of the sky equator, in radians. | From minus pi/2 to pi/2. |
  | `latitude` | Number | radians | The angle of the observer north of the Earth equator, in radians. | From minus pi/2 to pi/2. |

- **Result:** Type: Perl number. The parallactic angle, in radians, from minus pi to pi.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite or is outside its range. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the object is at the zenith, where the angle has no value, or when the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(parallactic_angle);
printf "%.8g\n", parallactic_angle( 0.5, 0.2, 0.6 );
```

```text
0.76825578
```

- **Method:** It takes the arctangent of two parts of the direction of the zenith.

### `hour_angle_at_zenith_distance`

**In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

- **Call:** `my $result = hour_angle_at_zenith_distance( $zenith, $declination, $latitude );`
  Single precision: `hour_angle_at_zenith_distance_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | Number | radians | Wanted zenith distance, in radians. | From 0 to pi. |
  | `declination` | Number | radians | The angle of the object north of the sky equator, in radians. | From minus pi/2 to pi/2. |
  | `latitude` | Number | radians | The angle of the observer north of the Earth equator, in radians. | From minus pi/2 to pi/2. |

- **Result:** Type: Perl number. The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite or is outside its range. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the object never reaches that zenith distance at this latitude. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(hour_angle_at_zenith_distance);
printf "%.8g\n", hour_angle_at_zenith_distance( 1.0, 0.2, 0.6 );
```

```text
1.0130459
```

- **Method:** It solves the spherical law of cosines for the hour angle.

### `zenith_distance_rate`

**In plain words:** Tells you how fast the zenith distance of an object changes as the Earth turns. Use it to know how fast an object rises or sets.

- **Call:** `my $result = zenith_distance_rate( $hour_angle, $declination, $latitude );`
  Single precision: `zenith_distance_rate_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | Number | radians | how far the object is west of the north-south line | Finite. West is positive. |
  | `declination` | Number | radians | angle of the object north of the sky equator | From minus pi/2 to pi/2. |
  | `latitude` | Number | radians | angle of the observer north of the Earth equator | From minus pi/2 to pi/2. |

- **Result:** Type: Perl number. The rate of the zenith distance, in radians for each radian of hour angle. Multiply it by the hour angle rate to get radians for each unit of time.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite or is outside its range. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the object is at the zenith, so the rate is not defined, or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(zenith_distance_rate);
printf "%.8g\n", zenith_distance_rate( 0.5, 0.2, 0.6 );
```

```text
0.68103061
```

- **Method:** It differentiates the spherical law of cosines for the zenith distance with respect to the hour angle.

### `parallactic_angle_rate`

**In plain words:** Tells you how fast the parallactic angle of an object changes as the Earth turns. Use it to know how fast a picture turns on an alt-az mount.

- **Call:** `my $result = parallactic_angle_rate( $hour_angle, $declination, $latitude );`
  Single precision: `parallactic_angle_rate_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | Number | radians | how far the object is west of the north-south line | Finite. West is positive. |
  | `declination` | Number | radians | angle of the object north of the sky equator | From minus pi/2 to pi/2. |
  | `latitude` | Number | radians | angle of the observer north of the Earth equator | From minus pi/2 to pi/2. |

- **Result:** Type: Perl number. The rate of the parallactic angle, in radians for each radian of hour angle. Multiply it by the hour angle rate to get radians for each unit of time.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite or is outside its range. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: both parts of the angle are zero, so the direction has no angle, or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(parallactic_angle_rate);
printf "%.8g\n", parallactic_angle_rate( 0.5, 0.2, 0.6 );
```

```text
0.81877634
```

- **Method:** It differentiates the `atan2` form of the parallactic angle with respect to the hour angle.

### `magnitude_from_flux_ratio`

**In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

- **Call:** `my $result = magnitude_from_flux_ratio( $ratio );`
  Single precision: `magnitude_from_flux_ratio_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ratio` | Number | none | Flux of the first source divided by flux of the second. No unit. | Finite and above 0. |

- **Result:** Type: Perl number. The magnitude of the first source minus the magnitude of the second, in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `ratio` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(magnitude_from_flux_ratio);
printf "%.8g\n", magnitude_from_flux_ratio( 2 );
```

```text
-0.75257499
```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the ratio.

### `flux_ratio_from_magnitude`

**In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

- **Call:** `my $result = flux_ratio_from_magnitude( $magnitude_difference );`
  Single precision: `flux_ratio_from_magnitude_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude_difference` | Number | mag | Magnitude of the first source minus magnitude of the second, in magnitudes. | Any finite number. |

- **Result:** Type: Perl number. The flux of the first source divided by the flux of the second. No unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `magnitude_difference` is not finite. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is too large or not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(flux_ratio_from_magnitude);
printf "%.8g\n", flux_ratio_from_magnitude( 1.5 );
```

```text
0.25118864
```

- **Method:** It raises 10 to the power of minus 0.4 times the difference.

### `magnitude_sum`

**In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

- **Call:** `my $result = magnitude_sum( $magnitude_1, $magnitude_2 );`
  Single precision: `magnitude_sum_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude_1` | Number | mag | The magnitude 1, in magnitudes. | Finite. |
  | `magnitude_2` | Number | mag | The magnitude 2, in magnitudes, in the same system. | Finite. |

- **Result:** Type: Perl number. The magnitude of both sources together, in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(magnitude_sum);
printf "%.8g\n", magnitude_sum( 10, 10.5 );
```

```text
9.4688935
```

- **Method:** It adds the two fluxes and changes the sum back into a magnitude.

### `distance_modulus`

**In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

- **Call:** `my $result = distance_modulus( $distance_pc );`
  Single precision: `distance_modulus_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `distance_pc` | Number | parsec | Distance in parsec (1 parsec is about 3.26 light years). | Finite and above 0. |

- **Result:** Type: Perl number. The distance modulus, in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `distance_pc` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(distance_modulus);
printf "%.8g\n", distance_modulus( 100 );
```

```text
5
```

- **Method:** It returns 5 times the base-10 logarithm of the distance, minus 5.

### `distance_from_modulus`

**In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

- **Call:** `my $result = distance_from_modulus( $modulus );`
  Single precision: `distance_from_modulus_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `modulus` | Number | mag | Apparent magnitude minus absolute magnitude, in magnitudes. | Finite. |

- **Result:** Type: Perl number. The distance, in parsec.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `modulus` is not finite. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is too large or not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(distance_from_modulus);
printf "%.8g\n", distance_from_modulus( 5 );
```

```text
100
```

- **Method:** It returns 10 raised to the power of (modulus plus 5) divided by 5.

### `absolute_magnitude`

**In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

- **Call:** `my $result = absolute_magnitude( $magnitude, $distance_pc );`
  Single precision: `absolute_magnitude_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | Number | mag | Apparent magnitude, in magnitudes. | Finite. |
  | `distance_pc` | Number | parsec | Distance in parsec. | Finite and above 0. |

- **Result:** Type: Perl number. The absolute magnitude, in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(absolute_magnitude);
printf "%.8g\n", absolute_magnitude( 12, 100 );
```

```text
7
```

- **Method:** It subtracts the distance modulus from the apparent magnitude.

### `magnitude_per_pixel`

**In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

- **Call:** `my $result = magnitude_per_pixel( $surface_brightness, $pixel_area );`
  Single precision: `magnitude_per_pixel_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_brightness` | Number | mag | Magnitudes for each square arcsecond. | Finite. |
  | `pixel_area` | Number | arcsec² | Area of one pixel, in square arcseconds. | Finite and above 0. |

- **Result:** Type: Perl number. The magnitude of one pixel, in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(magnitude_per_pixel);
printf "%.8g\n", magnitude_per_pixel( 21.5, 0.25 );
```

```text
23.00515
```

- **Method:** It adds 2.5 times the base-10 logarithm of the pixel area.

### `count_rate`

**In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

- **Call:** `my $result = count_rate( $magnitude, $zero_point );`
  Single precision: `count_rate_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | Number | mag | The magnitude, of the source, in magnitudes. | Finite. |
  | `zero_point` | Number | see meaning | The magnitude that gives 1 count in one time unit. | Finite. |

- **Result:** Type: Perl number. The count rate, in counts for each time unit of the zero point.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is too large or not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(count_rate);
printf "%.8g\n", count_rate( 15, 25 );
```

```text
10000
```

- **Method:** It raises 10 to the power of 0.4 times (zero point minus magnitude).

### `magnitude_total`

**In plain words:** Tells you how bright a group of stars looks when you see them as one point. Use it for stars that are too close to see apart.

- **Call:** `my $result = magnitude_total( \@magnitudes );`
  Single precision: `magnitude_total_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitudes` | Array reference | mag | array reference of magnitudes, all in the same system | Not empty. Every value is finite. |

- **Result:** Type: Perl number. The total magnitude, in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: the array is empty or has a value that is not finite. `field` is `magnitudes`. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(magnitude_total);
my @magnitudes = (12, 12.5, 13);
printf "%.8g\n", magnitude_total( \@magnitudes );
```

```text
11.23176
```

- **Method:** It adds the relative fluxes of all sources and converts the sum back to a magnitude.

### `surface_brightness`

**In plain words:** Tells you how bright a patch of sky looks for each unit of area, from the magnitude of one pixel and the area of the pixel. It is the reverse of `magnitude_per_pixel`.

- **Call:** `my $result = surface_brightness( $magnitude, $pixel_area );`
  Single precision: `surface_brightness_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | Number | mag | magnitude of the pixel | Finite. |
  | `pixel_area` | Number | arcsec² usually | area of one pixel | Finite and above 0. |

- **Result:** Type: Perl number. The surface brightness, in magnitudes for each unit of area of `pixel_area`.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `magnitude` is not finite, or `pixel_area` is not finite or not above 0. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result overflows. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(surface_brightness);
printf "%.8g\n", surface_brightness( 18, 0.25 );
```

```text
16.49485
```

- **Method:** It adds 2.5 times the base 10 logarithm of `pixel_area` to the magnitude.

### `apparent_magnitude`

**In plain words:** Tells you how bright a star looks from a given distance, when you know how bright it is at 10 parsec. It is the reverse of `absolute_magnitude`.

- **Call:** `my $result = apparent_magnitude( $absolute, $distance_pc );`
  Single precision: `apparent_magnitude_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `absolute` | Number | mag | absolute magnitude | Finite. |
  | `distance_pc` | Number | parsec | distance | Finite and above 0. |

- **Result:** Type: Perl number. The apparent magnitude, in magnitudes. It has no loss of light in the air in it.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `absolute` is not finite, or `distance_pc` is not finite or not above 0. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result overflows. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(apparent_magnitude);
printf "%.8g\n", apparent_magnitude( 4.8, 100 );
```

```text
9.8
```

- **Method:** It adds the distance modulus (5 times the base 10 logarithm of the distance, minus 5) to the absolute magnitude.

### `magnitude_error_from_snr`

**In plain words:** Tells you the error of a magnitude, from the signal-to-noise ratio of the measurement. Use it when the signal is strong.

- **Call:** `my $result = magnitude_error_from_snr( $snr );`
  Single precision: `magnitude_error_from_snr_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | Number | none | signal-to-noise ratio | Finite and above 0. |

- **Result:** Type: Perl number. The error of the magnitude, in magnitudes. It is a first-order value for a high ratio.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `snr` is not finite or not above 0. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result overflows. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(magnitude_error_from_snr);
printf "%.8g\n", magnitude_error_from_snr( 50 );
```

```text
0.021714724
```

- **Method:** It returns 2.5 times the base 10 logarithm of e, divided by `snr`.

### `plate_scale`

**In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

- **Call:** `my $result = plate_scale( $focal_length );`
  Single precision: `plate_scale_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | Number | same unit as stated | Length of the telescope focus. The result uses the same unit. | Finite and above 0. |

- **Result:** Type: Perl number. Radians for each unit of length.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `focal_length` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(plate_scale);
printf "%.8g\n", plate_scale( 2000 );
```

```text
0.0005
```

- **Method:** It returns 1 divided by the focal length.

### `angular_size`

**In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

- **Call:** `my $result = angular_size( $size, $focal_length );`
  Single precision: `angular_size_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `size` | Number | see meaning | Length of the pixel or sensor, centred on the axis. | Finite and at least 0. |
  | `focal_length` | Number | same unit as stated | The focal length, in the same unit as `size`. | Finite and above 0. |

- **Result:** Type: Perl number. The angle, in radians.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(angular_size);
printf "%.8g\n", angular_size( 0.009, 2000 );
```

```text
4.5e-06
```

- **Method:** It returns 2 times the arctangent of the size divided by twice the focal length.

### `size_from_angle`

**In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

- **Call:** `my $result = size_from_angle( $angle, $focal_length );`
  Single precision: `size_from_angle_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | Number | radians | The angle, in radians. | At least 0 and less than pi. |
  | `focal_length` | Number | see meaning | The result uses its unit. | above 0. |

- **Result:** Type: Perl number. The length on the sensor, in the unit of `focal_length`.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(size_from_angle);
printf "%.8g\n", size_from_angle( 0.0002, 2000 );
```

```text
0.4
```

- **Method:** It returns 2 times the focal length times the tangent of half the angle.

### `focal_plane_angle`

**In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

- **Call:** `my $result = focal_plane_angle( $offset, $focal_length );`
  Single precision: `focal_plane_angle_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `offset` | Number | see meaning | Signed distance from the centre of the sensor. | Any finite number. |
  | `focal_length` | Number | same unit as stated | The focal length, in the same unit. | Finite and above 0. |

- **Result:** Type: Perl number. The angle from the axis, in radians.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `offset` is not finite, or `focal_length` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(focal_plane_angle);
printf "%.8g\n", focal_plane_angle( 0.01, 2000 );
```

```text
5e-06
```

- **Method:** It returns the arctangent of the offset divided by the focal length.

### `focal_plane_offset`

**In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

- **Call:** `my $result = focal_plane_offset( $angle, $focal_length );`
  Single precision: `focal_plane_offset_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | Number | radians | The angle, in radians, between minus pi/2 and pi/2, not including the ends. | none |
  | `focal_length` | Number | see meaning | The result uses its unit. | above 0. |

- **Result:** Type: Perl number. The signed distance from the centre, in the unit of `focal_length`.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(focal_plane_offset);
printf "%.8g\n", focal_plane_offset( 5e-06, 2000 );
```

```text
0.01
```

- **Method:** It returns the focal length times the tangent of the angle.

### `diffraction_limit`

**In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

- **Call:** `my $result = diffraction_limit( $wavelength, $aperture );`
  Single precision: `diffraction_limit_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavelength` | Number | see meaning | The wavelength, of the light. | Finite and above 0. |
  | `aperture` | Number | same unit as stated | Diameter of the telescope opening, in the same unit as the wavelength. | Finite and above 0. |

- **Result:** Type: Perl number. The radius of the first dark ring of the blur of a point, in radians.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `wavelength` or `aperture` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(diffraction_limit);
printf "%.8g\n", diffraction_limit( 5.5e-07, 0.2 );
```

```text
3.3540922e-06
```

- **Method:** It returns 1.22 times the wavelength divided by the aperture.

### `refraction_from_apparent`

**In plain words:** Tells you how much the air lifts a star, when you know where you see it.

- **Call:** `my $result = refraction_from_apparent( $apparent_zenith, $index );`
  Single precision: `refraction_from_apparent_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `apparent_zenith` | Number | radians | Seen zenith distance, in radians. | From 0 to pi/2. |
  | `index` | Number | none | Refractive index of the air at the ground. No unit. | At least 1 (air is about 1.0003). |

- **Result:** Type: Perl number. The size of the bend, in radians.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `apparent_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(refraction_from_apparent);
printf "%.8g\n", refraction_from_apparent( 0.8, 1.0003 );
```

```text
0.00030894071
```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `refraction_from_true`

**In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

- **Call:** `my $result = refraction_from_true( $true_zenith, $index );`
  Single precision: `refraction_from_true_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `true_zenith` | Number | radians | True zenith distance, in radians. | From 0 to pi/2. |
  | `index` | Number | see meaning | Refractive index of the air at the ground. | At least 1. |

- **Result:** Type: Perl number. The size of the bend, in radians.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `true_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(refraction_from_true);
printf "%.8g\n", refraction_from_true( 0.8, 1.0003 );
```

```text
0.00030874986
```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `differential_refraction`

**In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

- **Call:** `my $result = differential_refraction( $true_zenith, $index_1, $index_2 );`
  Single precision: `differential_refraction_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `true_zenith` | Number | radians | The true zenith, in radians. | From 0 to pi/2. |
  | `index_1` | Number | see meaning | Refractive index for the first colour. | At least 1. |
  | `index_2` | Number | see meaning | Refractive index for the second colour. | At least 1. |

- **Result:** Type: Perl number. The difference between the two bends, in radians. It changes sign when you swap the colours.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `true_zenith` is outside its range, or an index is below 1 or not finite. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(differential_refraction);
printf "%.8g\n", differential_refraction( 0.8, 1.00029, 1.00031 );
```

```text
2.0573882e-05
```

- **Method:** It subtracts the two refraction values.

### `refraction_tan_series`

**In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

- **Call:** `my $result = refraction_tan_series( $apparent_zenith, $a, $b );`
  Single precision: `refraction_tan_series_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `apparent_zenith` | Number | radians | The apparent zenith, in radians. | At least 0 and less than pi/2. |
  | `a` | Number | radians | First coefficient, in radians. | Finite. |
  | `b` | Number | radians | Second coefficient, in radians. | Finite. |

- **Result:** Type: Perl number. The size of the bend, in radians.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `apparent_zenith` is outside its range, or `a` or `b` is not finite. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(refraction_tan_series);
printf "%.8g\n", refraction_tan_series( 0.8, 0.00029, -3e-07 );
```

```text
0.00029826771
```

- **Method:** It returns a times the tangent of the zenith angle plus b times its cube.

### `refraction_shell_from_apparent`

**In plain words:** Tells you how much the air bends the light of an object, when the air is a round shell of equal density around the planet. You give the zenith distance that you see.

- **Call:** `my $result = refraction_shell_from_apparent( $apparent_zenith, $index, $radius_ratio );`
  Single precision: `refraction_shell_from_apparent_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `apparent_zenith` | Number | radians | seen zenith distance | From 0 to pi/2. |
  | `index` | Number | none | refractive index of the air at the ground | At least 1 (air is about 1.0003). |
  | `radius_ratio` | Number | none | planet radius divided by the height of the air shell | Above 0 and at most the largest number of the type divided by 4. |

- **Result:** Type: Perl number. The refraction, in radians.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is outside its limits. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: no ray reaches the observer for these inputs, or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(refraction_shell_from_apparent);
printf "%.8g\n", refraction_shell_from_apparent( 0.8, 1.0003, 800 );
```

```text
0.00030814744
```

- **Method:** It follows a ray through a shell of equal density with Snell's law at the top of the shell.

### `refraction_shell_from_true`

**In plain words:** Tells you how much the air bends the light of an object, when the air is a round shell of equal density around the planet. You give the true zenith distance.

- **Call:** `my $result = refraction_shell_from_true( $true_zenith, $index, $radius_ratio );`
  Single precision: `refraction_shell_from_true_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `true_zenith` | Number | radians | true zenith distance | From 0 to pi/2. |
  | `index` | Number | none | refractive index of the air at the ground | At least 1 (air is about 1.0003). |
  | `radius_ratio` | Number | none | planet radius divided by the height of the air shell | Above 0 and at most the largest number of the type divided by 4. |

- **Result:** Type: Perl number. The refraction, in radians.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is outside its limits. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(refraction_shell_from_true);
printf "%.8g\n", refraction_shell_from_true( 0.8, 1.0003, 800 );
```

```text
0.00030795807
```

- **Method:** It solves `refraction_shell_from_apparent` for the seen angle with up to 200 bisection steps.

### `signal_to_noise`

**In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

- **Call:** `my $result = signal_to_noise( $source_rate, $sky_rate, $dark_rate, $read_noise, $pixels, $exposure );`
  Single precision: `signal_to_noise_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `source_rate` | Number | electrons | Electrons for each time unit from the whole source. | Finite and at least 0. |
  | `sky_rate` | Number | electrons | Electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
  | `dark_rate` | Number | electrons | Electrons for each pixel for each time unit from the camera heat. | Finite and at least 0. |
  | `read_noise` | Number | electrons | Electrons (rms) for each pixel from the camera read-out. | Finite and at least 0. |
  | `pixels` | Number | see meaning | Number of pixels in the aperture. A part of a pixel is allowed. | Finite and above 0. |
  | `exposure` | Number | see meaning | Time, in the time unit of the rates. | Finite and above 0. |

- **Result:** Type: Perl number. The signal-to-noise ratio. It has no unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite or is outside its range. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: all noise and the source are 0, or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(signal_to_noise);
printf "%.8g\n", signal_to_noise( 100, 5, 0.1, 3, 9, 60 );
```

```text
63.833399
```

- **Method:** It divides the source count by the square root of the total variance of the counts.

### `exposure_time`

**In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

- **Call:** `my $result = exposure_time( $snr, $source_rate, $sky_rate, $dark_rate, $read_noise, $pixels );`
  Single precision: `exposure_time_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | Number | see meaning | Wanted ratio. | Finite and above 0. |
  | `source_rate` | Number | electrons | Electrons for each time unit. | Finite and above 0. |
  | `sky_rate` | Number | electrons | Electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
  | `dark_rate` | Number | electrons | Electrons for each pixel for each time unit from the camera heat. | Finite and at least 0. |
  | `read_noise` | Number | electrons | Electrons (rms) for each pixel from the camera read-out. | Finite and at least 0. |
  | `pixels` | Number | see meaning | Number of pixels in the aperture. A part of a pixel is allowed. | Finite and above 0. |

- **Result:** Type: Perl number. The exposure time, in the time unit of the rates.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite or is outside its range. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(exposure_time);
printf "%.8g\n", exposure_time( 20, 100, 5, 0.1, 3, 9 );
```

```text
6.3465163
```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the time.

### `limiting_source_rate`

**In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

- **Call:** `my $result = limiting_source_rate( $snr, $exposure, $sky_rate, $dark_rate, $read_noise, $pixels );`
  Single precision: `limiting_source_rate_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | Number | see meaning | Wanted ratio. | Finite and above 0. |
  | `exposure` | Number | see meaning | Time, in the time unit of the rates. | Finite and above 0. |
  | `sky_rate` | Number | electrons | Electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
  | `dark_rate` | Number | electrons | Electrons for each pixel for each time unit from the camera heat. | Finite and at least 0. |
  | `read_noise` | Number | electrons | Electrons (rms) for each pixel from the camera read-out. | Finite and at least 0. |
  | `pixels` | Number | see meaning | Number of pixels in the aperture. A part of a pixel is allowed. | Finite and above 0. |

- **Result:** Type: Perl number. The source rate, in electrons for each time unit from the whole source.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite or is outside its range. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(limiting_source_rate);
printf "%.8g\n", limiting_source_rate( 20, 60, 5, 0.1, 3, 9 );
```

```text
21.39188
```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the source rate. --- **[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library. Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option. <!-- user-page -->

### `signal_to_noise_ccd`

**In plain words:** Tells you how clean a picture is, with the extra noise of a real CCD camera: the noise from the sky estimate and from the digitisation. It is a fuller form of `signal_to_noise`.

- **Call:** `my $result = signal_to_noise_ccd( $source_rate, $sky_rate, $dark_rate, $read_noise, $digitization_noise, $pixels, $sky_pixels, $exposure );`
  Single precision: `signal_to_noise_ccd_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `source_rate` | Number | electrons/time | electrons from the whole source for each time unit | Finite and at least 0. |
  | `sky_rate` | Number | electrons/pixel/time | electrons for each pixel for each time unit from the sky | Finite and at least 0. |
  | `dark_rate` | Number | electrons/pixel/time | electrons for each pixel for each time unit from the camera heat | Finite and at least 0. |
  | `read_noise` | Number | electrons rms | noise of the read-out for each pixel | Finite and at least 0. |
  | `digitization_noise` | Number | electrons rms | noise of the digitisation (gain times the rms of the ADU rounding) | Finite and at least 0. |
  | `pixels` | Number | none | number of pixels in the aperture | Finite and above 0. |
  | `sky_pixels` | Number | none | number of pixels used to estimate the sky | Finite and above 0. |
  | `exposure` | Number | same time unit as the rates | exposure time | Finite and above 0. |

- **Result:** Type: Perl number. The signal-to-noise ratio. It has no unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite or is outside its limits. The inputs are checked in argument order. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the noise or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(signal_to_noise_ccd);
printf "%.8g\n", signal_to_noise_ccd( 100, 5, 0.1, 3, 0.5, 9, 100, 60 );
```

```text
62.922671
```

- **Method:** It uses the `signal_to_noise` equation with the noise of the sky estimate and of the digitisation added.

### `exposure_time_ccd`

**In plain words:** Tells you how long to expose to reach a wanted signal-to-noise ratio, with the extra noise of a real CCD camera. It is a fuller form of `exposure_time`.

- **Call:** `my $result = exposure_time_ccd( $snr, $source_rate, $sky_rate, $dark_rate, $read_noise, $digitization_noise, $pixels, $sky_pixels );`
  Single precision: `exposure_time_ccd_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | Number | none | wanted signal-to-noise ratio | Finite and above 0. |
  | `source_rate` | Number | electrons/time | electrons from the whole source for each time unit | Finite and above 0. |
  | `sky_rate` | Number | electrons/pixel/time | electrons for each pixel for each time unit from the sky | Finite and at least 0. |
  | `dark_rate` | Number | electrons/pixel/time | electrons for each pixel for each time unit from the camera heat | Finite and at least 0. |
  | `read_noise` | Number | electrons rms | noise of the read-out for each pixel | Finite and at least 0. |
  | `digitization_noise` | Number | electrons rms | noise of the digitisation (gain times the rms of the ADU rounding) | Finite and at least 0. |
  | `pixels` | Number | none | number of pixels in the aperture | Finite and above 0. |
  | `sky_pixels` | Number | none | number of pixels used to estimate the sky | Finite and above 0. |

- **Result:** Type: Perl number. The exposure time, in the time unit of the rates.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite or is outside its limits. The inputs are checked in argument order. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the noise or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(exposure_time_ccd);
printf "%.8g\n", exposure_time_ccd( 20, 100, 5, 0.1, 3, 0.5, 9, 100 );
```

```text
6.5549723
```

- **Method:** It solves the `signal_to_noise_ccd` equation for the exposure time.

### `limiting_source_rate_ccd`

**In plain words:** Tells you the faintest source that you can measure at a wanted signal-to-noise ratio, with the extra noise of a real CCD camera. It is a fuller form of `limiting_source_rate`.

- **Call:** `my $result = limiting_source_rate_ccd( $snr, $exposure, $sky_rate, $dark_rate, $read_noise, $digitization_noise, $pixels, $sky_pixels );`
  Single precision: `limiting_source_rate_ccd_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | Number | none | wanted signal-to-noise ratio | Finite and above 0. |
  | `exposure` | Number | same time unit as the rates | exposure time | Finite and above 0. |
  | `sky_rate` | Number | electrons/pixel/time | electrons for each pixel for each time unit from the sky | Finite and at least 0. |
  | `dark_rate` | Number | electrons/pixel/time | electrons for each pixel for each time unit from the camera heat | Finite and at least 0. |
  | `read_noise` | Number | electrons rms | noise of the read-out for each pixel | Finite and at least 0. |
  | `digitization_noise` | Number | electrons rms | noise of the digitisation (gain times the rms of the ADU rounding) | Finite and at least 0. |
  | `pixels` | Number | none | number of pixels in the aperture | Finite and above 0. |
  | `sky_pixels` | Number | none | number of pixels used to estimate the sky | Finite and above 0. |

- **Result:** Type: Perl number. The source rate, in electrons for each time unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite or is outside its limits. The inputs are checked in argument order. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the noise or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(limiting_source_rate_ccd);
printf "%.8g\n", limiting_source_rate_ccd( 20, 60, 5, 0.1, 3, 0.5, 9, 100 );
```

```text
22.167706
```

- **Method:** It solves the `signal_to_noise_ccd` equation for the source rate.

### `dawes_limit`

**In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

- **Call:** `my $result = dawes_limit( $aperture );`
  Single precision: `dawes_limit_f32` takes the same input. It rounds the input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aperture` | Number | millimetres | Diameter of the telescope opening. | Finite and above 0. |

- **Result:** Type: Perl number. The limit, in radians.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `aperture` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(dawes_limit);
printf "%.8g\n", dawes_limit( 200 );
```

```text
2.8119194e-06
```

- **Method:** It returns 116 arcseconds divided by the aperture in millimetres, converted to radians.

### `seeing_fwhm_fried`

**In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

- **Call:** `my $result = seeing_fwhm_fried( $wavelength, $r0 );`
  Single precision: `seeing_fwhm_fried_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavelength` | Number | same unit as `r0` | The wavelength of the light. | Finite and above 0. |
  | `r0` | Number | same unit as `wavelength` | The Fried parameter at the observing wavelength. | Finite and above 0. |

- **Result:** Type: Perl number. The long-exposure blur, in radians.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `wavelength` or `r0` is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(seeing_fwhm_fried);
printf "%.8g\n", seeing_fwhm_fried( 5.5e-07, 0.1 );
```

```text
5.39e-06
```

- **Method:** It returns 0.98 times the wavelength divided by `r0`.

### `seeing_fwhm_power`

**In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

- **Call:** `my $result = seeing_fwhm_power( $fwhm_ref, $wavelength, $reference_wavelength );`
  Single precision: `seeing_fwhm_power_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fwhm_ref` | Number | radians | The seeing blur at the reference wavelength. | Finite and above 0. |
  | `wavelength` | Number | same unit as `reference_wavelength` | The wanted wavelength. | Finite and above 0. |
  | `reference_wavelength` | Number | same unit as `wavelength` | The wavelength of the measured blur. | Finite and above 0. |

- **Result:** Type: Perl number. The blur at `wavelength`, in radians.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is not finite or is 0 or below. To correct it: Give the input that `field` names a value inside its limits.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(seeing_fwhm_power);
printf "%.8g\n", seeing_fwhm_power( 2e-05, 5.5e-07, 1.0e-06 );
```

```text
2.2540184e-05
```

- **Method:** It multiplies `fwhm_ref` by the wavelength ratio to the power -1/5.

### `ozone_column_from_dobson`

**In plain words:** Changes an ozone column in Dobson units into molecules for each square centimetre.

- **Call:** `my $result = ozone_column_from_dobson( $dobson );`
  Single precision: `ozone_column_from_dobson_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dobson` | Number | Dobson unit | ozone column | Finite and at least 0. |

- **Result:** Type: Perl number. The column in molecules per cm^2.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `dobson` is not finite or is below 0. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(ozone_column_from_dobson);
printf "%.8g\n", ozone_column_from_dobson( 300 );
```

```text
8.0603403e+18
```

- **Method:** It multiplies by 101325e22 divided by (1380649 times 27315).

### `ozone_optical_depth`

**In plain words:** Gives the optical depth of ozone for one wavelength from the cross section and the column.

- **Call:** `my $result = ozone_optical_depth( $cross_section, $dobson );`
  Single precision: `ozone_optical_depth_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cross_section` | Number | cm^2 per molecule | ozone cross section at the wavelength | Finite and at least 0. |
  | `dobson` | Number | Dobson unit | ozone column | Finite and at least 0. |

- **Result:** Type: Perl number. The optical depth. It has no unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `cross_section` or `dobson` is outside its limits. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(ozone_optical_depth);
printf "%.8g\n", ozone_optical_depth( 2e-19, 300 );
```

```text
1.6120681
```

- **Method:** It multiplies the cross section by the column in molecules per cm^2.

### `ozone_extinction_magnitude`

**In plain words:** Gives the extinction by ozone in magnitudes, from its optical depth and the airmass.

- **Call:** `my $result = ozone_extinction_magnitude( $optical_depth, $airmass );`
  Single precision: `ozone_extinction_magnitude_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `optical_depth` | Number | none | ozone optical depth | Finite and at least 0. |
  | `airmass` | Number | none | airmass of the line of sight | Finite and at least 0. |

- **Result:** Type: Perl number. The extinction in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `optical_depth` or `airmass` is outside its limits. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(ozone_extinction_magnitude);
printf "%.8g\n", ozone_extinction_magnitude( 0.02, 1.5 );
```

```text
0.032572086
```

- **Method:** It multiplies 2.5 over the natural logarithm of 10 by the depth and the airmass.

### `ozone_cross_section_interpolated`

**In plain words:** Reads the ozone cross section at one wavelength from a table, by linear interpolation.

- **Call:** `my $result = ozone_cross_section_interpolated( $wavelengths, $cross_sections, $wavelength );`
  Single precision: `ozone_cross_section_interpolated_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavelengths` | Array reference of numbers | same unit as `wavelength` | table wavelengths | Finite, rising, at least two points. |
  | `cross_sections` | Array reference of numbers | cm^2 per molecule | table cross sections | Same length as `wavelengths`; finite and at least 0. |
  | `wavelength` | Number | same unit as `wavelengths` | wavelength to read | Inside the table range. |

- **Result:** Type: Perl number. The cross section in cm^2 per molecule.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is outside its limits; `field` names it. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(ozone_cross_section_interpolated);
printf "%.8g\n", ozone_cross_section_interpolated( [ 300, 400, 500 ], [ 4e-19, 2e-19, 1e-19 ], 450 );
```

```text
1.5e-19
```

- **Method:** It finds the two table points around the wavelength and interpolates in a straight line.

### `ozone_optical_depth_from_table`

**In plain words:** Gives the optical depth of ozone at one wavelength from a cross-section table and the column.

- **Call:** `my $result = ozone_optical_depth_from_table( $wavelengths, $cross_sections, $wavelength, $dobson );`
  Single precision: `ozone_optical_depth_from_table_f32` takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavelengths` | Array reference of numbers | same unit as `wavelength` | table wavelengths | Finite, rising, at least two points. |
  | `cross_sections` | Array reference of numbers | cm^2 per molecule | table cross sections | Same length as `wavelengths`; finite and at least 0. |
  | `wavelength` | Number | same unit as `wavelengths` | wavelength to find the depth at | Inside the table range. |
  | `dobson` | Number | Dobson unit | ozone column | Finite and at least 0. |

- **Result:** Type: Perl number. The optical depth. It has no unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: an input is outside its limits; `field` names it. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(ozone_optical_depth_from_table);
printf "%.8g\n", ozone_optical_depth_from_table( [ 300, 400, 500 ], [ 4e-19, 2e-19, 1e-19 ], 450, 300 );
```

```text
1.2090511
```

- **Method:** It interpolates the cross section, then multiplies it by the column in molecules per cm^2.

### `dust_extinction_ratio`

**In plain words:** Gives the ratio A(lambda)/A(V) of a dust curve at one wavelength.

- **Call:** `my $result = dust_extinction_ratio( $curve, $wavelength_um, $r_v );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | Whole number | none | 0 CCM 1989, 1 CCM with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar of Gordon 2003 | One of 0 to 3. |
  | `wavelength_um` | Number | micrometre | wavelength | Inside the range of the curve. |
  | `r_v` | Number | none | total to selective extinction | Finite and positive. |

- **Result:** Type: Perl number. The ratio of the extinction at the wavelength to the extinction in V.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `curve` or `wavelength_um` or `r_v` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(dust_extinction_ratio);
printf "%.8g\n", dust_extinction_ratio( 0, 1/1.82, 3.1 );
```

```text
1
```

- **Method:** It calls the Rust function `dust_extinction_ratio` through the C library.

### `dust_extinction_coefficient`

**In plain words:** Gives A(lambda)/E(B-V) of a dust curve at one wavelength.

- **Call:** `my $result = dust_extinction_coefficient( $curve, $wavelength_um, $r_v );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | Whole number | none | curve number, as for dust_extinction_ratio | One of 0 to 3. |
  | `wavelength_um` | Number | micrometre | wavelength | Inside the range of the curve. |
  | `r_v` | Number | none | total to selective extinction | Finite and positive. |

- **Result:** Type: Perl number. Magnitudes of extinction for each magnitude of E(B-V).

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `curve` or `wavelength_um` or `r_v` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(dust_extinction_coefficient);
printf "%.8g\n", dust_extinction_coefficient( 0, 0.55, 3.1 );
```

```text
3.096435
```

- **Method:** It calls the Rust function `dust_extinction_coefficient` through the C library.

### `dust_extinction_magnitude`

**In plain words:** Gives the extinction in magnitudes at one wavelength for a colour excess.

- **Call:** `my $result = dust_extinction_magnitude( $curve, $wavelength_um, $r_v, $colour_excess );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | Whole number | none | curve number, as for dust_extinction_ratio | One of 0 to 3. |
  | `wavelength_um` | Number | micrometre | wavelength | Inside the range of the curve. |
  | `r_v` | Number | none | total to selective extinction | Finite and positive. |
  | `colour_excess` | Number | magnitude | E(B-V) | Finite. |

- **Result:** Type: Perl number. The extinction in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `curve` or `wavelength_um` or `r_v` or `colour_excess` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(dust_extinction_magnitude);
printf "%.8g\n", dust_extinction_magnitude( 0, 0.55, 3.1, 0.3 );
```

```text
0.9289305
```

- **Method:** It calls the Rust function `dust_extinction_magnitude` through the C library.

### `flux_corrected_for_extinction`

**In plain words:** Gives the flux that a source would have without dust extinction.

- **Call:** `my $result = flux_corrected_for_extinction( $flux, $extinction_magnitude );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux` | Number | any flux unit | observed flux | Finite. |
  | `extinction_magnitude` | Number | magnitude | extinction | Finite. |

- **Result:** Type: Perl number. The corrected flux in the unit of the input.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `flux` or `extinction_magnitude` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(flux_corrected_for_extinction);
printf "%.8g\n", flux_corrected_for_extinction( 10, 0.5 );
```

```text
15.848932
```

- **Method:** It calls the Rust function `flux_corrected_for_extinction` through the C library.

### `colour_excess_from_line_ratio`

**In plain words:** Gives E(B-V) from an observed line ratio, for example the Balmer decrement.

- **Call:** `my $result = colour_excess_from_line_ratio( $observed_ratio, $intrinsic_ratio, $k_numerator, $k_denominator );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `observed_ratio` | Number | none | observed line ratio | Finite and positive. |
  | `intrinsic_ratio` | Number | none | intrinsic line ratio | Finite and positive. |
  | `k_numerator` | Number | none | curve value at the first line | Finite. |
  | `k_denominator` | Number | none | curve value at the second line | Finite and different from k_numerator. |

- **Result:** Type: Perl number. The colour excess E(B-V) in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `observed_ratio` or `intrinsic_ratio` or `k_numerator` or `k_denominator` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(colour_excess_from_line_ratio);
printf "%.8g\n", colour_excess_from_line_ratio( 3.5, 2.86, 3.33, 2.53 );
```

```text
-0.27406879
```

- **Method:** It calls the Rust function `colour_excess_from_line_ratio` through the C library.

### `stellar_colour_excess`

**In plain words:** Gives the stellar colour excess from the nebular one.

- **Call:** `my $result = stellar_colour_excess( $nebular_colour_excess, $stellar_to_nebular );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nebular_colour_excess` | Number | magnitude | nebular E(B-V) | Finite. |
  | `stellar_to_nebular` | Number | none | ratio of stellar to nebular excess | Finite. |

- **Result:** Type: Perl number. The stellar E(B-V) in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `nebular_colour_excess` or `stellar_to_nebular` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(stellar_colour_excess);
printf "%.8g\n", stellar_colour_excess( 0.4, 0.44 );
```

```text
0.176
```

- **Method:** It calls the Rust function `stellar_colour_excess` through the C library.

### `air_refractivity`

**In plain words:** Gives n - 1 of air for a vacuum wavelength.

- **Call:** `my $result = air_refractivity( $air_set, $vacuum_wavelength );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `air_set` | Whole number | none | 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999 | One of 0 to 3. |
  | `vacuum_wavelength` | Number | angstrom | vacuum wavelength | Inside the range of the set. |

- **Result:** Type: Perl number. The value n - 1, without unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `air_set` or `vacuum_wavelength` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(air_refractivity);
printf "%.8g\n", air_refractivity( 0, 5500 );
```

```text
0.00027783764
```

- **Method:** It calls the Rust function `air_refractivity` through the C library.

### `air_wavelength_from_vacuum`

**In plain words:** Changes a vacuum wavelength into the wavelength in air.

- **Call:** `my $result = air_wavelength_from_vacuum( $air_set, $vacuum_wavelength );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `air_set` | Whole number | none | air set, as for air_refractivity | One of 0 to 3. |
  | `vacuum_wavelength` | Number | angstrom | vacuum wavelength | Inside the range of the set. |

- **Result:** Type: Perl number. The wavelength in air, in angstrom.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `air_set` or `vacuum_wavelength` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(air_wavelength_from_vacuum);
printf "%.8g\n", air_wavelength_from_vacuum( 0, 5500 );
```

```text
5498.4723
```

- **Method:** It calls the Rust function `air_wavelength_from_vacuum` through the C library.

### `vacuum_wavelength_from_air`

**In plain words:** Changes a wavelength in air into the vacuum wavelength.

- **Call:** `my $result = vacuum_wavelength_from_air( $air_set, $air_wavelength );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `air_set` | Whole number | none | air set, as for air_refractivity | One of 0 to 3. |
  | `air_wavelength` | Number | angstrom | wavelength in air | Inside the range of the set. |

- **Result:** Type: Perl number. The vacuum wavelength in angstrom.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `air_set` or `air_wavelength` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(vacuum_wavelength_from_air);
printf "%.8g\n", vacuum_wavelength_from_air( 0, 5500 );
```

```text
5501.5281
```

- **Method:** It calls the Rust function `vacuum_wavelength_from_air` through the C library.

### `velocity_from_redshift`

**In plain words:** Gives a velocity from a redshift in one of three conventions.

- **Call:** `my $result = velocity_from_redshift( $convention, $redshift );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `convention` | Whole number | none | 0 radio, 1 optical, 2 relativistic | One of 0 to 2. |
  | `redshift` | Number | none | redshift | Finite and inside the range of the convention. |

- **Result:** Type: Perl number. The velocity in km/s.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `convention` or `redshift` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(velocity_from_redshift);
printf "%.8g\n", velocity_from_redshift( 2, 0.1 );
```

```text
28487.066
```

- **Method:** It calls the Rust function `velocity_from_redshift` through the C library.

### `redshift_from_velocity`

**In plain words:** Gives a redshift from a velocity in one of three conventions.

- **Call:** `my $result = redshift_from_velocity( $convention, $velocity_km_s );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `convention` | Whole number | none | 0 radio, 1 optical, 2 relativistic | One of 0 to 2. |
  | `velocity_km_s` | Number | km/s | velocity | Finite and inside the range of the convention. |

- **Result:** Type: Perl number. The redshift, without unit.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `convention` or `velocity_km_s` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(redshift_from_velocity);
printf "%.8g\n", redshift_from_velocity( 2, 1000 );
```

```text
0.0033412228
```

- **Method:** It calls the Rust function `redshift_from_velocity` through the C library.

### `velocity_from_wavelength`

**In plain words:** Gives a velocity from an observed and a rest wavelength.

- **Call:** `my $result = velocity_from_wavelength( $convention, $wavelength, $rest_wavelength );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `convention` | Whole number | none | 0 radio, 1 optical, 2 relativistic | One of 0 to 2. |
  | `wavelength` | Number | angstrom | observed wavelength | Finite and positive. |
  | `rest_wavelength` | Number | angstrom | rest wavelength | Finite and positive. |

- **Result:** Type: Perl number. The velocity in km/s.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `convention` or `wavelength` or `rest_wavelength` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(velocity_from_wavelength);
printf "%.8g\n", velocity_from_wavelength( 1, 6570, 6562.8 );
```

```text
328.90012
```

- **Method:** It calls the Rust function `velocity_from_wavelength` through the C library.

### `line_width_km_s`

**In plain words:** Changes a line width into km/s.

- **Call:** `my $result = line_width_km_s( $width, $wavelength );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | Number | any length unit | line width | Finite and not negative. |
  | `wavelength` | Number | same unit as width | line centre | Finite and positive. |

- **Result:** Type: Perl number. The width in km/s.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `width` or `wavelength` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(line_width_km_s);
printf "%.8g\n", line_width_km_s( 2, 6562.8 );
```

```text
91.361144
```

- **Method:** It calls the Rust function `line_width_km_s` through the C library.

### `line_width_intrinsic`

**In plain words:** Removes the width of the instrument from an observed line width.

- **Call:** `my $result = line_width_intrinsic( $observed_width, $instrumental_width );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `observed_width` | Number | any unit | observed width | Not smaller than instrumental_width. |
  | `instrumental_width` | Number | same unit | instrument width | Finite and not negative. |

- **Result:** Type: Perl number. The intrinsic width in the unit of the inputs.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `observed_width` or `instrumental_width` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(line_width_intrinsic);
printf "%.8g\n", line_width_intrinsic( 5, 3 );
```

```text
4
```

- **Method:** It calls the Rust function `line_width_intrinsic` through the C library.

### `k_correction_power_law`

**In plain words:** Gives the K-correction of a power-law spectrum.

- **Call:** `my $result = k_correction_power_law( $redshift, $spectral_index );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `redshift` | Number | none | redshift | Finite and greater than -1. |
  | `spectral_index` | Number | none | spectral index | Finite. |

- **Result:** Type: Perl number. The K-correction in magnitudes.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `redshift` or `spectral_index` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(k_correction_power_law);
printf "%.8g\n", k_correction_power_law( 0.5, -0.7 );
```

```text
-0.13206844
```

- **Method:** It calls the Rust function `k_correction_power_law` through the C library.

### `log10_nu_l_nu`

**In plain words:** Gives log10 of nu L_nu in erg/s from a flux density.

- **Call:** `my $result = log10_nu_l_nu( $flux_density_jy, $wavelength, $luminosity_distance_pc );`
  This function has no `_f32` twin.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density_jy` | Number | Jy | flux density | Finite and positive. |
  | `wavelength` | Number | angstrom | wavelength | Finite and positive. |
  | `luminosity_distance_pc` | Number | parsec | luminosity distance | Finite and positive. |

- **Result:** Type: Perl number. The log10 of nu L_nu in erg/s.

- **Errors:** The call throws an error object (see [Errors](#errors)). These errors can happen:

  - `InvalidInput`: `flux_density_jy` or `wavelength` or `luminosity_distance_pc` is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that `field` names a value inside its limits.
  - `NoValue`: the result is not finite. To correct it: Use inputs that give a finite result.

- **Example:** The inputs are examples. They are not calibration data.

```perl
use Math::RiceMath::AstroObs qw(log10_nu_l_nu);
printf "%.8g\n", log10_nu_l_nu( 1e-3, 5500, 1e8 );
```

```text
42.814369
```

- **Method:** It calls the Rust function `log10_nu_l_nu` through the C library.

## Calls with measured numbers

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md): when to use it, warnings, and unavailable outputs.

Each function in the table above also takes a measured number in place of a plain number. A measured number is a hash reference `{ value => ..., std_dev => ... }`. The `std_dev` is the standard deviation of the measurement, in the unit of the value. A temperature `std_dev` is a difference. You can mix measured and plain arguments, in the original order. A plain argument counts as exact (a `std_dev` of 0). A call with measured arguments returns a hash reference with `value`, `std_dev`, `gradient`, `warnings` and `unavailable`.

Plain calls do not change. A call with only plain numbers has the same arguments, result, errors and bits as before.

```perl
use strict;
use warnings;
use Math::RiceMath::AstroObs qw(observed_magnitude);

# Plain call: a number.
printf "plain: %.6f\n", observed_magnitude( 10.0, 0.2, 1.5 );

# The same call, with a measured magnitude and a measured airmass.
my $r = observed_magnitude( { value => 10.0, std_dev => 0.02 }, 0.2, { value => 1.5, std_dev => 0.05 } );
printf "measured: %.6f std_dev %.6f\n", $r->{value}, $r->{std_dev};
printf "gradient: %s\n", join q{ }, map { sprintf '%.3f', $_ } @{ $r->{gradient} };
```

The library treats the inputs as independent. `std_dev` is the square root of the sum of (`gradient[i]` times the `std_dev` of input `i`) squared. The value is bit for bit the plain result. If your inputs are correlated, use the `gradient` to calculate the variance yourself: variance = sum over `i` and `j` of `gradient[i]` times `gradient[j]` times the covariance of inputs `i` and `j`.

```perl
# Two inputs with a correlation of 0.5: the variance from the gradient.
my @g = @{ $r->{gradient} };
my @s = ( 0.02, 0, 0.05 );
my @rho = ( [ 1, 0, 0.5 ], [ 0, 1, 0 ], [ 0.5, 0, 1 ] );
my $variance = 0;
for my $i ( 0 .. 2 ) { for my $j ( 0 .. 2 ) { $variance += $g[$i] * $g[$j] * $rho[$i][$j] * $s[$i] * $s[$j]; } }
printf "correlated std_dev %.6f\n", sqrt $variance;
```

Rules:

- A negative, infinite or NaN `std_dev` throws an `InvalidInput` error with the field `std_dev`.
- A RiceMath `Uncertain` object throws an error. Converting it would lose its correlations. Pass the values, the `std_dev` values and the gradient instead.
- An invalid nominal point throws the same error as the plain call.
- When the interval of two standard deviations leaves the range of an input, the call returns the full result and `carp` warns `near_limit` with the name of the input. The warning is also in `warnings`.
- Near a seam of the formula, the call uses one complete gradient and warns `near_limit`. When the formula jumps at a seam, the affected outputs are `undef` and the reason for each is in `unavailable`. The other outputs stay normal.

## Errors

A call that fails throws an error object. Catch it with `eval`. Save `$@` at once, then check `ref` and `->isa` before you use the accessors, as the second Quick start program shows.

All error classes inherit from `Math::RiceMath::AstroObs::Error`. The object turns into a message when you print it.

| Subclass under `Math::RiceMath::AstroObs::Error::` | Meaning |
|---|---|
| `InvalidInput` | An input is not finite, or it breaks a rule of its limits. |
| `NoValue` | The inputs are valid, but no finite result or no solution exists. |
| `NullPointer` | A required C pointer is null. |
| `Panic` | The native library caught an unwinding panic. |
| `UnknownError` | Another native failure. |
| `LibraryNotFound` | The chosen shared-library file does not exist. |

Fields of an error object (read each with a method of the same name):

- `status`: the numeric status code of the C library.
- `kind` and `kind_name`: the class of the error, as a number and as a name.
- `field`: the name of the input that is wrong.
- `reason`: the cause.
- `position`: the place of the input in the C argument list, from 0. Array lengths count as arguments. It is undef when no input is named.
- `set`: bits that tell which of the next fields hold a value.
- `expected`, `found`, `index`, `expected_value` and `found_value`: numeric details. Each one is undef unless its bit is in `set`.

For example, a bad second input of `airmass_spherical` gives status 513, kind 1, kind name `invalid_input`, position 1 and field `radius_ratio`.

`LibraryNotFound` names the chosen path and the fallback path in its message. It has no native-call fields. A wrong number of arguments, or a value that is not an array reference for an array input, throws a plain string. Some loader failures also throw a string. So not every exception is an error object: check `ref` first.

## Number types

- A plain name (for example `airmass_spherical`) computes in f64, double precision.
- A name that ends in `_f32` rounds each input to a C float, computes in single precision, and widens the result to a Perl number.
- Use a Perl with double-precision numbers (the usual build) to keep all bits of an f64 result.
- Scalar functions return a Perl number. `langley_fit` returns a hash reference with `slope` and `intercept`.
- `langley_fit` takes two array references of equal length, with at least two points. `magnitude_total` takes one array reference that is not empty. The binding passes the lengths and pointers to C.

## Accuracy

The Perl binding calls the C library, and the C library calls the Rust core. The Rust core computes every result. The binding does no maths of its own.

The test rows of the core were checked against values that the tests did not make by themselves:

- Values from the `mpmath` library at 60 digits, from the defining relation of each function.
- A second check of those values with other formulas, integrals or roots.
- Values from `numpy` and `scipy` in float64, where they have the same function.

The report is [docs/validation-report.json](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/validation-report.json). It covers the 39 functions of the core, in f64 and in f32. Its measure is the error divided by (machine epsilon times a scale set by the condition of the case). It is not a relative error. A value of 1 means about one rounding step.

- Largest value for f64: 10.5.
- Largest value for f32: 9.14.

The 14 functions that are only in the C library and the Perl binding are not in that report. They are: `optical_depth_power_law`, `angstrom_exponent`, `rayleigh_optical_depth`, `zenith_distance_rate`, `parallactic_angle_rate`, `magnitude_total`, `surface_brightness`, `apparent_magnitude`, `magnitude_error_from_snr`, `refraction_shell_from_apparent`, `refraction_shell_from_true`, and the three `_ccd` functions.

## Settings

The class `Math::RiceMath::AstroObs::Settings` holds the settings: `new`, `from_file`, `from_env`, `get`, `set`, `set_named`, `apply_yaml`, `apply_env_text`, `apply_env_var`, `yaml` (the written text), `fingerprint`, `validate`, `describe` and `copy`. `settings_from_process()` gives the settings of the process.

Each function that has a settings form in the library takes a last argument `{ settings => $settings }`. Then give only the numbers of the settings form: the selector arguments (curve, air set, convention) are not given, because the settings hold them. For example `dawes_limit( 100, { settings => $s } )`.

The layers, from the first to the last: the defaults, the file that the variable `RICEMATH_CONFIG` names, the variables `RICEMATH_ASTROOBS_*`, the calls of your program, and the settings argument of a call. The package does not look for a file in any folder. The C library reads the config text (`.yml` or `.env`); the package only reads the file and the variables. A call without the settings argument gives the same bits as before. A refused text stops with the error type of the package; the error holds the key and the line. The error is a `Math::RiceMath::AstroObs::Error`: `field` is the key and `index` is the line.

## Release notes

Newest first. This is what a Perl user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/CHANGELOG.md).

- **Unreleased:** no change for users yet.
- **0.1.1:** the Perl module is version 0.1.1. Version 0.1.2 is on CPAN: `cpanm Math::RiceMath::AstroObs`. To build 0.1.1 from a checkout, see the Install section.
- **0.1.0:** the C library that the Perl module calls has the functions in f64 and f32, status codes and a header. Each failing call names the input that is wrong.

## Help

Open an issue at [the issues page](https://github.com/ricemath/ricemath-astro-obs/issues).

## Technical notes

These notes are for people who work on the binding.

### Why this route

FFI::Platypus calls the existing C library without a compiled Perl extension or another implementation of the formulas. The binding declares argument types, owns output and error buffers, and converts nonzero status codes to error objects. See [the C API guide](c-api.md).

For the units and the domains, see [the C function units](c-api.md#functions-and-units) and [the Rust input rules](../README.md#errors-input-rules-and-float-types). For the status codes, see [C status and detail rules](c-api.md#status-codes-and-memory-rules). Tests use Test2::V0. Distribution checks otherwise use Perl core modules. Nothing is published by the build or the tests.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
