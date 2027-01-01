# ricemath-astro-obs, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

This library does the sums that an observer of the night sky needs. It answers questions like these: how much of a star's light does the air take away? How long must the camera expose to get a clean picture? How big is one pixel on the sky? Amateur astronomers, students, and people who write software for telescopes use it. For example, you plan to take a picture of a faint galaxy low in the sky. You give the library the angle of the galaxy and the numbers of your camera. It tells you how much light the air takes away and how long you must expose. You can then plan the night before you go outside. Each function takes plain numbers and gives back one number or an error.

This page is for the C library of `ricemath-astro-obs`. It has 53 functions. Each function has a double (`f64`) form and a float (`f32`) form, and both forms give the same result bits as the Rust library. The library keeps no state and does not allocate memory. The header also works in C++: it has `extern "C"` guards.

## Install

The C library is in this repository. It is in no package registry, so you build it from a checkout. You need a Rust toolchain (`cargo`, Rust 1.85 or later) and a C99 compiler. The commands below are for Linux.

```sh
cargo build --release -p ricemath-astro-obs-capi
python3 -I tools/gen_capi.py
```

The build makes a static library (`target/release/libricemath_astro_obs_capi.a`) and a shared library (`target/release/libricemath_astro_obs_capi.so`). The second command writes the header `capi/include/ricemath_astroobs.h`.

The shared library records only its short name (`libricemath_astro_obs_capi.so`, or `@rpath/libricemath_astro_obs_capi.dylib` on macOS), not the build folder. A program finds it in a standard system folder, in a folder named by `LD_LIBRARY_PATH` (`DYLD_LIBRARY_PATH` on macOS), or in an rpath that the program was linked with.

Link a program statically:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_astro_obs_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_astro_obs_capi -o prog
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" ./prog
```

Import line:

```c
#include "ricemath_astroobs.h"
```

## Quick start

A program that gets a result:

```c
#include <stdio.h>
#include <stdint.h>
#include "ricemath_astroobs.h"

int main(void) {
    double airmass;
    int32_t code = rm_astroobs_airmass_plane_parallel(0.5, &airmass, NULL);
    if (code != RM_ASTROOBS_OK) {
        printf("error: %s\n", rm_astroobs_error_kind_name(code));
        return 1;
    }
    printf("airmass at zenith distance 0.5 rad: %.12g\n", airmass);
    return 0;
}
```

```text
airmass at zenith distance 0.5 rad: 1.13949392732
```

A program that shows an error. The radius ratio 0 is not allowed. The code is `kind + 256 * (position + 1)`, so the code 513 means kind 1 at C position 1:

```c
#include <stdio.h>
#include <stdint.h>
#include "ricemath_astroobs.h"

int main(void) {
    double airmass;
    rm_astroobs_error_detail detail;
    int32_t code = rm_astroobs_airmass_spherical(0.5, 0.0, &airmass, &detail);
    if (code != RM_ASTROOBS_OK) {
        printf("code %d, kind %d (%s), position %d\n", (int)code, (int)rm_astroobs_error_kind(code),
               rm_astroobs_error_kind_name(code), (int)(code / 256 - 1));
        printf("input: %s\nreason: %s\n", detail.field, detail.reason);
        return 1;
    }
    printf("airmass: %.12g\n", airmass);
    return 0;
}
```

```text
code 513, kind 1 (invalid_input), position 1
input: radius_ratio
reason: must be finite and greater than 0
```

A longer program is [capi/examples/example.c](https://github.com/ricemath/ricemath-astro-obs/blob/main/capi/examples/example.c). Its output is:

<!-- expected output of capi/examples/example.c -->
```text
airmass_spherical: 2.74777954748
airmass_exponential: 2.73630915593
refraction_from_apparent: 0.000160073629317
langley_fit: slope 0.15 intercept 10
ab_magnitude: -6.56222822304e-05
exposure_time: 6.90733519652
airmass_spherical_f32: 2.74778
error: code 513 kind 1 invalid_input position 1 (radius_ratio)
```

## Functions

Each function name has a `double` form `rm_astroobs_<name>` and a `float` form `rm_astroobs_<name>_f32`. The arguments follow the order of the Inputs table, then `out`, then `detail`. Each function returns an `int32_t` status code (0 is success). Angles are in radians. Pointers: `out` and the input arrays must not be null; `detail` may be null. The caller owns all memory; the library allocates none.

| Function | Result |
|---|---|
| [`airmass_plane_parallel`](#airmass_plane_parallel) | The airmass. |
| [`airmass_spherical`](#airmass_spherical) | The airmass. |
| [`airmass_exponential`](#airmass_exponential) | The airmass. |
| [`airmass_young_irvine`](#airmass_young_irvine) | The airmass. |
| [`airmass_hardie`](#airmass_hardie) | The airmass. |
| [`airmass_rozenberg`](#airmass_rozenberg) | The airmass. |
| [`airmass_kasten_young`](#airmass_kasten_young) | The airmass. |
| [`airmass_young`](#airmass_young) | The airmass. |
| [`airmass_pickering`](#airmass_pickering) | The airmass. |
| [`refraction_from_apparent`](#refraction_from_apparent) | The size of the bend, in radians. |
| [`refraction_from_true`](#refraction_from_true) | The size of the bend, in radians. |
| [`differential_refraction`](#differential_refraction) | The difference between the two bends, in radians. |
| [`refraction_tan_series`](#refraction_tan_series) | The size of the bend, in radians. |
| [`zenith_distance`](#zenith_distance) | The zenith distance, in radians, from 0 to pi. |
| [`parallactic_angle`](#parallactic_angle) | The parallactic angle, in radians, from minus pi to pi. |
| [`hour_angle_at_zenith_distance`](#hour_angle_at_zenith_distance) | The hour angle, in radians, from 0 to pi. |
| [`observed_magnitude`](#observed_magnitude) | The magnitude seen from the ground, in magnitudes. |
| [`extra_atmospheric_magnitude`](#extra_atmospheric_magnitude) | The magnitude above the air, in magnitudes. |
| [`transmission`](#transmission) | A number from 0 to 1. |
| [`extinction_from_optical_depth`](#extinction_from_optical_depth) | The extinction coefficient, in magnitudes for each unit of airmass. |
| [`optical_depth_from_extinction`](#optical_depth_from_extinction) | The optical depth. |
| [`magnitude_from_flux_ratio`](#magnitude_from_flux_ratio) | The magnitude of the first source minus the magnitude of the second, in magnitudes. |
| [`flux_ratio_from_magnitude`](#flux_ratio_from_magnitude) | The flux of the first source divided by the flux of the second. |
| [`magnitude_sum`](#magnitude_sum) | The magnitude of both sources together, in magnitudes. |
| [`distance_modulus`](#distance_modulus) | The distance modulus, in magnitudes. |
| [`distance_from_modulus`](#distance_from_modulus) | The distance, in parsec. |
| [`absolute_magnitude`](#absolute_magnitude) | The absolute magnitude, in magnitudes. |
| [`magnitude_per_pixel`](#magnitude_per_pixel) | The magnitude of one pixel, in magnitudes. |
| [`count_rate`](#count_rate) | The count rate, in counts for each time unit of the zero point. |
| [`ab_magnitude`](#ab_magnitude) | The AB magnitude, in magnitudes. |
| [`flux_density_from_ab`](#flux_density_from_ab) | The flux density per unit of frequency, in jansky. |
| [`st_magnitude`](#st_magnitude) | The ST magnitude, in magnitudes. |
| [`flux_density_from_st`](#flux_density_from_st) | The flux density per unit of wavelength, in erg per second per square centimetre per angstrom. |
| [`flux_nu_from_lambda`](#flux_nu_from_lambda) | The flux density per unit of frequency, in jansky. |
| [`flux_lambda_from_nu`](#flux_lambda_from_nu) | The flux density per unit of wavelength, in erg per second per square centimetre per angstrom. |
| [`plate_scale`](#plate_scale) | Radians for each unit of length. |
| [`angular_size`](#angular_size) | The angle, in radians. |
| [`size_from_angle`](#size_from_angle) | The length on the sensor, in the unit of `focal_length`. |
| [`focal_plane_angle`](#focal_plane_angle) | The angle from the axis, in radians. |
| [`focal_plane_offset`](#focal_plane_offset) | The signed distance from the centre, in the unit of `focal_length`. |
| [`diffraction_limit`](#diffraction_limit) | The radius of the first dark ring of the blur of a point, in radians. |
| [`signal_to_noise`](#signal_to_noise) | The signal-to-noise ratio. |
| [`exposure_time`](#exposure_time) | The exposure time, in the time unit of the rates. |
| [`limiting_source_rate`](#limiting_source_rate) | The source rate, in electrons for each time unit from the whole source. |
| [`langley_fit`](#langley_fit) | A `LineFit` with a `slope` (the extinction, in magnitudes for each unit of airmass) and an `intercept` (the magnitude above the air). |
| [`optical_depth_power_law`](#optical_depth_power_law) | The optical depth at `wavelength`. |
| [`angstrom_exponent`](#angstrom_exponent) | The Angstrom exponent. |
| [`rayleigh_optical_depth`](#rayleigh_optical_depth) | The Rayleigh optical depth. |
| [`zenith_distance_rate`](#zenith_distance_rate) | The change of zenith distance for each radian of hour angle. |
| [`parallactic_angle_rate`](#parallactic_angle_rate) | The change of parallactic angle for each radian of hour angle. |
| [`surface_brightness`](#surface_brightness) | The surface brightness, in magnitudes for each unit of area. |
| [`apparent_magnitude`](#apparent_magnitude) | The apparent magnitude, in magnitudes. |
| [`magnitude_error_from_snr`](#magnitude_error_from_snr) | The magnitude error, in magnitudes. |
| [`refraction_shell_from_apparent`](#refraction_shell_from_apparent) | The refraction, in radians. |
| [`refraction_shell_from_true`](#refraction_shell_from_true) | The refraction, in radians. |
| [`signal_to_noise_ccd`](#signal_to_noise_ccd) | The signal-to-noise ratio. |
| [`exposure_time_ccd`](#exposure_time_ccd) | The exposure time, in the time unit of the rates. |
| [`limiting_source_rate_ccd`](#limiting_source_rate_ccd) | The source rate, in electrons for each time unit of the exposure. |
| [`dawes_limit`](#dawes_limit) | The Dawes limit, the smallest angle between two stars that can just be told apart, in radians. |
| [`seeing_fwhm_fried`](#seeing_fwhm_fried) | The full width at half maximum of the star image, in radians. |
| [`seeing_fwhm_power`](#seeing_fwhm_power) | The star width at `wavelength`, in radians. |
| [`ozone_column_from_dobson`](#ozone_column_from_dobson) | The column, in molecules per square centimetre. |
| [`ozone_optical_depth`](#ozone_optical_depth) | The optical depth, with no unit. |
| [`ozone_cross_section_interpolated`](#ozone_cross_section_interpolated) | The cross section at `wavelength`, in square centimetres. |
| [`ozone_optical_depth_from_table`](#ozone_optical_depth_from_table) | The optical depth, with no unit. |
| [`ozone_extinction_magnitude`](#ozone_extinction_magnitude) | The extinction, in magnitudes. |
| [`dust_extinction_ratio`](#dust_extinction_ratio) | The ratio A(lambda) / A(V). |
| [`dust_extinction_coefficient`](#dust_extinction_coefficient) | The value k(lambda) = A(lambda) / E(B-V), in magnitudes for each magnitude of E(B-V). |
| [`dust_extinction_magnitude`](#dust_extinction_magnitude) | The extinction k(lambda) E(B-V), in magnitudes. |
| [`flux_corrected_for_extinction`](#flux_corrected_for_extinction) | The flux before the dust, in the unit of `flux`. |
| [`colour_excess_from_line_ratio`](#colour_excess_from_line_ratio) | The colour excess E(B-V), in magnitudes. |
| [`stellar_colour_excess`](#stellar_colour_excess) | The colour excess of the stars, in magnitudes. |
| [`air_refractivity`](#air_refractivity) | The refractivity n - 1 of air. |
| [`air_wavelength_from_vacuum`](#air_wavelength_from_vacuum) | The wavelength in air, in angstrom. |
| [`vacuum_wavelength_from_air`](#vacuum_wavelength_from_air) | The wavelength in vacuum, in angstrom. |
| [`velocity_from_redshift`](#velocity_from_redshift) | The velocity, in kilometres per second. |
| [`redshift_from_velocity`](#redshift_from_velocity) | The redshift z. |
| [`velocity_from_wavelength`](#velocity_from_wavelength) | The velocity, in kilometres per second. |
| [`line_width_km_s`](#line_width_km_s) | The width of the line, in kilometres per second. |
| [`line_width_intrinsic`](#line_width_intrinsic) | The width of the line without the instrument, in the unit of the inputs. |
| [`k_correction_power_law`](#k_correction_power_law) | The K-correction, in magnitudes. |
| [`log10_nu_l_nu`](#log10_nu_l_nu) | The logarithm to base 10 of nu times L_nu, with L_nu in erg per second. |
| [`dust_extinction_ratio_with`](#dust_extinction_ratio_with) | The ratio A(lambda) / A(V). |
| [`dust_extinction_coefficient_with`](#dust_extinction_coefficient_with) | The value k(lambda) = A(lambda) / E(B-V), in magnitudes for each magnitude of E(B-V). |
| [`dust_extinction_magnitude_with`](#dust_extinction_magnitude_with) | The extinction k(lambda) E(B-V), in magnitudes. |
| [`stellar_colour_excess_with`](#stellar_colour_excess_with) | The colour excess of the stars, in magnitudes. |
| [`air_refractivity_with`](#air_refractivity_with) | The refractivity n - 1 of air. |
| [`air_wavelength_from_vacuum_with`](#air_wavelength_from_vacuum_with) | The wavelength in air, in angstrom. |
| [`vacuum_wavelength_from_air_with`](#vacuum_wavelength_from_air_with) | The wavelength in vacuum, in angstrom. |
| [`velocity_from_redshift_with`](#velocity_from_redshift_with) | The velocity, in kilometres per second. |
| [`redshift_from_velocity_with`](#redshift_from_velocity_with) | The redshift z. |
| [`velocity_from_wavelength_with`](#velocity_from_wavelength_with) | The velocity, in kilometres per second. |
| [`ab_magnitude_with`](#ab_magnitude_with) | The AB magnitude, in magnitudes. |
| [`flux_density_from_ab_with`](#flux_density_from_ab_with) | The flux density per unit of frequency, in jansky. |
| [`st_magnitude_with`](#st_magnitude_with) | The ST magnitude, in magnitudes. |
| [`flux_density_from_st_with`](#flux_density_from_st_with) | The flux density per unit of wavelength, in erg per second per square centimetre per angstrom. |
| [`dawes_limit_with`](#dawes_limit_with) | The Dawes limit, the smallest angle between two stars that can just be told apart, in radians. |
| [`seeing_fwhm_fried_with`](#seeing_fwhm_fried_with) | The full width at half maximum of the star image, in radians. |
| [`seeing_fwhm_power_with`](#seeing_fwhm_power_with) | The star width at `wavelength`, in radians. |
| [`rayleigh_optical_depth_with`](#rayleigh_optical_depth_with) | The optical depth at `wavelength` and `pressure`. |
| [`magnitude_total`](#magnitude_total) | The combined magnitude, in magnitudes. |

### `airmass_plane_parallel`

- **In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

- **Call:**

  ```c
  int32_t rm_astroobs_airmass_plane_parallel(double zenith, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_airmass_plane_parallel_f32(float zenith, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` (`float` for f32) | rad | angle from straight overhead, in radians | At least 0 and less than pi/2 (about 1.5708). |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The airmass. It has no unit. It is 1 straight overhead. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `zenith` is not a finite number, is below 0, or is pi/2 or more. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large for the number type. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_airmass_plane_parallel(0.5, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 1.13949392732

  ```

- **Method:** It returns 1 divided by the cosine of the zenith angle.

### `airmass_spherical`

- **In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

- **Call:**

  ```c
  int32_t rm_astroobs_airmass_spherical(double zenith, double radius_ratio, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_airmass_spherical_f32(float zenith, float radius_ratio, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` (`float` for f32) | rad | angle from straight overhead, in radians | From 0 to pi/2, including pi/2. |
  | `radius_ratio` | `double` (`float` for f32) | none | planet radius divided by the height of the air shell | It has no unit. It must be above 0 and at most the largest number of the type divided by 4. Use one length unit for both lengths. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The airmass. It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `zenith` or `radius_ratio` is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_airmass_spherical(1.2, 800.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 2.7483996815

  ```

- **Method:** It finds the length of a straight line through a round shell of air and divides it by the shell height.

### `airmass_exponential`

- **In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

- **Call:**

  ```c
  int32_t rm_astroobs_airmass_exponential(double zenith, double radius_ratio, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_airmass_exponential_f32(float zenith, float radius_ratio, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` (`float` for f32) | rad | angle from straight overhead, in radians | From 0 to pi/2, including pi/2. |
  | `radius_ratio` | `double` (`float` for f32) | none | planet radius divided by the scale height (the height over which the air density falls by a factor of e) | It has no unit. It must be above 0 and at most the largest number of the type divided by 4. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The airmass. It has no unit. It is exactly 1 straight overhead. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `zenith` or `radius_ratio` is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_airmass_exponential(1.2, 800.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 2.73750438072

  ```

- **Method:** It adds up the air density along the ray with a numerical integral.

### `airmass_young_irvine`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

- **Call:**

  ```c
  int32_t rm_astroobs_airmass_young_irvine(double zenith, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_airmass_young_irvine_f32(float zenith, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` | radians | angle from straight overhead, in radians. | `zenith` from 0 to 80 degrees, including both. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `zenith` is outside its range or is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `airmass_hardie`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

- **Call:**

  ```c
  int32_t rm_astroobs_airmass_hardie(double zenith, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_airmass_hardie_f32(float zenith, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` | radians | angle from straight overhead, in radians. | `zenith` from 0 to 85 degrees, including both. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `zenith` is outside its range or is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `airmass_rozenberg`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

- **Call:**

  ```c
  int32_t rm_astroobs_airmass_rozenberg(double zenith, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_airmass_rozenberg_f32(float zenith, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` | radians | angle from straight overhead, in radians. | `zenith` from 0 to pi/2 radians, including both. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `zenith` is outside its range or is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `airmass_kasten_young`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

- **Call:**

  ```c
  int32_t rm_astroobs_airmass_kasten_young(double zenith, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_airmass_kasten_young_f32(float zenith, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` | radians | angle from straight overhead, in radians. | `zenith` from 0 to pi/2 radians, including both. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `zenith` is outside its range or is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `airmass_young`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

- **Call:**

  ```c
  int32_t rm_astroobs_airmass_young(double zenith, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_airmass_young_f32(float zenith, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` | radians | angle from straight overhead, in radians. | `zenith` from 0 to pi/2 radians, including both. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `zenith` is outside its range or is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `airmass_pickering`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

- **Call:**

  ```c
  int32_t rm_astroobs_airmass_pickering(double zenith, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_airmass_pickering_f32(float zenith, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` | radians | angle from straight overhead, in radians. | `zenith` from 0 to pi/2 radians, including both. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `zenith` is outside its range or is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `refraction_from_apparent`

- **In plain words:** Tells you how much the air lifts a star, when you know where you see it.

- **Call:**

  ```c
  int32_t rm_astroobs_refraction_from_apparent(double apparent_zenith, double index, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_refraction_from_apparent_f32(float apparent_zenith, float index, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `apparent_zenith` | `double` (`float` for f32) | rad | seen zenith distance, in radians, from 0 to pi/2 | None. |
  | `index` | `double` (`float` for f32) | none | refractive index of the air at the ground | No unit. At least 1 (air is about 1.0003). |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The size of the bend, in radians. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `apparent_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_refraction_from_apparent(0.8, 1.000277, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.000285251774282

  ```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `refraction_from_true`

- **In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

- **Call:**

  ```c
  int32_t rm_astroobs_refraction_from_true(double true_zenith, double index, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_refraction_from_true_f32(float true_zenith, float index, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `true_zenith` | `double` (`float` for f32) | rad | true zenith distance, in radians, from 0 to pi/2 | None. |
  | `index` | `double` (`float` for f32) | none | refractive index of the air at the ground | At least 1. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The size of the bend, in radians. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `true_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_refraction_from_true(0.8, 1.000277, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.000285089060572

  ```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `differential_refraction`

- **In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

- **Call:**

  ```c
  int32_t rm_astroobs_differential_refraction(double true_zenith, double index_1, double index_2, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_differential_refraction_f32(float true_zenith, float index_1, float index_2, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `true_zenith` | `double` (`float` for f32) | rad | in radians, from 0 to pi/2 | None. |
  | `index_1` | `double` (`float` for f32) | none | refractive index for the first colour | At least 1. |
  | `index_2` | `double` (`float` for f32) | none | refractive index for the second colour | At least 1. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The difference between the two bends, in radians. It changes sign when you swap the colours. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `true_zenith` is outside its range, or an index is below 1 or not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_differential_refraction(0.8, 1.000277, 1.000280, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 3.08628514255e-06

  ```

- **Method:** It subtracts the two refraction values.

### `refraction_tan_series`

- **In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

- **Call:**

  ```c
  int32_t rm_astroobs_refraction_tan_series(double apparent_zenith, double a, double b, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_refraction_tan_series_f32(float apparent_zenith, float a, float b, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `apparent_zenith` | `double` (`float` for f32) | rad | in radians, at least 0 and less than pi/2 | None. |
  | `a` | `double` (`float` for f32) | rad | first coefficient, in radians | Finite. |
  | `b` | `double` (`float` for f32) | rad | second coefficient, in radians | Finite. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The size of the bend, in radians. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `apparent_zenith` is outside its range, or `a` or `b` is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_refraction_tan_series(0.8, 6.0e-5, 6.0e-8, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 6.18438080454e-05

  ```

- **Method:** It returns a times the tangent of the zenith angle plus b times its cube.

### `zenith_distance`

- **In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

- **Call:**

  ```c
  int32_t rm_astroobs_zenith_distance(double hour_angle, double declination, double latitude, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_zenith_distance_f32(float hour_angle, float declination, float latitude, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | `double` (`float` for f32) | rad | how far the object is west of the north-south line in the sky, in radians | Finite. West is positive. |
  | `declination` | `double` (`float` for f32) | rad | the angle of the object north of the sky equator, in radians | From minus pi/2 to pi/2. |
  | `latitude` | `double` (`float` for f32) | rad | the angle of the observer north of the Earth equator, in radians | From minus pi/2 to pi/2. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The zenith distance, in radians, from 0 to pi. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_zenith_distance(0.5, 0.2, 0.8, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.735125383382

  ```

- **Method:** It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.

### `parallactic_angle`

- **In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

- **Call:**

  ```c
  int32_t rm_astroobs_parallactic_angle(double hour_angle, double declination, double latitude, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_parallactic_angle_f32(float hour_angle, float declination, float latitude, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | `double` (`float` for f32) | rad | how far the object is west of the north-south line in the sky, in radians | Finite. West is positive. |
  | `declination` | `double` (`float` for f32) | rad | the angle of the object north of the sky equator, in radians | From minus pi/2 to pi/2. |
  | `latitude` | `double` (`float` for f32) | rad | the angle of the observer north of the Earth equator, in radians | From minus pi/2 to pi/2. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The parallactic angle, in radians, from minus pi to pi. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the object is at the zenith, where the angle has no value, or when the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_parallactic_angle(0.5, 0.2, 0.8, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.521325758986

  ```

- **Method:** It takes the arctangent of two parts of the direction of the zenith.

### `hour_angle_at_zenith_distance`

- **In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

- **Call:**

  ```c
  int32_t rm_astroobs_hour_angle_at_zenith_distance(double zenith, double declination, double latitude, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_hour_angle_at_zenith_distance_f32(float zenith, float declination, float latitude, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | `double` (`float` for f32) | rad | wanted zenith distance, in radians | From 0 to pi. |
  | `declination` | `double` (`float` for f32) | rad | the angle of the object north of the sky equator, in radians | From minus pi/2 to pi/2. |
  | `latitude` | `double` (`float` for f32) | rad | the angle of the observer north of the Earth equator, in radians | From minus pi/2 to pi/2. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the object never reaches that zenith distance at this latitude. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_hour_angle_at_zenith_distance(1.0, 0.2, 0.8, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.948916771256

  ```

- **Method:** It solves the spherical law of cosines for the hour angle.

### `observed_magnitude`

- **In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

- **Call:**

  ```c
  int32_t rm_astroobs_observed_magnitude(double magnitude, double coefficient, double airmass, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_observed_magnitude_f32(float magnitude, float coefficient, float airmass, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | `double` (`float` for f32) | mag | brightness above the air, in magnitudes | Any finite number. |
  | `coefficient` | `double` (`float` for f32) | mag/airmass | extinction in magnitudes for each unit of airmass | Any finite number. |
  | `airmass` | `double` (`float` for f32) | none | no unit | Finite and at least 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The magnitude seen from the ground, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite, or `airmass` is below 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_observed_magnitude(12.0, 0.2, 1.5, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 12.3

  ```

- **Method:** It adds the coefficient times the airmass to the magnitude.

### `extra_atmospheric_magnitude`

- **In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

- **Call:**

  ```c
  int32_t rm_astroobs_extra_atmospheric_magnitude(double magnitude, double coefficient, double airmass, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_extra_atmospheric_magnitude_f32(float magnitude, float coefficient, float airmass, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | `double` (`float` for f32) | mag | measured brightness, in magnitudes | Any finite number. |
  | `coefficient` | `double` (`float` for f32) | mag/airmass | extinction in magnitudes for each unit of airmass | Any finite number. |
  | `airmass` | `double` (`float` for f32) | none | no unit | Finite and at least 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The magnitude above the air, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite, or `airmass` is below 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_extra_atmospheric_magnitude(12.3, 0.2, 1.5, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 12

  ```

- **Method:** It subtracts the coefficient times the airmass from the magnitude.

### `transmission`

- **In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

- **Call:**

  ```c
  int32_t rm_astroobs_transmission(double optical_depth, double airmass, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_transmission_f32(float optical_depth, float airmass, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `optical_depth` | `double` (`float` for f32) | none | how opaque the air is | No unit. Finite and at least 0. |
  | `airmass` | `double` (`float` for f32) | none | no unit | Finite and at least 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** A number from 0 to 1. It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `optical_depth` or `airmass` is not finite or is below 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_transmission(0.1, 1.5, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.860707976425

  ```

- **Method:** It returns e raised to minus the optical depth times the airmass.

### `extinction_from_optical_depth`

- **In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

- **Call:**

  ```c
  int32_t rm_astroobs_extinction_from_optical_depth(double optical_depth, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_extinction_from_optical_depth_f32(float optical_depth, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `optical_depth` | `double` (`float` for f32) | none | how opaque the air is | No unit. Any finite number, also below 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The extinction coefficient, in magnitudes for each unit of airmass. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `optical_depth` is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_extinction_from_optical_depth(0.2, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.217147240952

  ```

- **Method:** It multiplies the optical depth by 2.5 times the base-10 logarithm of e.

### `optical_depth_from_extinction`

- **In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

- **Call:**

  ```c
  int32_t rm_astroobs_optical_depth_from_extinction(double coefficient, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_optical_depth_from_extinction_f32(float coefficient, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coefficient` | `double` (`float` for f32) | mag/airmass | extinction in magnitudes for each unit of airmass | Any finite number. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The optical depth. It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `coefficient` is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_optical_depth_from_extinction(0.2, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.18420680744

  ```

- **Method:** It multiplies the coefficient by 0.4 times the natural logarithm of 10.

### `magnitude_from_flux_ratio`

- **In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

- **Call:**

  ```c
  int32_t rm_astroobs_magnitude_from_flux_ratio(double ratio, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_magnitude_from_flux_ratio_f32(float ratio, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ratio` | `double` (`float` for f32) | none | flux of the first source divided by flux of the second | No unit. Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The magnitude of the first source minus the magnitude of the second, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `ratio` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_magnitude_from_flux_ratio(100.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result -5

  ```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the ratio.

### `flux_ratio_from_magnitude`

- **In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

- **Call:**

  ```c
  int32_t rm_astroobs_flux_ratio_from_magnitude(double magnitude_difference, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_flux_ratio_from_magnitude_f32(float magnitude_difference, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude_difference` | `double` (`float` for f32) | mag | magnitude of the first source minus magnitude of the second, in magnitudes | Any finite number. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The flux of the first source divided by the flux of the second. No unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `magnitude_difference` is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large or not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_flux_ratio_from_magnitude(5.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.01

  ```

- **Method:** It raises 10 to the power of minus 0.4 times the difference.

### `magnitude_sum`

- **In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

- **Call:**

  ```c
  int32_t rm_astroobs_magnitude_sum(double magnitude_1, double magnitude_2, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_magnitude_sum_f32(float magnitude_1, float magnitude_2, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude_1` | `double` (`float` for f32) | mag | in magnitudes | Finite. |
  | `magnitude_2` | `double` (`float` for f32) | mag | in magnitudes, in the same system | Finite. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The magnitude of both sources together, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_magnitude_sum(10.0, 10.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 9.24742501084

  ```

- **Method:** It adds the two fluxes and changes the sum back into a magnitude.

### `distance_modulus`

- **In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

- **Call:**

  ```c
  int32_t rm_astroobs_distance_modulus(double distance_pc, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_distance_modulus_f32(float distance_pc, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `distance_pc` | `double` (`float` for f32) | pc | distance in parsec (1 parsec is about 3.26 light years) | Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The distance modulus, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `distance_pc` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_distance_modulus(100.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 5

  ```

- **Method:** It returns 5 times the base-10 logarithm of the distance, minus 5.

### `distance_from_modulus`

- **In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

- **Call:**

  ```c
  int32_t rm_astroobs_distance_from_modulus(double modulus, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_distance_from_modulus_f32(float modulus, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `modulus` | `double` (`float` for f32) | mag | apparent magnitude minus absolute magnitude, in magnitudes | Finite. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The distance, in parsec. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `modulus` is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large or not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_distance_from_modulus(5.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 100

  ```

- **Method:** It returns 10 raised to the power of (modulus plus 5) divided by 5.

### `absolute_magnitude`

- **In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

- **Call:**

  ```c
  int32_t rm_astroobs_absolute_magnitude(double magnitude, double distance_pc, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_absolute_magnitude_f32(float magnitude, float distance_pc, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | `double` (`float` for f32) | mag | apparent magnitude, in magnitudes | Finite. |
  | `distance_pc` | `double` (`float` for f32) | pc | distance in parsec | Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The absolute magnitude, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_absolute_magnitude(12.0, 100.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 7

  ```

- **Method:** It subtracts the distance modulus from the apparent magnitude.

### `magnitude_per_pixel`

- **In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

- **Call:**

  ```c
  int32_t rm_astroobs_magnitude_per_pixel(double surface_brightness, double pixel_area, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_magnitude_per_pixel_f32(float surface_brightness, float pixel_area, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_brightness` | `double` (`float` for f32) | mag per area | magnitudes for each square arcsecond | Finite. |
  | `pixel_area` | `double` (`float` for f32) | area unit of the sky | area of one pixel, in square arcseconds | Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The magnitude of one pixel, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_magnitude_per_pixel(21.5, 0.25, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 23.0051499783

  ```

- **Method:** It adds 2.5 times the base-10 logarithm of the pixel area.

### `count_rate`

- **In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

- **Call:**

  ```c
  int32_t rm_astroobs_count_rate(double magnitude, double zero_point, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_count_rate_f32(float magnitude, float zero_point, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | `double` (`float` for f32) | mag | of the source, in magnitudes | Finite. |
  | `zero_point` | `double` (`float` for f32) | mag | the magnitude that gives 1 count in one time unit | Finite. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The count rate, in counts for each time unit of the zero point. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large or not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_count_rate(15.0, 25.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 10000

  ```

- **Method:** It raises 10 to the power of 0.4 times (zero point minus magnitude).

### `ab_magnitude`

- **In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

- **Call:**

  ```c
  int32_t rm_astroobs_ab_magnitude(double flux_density, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_ab_magnitude_f32(float flux_density, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density` | `double` (`float` for f32) | Jy | flux density per unit of frequency, in jansky | Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The AB magnitude, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `flux_density` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_ab_magnitude(3631.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result -6.56222822304e-05

  ```

- **Method:** It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.

### `flux_density_from_ab`

- **In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

- **Call:**

  ```c
  int32_t rm_astroobs_flux_density_from_ab(double magnitude, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_flux_density_from_ab_f32(float magnitude, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | `double` (`float` for f32) | mag | AB magnitude | Any finite number. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The flux density per unit of frequency, in jansky. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `magnitude` is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large or not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_flux_density_from_ab(0.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 3630.7805477

  ```

- **Method:** It raises 10 to the power of 0.4 times (8.90 minus the magnitude).

### `st_magnitude`

- **In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

- **Call:**

  ```c
  int32_t rm_astroobs_st_magnitude(double flux_density, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_st_magnitude_f32(float flux_density, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density` | `double` (`float` for f32) | erg s^-1 cm^-2 A^-1 | flux density per unit of wavelength, in erg per second per square centimetre per angstrom | Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The ST magnitude, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `flux_density` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_st_magnitude(3.63e-9, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.000233437409715

  ```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.

### `flux_density_from_st`

- **In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

- **Call:**

  ```c
  int32_t rm_astroobs_flux_density_from_st(double magnitude, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_flux_density_from_st_f32(float magnitude, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | `double` (`float` for f32) | mag | ST magnitude | Any finite number. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `magnitude` is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large or not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_flux_density_from_st(0.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 3.6307805477e-09

  ```

- **Method:** It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).

### `flux_nu_from_lambda`

- **In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

- **Call:**

  ```c
  int32_t rm_astroobs_flux_nu_from_lambda(double flux_density, double wavelength, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_flux_nu_from_lambda_f32(float flux_density, float wavelength, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density` | `double` (`float` for f32) | erg s^-1 cm^-2 A^-1 | per unit of wavelength, in erg per second per square centimetre per angstrom | Any finite number, also below 0. |
  | `wavelength` | `double` (`float` for f32) | A | in angstrom | Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The flux density per unit of frequency, in jansky. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_flux_nu_from_lambda(1.0e-9, 5500.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 1009.03138797

  ```

- **Method:** It multiplies by the wavelength squared and a fixed unit factor.

### `flux_lambda_from_nu`

- **In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

- **Call:**

  ```c
  int32_t rm_astroobs_flux_lambda_from_nu(double flux_density, double wavelength, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_flux_lambda_from_nu_f32(float flux_density, float wavelength, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density` | `double` (`float` for f32) | Jy | per unit of frequency, in jansky | Any finite number, also below 0. |
  | `wavelength` | `double` (`float` for f32) | A | in angstrom | Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_flux_lambda_from_nu(3631.0, 5500.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 3.59850054545e-09

  ```

- **Method:** It divides by the wavelength squared and a fixed unit factor.

### `plate_scale`

- **In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

- **Call:**

  ```c
  int32_t rm_astroobs_plate_scale(double focal_length, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_plate_scale_f32(float focal_length, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | `double` (`float` for f32) | length | length of the telescope focus | Finite and above 0. The result uses the same unit. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** Radians for each unit of length. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `focal_length` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_plate_scale(2000.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.0005

  ```

- **Method:** It returns 1 divided by the focal length.

### `angular_size`

- **In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

- **Call:**

  ```c
  int32_t rm_astroobs_angular_size(double size, double focal_length, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_angular_size_f32(float size, float focal_length, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `size` | `double` (`float` for f32) | length | length of the pixel or sensor, centred on the axis | Finite and at least 0. |
  | `focal_length` | `double` (`float` for f32) | length | in the same unit as `size` | Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The angle, in radians. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_angular_size(0.01, 2000.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 4.99999999999e-06

  ```

- **Method:** It returns 2 times the arctangent of the size divided by twice the focal length.

### `size_from_angle`

- **In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

- **Call:**

  ```c
  int32_t rm_astroobs_size_from_angle(double angle, double focal_length, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_size_from_angle_f32(float angle, float focal_length, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | `double` (`float` for f32) | rad | in radians, at least 0 and less than pi | None. |
  | `focal_length` | `double` (`float` for f32) | length | above 0 | The result uses its unit. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The length on the sensor, in the unit of `focal_length`. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_size_from_angle(5.0e-6, 2000.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.01

  ```

- **Method:** It returns 2 times the focal length times the tangent of half the angle.

### `focal_plane_angle`

- **In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

- **Call:**

  ```c
  int32_t rm_astroobs_focal_plane_angle(double offset, double focal_length, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_focal_plane_angle_f32(float offset, float focal_length, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `offset` | `double` (`float` for f32) | length | signed distance from the centre of the sensor | Any finite number. |
  | `focal_length` | `double` (`float` for f32) | length | in the same unit | Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The angle from the axis, in radians. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `offset` is not finite, or `focal_length` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_focal_plane_angle(0.01, 2000.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 4.99999999996e-06

  ```

- **Method:** It returns the arctangent of the offset divided by the focal length.

### `focal_plane_offset`

- **In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

- **Call:**

  ```c
  int32_t rm_astroobs_focal_plane_offset(double angle, double focal_length, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_focal_plane_offset_f32(float angle, float focal_length, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | `double` (`float` for f32) | rad | in radians, between minus pi/2 and pi/2, not including the ends | None. |
  | `focal_length` | `double` (`float` for f32) | length | above 0 | The result uses its unit. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The signed distance from the centre, in the unit of `focal_length`. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_focal_plane_offset(5.0e-6, 2000.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.0100000000001

  ```

- **Method:** It returns the focal length times the tangent of the angle.

### `diffraction_limit`

- **In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

- **Call:**

  ```c
  int32_t rm_astroobs_diffraction_limit(double wavelength, double aperture, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_diffraction_limit_f32(float wavelength, float aperture, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavelength` | `double` (`float` for f32) | length (same as `aperture`) | of the light | Finite and above 0. |
  | `aperture` | `double` (`float` for f32) | length | diameter of the telescope opening, in the same unit as the wavelength | Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The radius of the first dark ring of the blur of a point, in radians. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `wavelength` or `aperture` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_diffraction_limit(5.5e-7, 0.2, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 3.35409220099e-06

  ```

- **Method:** It returns 1.22 times the wavelength divided by the aperture.

### `signal_to_noise`

- **In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

- **Call:**

  ```c
  int32_t rm_astroobs_signal_to_noise(double source_rate, double sky_rate, double dark_rate, double read_noise, double pixels, double exposure, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_signal_to_noise_f32(float source_rate, float sky_rate, float dark_rate, float read_noise, float pixels, float exposure, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `source_rate` | `double` (`float` for f32) | electrons per time unit | electrons for each time unit from the whole source | Finite and at least 0. |
  | `sky_rate` | `double` (`float` for f32) | electrons per time unit per pixel | electrons for each pixel for each time unit from the sky | Finite and at least 0. |
  | `dark_rate` | `double` (`float` for f32) | electrons per time unit per pixel | electrons for each pixel for each time unit from the camera heat | Finite and at least 0. |
  | `read_noise` | `double` (`float` for f32) | rms electrons per pixel | electrons (rms) for each pixel from the camera read-out | Finite and at least 0. |
  | `pixels` | `double` (`float` for f32) | count | number of pixels in the aperture | A part of a pixel is allowed. Finite and above 0. |
  | `exposure` | `double` (`float` for f32) | time unit of the rates | time, in the time unit of the rates | Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The signal-to-noise ratio. It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): all noise and the source are 0, or the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_signal_to_noise(1000.0, 50.0, 1.0, 5.0, 25.0, 60.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 162.029066571

  ```

- **Method:** It divides the source count by the square root of the total variance of the counts.

### `exposure_time`

- **In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

- **Call:**

  ```c
  int32_t rm_astroobs_exposure_time(double snr, double source_rate, double sky_rate, double dark_rate, double read_noise, double pixels, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_exposure_time_f32(float snr, float source_rate, float sky_rate, float dark_rate, float read_noise, float pixels, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | `double` (`float` for f32) | none | wanted ratio | Finite and above 0. |
  | `source_rate` | `double` (`float` for f32) | electrons per time unit | electrons for each time unit | Finite and above 0. |
  | `sky_rate` | `double` (`float` for f32) | electrons per time unit per pixel | electrons for each pixel for each time unit from the sky | Finite and at least 0. |
  | `dark_rate` | `double` (`float` for f32) | electrons per time unit per pixel | electrons for each pixel for each time unit from the camera heat | Finite and at least 0. |
  | `read_noise` | `double` (`float` for f32) | rms electrons per pixel | electrons (rms) for each pixel from the camera read-out | Finite and at least 0. |
  | `pixels` | `double` (`float` for f32) | count | number of pixels in the aperture | A part of a pixel is allowed. Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The exposure time, in the time unit of the rates. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_exposure_time(10.0, 1000.0, 50.0, 1.0, 5.0, 25.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.388411723762

  ```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the time.

### `limiting_source_rate`

- **In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

- **Call:**

  ```c
  int32_t rm_astroobs_limiting_source_rate(double snr, double exposure, double sky_rate, double dark_rate, double read_noise, double pixels, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_limiting_source_rate_f32(float snr, float exposure, float sky_rate, float dark_rate, float read_noise, float pixels, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | `double` (`float` for f32) | none | wanted ratio | Finite and above 0. |
  | `exposure` | `double` (`float` for f32) | time unit of the rates | time, in the time unit of the rates | Finite and above 0. |
  | `sky_rate` | `double` (`float` for f32) | electrons per time unit per pixel | electrons for each pixel for each time unit from the sky | Finite and at least 0. |
  | `dark_rate` | `double` (`float` for f32) | electrons per time unit per pixel | electrons for each pixel for each time unit from the camera heat | Finite and at least 0. |
  | `read_noise` | `double` (`float` for f32) | rms electrons per pixel | electrons (rms) for each pixel from the camera read-out | Finite and at least 0. |
  | `pixels` | `double` (`float` for f32) | count | number of pixels in the aperture | A part of a pixel is allowed. Finite and above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The source rate, in electrons for each time unit from the whole source. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_limiting_source_rate(10.0, 60.0, 50.0, 1.0, 5.0, 25.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 47.1264813744

  ```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the source rate.

### `langley_fit`

- **In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

- **Call:**

  ```c
  int32_t rm_astroobs_langley_fit(const double *airmass, size_t airmass_len, const double *magnitude, size_t magnitude_len, rm_astroobs_line_fit *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_langley_fit_f32(const float *airmass, size_t airmass_len, const float *magnitude, size_t magnitude_len, rm_astroobs_line_fit_f32 *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `airmass` | `const double *` and `size_t` length (`const float *` for f32) | none | a list of airmass values | No unit. Finite. At least 2 values. They must not all be equal. |
  | `magnitude` | `const double *` and `size_t` length (`const float *` for f32) | mag | a list of measured magnitudes, one for each airmass value | Finite. It must have the same length as `airmass`. |
  | `out` | `rm_astroobs_line_fit *` (f32: `rm_astroobs_line_fit_f32 *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** Written to `out`, a `rm_astroobs_line_fit` (f32: `rm_astroobs_line_fit_f32`). Fields: `slope`, the extinction, in magnitudes for each unit of airmass (mag/airmass); `intercept`, the magnitude above the air, in magnitudes (mag). The function returns a status code.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): all airmass values are equal or the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  const double airmass[] = {1.0, 1.5, 2.0, 2.5};
  const double magnitude[] = {10.15, 10.225, 10.3, 10.375};
  rm_astroobs_line_fit out;
  int32_t code = rm_astroobs_langley_fit(airmass, 4, magnitude, 4, &out, NULL);
  printf("code %d, slope %.12g, intercept %.12g\n", (int)code, out.slope, out.intercept);
  ```

  ```text
  code 0, slope 0.15, intercept 10

  ```

- **Method:** It fits a straight line to the points with least squares.

### `optical_depth_power_law`

- **In plain words:** Tells you how thick the haze is at one color of light, when you know how thick it is at another color. Use it for dust and smoke in the air.

- **Call:**

  ```c
  int32_t rm_astroobs_optical_depth_power_law(double tau_ref, double wavelength, double wavelength_ref, double exponent, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_optical_depth_power_law_f32(float tau_ref, float wavelength, float wavelength_ref, float exponent, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau_ref` | `double` (`float` for f32) | none | optical depth at the reference wavelength | Zero or more. |
  | `wavelength` | `double` (`float` for f32) | same unit as `wavelength_ref` (A for the flux functions) | the wavelength you want | Above 0. Use the same unit as `wavelength_ref`. |
  | `wavelength_ref` | `double` (`float` for f32) | length | the reference wavelength | Above 0. |
  | `exponent` | `double` (`float` for f32) | none | the power-law exponent (Angstrom exponent) | Finite. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The optical depth at `wavelength`. It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite, `tau_ref` is below 0, or a wavelength is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_optical_depth_power_law(0.2, 700.0, 500.0, 1.3, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.129140822849

  ```

- **Method:** It multiplies `tau_ref` by (`wavelength` divided by `wavelength_ref`) to the power of minus `exponent`.

### `angstrom_exponent`

- **In plain words:** Tells you how fast the haze changes with color, from two optical depths measured at two colors.

- **Call:**

  ```c
  int32_t rm_astroobs_angstrom_exponent(double tau_1, double wavelength_1, double tau_2, double wavelength_2, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_angstrom_exponent_f32(float tau_1, float wavelength_1, float tau_2, float wavelength_2, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau_1` | `double` (`float` for f32) | none | optical depth at `wavelength_1` | Above 0. |
  | `wavelength_1` | `double` (`float` for f32) | length | the first wavelength | Above 0. |
  | `tau_2` | `double` (`float` for f32) | none | optical depth at `wavelength_2` | Above 0. |
  | `wavelength_2` | `double` (`float` for f32) | length | the second wavelength | Above 0. Use the same unit as `wavelength_1`. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The Angstrom exponent. It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite, or an optical depth or a wavelength is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the two wavelengths are equal, or the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_angstrom_exponent(0.3, 400.0, 0.15, 800.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 1

  ```

- **Method:** It divides the natural logarithm of `tau_1` over `tau_2` by the natural logarithm of `wavelength_2` over `wavelength_1`.

### `rayleigh_optical_depth`

- **In plain words:** Tells you how much the air molecules themselves dim the light at one color, scaled from a known value for a given air pressure.

- **Call:**

  ```c
  int32_t rm_astroobs_rayleigh_optical_depth(double tau_ref, double wavelength, double wavelength_ref, double pressure, double pressure_ref, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_rayleigh_optical_depth_f32(float tau_ref, float wavelength, float wavelength_ref, float pressure, float pressure_ref, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau_ref` | `double` (`float` for f32) | none | Rayleigh optical depth at the reference wavelength and pressure | Zero or more. |
  | `wavelength` | `double` (`float` for f32) | same unit as `wavelength_ref` (A for the flux functions) | the wavelength you want | Above 0. Use the same unit as `wavelength_ref`. |
  | `wavelength_ref` | `double` (`float` for f32) | length | the reference wavelength | Above 0. |
  | `pressure` | `double` (`float` for f32) | pressure | the air pressure at the site | Zero or more. Use the same unit as `pressure_ref`. |
  | `pressure_ref` | `double` (`float` for f32) | pressure | the reference pressure | Above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The Rayleigh optical depth. It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite, `tau_ref` or `pressure` is below 0, or a wavelength or `pressure_ref` is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_rayleigh_optical_depth(0.1, 450.0, 550.0, 900.0, 1013.25, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.198210473909

  ```

- **Method:** It multiplies `tau_ref` by the pressure ratio and by (`wavelength_ref` divided by `wavelength`) to the power of 4.

### `zenith_distance_rate`

- **In plain words:** Tells you how fast the angle from straight overhead changes as the sky turns, for an object at a given place.

- **Call:**

  ```c
  int32_t rm_astroobs_zenith_distance_rate(double hour_angle, double declination, double latitude, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_zenith_distance_rate_f32(float hour_angle, float declination, float latitude, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | `double` (`float` for f32) | rad | how far the object is west of the north-south line, in radians | Finite. |
  | `declination` | `double` (`float` for f32) | rad | how far the object is north of the sky equator, in radians | From -pi/2 to pi/2. |
  | `latitude` | `double` (`float` for f32) | rad | how far the observer is north of the Earth equator, in radians | From -pi/2 to pi/2. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The change of zenith distance for each radian of hour angle. It is in radians per radian. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite, or `declination` or `latitude` is outside -pi/2 to pi/2. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the zenith distance is 0 (the object is at the zenith), or the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_zenith_distance_rate(0.5, 0.2, 0.8, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.488102773294

  ```

- **Method:** It takes the derivative of the haversine form of the zenith distance with respect to the hour angle.

### `parallactic_angle_rate`

- **In plain words:** Tells you how fast the picture turns on a telescope with an altitude and azimuth mount, as the sky moves.

- **Call:**

  ```c
  int32_t rm_astroobs_parallactic_angle_rate(double hour_angle, double declination, double latitude, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_parallactic_angle_rate_f32(float hour_angle, float declination, float latitude, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | `double` (`float` for f32) | rad | how far the object is west of the north-south line, in radians | Finite. |
  | `declination` | `double` (`float` for f32) | rad | how far the object is north of the sky equator, in radians | From -pi/2 to pi/2. |
  | `latitude` | `double` (`float` for f32) | rad | how far the observer is north of the Earth equator, in radians | From -pi/2 to pi/2. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The change of parallactic angle for each radian of hour angle. It is in radians per radian. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite, or `declination` or `latitude` is outside -pi/2 to pi/2. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): both direction components are 0 (the object is at the zenith), or the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_parallactic_angle_rate(0.5, 0.2, 0.8, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.741259117834

  ```

- **Method:** It takes the derivative of the arctangent form of the parallactic angle with respect to the hour angle.

### `surface_brightness`

- **In plain words:** Tells you how bright a patch of sky or a faint extended object is for each square arcsecond, from the magnitude in one pixel.

- **Call:**

  ```c
  int32_t rm_astroobs_surface_brightness(double magnitude, double pixel_area, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_surface_brightness_f32(float magnitude, float pixel_area, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | `double` (`float` for f32) | mag | the magnitude measured in one pixel | Finite. |
  | `pixel_area` | `double` (`float` for f32) | area unit of the sky | the sky area of one pixel | Above 0. The result is for the same area unit. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The surface brightness, in magnitudes for each unit of area. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `magnitude` is not finite, or `pixel_area` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_surface_brightness(21.0, 0.25, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 19.4948500217

  ```

- **Method:** It adds 2.5 times the base-10 logarithm of the pixel area to the magnitude.

### `apparent_magnitude`

- **In plain words:** Tells you how bright a star looks from Earth, when you know its true brightness and its distance.

- **Call:**

  ```c
  int32_t rm_astroobs_apparent_magnitude(double absolute, double distance_pc, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_apparent_magnitude_f32(float absolute, float distance_pc, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `absolute` | `double` (`float` for f32) | mag | the absolute magnitude of the star, in magnitudes | Finite. |
  | `distance_pc` | `double` (`float` for f32) | pc | the distance to the star, in parsecs | Above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The apparent magnitude, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `absolute` is not finite, or `distance_pc` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_apparent_magnitude(4.8, 10.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 4.8

  ```

- **Method:** It adds the distance modulus, 5 times the base-10 logarithm of the distance minus 5, to the absolute magnitude.

### `magnitude_error_from_snr`

- **In plain words:** Tells you how much error a magnitude has, from the signal-to-noise ratio of the measurement. Use it for a bright source.

- **Call:**

  ```c
  int32_t rm_astroobs_magnitude_error_from_snr(double snr, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_magnitude_error_from_snr_f32(float snr, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | `double` (`float` for f32) | none | the signal-to-noise ratio | Above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The magnitude error, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `snr` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_magnitude_error_from_snr(50.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.0217147240952

  ```

- **Method:** It divides 2.5 times the base-10 logarithm of e by the signal-to-noise ratio (a first-order result).

### `refraction_shell_from_apparent`

- **In plain words:** Tells you how much the air bends the light, when the air is a round shell of equal density, from the angle that you see.

- **Call:**

  ```c
  int32_t rm_astroobs_refraction_shell_from_apparent(double apparent_zenith, double index, double radius_ratio, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_refraction_shell_from_apparent_f32(float apparent_zenith, float index, float radius_ratio, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `apparent_zenith` | `double` (`float` for f32) | rad | the zenith distance where the star looks to be, in radians | From 0 to pi/2. |
  | `index` | `double` (`float` for f32) | none | the refractive index of the air at the ground | It has no unit. At least 1. |
  | `radius_ratio` | `double` (`float` for f32) | none | planet radius divided by the height of the air shell | It has no unit. Above 0 and at most the largest number of the type divided by 4. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The refraction, in radians. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the ray does not leave the shell, or the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_refraction_shell_from_apparent(0.8, 1.000277, 800.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.000284519351002

  ```

- **Method:** It traces the ray through a homogeneous spherical shell with the law of refraction at the outer edge.

### `refraction_shell_from_true`

- **In plain words:** Tells you how much the air bends the light, when the air is a round shell of equal density, from the true angle of the object.

- **Call:**

  ```c
  int32_t rm_astroobs_refraction_shell_from_true(double true_zenith, double index, double radius_ratio, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_refraction_shell_from_true_f32(float true_zenith, float index, float radius_ratio, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `true_zenith` | `double` (`float` for f32) | rad | the zenith distance where the star really is, in radians | From 0 to pi/2. |
  | `index` | `double` (`float` for f32) | none | the refractive index of the air at the ground | It has no unit. At least 1. |
  | `radius_ratio` | `double` (`float` for f32) | none | planet radius divided by the height of the air shell | It has no unit. Above 0 and at most the largest number of the type divided by 4. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The refraction, in radians. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the ray does not leave the shell, or the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_refraction_shell_from_true(0.8, 1.000277, 800.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.000284357898187

  ```

- **Method:** It solves the shell refraction of `refraction_shell_from_apparent` for the apparent zenith distance by at most 200 halvings.

### `signal_to_noise_ccd`

- **In plain words:** Tells you how clean a measurement is on a camera, when the sky level is itself measured with noise and the count is rounded to whole numbers.

- **Call:**

  ```c
  int32_t rm_astroobs_signal_to_noise_ccd(double source_rate, double sky_rate, double dark_rate, double read_noise, double digitization_noise, double pixels, double sky_pixels, double exposure, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_signal_to_noise_ccd_f32(float source_rate, float sky_rate, float dark_rate, float read_noise, float digitization_noise, float pixels, float sky_pixels, float exposure, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `source_rate` | `double` (`float` for f32) | electrons per time unit | electrons from the source in each time unit | Zero or more. |
  | `sky_rate` | `double` (`float` for f32) | electrons per time unit per pixel | electrons from the sky in each time unit for each pixel | Zero or more. |
  | `dark_rate` | `double` (`float` for f32) | electrons per time unit per pixel | electrons from the dark current in each time unit for each pixel | Zero or more. |
  | `read_noise` | `double` (`float` for f32) | rms electrons per pixel | read noise, in rms electrons for each pixel | Zero or more. |
  | `digitization_noise` | `double` (`float` for f32) | rms electrons per pixel | noise of the digitising step, in rms electrons for each pixel | Zero or more. |
  | `pixels` | `double` (`float` for f32) | count | the number of pixels of the source | Above 0. |
  | `sky_pixels` | `double` (`float` for f32) | count | the number of pixels used to estimate the sky | Above 0. |
  | `exposure` | `double` (`float` for f32) | time unit of the rates | the exposure time, in the time unit of the rates | Above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The signal-to-noise ratio. It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the noise is 0 or the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_signal_to_noise_ccd(1000.0, 50.0, 1.0, 5.0, 0.3, 25.0, 400.0, 60.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 159.252795866

  ```

- **Method:** It divides the source counts by the square root of the total variance; the sky and dark terms count with the factor pixels times (1 + pixels / sky_pixels).

### `exposure_time_ccd`

- **In plain words:** Tells you how long to expose a camera to reach a wanted ratio, when the sky level is measured with noise and the count is rounded.

- **Call:**

  ```c
  int32_t rm_astroobs_exposure_time_ccd(double snr, double source_rate, double sky_rate, double dark_rate, double read_noise, double digitization_noise, double pixels, double sky_pixels, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_exposure_time_ccd_f32(float snr, float source_rate, float sky_rate, float dark_rate, float read_noise, float digitization_noise, float pixels, float sky_pixels, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | `double` (`float` for f32) | none | the signal-to-noise ratio you want | Above 0. |
  | `source_rate` | `double` (`float` for f32) | electrons per time unit | electrons from the source in each time unit | Above 0. |
  | `sky_rate` | `double` (`float` for f32) | electrons per time unit per pixel | electrons from the sky in each time unit for each pixel | Zero or more. |
  | `dark_rate` | `double` (`float` for f32) | electrons per time unit per pixel | electrons from the dark current in each time unit for each pixel | Zero or more. |
  | `read_noise` | `double` (`float` for f32) | rms electrons per pixel | read noise, in rms electrons for each pixel | Zero or more. |
  | `digitization_noise` | `double` (`float` for f32) | rms electrons per pixel | noise of the digitising step, in rms electrons for each pixel | Zero or more. |
  | `pixels` | `double` (`float` for f32) | count | the number of pixels of the source | Above 0. |
  | `sky_pixels` | `double` (`float` for f32) | count | the number of pixels used to estimate the sky | Above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The exposure time, in the time unit of the rates. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_exposure_time_ccd(10.0, 1000.0, 50.0, 1.0, 5.0, 0.3, 25.0, 400.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.401471393305

  ```

- **Method:** It solves the quadratic equation of the CCD equation for the exposure time.

### `limiting_source_rate_ccd`

- **In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed time, when the sky level is measured with noise and the count is rounded.

- **Call:**

  ```c
  int32_t rm_astroobs_limiting_source_rate_ccd(double snr, double exposure, double sky_rate, double dark_rate, double read_noise, double digitization_noise, double pixels, double sky_pixels, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_limiting_source_rate_ccd_f32(float snr, float exposure, float sky_rate, float dark_rate, float read_noise, float digitization_noise, float pixels, float sky_pixels, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | `double` (`float` for f32) | none | the signal-to-noise ratio you want | Above 0. |
  | `exposure` | `double` (`float` for f32) | time unit of the rates | the exposure time, in the time unit of the rates | Above 0. |
  | `sky_rate` | `double` (`float` for f32) | electrons per time unit per pixel | electrons from the sky in each time unit for each pixel | Zero or more. |
  | `dark_rate` | `double` (`float` for f32) | electrons per time unit per pixel | electrons from the dark current in each time unit for each pixel | Zero or more. |
  | `read_noise` | `double` (`float` for f32) | rms electrons per pixel | read noise, in rms electrons for each pixel | Zero or more. |
  | `digitization_noise` | `double` (`float` for f32) | rms electrons per pixel | noise of the digitising step, in rms electrons for each pixel | Zero or more. |
  | `pixels` | `double` (`float` for f32) | count | the number of pixels of the source | Above 0. |
  | `sky_pixels` | `double` (`float` for f32) | count | the number of pixels used to estimate the sky | Above 0. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The source rate, in electrons for each time unit of the exposure. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_limiting_source_rate_ccd(10.0, 60.0, 50.0, 1.0, 5.0, 0.3, 25.0, 400.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 48.5514591478

  ```

- **Method:** It solves the quadratic equation of the CCD equation for the source rate.

### `dawes_limit`

- **In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

- **Call:**

  ```c
  int32_t rm_astroobs_dawes_limit(double aperture, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_dawes_limit_f32(float aperture, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aperture` | `double` | millimetres | diameter of the telescope opening, in millimetres. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The Dawes limit, the smallest angle between two stars that can just be told apart, in radians. It is 116 divided by the aperture in millimetres, in arcseconds. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `aperture` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `seeing_fwhm_fried`

- **In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

- **Call:**

  ```c
  int32_t rm_astroobs_seeing_fwhm_fried(double wavelength, double r0, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_seeing_fwhm_fried_f32(float wavelength, float r0, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavelength` | `double` | none | of the light. | Finite and above 0. Same length unit as `r0`. |
  | `r0` | `double` | none | the Fried coherence length of the air at the wavelength. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The full width at half maximum of the star image, in radians. It is 0.98 times `wavelength` divided by `r0`. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `wavelength` or `r0` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `seeing_fwhm_power`

- **In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

- **Call:**

  ```c
  int32_t rm_astroobs_seeing_fwhm_power(double fwhm_ref, double wavelength, double reference_wavelength, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_seeing_fwhm_power_f32(float fwhm_ref, float wavelength, float reference_wavelength, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fwhm_ref` | `double` | radians | star width measured at the reference wavelength, in radians. | Finite and above 0. |
  | `wavelength` | `double` | none | the wavelength you want. | Finite and above 0. Same unit as `reference_wavelength`. |
  | `reference_wavelength` | `double` | none | the wavelength of the measurement. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The star width at `wavelength`, in radians. It scales as the wavelength to the power minus one fifth. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `ozone_column_from_dobson`

- **In plain words:** Changes an ozone column in Dobson units into molecules for each square centimetre. This function is in the Rust crate module `ricemath_astro_obs::ozone`.

- **Call:**

  ```c
  int32_t rm_astroobs_ozone_column_from_dobson(double dobson, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_ozone_column_from_dobson_f32(float dobson, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dobson` | `double` | none | the ozone column, in Dobson units. | Finite and 0 or above. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The column, in molecules per square centimetre. One Dobson unit is about 2.6868e16 molecules per square centimetre. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `dobson` is not finite or is below 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `ozone_optical_depth`

- **In plain words:** Gives the optical depth of ozone for one wavelength, when you give the cross section of the molecule and the column. The crate has no cross-section data: you give it.

- **Call:**

  ```c
  int32_t rm_astroobs_ozone_optical_depth(double cross_section, double dobson, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_ozone_optical_depth_f32(float cross_section, float dobson, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cross_section` | `double` | square centimetres | cross section of one ozone molecule, in square centimetres. | Finite and 0 or above. |
  | `dobson` | `double` | none | the ozone column, in Dobson units. | Finite and 0 or above. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The optical depth, with no unit. A column of 0 gives 0. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `cross_section` or `dobson` is not finite or is below 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `ozone_cross_section_interpolated`

- **In plain words:** Reads the cross section of ozone at a wavelength from your table, with a straight line between two table points.

- **Call:**

  ```c
  int32_t rm_astroobs_ozone_cross_section_interpolated(const double * wavelengths, size_t wavelengths_len, const double * cross_sections, size_t cross_sections_len, double wavelength, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_ozone_cross_section_interpolated_f32(const float * wavelengths, size_t wavelengths_len, const float * cross_sections, size_t cross_sections_len, float wavelength, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavelengths` | `const double *` | one unit of your choice | the table wavelengths, in one unit of your choice. | At least 2 values, finite, each above the one before. |
  | `wavelengths_len` | `size_t` | none | The number of values in `wavelengths`. | At least 1. |
  | `cross_sections` | `const double *` | square centimetres | the cross sections of the table, in square centimetres. | Same length as `wavelengths`. Finite and 0 or above. |
  | `cross_sections_len` | `size_t` | none | The number of values in `cross_sections`. | At least 1. |
  | `wavelength` | `double` | the unit of the table | the wavelength you want, in the unit of the table. | Finite, from the first to the last table wavelength. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The cross section at `wavelength`, in square centimetres. At a table point it is the table value. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): a table rule is broken or `wavelength` is outside the table. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `ozone_optical_depth_from_table`

- **In plain words:** Gives the optical depth of ozone at a wavelength, when you give a table of cross sections and the column.

- **Call:**

  ```c
  int32_t rm_astroobs_ozone_optical_depth_from_table(const double * wavelengths, size_t wavelengths_len, const double * cross_sections, size_t cross_sections_len, double wavelength, double dobson, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_ozone_optical_depth_from_table_f32(const float * wavelengths, size_t wavelengths_len, const float * cross_sections, size_t cross_sections_len, float wavelength, float dobson, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavelengths` | `const double *` | none | the table wavelengths, as in `ozone_cross_section_interpolated`. | See Meaning. |
  | `wavelengths_len` | `size_t` | none | The number of values in `wavelengths`. | At least 1. |
  | `cross_sections` | `const double *` | square centimetres | the table cross sections, in square centimetres. | See Meaning. |
  | `cross_sections_len` | `size_t` | none | The number of values in `cross_sections`. | At least 1. |
  | `wavelength` | `double` | the unit of the table | the wavelength you want, in the unit of the table. | See Meaning. |
  | `dobson` | `double` | none | the ozone column, in Dobson units. | Finite and 0 or above. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The optical depth, with no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `ozone_extinction_magnitude`

- **In plain words:** Gives the dimming in magnitudes that an optical depth causes at an airmass.

- **Call:**

  ```c
  int32_t rm_astroobs_ozone_extinction_magnitude(double optical_depth, double airmass, double * out, rm_astroobs_error_detail * detail);
  int32_t rm_astroobs_ozone_extinction_magnitude_f32(float optical_depth, float airmass, float * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `optical_depth` | `double` | none | the optical depth, with no unit. | Finite and 0 or above. |
  | `airmass` | `double` | none | the airmass of the observation. | Finite and 1 or above. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The extinction, in magnitudes. An optical depth of 0 gives 0. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `optical_depth` is not finite or is below 0, or `airmass` is not finite or is below 1. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `dust_extinction_ratio`

- **In plain words:** Gives A(lambda) / A(V) for a curve (`CCM89`, `CCM89_ODONNELL94` or `CALZETTI00` or `SMC_BAR_G03`, valid 3.3 <= x < 8.4 per micron) at a wavelength in micron. A wavelength outside the range of the curve is an error. Example: `dust_extinction_ratio(&CCM89.into(), 1.0 / 1.82, 3.1)` gives 1.

- **Call:**

  ```c
  int32_t rm_astroobs_dust_extinction_ratio(int32_t curve, double wavelength_um, double r_v, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | `int32_t` | none | which dust curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). | A number that names nothing is an error. |
  | `wavelength_um` | `double` | none | wavelength in micron. | Finite and above 0, inside the range of the curve. |
  | `r_v` | `double` | none | the ratio of total to selective extinction. | Finite and above 0 (3.1 is the usual value). |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The ratio A(lambda) / A(V). It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `wavelength_um` or `r_v` is not finite or not above 0, when the wavelength is outside the range of the curve, or when `curve` names no curve. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_dust_extinction_ratio(0, 0.55, 3.1, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.998850003114

  ```

### `dust_extinction_coefficient`

- **In plain words:** Gives k(lambda) = A(lambda) / E(B-V), that is `r_v` times [dust_extinction_ratio](#dust_extinction_ratio). Example: `dust_extinction_coefficient(&CCM89.into(), 0.55, 3.1)` gives about 3.1.

- **Call:**

  ```c
  int32_t rm_astroobs_dust_extinction_coefficient(int32_t curve, double wavelength_um, double r_v, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | `int32_t` | none | which dust curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). | A number that names nothing is an error. |
  | `wavelength_um` | `double` | none | wavelength in micron. | Finite and above 0, inside the range of the curve. |
  | `r_v` | `double` | none | the ratio of total to selective extinction. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The value k(lambda) = A(lambda) / E(B-V), in magnitudes for each magnitude of E(B-V). It is `r_v` times the ratio. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `dust_extinction_magnitude`

- **In plain words:** Gives the extinction in magnitudes, k(lambda) E(B-V), for any finite colour excess. Example: `dust_extinction_magnitude(&CCM89.into(), 0.55, 3.1, 0.1)`.

- **Call:**

  ```c
  int32_t rm_astroobs_dust_extinction_magnitude(int32_t curve, double wavelength_um, double r_v, double colour_excess, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | `int32_t` | none | which dust curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). | A number that names nothing is an error. |
  | `wavelength_um` | `double` | none | wavelength in micron. | Finite and above 0, inside the range of the curve. |
  | `r_v` | `double` | none | the ratio of total to selective extinction. | Finite and above 0. |
  | `colour_excess` | `double` | magnitudes | the colour excess E(B-V), in magnitudes. | Any finite number. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The extinction k(lambda) E(B-V), in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `flux_corrected_for_extinction`

- **In plain words:** Multiplies a flux by 10^(0.4 A), the flux before the dust. Any flux unit. Example: `flux_corrected_for_extinction(1.0, 2.5)` gives 10.

- **Call:**

  ```c
  int32_t rm_astroobs_flux_corrected_for_extinction(double flux, double extinction_magnitude, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux` | `double` | any unit | the flux that you measured, in any unit. | Finite. |
  | `extinction_magnitude` | `double` | magnitudes | the extinction A, in magnitudes. | Finite. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The flux before the dust, in the unit of `flux`. It is the flux times 10 to the power 0.4 A. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `colour_excess_from_line_ratio`

- **In plain words:** Gives E(B-V) from an observed and an intrinsic line ratio (for the Balmer decrement H-alpha over H-beta) and the k values of the two lines. Equal k values are an error. Example: `colour_excess_from_line_ratio(2.86, 2.86, 2.5, 3.6)` gives 0.

- **Call:**

  ```c
  int32_t rm_astroobs_colour_excess_from_line_ratio(double observed_ratio, double intrinsic_ratio, double k_numerator, double k_denominator, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `observed_ratio` | `double` | none | the ratio of the two lines that you measured. | Finite and above 0. |
  | `intrinsic_ratio` | `double` | none | the ratio of the two lines without dust. | Finite and above 0. |
  | `k_numerator` | `double` | none | the value k of the line in the numerator. | Finite. |
  | `k_denominator` | `double` | none | the value k of the line in the denominator. | Finite and not equal to `k_numerator`. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The colour excess E(B-V), in magnitudes. A negative result is given as it is. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): a ratio is not above 0, when a k is not finite, or when the two k values are equal. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `stellar_colour_excess`

- **In plain words:** Gives the stellar colour excess as the nebular colour excess times a factor; `STELLAR_TO_NEBULAR_CALZETTI00` is 0.44. Example: `stellar_colour_excess(1.0, STELLAR_TO_NEBULAR_CALZETTI00)` gives 0.44.

- **Call:**

  ```c
  int32_t rm_astroobs_stellar_colour_excess(double nebular_colour_excess, double stellar_to_nebular, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nebular_colour_excess` | `double` | magnitudes | the colour excess of the gas, in magnitudes. | Finite. |
  | `stellar_to_nebular` | `double` | none | the factor from the gas to the stars. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The colour excess of the stars, in magnitudes. It is `nebular_colour_excess` times `stellar_to_nebular`. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `nebular_colour_excess` is not finite or `stellar_to_nebular` is not above 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `air_refractivity`

- **In plain words:** Gives n - 1 of air (not n) at a vacuum wavelength in angstrom (at least 2000) for a named set: `AIR_CIDDOR_1996`, `AIR_PECK_REEDER`, `AIR_EDLEN_1953` or `AIR_IUGG_1999`. 1 plus the result is the `index` of `refraction_from_true`. The sets do not all describe the same air: convert back with the set that converted. Example: `air_refractivity(&AIR_CIDDOR_1996, 5000.0)` gives about 2.79e-4.

- **Call:**

  ```c
  int32_t rm_astroobs_air_refractivity(int32_t set, double vacuum_wavelength, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `set` | `int32_t` | none | which air set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. | A number that names nothing is an error. |
  | `vacuum_wavelength` | `double` | none | the wavelength in angstrom. | Finite and at least 2000. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The refractivity n - 1 of air. It has no unit. 1 plus the result is the index for `refraction_from_true`. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): the wavelength is not finite or is below 2000 angstrom. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): n - 1 is not finite or is below 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_air_refractivity(0, 5000.0, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 0.000278973810602

  ```

### `air_wavelength_from_vacuum`

- **In plain words:** Gives the air wavelength (angstrom) of a vacuum wavelength: vacuum / n. Sets that give n from the air wavelength are solved by iteration. Example: `air_wavelength_from_vacuum(&AIR_IUGG_1999, 5000.0)` gives about 4998.6.

- **Call:**

  ```c
  int32_t rm_astroobs_air_wavelength_from_vacuum(int32_t set, double vacuum_wavelength, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `set` | `int32_t` | none | which air set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. | A number that names nothing is an error. |
  | `vacuum_wavelength` | `double` | none | the wavelength in angstrom. | Finite and at least 2000. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The wavelength in air, in angstrom. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): the wavelength is not finite or is below 2000 angstrom. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite or the iteration does not end. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `vacuum_wavelength_from_air`

- **In plain words:** Gives the vacuum wavelength (angstrom) of an air wavelength: air * n. Use the set that made the air wavelength. Example: `vacuum_wavelength_from_air(&AIR_EDLEN_1953, 6562.8)` gives about 6564.6.

- **Call:**

  ```c
  int32_t rm_astroobs_vacuum_wavelength_from_air(int32_t set, double air_wavelength, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `set` | `int32_t` | none | which air set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. | A number that names nothing is an error. |
  | `air_wavelength` | `double` | angstrom | the wavelength in air, in angstrom. | Finite and at least 2000. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The wavelength in vacuum, in angstrom. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): the wavelength is not finite or is below 2000 angstrom. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite or the iteration does not end. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `velocity_from_redshift`

- **In plain words:** Gives the velocity in km/s of a redshift z (above -1) for `VelocityConvention::Radio`, `Optical` or `Relativistic`; a positive velocity is a receding source. Example: `velocity_from_redshift(VelocityConvention::Radio, 1.0)` gives 149896.229.

- **Call:**

  ```c
  int32_t rm_astroobs_velocity_from_redshift(int32_t convention, double redshift, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `convention` | `int32_t` | none | which velocity convention: 0 radio, 1 optical, 2 relativistic. | A number that names nothing is an error. |
  | `redshift` | `double` | none | the redshift z. | Finite and above -1. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The velocity, in kilometres per second. A positive value means that the source moves away. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `redshift` is not finite or is not above -1. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  double out;
  int32_t code = rm_astroobs_velocity_from_redshift(1, 0.1, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 29979.2458

  ```

### `redshift_from_velocity`

- **In plain words:** The inverse of [velocity_from_redshift](#velocity_from_redshift). To change a velocity from one convention to another, take the redshift with the first and the velocity with the second. Example: `redshift_from_velocity(VelocityConvention::Optical, 29979.2458)` gives 0.1.

- **Call:**

  ```c
  int32_t rm_astroobs_redshift_from_velocity(int32_t convention, double velocity_km_s, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `convention` | `int32_t` | none | which velocity convention: 0 radio, 1 optical, 2 relativistic. | A number that names nothing is an error. |
  | `velocity_km_s` | `double` | kilometres per second | the velocity, in kilometres per second. | Finite and inside the range of the convention (below the speed of light). |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The redshift z. It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): the velocity is not finite or is outside the range of the convention. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `velocity_from_wavelength`

- **In plain words:** Gives the velocity in km/s of a vacuum wavelength against a rest wavelength (same unit) for a convention. Example: `velocity_from_wavelength(VelocityConvention::Optical, 6600.0, 6562.8)` gives about 1699 km/s.

- **Call:**

  ```c
  int32_t rm_astroobs_velocity_from_wavelength(int32_t convention, double wavelength, double rest_wavelength, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `convention` | `int32_t` | none | which velocity convention: 0 radio, 1 optical, 2 relativistic. | A number that names nothing is an error. |
  | `wavelength` | `double` | vacuum | the observed wavelength, in vacuum. | Finite and above 0. |
  | `rest_wavelength` | `double` | the same unit | the wavelength at rest, in the same unit. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The velocity, in kilometres per second. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): a wavelength is not finite or is not above 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `line_width_km_s`

- **In plain words:** Gives the width of a line in km/s: C times width / wavelength. First order, for a width much smaller than the wavelength. Example: `line_width_km_s(1.0, 5000.0)` gives 59.958 km/s.

- **Call:**

  ```c
  int32_t rm_astroobs_line_width_km_s(double width, double wavelength, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `width` | `double` | none | the width of the line. | Finite and at least 0. |
  | `wavelength` | `double` | none | the wavelength of the line, in the unit of `width`. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The width of the line, in kilometres per second. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `width` is not finite or is below 0, or when `wavelength` is not finite or is not above 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `line_width_intrinsic`

- **In plain words:** Removes the instrument width in quadrature from the observed width (same unit and kind). An instrument width above the observed one is an error. Example: `line_width_intrinsic(5.0, 3.0)` gives 4.

- **Call:**

  ```c
  int32_t rm_astroobs_line_width_intrinsic(double observed_width, double instrumental_width, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `observed_width` | `double` | none | the width that you measured. | Finite and above 0. |
  | `instrumental_width` | `double` | none | the width of the instrument, of the same kind and in the same unit. | Finite and at least 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The width of the line without the instrument, in the unit of the inputs. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `observed_width` is not above 0 or `instrumental_width` is below 0 or not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the instrument width is more than the observed width. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `k_correction_power_law`

- **In plain words:** Gives K = -2.5 (1 + alpha) log10(1 + z) in magnitudes for a power law L_nu proportional to nu^alpha, in the sense m = M + DM + K. For f_lambda proportional to lambda^beta, alpha = -2 - beta. Example: `k_correction_power_law(1.0, 0.0)` gives -0.7526.

- **Call:**

  ```c
  int32_t rm_astroobs_k_correction_power_law(double redshift, double spectral_index, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `redshift` | `double` | none | the redshift z. | Finite and above -1. |
  | `spectral_index` | `double` | none | the index alpha of the power law. | Finite. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The K-correction, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `redshift` is not finite or is not above -1, or when `spectral_index` is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `log10_nu_l_nu`

- **In plain words:** Gives log10 of nu L_nu in erg/s from the observed flux density in jansky, the observed wavelength in angstrom and the luminosity distance in parsec. The redshift cancels, so it is no argument. Example: `log10_nu_l_nu(1.0, 5000.0, 1.0e6)` adds 1 when the flux density grows by 10.

- **Call:**

  ```c
  int32_t rm_astroobs_log10_nu_l_nu(double flux_density_jy, double wavelength, double luminosity_distance_pc, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density_jy` | `double` | jansky | the flux density, in jansky. | Finite and above 0. |
  | `wavelength` | `double` | angstrom | the observed wavelength, in angstrom. | Finite and above 0. |
  | `luminosity_distance_pc` | `double` | parsec | the luminosity distance, in parsec. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The logarithm to base 10 of nu times L_nu, with L_nu in erg per second. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is not above 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `dust_extinction_ratio_with`

- **In plain words:** Gives A(lambda) / A(V) with the curve and `R_V` of the settings. Example: `dust_extinction_ratio_with(&Settings::DEFAULT, 0.55)`.

- **Call:**

  ```c
  int32_t rm_astroobs_dust_extinction_ratio_with(const uint8_t * settings, double wavelength_um, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `wavelength_um` | `double` | none | wavelength in micron. | Finite and above 0, inside the range of the curve. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The ratio A(lambda) / A(V). It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `wavelength_um` or `r_v` is not finite or not above 0, when the wavelength is outside the range of the curve, or when `curve` names no curve. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `dust_extinction_coefficient_with`

- **In plain words:** Gives k(lambda) = A(lambda) / E(B-V) with the curve and `R_V` of the settings. Example: `dust_extinction_coefficient_with(&Settings::DEFAULT, 0.55)`.

- **Call:**

  ```c
  int32_t rm_astroobs_dust_extinction_coefficient_with(const uint8_t * settings, double wavelength_um, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `wavelength_um` | `double` | none | wavelength in micron. | Finite and above 0, inside the range of the curve. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The value k(lambda) = A(lambda) / E(B-V), in magnitudes for each magnitude of E(B-V). It is `r_v` times the ratio. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `dust_extinction_magnitude_with`

- **In plain words:** Gives the extinction in magnitudes with the curve and `R_V` of the settings. Example: `dust_extinction_magnitude_with(&Settings::DEFAULT, 0.55, 0.1)`.

- **Call:**

  ```c
  int32_t rm_astroobs_dust_extinction_magnitude_with(const uint8_t * settings, double wavelength_um, double colour_excess, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `wavelength_um` | `double` | none | wavelength in micron. | Finite and above 0, inside the range of the curve. |
  | `colour_excess` | `double` | magnitudes | the colour excess E(B-V), in magnitudes. | Any finite number. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The extinction k(lambda) E(B-V), in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `stellar_colour_excess_with`

- **In plain words:** Gives the stellar colour excess with the factor of the settings (0.44 by default). Example: `stellar_colour_excess_with(&Settings::DEFAULT, 1.0)` gives 0.44.

- **Call:**

  ```c
  int32_t rm_astroobs_stellar_colour_excess_with(const uint8_t * settings, double nebular_colour_excess, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `nebular_colour_excess` | `double` | magnitudes | the colour excess of the gas, in magnitudes. | Finite. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The colour excess of the stars, in magnitudes. It is `nebular_colour_excess` times `stellar_to_nebular`. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `nebular_colour_excess` is not finite or `stellar_to_nebular` is not above 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `air_refractivity_with`

- **In plain words:** Gives n - 1 of air at a vacuum wavelength in angstrom with the air index set of the settings. Example: `air_refractivity_with(&Settings::DEFAULT, 5000.0)`.

- **Call:**

  ```c
  int32_t rm_astroobs_air_refractivity_with(const uint8_t * settings, double vacuum_wavelength, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `vacuum_wavelength` | `double` | none | the wavelength in angstrom. | Finite and at least 2000. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The refractivity n - 1 of air. It has no unit. 1 plus the result is the index for `refraction_from_true`. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): the wavelength is not finite or is below 2000 angstrom. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): n - 1 is not finite or is below 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `air_wavelength_from_vacuum_with`

- **In plain words:** Gives the air wavelength of a vacuum wavelength with the air index set of the settings. Example: `air_wavelength_from_vacuum_with(&Settings::DEFAULT, 5000.0)`.

- **Call:**

  ```c
  int32_t rm_astroobs_air_wavelength_from_vacuum_with(const uint8_t * settings, double vacuum_wavelength, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `vacuum_wavelength` | `double` | none | the wavelength in angstrom. | Finite and at least 2000. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The wavelength in air, in angstrom. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): the wavelength is not finite or is below 2000 angstrom. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite or the iteration does not end. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `vacuum_wavelength_from_air_with`

- **In plain words:** Gives the vacuum wavelength of an air wavelength with the air index set of the settings. Example: `vacuum_wavelength_from_air_with(&Settings::DEFAULT, 5000.0)`.

- **Call:**

  ```c
  int32_t rm_astroobs_vacuum_wavelength_from_air_with(const uint8_t * settings, double air_wavelength, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `air_wavelength` | `double` | angstrom | the wavelength in air, in angstrom. | Finite and at least 2000. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The wavelength in vacuum, in angstrom. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): the wavelength is not finite or is below 2000 angstrom. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite or the iteration does not end. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `velocity_from_redshift_with`

- **In plain words:** Gives the velocity in km/s of a redshift with the velocity convention of the settings (optical by default). Example: `velocity_from_redshift_with(&Settings::DEFAULT, 0.1)`.

- **Call:**

  ```c
  int32_t rm_astroobs_velocity_from_redshift_with(const uint8_t * settings, double redshift, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `redshift` | `double` | none | the redshift z. | Finite and above -1. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The velocity, in kilometres per second. A positive value means that the source moves away. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `redshift` is not finite or is not above -1. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `redshift_from_velocity_with`

- **In plain words:** The inverse of [velocity_from_redshift_with](#velocity_from_redshift_with). Example: `redshift_from_velocity_with(&Settings::DEFAULT, 0.0)` gives 0.

- **Call:**

  ```c
  int32_t rm_astroobs_redshift_from_velocity_with(const uint8_t * settings, double velocity_km_s, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `velocity_km_s` | `double` | kilometres per second | the velocity, in kilometres per second. | Finite and inside the range of the convention (below the speed of light). |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The redshift z. It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): the velocity is not finite or is outside the range of the convention. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `velocity_from_wavelength_with`

- **In plain words:** Gives the velocity in km/s of a wavelength against a rest wavelength with the convention of the settings. Example: `velocity_from_wavelength_with(&Settings::DEFAULT, 5000.0, 5000.0)` gives 0.

- **Call:**

  ```c
  int32_t rm_astroobs_velocity_from_wavelength_with(const uint8_t * settings, double wavelength, double rest_wavelength, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `wavelength` | `double` | vacuum | the observed wavelength, in vacuum. | Finite and above 0. |
  | `rest_wavelength` | `double` | the same unit | the wavelength at rest, in the same unit. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The velocity, in kilometres per second. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): a wavelength is not finite or is not above 0. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `ab_magnitude_with`

- **In plain words:** Gives the AB magnitude of a flux density in jansky with the AB zero point of the settings (48.60 for erg/s/cm^2/Hz by default). Example: `ab_magnitude_with(&Settings::DEFAULT, 3631.0)` is near 0.

- **Call:**

  ```c
  int32_t rm_astroobs_ab_magnitude_with(const uint8_t * settings, double flux_density, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `flux_density` | `double` | jansky | flux density per unit of frequency, in jansky. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The AB magnitude, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `flux_density` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `flux_density_from_ab_with`

- **In plain words:** The inverse of [ab_magnitude_with](#ab_magnitude_with): the flux density in jansky of an AB magnitude. Example: `flux_density_from_ab_with(&Settings::DEFAULT, 8.9)` is near 1.

- **Call:**

  ```c
  int32_t rm_astroobs_flux_density_from_ab_with(const uint8_t * settings, double magnitude, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `magnitude` | `double` | none | AB magnitude. | Any finite number. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The flux density per unit of frequency, in jansky. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `magnitude` is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large or not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `st_magnitude_with`

- **In plain words:** Gives the ST magnitude of a flux density per wavelength with the ST zero point of the settings (21.10 by default). Example: `st_magnitude_with(&Settings::DEFAULT, 3.63e-9)` is near 0.

- **Call:**

  ```c
  int32_t rm_astroobs_st_magnitude_with(const uint8_t * settings, double flux_density, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `flux_density` | `double` | erg per second per square centimetre per angstrom | flux density per unit of wavelength, in erg per second per square centimetre per angstrom. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The ST magnitude, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `flux_density` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `flux_density_from_st_with`

- **In plain words:** The inverse of [st_magnitude_with](#st_magnitude_with). Example: `flux_density_from_st_with(&Settings::DEFAULT, 0.0)`.

- **Call:**

  ```c
  int32_t rm_astroobs_flux_density_from_st_with(const uint8_t * settings, double magnitude, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `magnitude` | `double` | none | ST magnitude. | Any finite number. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `magnitude` is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is too large or not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `dawes_limit_with`

- **In plain words:** Gives the Dawes limit in radians of an aperture in millimetres with the coefficient of the settings (116 arcsecond times millimetre by default). Example: `dawes_limit_with(&Settings::DEFAULT, 100.0)`.

- **Call:**

  ```c
  int32_t rm_astroobs_dawes_limit_with(const uint8_t * settings, double aperture, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `aperture` | `double` | millimetres | diameter of the telescope opening, in millimetres. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The Dawes limit, the smallest angle between two stars that can just be told apart, in radians. It is 116 divided by the aperture in millimetres, in arcseconds. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `aperture` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `seeing_fwhm_fried_with`

- **In plain words:** Gives the Fried seeing FWHM in radians with the factor of the settings (0.98 by default). Example: `seeing_fwhm_fried_with(&Settings::DEFAULT, 5.0e-7, 0.1)`.

- **Call:**

  ```c
  int32_t rm_astroobs_seeing_fwhm_fried_with(const uint8_t * settings, double wavelength, double r0, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `wavelength` | `double` | none | of the light. | Finite and above 0. Same length unit as `r0`. |
  | `r0` | `double` | none | the Fried coherence length of the air at the wavelength. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The full width at half maximum of the star image, in radians. It is 0.98 times `wavelength` divided by `r0`. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): `wavelength` or `r0` is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `seeing_fwhm_power_with`

- **In plain words:** Scales a seeing FWHM to another wavelength with the exponent of the settings (-1/5 by default). Example: `seeing_fwhm_power_with(&Settings::DEFAULT, 1.0, 1.0, 1.0)` gives 1.

- **Call:**

  ```c
  int32_t rm_astroobs_seeing_fwhm_power_with(const uint8_t * settings, double fwhm_ref, double wavelength, double reference_wavelength, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `fwhm_ref` | `double` | radians | star width measured at the reference wavelength, in radians. | Finite and above 0. |
  | `wavelength` | `double` | none | the wavelength you want. | Finite and above 0. Same unit as `reference_wavelength`. |
  | `reference_wavelength` | `double` | none | the wavelength of the measurement. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The star width at `wavelength`, in radians. It scales as the wavelength to the power minus one fifth. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is 0 or below. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `rayleigh_optical_depth_with`

- **In plain words:** Gives the Rayleigh optical depth at a wavelength and pressure with the wavelength exponent of the settings (4 by default). Example: `rayleigh_optical_depth_with(&Settings::DEFAULT, 0.1, 0.5, 1.0, 900.0, 900.0)` gives 1.6.

- **Call:**

  ```c
  int32_t rm_astroobs_rayleigh_optical_depth_with(const uint8_t * settings, double tau_ref, double wavelength, double wavelength_ref, double pressure, double pressure_ref, double * out, rm_astroobs_error_detail * detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `settings` | `const uint8_t *` | none | The settings block. | Not null. Made by `rm_astroobs_settings_default`. |
  | `tau_ref` | `double` | none | optical depth at the reference color and pressure. | Finite and at least 0. |
  | `wavelength` | `double` | any length unit | the color you want, in any length unit. | Finite and above 0. |
  | `wavelength_ref` | `double` | the same unit | the reference color, in the same unit. | Finite and above 0. |
  | `pressure` | `double` | any pressure unit | the air pressure at your site, in any pressure unit. | Finite and at least 0. |
  | `pressure_ref` | `double` | the same unit | the reference pressure, in the same unit. | Finite and above 0. |
  | `out` | `double *` | see Result | Where the result goes. | Not null. Written only on success. |

- **Result:** The optical depth at `wavelength` and `pressure`. It has no unit. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): an input is not finite or is outside its range. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

### `magnitude_total`

- **In plain words:** Tells you the magnitude of several sources that you cannot tell apart, when they share one magnitude system.

- **Call:**

  ```c
  int32_t rm_astroobs_magnitude_total(const double *magnitudes, size_t magnitudes_len, double *out, rm_astroobs_error_detail *detail);
  int32_t rm_astroobs_magnitude_total_f32(const float *magnitudes, size_t magnitudes_len, float *out, rm_astroobs_error_detail *detail);
  ```

- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitudes` | `const double *` and `size_t` length (`const float *` for f32) | mag | an array of magnitudes | Each value is finite. At least 1 value. |
  | `out` | `double *` (f32: `float *`) | see Result | Where the result goes. | Not null. Written only on success. |
  | `detail` | `rm_astroobs_error_detail *` | none | Where the error detail goes. | May be null. |

- **Result:** The combined magnitude, in magnitudes. The function writes it to `out` and returns a status code. `out` keeps its old value on error.

- **Errors:**

  - `RM_ASTROOBS_INVALID_INPUT` (1): the array is empty or holds a value that is not finite. Change the input so that it is inside its limits, then call again.
  - `RM_ASTROOBS_NO_VALUE` (2): the result is not finite. Use inputs that give a finite result, then call again.
  - `RM_ASTROOBS_NULL_POINTER` (3): a pointer other than `detail` is null. Pass a valid pointer.

- **Example:**

  ```c
  const double magnitudes[] = {10.0, 11.0, 12.0};
  double out;
  int32_t code = rm_astroobs_magnitude_total(magnitudes, 3, &out, NULL);
  printf("code %d, result %.12g\n", (int)code, out);
  ```

  ```text
  code 0, result 9.5195598831

  ```

- **Method:** It adds the fluxes, 10 to the power of minus 0.4 times each magnitude, and returns minus 2.5 times the base-10 logarithm of the sum.

## Numbers with an uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md): when to use it, warnings, and unavailable outputs.

Plain calls stay as they are. If your inputs have a standard deviation, include the optional header `ricemath_astro_obs_uncertain.h` as well. For each function in scope of `docs/uncertainty-scope.md` it declares two calls: `rm_astroobs_<name>_u` for `double` and `rm_astroobs_<name>_f32_u` for `float`. Each real input of the plain call becomes a measured input (`rm_measured` or `rm_measured_f32`: the value, then the standard deviation in the unit of the value), in the plain order. The result is one measured output (`rm_measured_out` or `rm_measured_out_f32`: value, standard deviation, then `note`). The error detail stays last. A temperature deviation is a difference. The value has the bits of the plain result.

Plain call and measured call side by side:

```c
double airmass;
int32_t code = rm_astroobs_airmass_spherical(0.5, 758.0, &airmass, NULL);

rm_measured_out y;
rm_measured zenith = { 0.5, 0.01 };
rm_measured radius_ratio = { 758.0, 0.0 };   /* exact: deviation 0 */
int32_t code_u = rm_astroobs_airmass_spherical_u(zenith, radius_ratio, &y, NULL);
```

Read `note` after every call, also when the status is 0. A note of 0 means no report. Otherwise the note is `kind + 256 * (input position + 1)`: kind 1 is `near_limit` (an input is within two standard deviations of the edge of its range) and kind 2 is `unavailable`. `rm_astro_obs_note_text` gives the text of the kind; do not free it.

```c
#include <stdio.h>
#include <stdint.h>
#include "ricemath_astro_obs_uncertain.h"

int main(void) {
    rm_measured zenith = { 1.5707, 0.01 };      /* close to the limit */
    rm_measured radius_ratio = { 758.0, 0.0 };
    rm_measured_out y;
    int32_t code = rm_astroobs_airmass_spherical_u(zenith, radius_ratio, &y, NULL);
    if (code != RM_ASTROOBS_OK) {
        printf("error: %s\n", rm_astroobs_error_kind_name(code));
        return 1;
    }
    printf("status 0, note: %s\n", rm_astro_obs_note_text(y.note));
    return 0;
}
```

```text
status 0, note: near_limit
```

A negative, infinite or NaN `std_dev` gives an invalid-input error that names the input and the field `std_dev`. On any error the output memory does not change.

### Lower-level form

The `_propagate` exports of the same header have the full gradient and a correlation matrix. Pass `value` and `std_dev` arrays in the plain input order (grouped inputs flattened in order), `corr` as a row-major n by n matrix or NULL for independent inputs, and the outputs `out_value`, `out_std_dev`, `out_note` and, if you want the gradient, `out_grad` (row-major, NULL to skip). The variance is the sum of g[i] g[j] u[i] u[j] r[i][j]. The gradient keeps the partial derivative of an exact input. A negative, infinite or NaN `std_dev` gives an invalid-input error that names `std_dev`; on any error no output memory changes. An input whose value plus or minus two standard deviations leaves its range gives status 0 and the `near_limit` note; an interval that only touches the boundary gives no note.

## Errors

Each function returns a status code. A call that works returns 0. The kinds below are in the low byte of the code.

Success is 0. An error is `kind + 256 * (position + 1)`, or the kind alone when
there is no argument to identify. Position is zero-based in the C parameter list;
inputs, lengths and outputs count. Decode a position only when the code has an
argument (`code >= 256`).

| Kind | Constant | Name |
|---|---|---|
| 0 | `RM_ASTROOBS_OK` | `ok` |
| 1 | `RM_ASTROOBS_INVALID_INPUT` | `invalid_input` |
| 2 | `RM_ASTROOBS_NO_VALUE` | `no_value` |
| 3 | `RM_ASTROOBS_NULL_POINTER` | `null_pointer` |
| 4 | `RM_ASTROOBS_PANIC` | `panic` |
| 5 | `RM_ASTROOBS_UNKNOWN_ERROR` | `unknown_error` |

For `rm_astroobs_airmass_spherical(0.5, 0, &out, &detail)`, `radius_ratio` is
invalid at position 1: `1 + 256 * (1 + 1) = 513`. Its kind is 1 and its position
is `513 / 256 - 1 = 1`; `detail.field` is `radius_ratio`.

`rm_astroobs_error_kind(int32_t code)` returns `code & 255`.
`rm_astroobs_error_kind_name(int32_t code)` takes the **full code** and returns its
kind name (`unknown` for an unrecognized kind).
`rm_astroobs_version(void)` returns the library version. These three functions
cannot fail and take no `detail`. Returned strings are static; do not free them.

Every pointer except `detail` must be nonnull, including an array of length zero.
Null pointers are checked before the core call. Nonnull arrays must be aligned
and readable for their full lengths, each at most `isize::MAX` bytes. Outputs must
be aligned and writable. Only success writes the scalar or line result to `out`;
on error it remains unchanged. Output and detail storage must not overlap other
arguments. Use separate output and detail storage for each call in progress.
The library keeps no state: a saved code stays correct when a task moves to
another thread, and concurrent calls do not overwrite one another's details.

## Caller-owned error details

All computing calls end with an optional `rm_astroobs_error_detail *detail`.
Null means no details and is never a null pointer error. Otherwise, the library
writes the struct once, without reading its previous contents. Success makes all
fields zero, including empty strings; an error sets `code`, `field` and `reason`.
Use one struct per call in progress, aligned and writable, with no overlap with
another argument.

The struct has size 208 bytes and this layout:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` equals the returned status. `field` gives the core name of the input;
the code gives its C argument position. `reason` carries the core error text.
Both strings are NUL-terminated UTF-8, at most 31 and 127 bytes respectively,
truncated at a character boundary, and empty when there is none. Pointer errors
identify the C pointer name; internal errors can have no field.

A numeric detail is valid only if its bit in `set` is set:

| Bit constant | Value | Field |
|---|---|---|
| `RM_ASTROOBS_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_ASTROOBS_DETAIL_FOUND` | 2 | `found` |
| `RM_ASTROOBS_DETAIL_INDEX` | 4 | `index` |
| `RM_ASTROOBS_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_ASTROOBS_DETAIL_FOUND_VALUE` | 16 | `found_value` |

No present error of this library sets one of these bits; `set` and the numeric
fields are zero. The strings belong to the caller's struct and need no cleanup.

## Number types

`double` is the plain form. For example, `rm_astroobs_plate_scale(2.0, &d, NULL)` writes `0.5` to a `double d`.
The `_f32` form takes and returns `float`: `rm_astroobs_plate_scale_f32(2.0f, &f, NULL)` writes `0.5f` to `float f`.

The `_ratio` form takes `rm_ratio`, a pair of signed 64-bit integers named `num` and `den`.
A denominator of zero is an error. Exact formulas return a reduced `rm_ratio`; a result whose numerator or denominator does not fit is an error.
For example, with `rm_ratio r`, `rm_astroobs_plate_scale_ratio((rm_ratio){2, 1}, &r, NULL)` writes `{1, 2}`.
Other formulas round each fraction once to `double` and return `double`. An integer that `double` cannot hold exactly is refused, including an integer-valued fraction.

The `_i64` form takes `int64_t` for each real input and has the same output type as `_ratio`.
For example, `rm_astroobs_plate_scale_i64(2, &r, NULL)` writes `{1, 2}`.
This form is necessary because C silently converts `int64_t` to `double`, including integers above 2^53.
An `int32_t` converts to `_i64` without loss. Rounded formulas refuse 2^53 + 1; exact formulas retain it when the result fits.

All calls above return status 0. On failure the output is unchanged and the optional error detail reports the cause.
The existing native float forms retain their methods; newly added float forms round their double calculation once and reject finite results above the float range.
Array lengths use `size_t`; status codes use `int32_t`.
The line-fit structures hold `slope` and `intercept` in their respective precision.

[Number form omissions](c-number-form-omissions.md) names the functions whose list, structure or array binding cannot carry a form without library allocation, and the functions without a scalar C entry point.
The [C number-form table](c-number-forms.tsv) checks every entry of the shared index.

## Accuracy

Each result was compared with a value that was computed with the `mpmath` package at 60 digits. Part of the results was also compared with `numpy` and `scipy` in double precision. The comparison covers the functions that the validation report lists, for both number types where the reference data has both. The C library gives the same result bits as the Rust code, so the numbers hold for C.

The largest error is 10.46 times the machine epsilon of the number type, scaled by the condition of the function. The [validation report](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/validation-report.json) lists the largest error of each function.

A function that the report does not list has its own tests in the repository, but no reference values are shown for it in the report.

Not in this language: dawes_limit, seeing_fwhm_fried, seeing_fwhm_power, airmass_young_irvine, airmass_hardie, airmass_rozenberg, airmass_kasten_young, airmass_young, airmass_pickering

## Batch calls

Include `ricemath_astroobs_batch.h` for these calls. Each call writes to a caller-owned output array. An invalid element becomes NaN; the return code and error detail identify the first invalid element.

### airmass_plane_parallel_batch

**In plain words:** Gives the flat-sheet airmass for a slice of zenith distances.

**More detail:** Each element of `out` has the same bits as `airmass_plane_parallel` for the same row. Every input array and `out` must be valid for `n` doubles; `out` must not overlap an input array. Invalid rows become NaN, and processing continues through the remaining rows.

**How it fits:** Use it to fill a whole table at once instead of calling [airmass_plane_parallel](#airmass_plane_parallel) in a loop.

**Inputs:**
- `zenith`: zenith distances in radians.
- `n`: number of elements in each array.
- `out`: caller-owned array of `n` doubles.
- `detail`: optional pointer to an error detail record.

**Result:** Zero when every row is valid. Otherwise the status code of the first invalid row; `detail->index` gives its index when `detail` is supplied. All rows are processed. A null input or output pointer returns a null-pointer error before processing.
**Sources:** same method and sources as `airmass_plane_parallel`.

### observed_magnitude_batch

**In plain words:** Gives the observed magnitude for each row of three slices.

**More detail:** Each element of `out` has the same bits as `observed_magnitude` for the same row. Every input array and `out` must be valid for `n` doubles; `out` must not overlap an input array. Invalid rows become NaN, and processing continues through the remaining rows.

**How it fits:** Use it to fill a whole table at once instead of calling [observed_magnitude](#observed_magnitude) in a loop.

**Inputs:**
- Pointers to the inputs of `observed_magnitude`, then `n`, `out` and the optional `detail` pointer.

**Result:** Zero when every row is valid. Otherwise the status code of the first invalid row; `detail->index` gives its index when `detail` is supplied. All rows are processed. A null input or output pointer returns a null-pointer error before processing.
**Sources:** same method and sources as `observed_magnitude`.

### signal_to_noise_batch

**In plain words:** Gives the signal to noise for each row of six slices.

**More detail:** Each element of `out` has the same bits as `signal_to_noise` for the same row. Every input array and `out` must be valid for `n` doubles; `out` must not overlap an input array. Invalid rows become NaN, and processing continues through the remaining rows.

**How it fits:** Use it to fill a whole table at once instead of calling [signal_to_noise](#signal_to_noise) in a loop.

**Inputs:**
- Pointers to the inputs of `signal_to_noise`, then `n`, `out` and the optional `detail` pointer.

**Result:** Zero when every row is valid. Otherwise the status code of the first invalid row; `detail->index` gives its index when `detail` is supplied. All rows are processed. A null input or output pointer returns a null-pointer error before processing.
**Sources:** same method and sources as `signal_to_noise`.

## Release notes

Newest first. Only changes that a C user can see are listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/CHANGELOG.md).

- **Unreleased:** No change for users yet.
- **Rust crate `ricemath-astro-obs` 0.1.1 (2026-12-08):** No change to the C library.
- **Rust crate `ricemath-astro-obs`:** First release on crates.io. The C library wraps this code. It is in this repository and in no package registry. It has the functions of this page, in `double` and `float`, status codes, and the header `capi/include/ricemath_astroobs.h`.

## Prebuilt archives

Prebuilt C archives are on the release page: https://github.com/ricemath/ricemath-astro-obs/releases

Each archive is named `ricemath-astro-obs-capi-<version>-<target>.tar.gz`.
On Windows, the archive is named `ricemath-astro-obs-capi-<version>-<target>.zip`.

The normal archive has no level suffix, runs on every processor of its target, and is the recommended download.
The level archives are named `ricemath-astro-obs-capi-<version>-<target>-<level>` and have the same layout.

| Archive | Target | Level | Use |
| --- | --- | --- | --- |
| normal (first, recommended) `...-x86_64-unknown-linux-gnu` | `x86_64-unknown-linux-gnu` | baseline | every processor |
| `...-aarch64-unknown-linux-gnu` | `aarch64-unknown-linux-gnu` | baseline | every processor |
| `...-x86_64-apple-darwin` | `x86_64-apple-darwin` | baseline | every processor |
| `...-aarch64-apple-darwin` | `aarch64-apple-darwin` | baseline | every processor |
| `...-x86_64-pc-windows-msvc` | `x86_64-pc-windows-msvc` | baseline | every processor |
| `...-aarch64-pc-windows-msvc` | `aarch64-pc-windows-msvc` | baseline | Windows on ARM64 |
| `...-x86_64-unknown-linux-gnu-x86-64-v3` | `x86_64-unknown-linux-gnu` | x86-64-v3 | processors with AVX2 |
| `...-x86_64-unknown-linux-gnu-x86-64-v4` | `x86_64-unknown-linux-gnu` | x86-64-v4 | processors with AVX-512 |
| `...-x86_64-pc-windows-msvc-x86-64-v3` | `x86_64-pc-windows-msvc` | x86-64-v3 | processors with AVX2 |
| `...-x86_64-pc-windows-msvc-x86-64-v4` | `x86_64-pc-windows-msvc` | x86-64-v4 | processors with AVX-512 |

The level builds do not use fused multiply-add, so the results are bit-equal to the normal archive.
To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`; it lists the supported levels.
A program stops on a processor below the level of its archive.
A level archive that the build runner could not run is listed as "built and not run" in the release text.

Each archive holds every public header of `capi/include/` in `include/` (`ricemath_astroobs.h`, `ricemath_astroobs_settings.h` and `ricemath_astro_obs_uncertain.h`), the shared and static libraries in `lib/`, and the license files. The archive step copies all of them; the workflow test fails when one is left out.

Each release also has a file named `SHA256SUMS.txt`.
Download it with the archives.
Verify the archives with this command: `sha256sum -c SHA256SUMS.txt`

## Settings

The settings of the library are one record: the curve, the air set, the velocity convention and some constants. In C the record is a block of memory that you own. Ask the library for its size and its alignment, then call `rm_astroobs_settings_default`.

| Call | What it does |
|---|---|
| `rm_astroobs_settings_size`, `rm_astroobs_settings_align` | Size and alignment of the block. The alignment is at most 8. |
| `rm_astroobs_settings_default` | Writes the default settings into the block. Call it first. |
| `rm_astroobs_settings_get`, `rm_astroobs_settings_set` | Read or write a number by its key. A key with the ending `_sd` is the standard deviation. |
| `rm_astroobs_settings_set_named`, `rm_astroobs_settings_get_named` | Choose or read a named set: `dust_curve`, `air_index`, `velocity_convention`. |
| `rm_astroobs_settings_apply_yaml` | Applies `.yml` text (section `astroobs`). |
| `rm_astroobs_settings_apply_env_text`, `rm_astroobs_settings_apply_env_var` | Apply `.env` text, or one variable named `RICEMATH_ASTROOBS_KEY`. |
| `rm_astroobs_settings_write_yaml` | Writes the settings as `.yml` text into your buffer. If the buffer is too small, the code points at `capacity` and `detail.expected` is the size that you need. |
| `rm_astroobs_settings_fingerprint`, `rm_astroobs_settings_validate` | A 64 bit number of the `.yml` text, and a range check. |
| `rm_astroobs_settings_key_count`, `rm_astroobs_settings_info` | The table of keys: unit, default, range, citation and locator. |

All texts have a 0 at the end. A refused text gives the kind `invalid_input` at the position of the `text` argument. Then `detail.index` is the line (first line 1), `detail.expected` is the start byte and `detail.found` is the end byte of the wrong part. A refused text changes nothing in the block.

Each function that has a `_with` form in Rust has a C export with the ending `_with`. It takes `const uint8_t *settings` as its first argument, for example `rm_astroobs_dust_extinction_ratio_with`. With the default settings it gives the same bits as the function without `_with`. The library keeps no state: the block is the only state, and you own it.

This program uses the settings and shows a refused text.

```c
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include "ricemath_astroobs_settings.h"

int main(void) {
    /* The block is memory of the caller: size and alignment come from the library. */
    uint64_t *block = calloc((rm_astroobs_settings_size() + 7) / 8, 8);
    rm_astroobs_error_detail detail;
    double ratio;
    size_t count;
    if (block == NULL || rm_astroobs_settings_default((uint8_t *)block, &detail) != 0) {
        return 1;
    }
    rm_astroobs_dust_extinction_ratio_with((const uint8_t *)block, 0.55, &ratio, &detail);
    printf("default curve: %.6f\n", ratio);
    rm_astroobs_settings_apply_yaml((uint8_t *)block,
                                    "astroobs:\n  dust_curve: calzetti00\n  dust_curve.r_v: 4.05\n",
                                    &count, &detail);
    rm_astroobs_dust_extinction_ratio_with((const uint8_t *)block, 0.55, &ratio, &detail);
    printf("entries applied: %zu\ncalzetti00 curve: %.6f\n", count, ratio);
    int32_t code = rm_astroobs_settings_apply_yaml(
        (uint8_t *)block, "astroobs:\n  ab_zero_point: 70\n", &count, &detail);
    printf("code %d, line %llu, field %s\n", (int)code, (unsigned long long)detail.index,
           detail.field);
    free(block);
    return 0;
}
```

```text
default curve: 0.998667
entries applied: 2
calzetti00 curve: 0.999479
code 513, line 2, field text
```

### Uncertain calls that take the settings block

`ricemath_astro_obs_uncertain.h` also declares the settings forms of two functions: `rm_astroobs_dust_extinction_magnitude_with_u` and `rm_astroobs_stellar_colour_excess_with_u` (a `rm_measured` colour excess, the settings block first), and `rm_astroobs_dust_extinction_magnitude_with_propagate` and `rm_astroobs_stellar_colour_excess_with_propagate` (arrays, an optional 1 by 1 correlation, the gradient). The value has the bits of the plain `_with` call; the standard deviation of `R_V` or of the factor in the block adds in quadrature. There is no `_f32` form, because the plain `_with` calls work in `double` only.

## Help

If you find a fault or have a question, open an issue: [issues page](https://github.com/ricemath/ricemath-astro-obs/issues).

`magnitude_total_u`: not exported; propagation over measured source slices and caller workspace requires a separate C binding.

## Technical notes

This part is for maintainers. `capi/` is a thin layer over the Rust crate. It adds no formulas and allocates nothing. `unsafe` is confined to the C boundary; the Rust core forbids it. The header is generated by `python3 -I tools/gen_capi.py`.

For a firmware target, the gate builds only the `no_std` static library:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-astro-obs-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

Install that Rust target before building. Link only one Rust static library into a firmware image. With `std`, an unwinding panic is caught and returns kind `panic`; it does not write `out`. The `no_std` build has no unwinding; its panic handler loops.

The gate builds `capi/examples/example.c` against both libraries and compares its output with the block in Quick start. The gate also runs every example block of this page (`capi/tests/page_examples.rs`) and compares its output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
