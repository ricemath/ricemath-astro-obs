# MATLAB and Octave functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

This library does the sums that an observer of the night sky needs. It answers questions like these: how much of a star's light does the air take away? How long must the camera expose to get a clean picture? How big is one pixel on the sky? Amateur astronomers, students, and people who write software for telescopes use it. For example, you plan to take a picture of a faint galaxy low in the sky. You give the library the angle of the galaxy and the numbers of your camera. It tells you how much light the air takes away and how long you must expose. You can then plan the night before you go outside. Each function takes plain numbers and gives back one number or an error.

In this page, `ricemath.astroobs` is the MATLAB package that holds every function. The page works for MATLAB and for Octave. It tells you where they differ.

## Install

The package is in this repository. It is not in a package registry. You build it from a checkout of the repository. The gateway runs on Linux with Octave 8 or later. MATLAB needs R2017b or later and a C compiler that MATLAB supports. The package targets the Octave version, platform and architecture that built it.

You need Octave 8 or later, `mkoctfile`, Python 3 and the Rust toolchain. Python is only for the build of the package archive.

### Build with Octave

From the root of the checkout on Linux:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-astro-obs-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_astro_obs_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_astroobs_mex.mex
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include matlab/src/mex_settings.c target/release/libricemath_astro_obs_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_astroobs_settings_mex.mex
```

In Octave, build and install the archive from the same root:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/pkg');
archive = build_pkg(tempname(), which('ricemath_astroobs_mex'));
pkg('install', '-local', archive);
```

`build_pkg` rejects checkout paths, including symlinks. It removes its staging folder after it makes the archive. The archive holds the wrappers, the generated namespace, the MEX file, DESCRIPTION, both licences, COPYING and INDEX.

The import line, in a fresh Octave session:

```matlab
pkg load ricemath-astroobs
ricemath.astroobs.airmass_plane_parallel(0)
```

### Build with MATLAB

Build the Rust library as above. Then run MATLAB from the root of the checkout, with a C compiler set up (Linux):

```matlab
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_astro_obs_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_astroobs_mex');
mex('-R2017b', '-Icapi/include', 'matlab/src/mex_settings.c', ...
    'target/release/libricemath_astro_obs_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_astroobs_settings_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

On other platforms, change the library names and the linker flags. MATLAB needs its own gateway file, built by this `mex` call. The import line for MATLAB is the `addpath` line.

### What differs between MATLAB and Octave

- Octave loads the package with `pkg load ricemath-astroobs`. MATLAB uses `addpath` and has no `pkg`.
- You build the MEX file with `mkoctfile --mex` for Octave and with `mex` for MATLAB. The two files do not work in the other program.
- Octave 8 or later is tested. MATLAB R2017b or later is the target. The MATLAB build is not covered by the automatic tests.
- The functions, the results and the errors are the same in both.

## Quick start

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

A program that gets results:

```matlab
% example  Typical calls through the MATLAB/Octave C gateway.
% Copyright (c) 2026 Kevin J. Rice
airmass = ricemath.astroobs.airmass_spherical(1.2, 6371 / 8.4);
fprintf('airmass: %.12g\n', airmass);
observed = ricemath.astroobs.observed_magnitude(12, 0.2, airmass);
fprintf('observed magnitude: %.12g\n', observed);
fit = ricemath.astroobs.langley_fit([1, 2, 3], [10.15, 10.3, 10.45]);
fprintf('Langley fit: slope %.12g intercept %.12g\n', fit.slope, fit.intercept);
exposure = ricemath.astroobs.exposure_time(20, 100, 5, 0.1, 3, 9);
fprintf('exposure: %.12g\n', exposure);
scale = ricemath.astroobs.plate_scale(single(1000));
fprintf('plate scale (single): %.12g\n', scale);
[result, err] = ricemath.astroobs.airmass_spherical(0.5, 0);
fprintf('error: %.12g %s %s (empty result: %.12g)\n', ...
        err.status, err.kind_name, err.field, isempty(result));
```

```text
airmass: 2.74778658921
observed magnitude: 12.5495573178
Langley fit: slope 0.15 intercept 10
exposure: 6.34651629718
plate scale (single): 0.0010000000475
error: 513 invalid_input radius_ratio (empty result: 1)
```

The last lines of this program show an error. A call with two outputs does not throw. It gives an empty result and an error struct. The `status` 513 means an invalid input. The `field` names the input that is wrong.

A program that catches an error from a call with one output:

```matlab
try
    ricemath.astroobs.airmass_plane_parallel(2);
catch caught
    fprintf('%s\n', caught.identifier);
end
```

```text
ricemath:astroobs:invalid_input
```

## Measured inputs

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md): when to use it, warnings, and unavailable outputs.

A call with plain numbers does not change. An input that you measured can be a scalar struct with the fields `value` and `std_dev`. The `std_dev` is the size of the error of the measurement, in the units of the input. Plain numbers and structs can be mixed, in the original order of the inputs. The call then gives a struct with `value`, `std_dev` and `gradient`.

Side by side:

```matlab
plain = ricemath.astroobs.observed_magnitude(10, 0.2, 1.5);
measured = ricemath.astroobs.observed_magnitude(10, 0.2, struct('value', 1.5, 'std_dev', 0.05));
fprintf('%.12g %.12g %.12g\n', plain, measured.value, measured.std_dev);
```

```text
10.3 10.3 0.01
```

The `value` of the measured call has the same bits as the plain result. A plain number has a `std_dev` of exactly 0. The gateway treats each measured input as independent of the others. The `gradient` holds one slope for each input, in order: the change of the result for a small change of that input. The `std_dev` is the root of the sum of the squares of the slopes times the deviations.

If a measured input is within two `std_dev` of the edge of its range, the call gives the full result and a warning with the identifier `ricemath:astroobs:near_limit`. Near a seam, where the formula changes, the call uses one full gradient of the worst case. If the result jumps at a seam, `std_dev` and `gradient` are NaN and `unavailable` names the reason; `value` stays normal.

Errors: a struct array gives `ricemath:astroobs:type`. A negative, infinite or NaN `std_dev` gives an error that names `std_dev`. A nominal value outside the range gives the same error as the plain call.

A MATLAB value of a RiceMath Uncertain handle that is held as a double cannot be recognized. Only a plain number or a scalar struct is accepted.

## Functions

The table lists each function. The name links to its section. All functions are in the package `ricemath.astroobs`. For each function, append `_f32` to the C name for single precision, but in MATLAB and Octave you call the same name. A `single` input selects single precision.

| Function | Result |
|---|---|
| [`airmass_plane_parallel`](#airmass_plane_parallel) | Airmass; dimensionless |
| [`airmass_spherical`](#airmass_spherical) | Airmass; dimensionless |
| [`airmass_exponential`](#airmass_exponential) | Airmass; dimensionless |
| [`airmass_young_irvine`](#airmass_young_irvine) | Airmass; dimensionless |
| [`airmass_hardie`](#airmass_hardie) | Airmass; dimensionless |
| [`airmass_rozenberg`](#airmass_rozenberg) | Airmass; dimensionless |
| [`airmass_kasten_young`](#airmass_kasten_young) | Airmass; dimensionless |
| [`airmass_young`](#airmass_young) | Airmass; dimensionless |
| [`airmass_pickering`](#airmass_pickering) | Airmass; dimensionless |
| [`refraction_from_apparent`](#refraction_from_apparent) | Refraction; rad |
| [`refraction_from_true`](#refraction_from_true) | Refraction; rad |
| [`differential_refraction`](#differential_refraction) | Differential refraction; rad |
| [`refraction_tan_series`](#refraction_tan_series) | Refraction; rad |
| [`zenith_distance`](#zenith_distance) | Zenith distance; rad |
| [`parallactic_angle`](#parallactic_angle) | Parallactic angle; rad |
| [`hour_angle_at_zenith_distance`](#hour_angle_at_zenith_distance) | Nonnegative hour angle; rad |
| [`observed_magnitude`](#observed_magnitude) | Observed magnitude; mag |
| [`extra_atmospheric_magnitude`](#extra_atmospheric_magnitude) | Extra-atmospheric magnitude; mag |
| [`transmission`](#transmission) | Transmission; dimensionless |
| [`extinction_from_optical_depth`](#extinction_from_optical_depth) | Extinction coefficient; mag/airmass |
| [`optical_depth_from_extinction`](#optical_depth_from_extinction) | Optical depth; dimensionless |
| [`magnitude_from_flux_ratio`](#magnitude_from_flux_ratio) | Magnitude difference; mag |
| [`flux_ratio_from_magnitude`](#flux_ratio_from_magnitude) | Flux ratio; dimensionless |
| [`magnitude_sum`](#magnitude_sum) | Combined magnitude; mag |
| [`distance_modulus`](#distance_modulus) | Distance modulus; mag |
| [`distance_from_modulus`](#distance_from_modulus) | Distance; pc |
| [`absolute_magnitude`](#absolute_magnitude) | Absolute magnitude; mag |
| [`magnitude_per_pixel`](#magnitude_per_pixel) | Pixel magnitude; mag |
| [`count_rate`](#count_rate) | Counts per time unit of the zero point |
| [`ab_magnitude`](#ab_magnitude) | AB magnitude; mag (input Jy) |
| [`flux_density_from_ab`](#flux_density_from_ab) | Flux density; Jy |
| [`st_magnitude`](#st_magnitude) | ST magnitude; mag (input erg s^-1 cm^-2 A^-1) |
| [`flux_density_from_st`](#flux_density_from_st) | Flux density; erg s^-1 cm^-2 A^-1 |
| [`flux_nu_from_lambda`](#flux_nu_from_lambda) | Flux density; Jy (input erg s^-1 cm^-2 A^-1, wavelength A) |
| [`flux_lambda_from_nu`](#flux_lambda_from_nu) | Flux density; erg s^-1 cm^-2 A^-1 (input Jy, wavelength A) |
| [`plate_scale`](#plate_scale) | Plate scale; rad per length unit |
| [`angular_size`](#angular_size) | Full angular size; rad |
| [`size_from_angle`](#size_from_angle) | Full size; focal length unit |
| [`focal_plane_angle`](#focal_plane_angle) | Field angle; rad |
| [`focal_plane_offset`](#focal_plane_offset) | Offset; focal length unit |
| [`diffraction_limit`](#diffraction_limit) | First dark-ring angle; rad |
| [`signal_to_noise`](#signal_to_noise) | Signal-to-noise ratio; dimensionless |
| [`exposure_time`](#exposure_time) | Exposure; rate time unit |
| [`limiting_source_rate`](#limiting_source_rate) | Source rate; electrons per exposure time unit |
| [`langley_fit`](#langley_fit) | Scalar struct: `slope` (mag/airmass), `intercept` (mag) |
| [`optical_depth_power_law`](#optical_depth_power_law) | Optical depth; dimensionless |
| [`angstrom_exponent`](#angstrom_exponent) | Angstrom exponent; dimensionless |
| [`rayleigh_optical_depth`](#rayleigh_optical_depth) | Optical depth; dimensionless |
| [`zenith_distance_rate`](#zenith_distance_rate) | Zenith distance rate; rad per rad of hour angle |
| [`parallactic_angle_rate`](#parallactic_angle_rate) | Parallactic angle rate; rad per rad of hour angle |
| [`surface_brightness`](#surface_brightness) | magnitudes. |
| [`apparent_magnitude`](#apparent_magnitude) | magnitudes. |
| [`magnitude_error_from_snr`](#magnitude_error_from_snr) | magnitudes. |
| [`refraction_shell_from_apparent`](#refraction_shell_from_apparent) | radians. |
| [`refraction_shell_from_true`](#refraction_shell_from_true) | radians. |
| [`signal_to_noise_ccd`](#signal_to_noise_ccd) | dimensionless. |
| [`exposure_time_ccd`](#exposure_time_ccd) | the rate time unit. |
| [`limiting_source_rate_ccd`](#limiting_source_rate_ccd) | electrons per time unit. |
| [`magnitude_total`](#magnitude_total) | Combined magnitude; mag |
| [`version`](#version) | Library version; character vector |

### `airmass_plane_parallel`

- **In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

- **Call:** `ricemath.astroobs.airmass_plane_parallel(zenith)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | radians | angle from straight overhead, in radians | At least 0 and less than pi/2 (about 1.5708) |

- **Result:** The airmass. It has no unit. It is 1 straight overhead. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `zenith` is not a finite number, is below 0, or is pi/2 or more. Fails with `ricemath:astroobs:no_value` when the result is too large for the number type. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.airmass_plane_parallel(1.0);
fprintf('%.12g\n', result);
```

```text
1.85081571768
```

- **Method:** It returns 1 divided by the cosine of the zenith angle.

### `airmass_spherical`

- **In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

- **Call:** `ricemath.astroobs.airmass_spherical(zenith, radius_ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | radians | angle from straight overhead, in radians | From 0 to pi/2, including pi/2 |
| `radius_ratio` | `double` or `single` array | none | planet radius divided by the height of the air shell | It has no unit. It must be above 0 and at most the largest number of the type divided by 4. Use one length unit for both lengths |

- **Result:** The airmass. It has no unit. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `zenith` or `radius_ratio` is outside its range. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.airmass_spherical(1.2, 6371 / 8.4);
fprintf('%.12g\n', result);
```

```text
2.74778658921
```

- **Method:** It finds the length of a straight line through a round shell of air and divides it by the shell height.

### `airmass_exponential`

- **In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

- **Call:** `ricemath.astroobs.airmass_exponential(zenith, radius_ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | radians | angle from straight overhead, in radians | From 0 to pi/2, including pi/2 |
| `radius_ratio` | `double` or `single` array | none | planet radius divided by the scale height (the height over which the air density falls by a factor of e) | It has no unit. It must be above 0 and at most the largest number of the type divided by 4 |

- **Result:** The airmass. It has no unit. It is exactly 1 straight overhead. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `zenith` or `radius_ratio` is outside its range. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.airmass_exponential(1.0, 6371 / 8.4);
fprintf('%.12g\n', result);
```

```text
1.84497537816
```

- **Method:** It adds up the air density along the ray with a numerical integral.

### `airmass_young_irvine`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

- **Call:** `ricemath.astroobs.airmass_young_irvine(zenith)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | radians | angle from straight overhead, in radians (true angle) | From 0 to 80 degrees |

- **Result:** The airmass. It has no unit. It is about 1 straight overhead. The class is `double`, or `single` when the input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `zenith` is not finite or is outside its range. Fails with `ricemath:astroobs:no_value` when the result is not finite.
- **Example:**

```matlab
result = ricemath.astroobs.airmass_young_irvine(1.0);
fprintf('%.12g\n', result);
```

```text
1.84542869165
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_hardie`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

- **Call:** `ricemath.astroobs.airmass_hardie(zenith)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | radians | angle from straight overhead, in radians (apparent angle) | From 0 to 85 degrees |

- **Result:** The airmass. It has no unit. It is about 1 straight overhead. The class is `double`, or `single` when the input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `zenith` is not finite or is outside its range. Fails with `ricemath:astroobs:no_value` when the result is not finite.
- **Example:**

```matlab
result = ricemath.astroobs.airmass_hardie(1.0);
fprintf('%.12g\n', result);
```

```text
1.84669103679
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_rozenberg`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

- **Call:** `ricemath.astroobs.airmass_rozenberg(zenith)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | radians | angle from straight overhead, in radians (apparent angle) | From 0 to 90 degrees |

- **Result:** The airmass. It has no unit. It is about 1 straight overhead. The class is `double`, or `single` when the input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `zenith` is not finite or is outside its range. Fails with `ricemath:astroobs:no_value` when the result is not finite.
- **Example:**

```matlab
result = ricemath.astroobs.airmass_rozenberg(1.0);
fprintf('%.12g\n', result);
```

```text
1.85059109157
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_kasten_young`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

- **Call:** `ricemath.astroobs.airmass_kasten_young(zenith)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | radians | angle from straight overhead, in radians (apparent angle) | From 0 to 90 degrees |

- **Result:** The airmass. It has no unit. It is about 1 straight overhead. The class is `double`, or `single` when the input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `zenith` is not finite or is outside its range. Fails with `ricemath:astroobs:no_value` when the result is not finite.
- **Example:**

```matlab
result = ricemath.astroobs.airmass_kasten_young(1.0);
fprintf('%.12g\n', result);
```

```text
1.84647119958
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_young`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

- **Call:** `ricemath.astroobs.airmass_young(zenith)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | radians | angle from straight overhead, in radians (true angle) | From 0 to 90 degrees |

- **Result:** The airmass. It has no unit. It is about 1 straight overhead. The class is `double`, or `single` when the input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `zenith` is not finite or is outside its range. Fails with `ricemath:astroobs:no_value` when the result is not finite.
- **Example:**

```matlab
result = ricemath.astroobs.airmass_young(1.0);
fprintf('%.12g\n', result);
```

```text
1.84454207362
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_pickering`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

- **Call:** `ricemath.astroobs.airmass_pickering(zenith)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | radians | angle from straight overhead, in radians (apparent angle) | From 0 to 90 degrees |

- **Result:** The airmass. It has no unit. It is about 1 straight overhead. The class is `double`, or `single` when the input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `zenith` is not finite or is outside its range. Fails with `ricemath:astroobs:no_value` when the result is not finite.
- **Example:**

```matlab
result = ricemath.astroobs.airmass_pickering(1.0);
fprintf('%.12g\n', result);
```

```text
1.84559556438
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `refraction_from_apparent`

- **In plain words:** Tells you how much the air lifts a star, when you know where you see it.

- **Call:** `ricemath.astroobs.refraction_from_apparent(apparent_zenith, index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `apparent_zenith` | `double` or `single` array | radians | seen zenith distance | in radians, from 0 to pi/2 |
| `index` | `double` or `single` array | none | refractive index of the air at the ground | At least 1 (air is about 1.0003) |

- **Result:** The size of the bend, in radians. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `apparent_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.refraction_from_apparent(1.0, 1.000277);
fprintf('%.12g\n', result);
```

```text
0.000431546973315
```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `refraction_from_true`

- **In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

- **Call:** `ricemath.astroobs.refraction_from_true(true_zenith, index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_zenith` | `double` or `single` array | radians | true zenith distance | in radians, from 0 to pi/2 |
| `index` | `double` or `single` array | none | refractive index of the air at the ground | At least 1 |

- **Result:** The size of the bend, in radians. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `true_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.refraction_from_true(1.0, 1.000277);
fprintf('%.12g\n', result);
```

```text
0.000431137742561
```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `differential_refraction`

- **In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

- **Call:** `ricemath.astroobs.differential_refraction(true_zenith, index_1, index_2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_zenith` | `double` or `single` array | radians | in radians | from 0 to pi/2 |
| `index_1` | `double` or `single` array | none | refractive index for the first colour | At least 1 |
| `index_2` | `double` or `single` array | none | refractive index for the second colour | At least 1 |

- **Result:** The difference between the two bends, in radians. It changes sign when you swap the colours. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `true_zenith` is outside its range, or an index is below 1 or not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.differential_refraction(0.8, 1.000277, 1.000283);
fprintf('%.12g\n', result);
```

```text
6.17254197094e-06
```

- **Method:** It subtracts the two refraction values.

### `refraction_tan_series`

- **In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

- **Call:** `ricemath.astroobs.refraction_tan_series(apparent_zenith, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `apparent_zenith` | `double` or `single` array | radians | in radians | at least 0 and less than pi/2 |
| `a` | `double` or `single` array | none | first coefficient, in radians | Finite |
| `b` | `double` or `single` array | none | second coefficient, in radians | Finite |

- **Result:** The size of the bend, in radians. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `apparent_zenith` is outside its range, or `a` or `b` is not finite. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.refraction_tan_series(1.0, 2.9e-4, -3.2e-7);
fprintf('%.12g\n', result);
```

```text
0.000450439433191
```

- **Method:** It returns a times the tangent of the zenith angle plus b times its cube.

### `zenith_distance`

- **In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

- **Call:** `ricemath.astroobs.zenith_distance(hour_angle, declination, latitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | `double` or `single` array | radians | how far the object is west of the north-south line in the sky, in radians | Finite. West is positive |
| `declination` | `double` or `single` array | radians | the angle of the object north of the sky equator, in radians | From minus pi/2 to pi/2 |
| `latitude` | `double` or `single` array | radians | the angle of the observer north of the Earth equator, in radians | From minus pi/2 to pi/2 |

- **Result:** The zenith distance, in radians, from 0 to pi. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside its range. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.zenith_distance(0.5, 0.2, 0.8);
fprintf('%.12g\n', result);
```

```text
0.735125383382
```

- **Method:** It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.

### `parallactic_angle`

- **In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

- **Call:** `ricemath.astroobs.parallactic_angle(hour_angle, declination, latitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | `double` or `single` array | radians | how far the object is west of the north-south line in the sky, in radians | Finite. West is positive |
| `declination` | `double` or `single` array | radians | the angle of the object north of the sky equator, in radians | From minus pi/2 to pi/2 |
| `latitude` | `double` or `single` array | radians | the angle of the observer north of the Earth equator, in radians | From minus pi/2 to pi/2 |

- **Result:** The parallactic angle, in radians, from minus pi to pi. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside its range. Fails with `ricemath:astroobs:no_value` when the object is at the zenith, where the angle has no value, or when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.parallactic_angle(0.5, 0.2, 0.8);
fprintf('%.12g\n', result);
```

```text
0.521325758986
```

- **Method:** It takes the arctangent of two parts of the direction of the zenith.

### `hour_angle_at_zenith_distance`

- **In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

- **Call:** `ricemath.astroobs.hour_angle_at_zenith_distance(zenith, declination, latitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `double` or `single` array | radians | wanted zenith distance, in radians | From 0 to pi |
| `declination` | `double` or `single` array | radians | the angle of the object north of the sky equator, in radians | From minus pi/2 to pi/2 |
| `latitude` | `double` or `single` array | radians | the angle of the observer north of the Earth equator, in radians | From minus pi/2 to pi/2 |

- **Result:** The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside its range. Fails with `ricemath:astroobs:no_value` when the object never reaches that zenith distance at this latitude. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.hour_angle_at_zenith_distance(1.0, 0.2, 0.8);
fprintf('%.12g\n', result);
```

```text
0.948916771256
```

- **Method:** It solves the spherical law of cosines for the hour angle.

### `observed_magnitude`

- **In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

- **Call:** `ricemath.astroobs.observed_magnitude(magnitude, coefficient, airmass)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `double` or `single` array | magnitudes | brightness above the air, in magnitudes | Any finite number |
| `coefficient` | `double` or `single` array | magnitudes for each airmass | extinction in magnitudes for each unit of airmass | Any finite number |
| `airmass` | `double` or `single` array | none | no unit | Finite and at least 0 |

- **Result:** The magnitude seen from the ground, in magnitudes. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite, or `airmass` is below 0. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.observed_magnitude(12, 0.2, 1.5);
fprintf('%.12g\n', result);
```

```text
12.3
```

- **Method:** It adds the coefficient times the airmass to the magnitude.

### `extra_atmospheric_magnitude`

- **In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

- **Call:** `ricemath.astroobs.extra_atmospheric_magnitude(magnitude, coefficient, airmass)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `double` or `single` array | magnitudes | measured brightness, in magnitudes | Any finite number |
| `coefficient` | `double` or `single` array | magnitudes for each airmass | extinction in magnitudes for each unit of airmass | Any finite number |
| `airmass` | `double` or `single` array | none | no unit | Finite and at least 0 |

- **Result:** The magnitude above the air, in magnitudes. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite, or `airmass` is below 0. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.extra_atmospheric_magnitude(12.5, 0.2, 1.5);
fprintf('%.12g\n', result);
```

```text
12.2
```

- **Method:** It subtracts the coefficient times the airmass from the magnitude.

### `transmission`

- **In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

- **Call:** `ricemath.astroobs.transmission(optical_depth, airmass)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `optical_depth` | `double` or `single` array | none | how opaque the air is | Finite and at least 0 |
| `airmass` | `double` or `single` array | none | no unit | Finite and at least 0 |

- **Result:** A number from 0 to 1. It has no unit. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `optical_depth` or `airmass` is not finite or is below 0. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.transmission(0.2, 1.5);
fprintf('%.12g\n', result);
```

```text
0.740818220682
```

- **Method:** It returns e raised to minus the optical depth times the airmass.

### `extinction_from_optical_depth`

- **In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

- **Call:** `ricemath.astroobs.extinction_from_optical_depth(optical_depth)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `optical_depth` | `double` or `single` array | none | how opaque the air is | Any finite number, also below 0 |

- **Result:** The extinction coefficient, in magnitudes for each unit of airmass. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `optical_depth` is not finite. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.extinction_from_optical_depth(0.2);
fprintf('%.12g\n', result);
```

```text
0.217147240952
```

- **Method:** It multiplies the optical depth by 2.5 times the base-10 logarithm of e.

### `optical_depth_from_extinction`

- **In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

- **Call:** `ricemath.astroobs.optical_depth_from_extinction(coefficient)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coefficient` | `double` or `single` array | magnitudes for each airmass | extinction in magnitudes for each unit of airmass | Any finite number |

- **Result:** The optical depth. It has no unit. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `coefficient` is not finite. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.optical_depth_from_extinction(0.2);
fprintf('%.12g\n', result);
```

```text
0.18420680744
```

- **Method:** It multiplies the coefficient by 0.4 times the natural logarithm of 10.

### `magnitude_from_flux_ratio`

- **In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

- **Call:** `ricemath.astroobs.magnitude_from_flux_ratio(ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | `double` or `single` array | none | flux of the first source divided by flux of the second | Finite and above 0 |

- **Result:** The magnitude of the first source minus the magnitude of the second, in magnitudes. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `ratio` is not finite or is 0 or below. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.magnitude_from_flux_ratio(100);
fprintf('%.12g\n', result);
```

```text
-5
```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the ratio.

### `flux_ratio_from_magnitude`

- **In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

- **Call:** `ricemath.astroobs.flux_ratio_from_magnitude(magnitude_difference)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude_difference` | `double` or `single` array | magnitudes | magnitude of the first source minus magnitude of the second, in magnitudes | Any finite number |

- **Result:** The flux of the first source divided by the flux of the second. No unit. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `magnitude_difference` is not finite. Fails with `ricemath:astroobs:no_value` when the result is too large or not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.flux_ratio_from_magnitude(5);
fprintf('%.12g\n', result);
```

```text
0.01
```

- **Method:** It raises 10 to the power of minus 0.4 times the difference.

### `magnitude_sum`

- **In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

- **Call:** `ricemath.astroobs.magnitude_sum(magnitude_1, magnitude_2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude_1` | `double` or `single` array | magnitudes | in magnitudes | Finite |
| `magnitude_2` | `double` or `single` array | magnitudes | in magnitudes, in the same system | Finite |

- **Result:** The magnitude of both sources together, in magnitudes. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.magnitude_sum(10, 10);
fprintf('%.12g\n', result);
```

```text
9.24742501084
```

- **Method:** It adds the two fluxes and changes the sum back into a magnitude.

### `distance_modulus`

- **In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

- **Call:** `ricemath.astroobs.distance_modulus(distance_pc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance_pc` | `double` or `single` array | parsecs | distance in parsec (1 parsec is about 3.26 light years) | Finite and above 0 |

- **Result:** The distance modulus, in magnitudes. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `distance_pc` is not finite or is 0 or below. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.distance_modulus(100);
fprintf('%.12g\n', result);
```

```text
5
```

- **Method:** It returns 5 times the base-10 logarithm of the distance, minus 5.

### `distance_from_modulus`

- **In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

- **Call:** `ricemath.astroobs.distance_from_modulus(modulus)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `modulus` | `double` or `single` array | magnitudes | apparent magnitude minus absolute magnitude, in magnitudes | Finite |

- **Result:** The distance, in parsec. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `modulus` is not finite. Fails with `ricemath:astroobs:no_value` when the result is too large or not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.distance_from_modulus(5);
fprintf('%.12g\n', result);
```

```text
100
```

- **Method:** It returns 10 raised to the power of (modulus plus 5) divided by 5.

### `absolute_magnitude`

- **In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

- **Call:** `ricemath.astroobs.absolute_magnitude(magnitude, distance_pc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `double` or `single` array | magnitudes | apparent magnitude, in magnitudes | Finite |
| `distance_pc` | `double` or `single` array | parsecs | distance in parsec | Finite and above 0 |

- **Result:** The absolute magnitude, in magnitudes. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.absolute_magnitude(12, 100);
fprintf('%.12g\n', result);
```

```text
7
```

- **Method:** It subtracts the distance modulus from the apparent magnitude.

### `magnitude_per_pixel`

- **In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

- **Call:** `ricemath.astroobs.magnitude_per_pixel(surface_brightness, pixel_area)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_brightness` | `double` or `single` array | magnitudes for each square arcsecond | magnitudes for each square arcsecond | Finite |
| `pixel_area` | `double` or `single` array | square arcseconds | area of one pixel, in square arcseconds | Finite and above 0 |

- **Result:** The magnitude of one pixel, in magnitudes. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.magnitude_per_pixel(21.5, 0.25);
fprintf('%.12g\n', result);
```

```text
23.0051499783
```

- **Method:** It adds 2.5 times the base-10 logarithm of the pixel area.

### `count_rate`

- **In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

- **Call:** `ricemath.astroobs.count_rate(magnitude, zero_point)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `double` or `single` array | magnitudes | of the source, in magnitudes | Finite |
| `zero_point` | `double` or `single` array | magnitudes | the magnitude that gives 1 count in one time unit | Finite |

- **Result:** The count rate, in counts for each time unit of the zero point. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite. Fails with `ricemath:astroobs:no_value` when the result is too large or not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.count_rate(15, 25);
fprintf('%.12g\n', result);
```

```text
10000
```

- **Method:** It raises 10 to the power of 0.4 times (zero point minus magnitude).

### `ab_magnitude`

- **In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

- **Call:** `ricemath.astroobs.ab_magnitude(flux_density)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flux_density` | `double` or `single` array | janskys (Jy) | flux density per unit of frequency, in jansky | Finite and above 0 |

- **Result:** The AB magnitude, in magnitudes. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `flux_density` is not finite or is 0 or below. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.ab_magnitude(3631);
fprintf('%.12g\n', result);
```

```text
-6.56222822304e-05
```

- **Method:** It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.

### `flux_density_from_ab`

- **In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

- **Call:** `ricemath.astroobs.flux_density_from_ab(magnitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `double` or `single` array | magnitudes | AB magnitude | Any finite number |

- **Result:** The flux density per unit of frequency, in jansky. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `magnitude` is not finite. Fails with `ricemath:astroobs:no_value` when the result is too large or not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.flux_density_from_ab(20);
fprintf('%.12g\n', result);
```

```text
3.6307805477e-05
```

- **Method:** It raises 10 to the power of 0.4 times (8.90 minus the magnitude).

### `st_magnitude`

- **In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

- **Call:** `ricemath.astroobs.st_magnitude(flux_density)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flux_density` | `double` or `single` array | erg s^-1 cm^-2 A^-1 | flux density per unit of wavelength, in erg per second per square centimetre per angstrom | Finite and above 0 |

- **Result:** The ST magnitude, in magnitudes. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `flux_density` is not finite or is 0 or below. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.st_magnitude(3.6e-9);
fprintf('%.12g\n', result);
```

```text
0.00924374808178
```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.

### `flux_density_from_st`

- **In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

- **Call:** `ricemath.astroobs.flux_density_from_st(magnitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `double` or `single` array | magnitudes | ST magnitude | Any finite number |

- **Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `magnitude` is not finite. Fails with `ricemath:astroobs:no_value` when the result is too large or not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.flux_density_from_st(20);
fprintf('%.12g\n', result);
```

```text
3.6307805477e-17
```

- **Method:** It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).

### `flux_nu_from_lambda`

- **In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

- **Call:** `ricemath.astroobs.flux_nu_from_lambda(flux_density, wavelength)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flux_density` | `double` or `single` array | erg s^-1 cm^-2 A^-1 | per unit of wavelength, in erg per second per square centimetre per angstrom | Any finite number, also below 0 |
| `wavelength` | `double` or `single` array | angstroms | in angstrom | Finite and above 0 |

- **Result:** The flux density per unit of frequency, in jansky. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.flux_nu_from_lambda(3.6e-9, 5500);
fprintf('%.12g\n', result);
```

```text
3632.51299671
```

- **Method:** It multiplies by the wavelength squared and a fixed unit factor.

### `flux_lambda_from_nu`

- **In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

- **Call:** `ricemath.astroobs.flux_lambda_from_nu(flux_density, wavelength)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flux_density` | `double` or `single` array | janskys (Jy) | per unit of frequency, in jansky | Any finite number, also below 0 |
| `wavelength` | `double` or `single` array | angstroms | in angstrom | Finite and above 0 |

- **Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.flux_lambda_from_nu(3631, 5500);
fprintf('%.12g\n', result);
```

```text
3.59850054545e-09
```

- **Method:** It divides by the wavelength squared and a fixed unit factor.

### `plate_scale`

- **In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

- **Call:** `ricemath.astroobs.plate_scale(focal_length)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `double` or `single` array | one length unit for all | length of the telescope focus | Finite and above 0. The result uses the same unit |

- **Result:** Radians for each unit of length. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `focal_length` is not finite or is 0 or below. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.plate_scale(1000);
fprintf('%.12g\n', result);
```

```text
0.001
```

- **Method:** It returns 1 divided by the focal length.

### `angular_size`

- **In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

- **Call:** `ricemath.astroobs.angular_size(size, focal_length)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `size` | `double` or `single` array | one length unit for all | length of the pixel or sensor, centred on the axis | Finite and at least 0 |
| `focal_length` | `double` or `single` array | one length unit for all | in the same unit as `size` | Finite and above 0 |

- **Result:** The angle, in radians. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.angular_size(0.01, 1000);
fprintf('%.12g\n', result);
```

```text
9.99999999992e-06
```

- **Method:** It returns 2 times the arctangent of the size divided by twice the focal length.

### `size_from_angle`

- **In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

- **Call:** `ricemath.astroobs.size_from_angle(angle, focal_length)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `double` or `single` array | radians | in radians | at least 0 and less than pi |
| `focal_length` | `double` or `single` array | one length unit for all | above 0 | The result uses its unit |

- **Result:** The length on the sensor, in the unit of `focal_length`. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.size_from_angle(1e-5, 1000);
fprintf('%.12g\n', result);
```

```text
0.0100000000001
```

- **Method:** It returns 2 times the focal length times the tangent of half the angle.

### `focal_plane_angle`

- **In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

- **Call:** `ricemath.astroobs.focal_plane_angle(offset, focal_length)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `offset` | `double` or `single` array | one length unit for all | signed distance from the centre of the sensor | Any finite number |
| `focal_length` | `double` or `single` array | one length unit for all | in the same unit | Finite and above 0 |

- **Result:** The angle from the axis, in radians. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `offset` is not finite, or `focal_length` is not finite or is 0 or below. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.focal_plane_angle(10, 1000);
fprintf('%.12g\n', result);
```

```text
0.00999966668667
```

- **Method:** It returns the arctangent of the offset divided by the focal length.

### `focal_plane_offset`

- **In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

- **Call:** `ricemath.astroobs.focal_plane_offset(angle, focal_length)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `double` or `single` array | radians | in radians | between minus pi/2 and pi/2, not including the ends |
| `focal_length` | `double` or `single` array | one length unit for all | above 0 | The result uses its unit |

- **Result:** The signed distance from the centre, in the unit of `focal_length`. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.focal_plane_offset(0.01, 1000);
fprintf('%.12g\n', result);
```

```text
10.0003333467
```

- **Method:** It returns the focal length times the tangent of the angle.

### `diffraction_limit`

- **In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

- **Call:** `ricemath.astroobs.diffraction_limit(wavelength, aperture)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `wavelength` | `double` or `single` array | any length unit | of the light | Finite and above 0 |
| `aperture` | `double` or `single` array | one length unit for all | diameter of the telescope opening, in the same unit as the wavelength | Finite and above 0 |

- **Result:** The radius of the first dark ring of the blur of a point, in radians. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `wavelength` or `aperture` is not finite or is 0 or below. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.diffraction_limit(5.5e-7, 0.2);
fprintf('%.12g\n', result);
```

```text
3.35409220099e-06
```

- **Method:** It returns 1.22 times the wavelength divided by the aperture.

### `signal_to_noise`

- **In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

- **Call:** `ricemath.astroobs.signal_to_noise(source_rate, sky_rate, dark_rate, read_noise, pixels, exposure)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `source_rate` | `double` or `single` array | electrons for each time unit | electrons for each time unit from the whole source | Finite and at least 0 |
| `sky_rate` | `double` or `single` array | electrons for each pixel for each time unit | electrons for each pixel for each time unit from the sky | Finite and at least 0 |
| `dark_rate` | `double` or `single` array | electrons for each pixel for each time unit | electrons for each pixel for each time unit from the camera heat | Finite and at least 0 |
| `read_noise` | `double` or `single` array | electrons (rms) for each pixel | electrons (rms) for each pixel from the camera read-out | Finite and at least 0 |
| `pixels` | `double` or `single` array | pixels | number of pixels in the aperture | A part of a pixel is allowed. Finite and above 0 |
| `exposure` | `double` or `single` array | time unit of the rates | time, in the time unit of the rates | Finite and above 0 |

- **Result:** The signal-to-noise ratio. It has no unit. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside its range. Fails with `ricemath:astroobs:no_value` when all noise and the source are 0, or the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.signal_to_noise(100, 5, 0.1, 3, 9, 60);
fprintf('%.12g\n', result);
```

```text
63.8333994571
```

- **Method:** It divides the source count by the square root of the total variance of the counts.

### `exposure_time`

- **In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

- **Call:** `ricemath.astroobs.exposure_time(snr, source_rate, sky_rate, dark_rate, read_noise, pixels)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `double` or `single` array | none | wanted ratio | Finite and above 0 |
| `source_rate` | `double` or `single` array | electrons for each time unit | electrons for each time unit | Finite and above 0 |
| `sky_rate` | `double` or `single` array | electrons for each pixel for each time unit | electrons for each pixel for each time unit from the sky | Finite and at least 0 |
| `dark_rate` | `double` or `single` array | electrons for each pixel for each time unit | electrons for each pixel for each time unit from the camera heat | Finite and at least 0 |
| `read_noise` | `double` or `single` array | electrons (rms) for each pixel | electrons (rms) for each pixel from the camera read-out | Finite and at least 0 |
| `pixels` | `double` or `single` array | pixels | number of pixels in the aperture | A part of a pixel is allowed. Finite and above 0 |

- **Result:** The exposure time, in the time unit of the rates. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside its range. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.exposure_time(20, 100, 5, 0.1, 3, 9);
fprintf('%.12g\n', result);
```

```text
6.34651629718
```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the time.

### `limiting_source_rate`

- **In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

- **Call:** `ricemath.astroobs.limiting_source_rate(snr, exposure, sky_rate, dark_rate, read_noise, pixels)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `double` or `single` array | none | wanted ratio | Finite and above 0 |
| `exposure` | `double` or `single` array | time unit of the rates | time, in the time unit of the rates | Finite and above 0 |
| `sky_rate` | `double` or `single` array | electrons for each pixel for each time unit | electrons for each pixel for each time unit from the sky | Finite and at least 0 |
| `dark_rate` | `double` or `single` array | electrons for each pixel for each time unit | electrons for each pixel for each time unit from the camera heat | Finite and at least 0 |
| `read_noise` | `double` or `single` array | electrons (rms) for each pixel | electrons (rms) for each pixel from the camera read-out | Finite and at least 0 |
| `pixels` | `double` or `single` array | pixels | number of pixels in the aperture | A part of a pixel is allowed. Finite and above 0 |

- **Result:** The source rate, in electrons for each time unit from the whole source. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside its range. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.limiting_source_rate(10, 300, 5, 0.1, 3, 9);
fprintf('%.12g\n', result);
```

```text
4.09321448603
```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the source rate.

### `langley_fit`

- **In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

- **Call:** `ricemath.astroobs.langley_fit(airmass, magnitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `airmass` | `double` or `single` vector | none | a list of airmass values | Finite. At least 2 values. They must not all be equal |
| `magnitude` | `double` or `single` vector | magnitudes | a list of measured magnitudes, one for each airmass value | Finite. It must have the same length as `airmass` |

- **Result:** A scalar struct with two fields. `slope` is the extinction, in magnitudes for each unit of airmass. `intercept` is the magnitude above the air, in magnitudes. Both fields have the class of the inputs. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. Fails with `ricemath:astroobs:no_value` when all airmass values are equal or the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
fit = ricemath.astroobs.langley_fit([1, 2, 3], [10.15, 10.3, 10.45]);
fprintf('slope %.12g intercept %.12g\n', fit.slope, fit.intercept);
```

```text
slope 0.15 intercept 10
```

- **Method:** It fits a straight line to the points with least squares.

### `optical_depth_power_law`

- **In plain words:** Tells you the optical depth of the air at one wavelength, from the optical depth at a reference wavelength, with a power law.

- **Call:** `ricemath.astroobs.optical_depth_power_law(tau_ref, wavelength, wavelength_ref, exponent)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau_ref` | `double` or `single` array | none | optical depth at the reference wavelength | finite, at least 0 |
| `wavelength` | `double` or `single` array | same as the reference | wavelength to find | finite, above 0 |
| `wavelength_ref` | `double` or `single` array | same as the wavelength | reference wavelength | finite, above 0 |
| `exponent` | `double` or `single` array | none | Angstrom exponent | finite |

- **Result:** The optical depth at `wavelength`. It has no unit. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside the limits above. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.optical_depth_power_law(0.2, 400, 550, 1.3);
fprintf('%.12g\n', result);
```

```text
0.30256835443
```

- **Method:** It scales the reference optical depth by the ratio of the wavelengths, raised to minus the exponent.

### `angstrom_exponent`

- **In plain words:** Tells you the Angstrom exponent, which says how fast the optical depth of the air changes with wavelength. You give two measurements.

- **Call:** `ricemath.astroobs.angstrom_exponent(tau_1, wavelength_1, tau_2, wavelength_2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau_1` | `double` or `single` array | none | optical depth at the first wavelength | finite, above 0 |
| `wavelength_1` | `double` or `single` array | any length unit | first wavelength | finite, above 0 |
| `tau_2` | `double` or `single` array | none | optical depth at the second wavelength | finite, above 0 |
| `wavelength_2` | `double` or `single` array | same as the first | second wavelength | finite, above 0 |

- **Result:** The Angstrom exponent. It has no unit. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside the limits above. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.angstrom_exponent(0.2, 400, 0.1, 800);
fprintf('%.12g\n', result);
```

```text
1
```

- **Method:** It divides the logarithm of the ratio of the optical depths by minus the logarithm of the ratio of the wavelengths.

### `rayleigh_optical_depth`

- **In plain words:** Tells you the optical depth that the gas of the air causes (Rayleigh scattering) at one wavelength and one air pressure.

- **Call:** `ricemath.astroobs.rayleigh_optical_depth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau_ref` | `double` or `single` array | none | optical depth at the reference wavelength and pressure | finite, at least 0 |
| `wavelength` | `double` or `single` array | any length unit | wavelength to find | finite, above 0 |
| `wavelength_ref` | `double` or `single` array | same as the wavelength | reference wavelength | finite, above 0 |
| `pressure` | `double` or `single` array | any pressure unit | air pressure of the site | finite, at least 0 |
| `pressure_ref` | `double` or `single` array | same as the pressure | reference air pressure | finite, above 0 |

- **Result:** The optical depth. It has no unit. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside the limits above. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.rayleigh_optical_depth(0.1, 400, 550, 900, 1013.25);
fprintf('%.12g\n', result);
```

```text
0.317494853349
```

- **Method:** It scales the reference optical depth by the pressure ratio and by the wavelength ratio to the power minus 4.

### `zenith_distance_rate`

- **In plain words:** Tells you how fast the zenith distance of an object changes as the hour angle grows.

- **Call:** `ricemath.astroobs.zenith_distance_rate(hour_angle, declination, latitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | `double` or `single` array | radians | hour angle of the object | finite, from -pi to pi |
| `declination` | `double` or `single` array | radians | declination of the object | from -pi/2 to pi/2 |
| `latitude` | `double` or `single` array | radians | latitude of the observer | from -pi/2 to pi/2 |

- **Result:** The rate, in radians of zenith distance for each radian of hour angle. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside the limits above. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.zenith_distance_rate(0.5, 0.2, 0.8);
fprintf('%.12g\n', result);
```

```text
0.488102773294
```

- **Method:** It differentiates the spherical-triangle formula of the zenith distance with respect to the hour angle.

### `parallactic_angle_rate`

- **In plain words:** Tells you how fast the parallactic angle of an object changes as the hour angle grows.

- **Call:** `ricemath.astroobs.parallactic_angle_rate(hour_angle, declination, latitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | `double` or `single` array | radians | hour angle of the object | finite, from -pi to pi |
| `declination` | `double` or `single` array | radians | declination of the object | from -pi/2 to pi/2 |
| `latitude` | `double` or `single` array | radians | latitude of the observer | from -pi/2 to pi/2 |

- **Result:** The rate, in radians of parallactic angle for each radian of hour angle. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside the limits above. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.parallactic_angle_rate(0.5, 0.2, 0.8);
fprintf('%.12g\n', result);
```

```text
0.741259117834
```

- **Method:** It differentiates the parallactic angle formula with respect to the hour angle.

### `surface_brightness`

- **In plain words:** Tells you the surface brightness in magnitudes for each unit of area, from the magnitude of one pixel and the area of the pixel.

- **Call:** `ricemath.astroobs.surface_brightness(magnitude, pixel_area)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `double` or `single` array | magnitudes | magnitude of one pixel | finite |
| `pixel_area` | `double` or `single` array | any area unit | area of one pixel | finite, above 0 |

- **Result:** The surface brightness, in magnitudes for each unit of the area. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside the limits above. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.surface_brightness(15, 0.25);
fprintf('%.12g\n', result);
```

```text
13.4948500217
```

- **Method:** It adds 2.5 times the base-10 logarithm of the pixel area to the magnitude.

### `apparent_magnitude`

- **In plain words:** Tells you how bright an object looks from its distance, when you know its absolute magnitude.

- **Call:** `ricemath.astroobs.apparent_magnitude(absolute, distance_pc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `absolute` | `double` or `single` array | magnitudes | absolute magnitude | finite |
| `distance_pc` | `double` or `single` array | parsecs | distance | finite, above 0 |

- **Result:** The apparent magnitude, in magnitudes. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside the limits above. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.apparent_magnitude(4.8, 10);
fprintf('%.12g\n', result);
```

```text
4.8
```

- **Method:** It adds the distance modulus to the absolute magnitude.

### `magnitude_error_from_snr`

- **In plain words:** Tells you the error of a magnitude when you know the signal-to-noise ratio of the measurement.

- **Call:** `ricemath.astroobs.magnitude_error_from_snr(snr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `double` or `single` array | none | signal-to-noise ratio | finite, above 0 |

- **Result:** The magnitude error, in magnitudes. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when `snr` is not finite or is 0 or below. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.magnitude_error_from_snr(20);
fprintf('%.12g\n', result);
```

```text
0.0542868102379
```

- **Method:** It uses the first-order formula 2.5 log10(e) divided by the ratio. It is good for a high ratio.

### `refraction_shell_from_apparent`

- **In plain words:** Tells you how much the air bends the light of a star, from the apparent zenith distance, when you treat the air as a round shell.

- **Call:** `ricemath.astroobs.refraction_shell_from_apparent(apparent_zenith, index, radius_ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `apparent_zenith` | `double` or `single` array | radians | angle from straight overhead, as you see the star | from 0 to pi/2 |
| `index` | `double` or `single` array | none | refractive index of the air at the ground | finite, at least 1 |
| `radius_ratio` | `double` or `single` array | none | planet radius divided by the height of the air shell (one length unit for both) | finite, above 0 |

- **Result:** The refraction, in radians. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside the limits above. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.refraction_shell_from_apparent(1.0, 1.000277, 6371 / 8.4);
fprintf('%.12g\n', result);
```

```text
0.000429608453036
```

- **Method:** It traces a ray through a spherical shell of air with Snell's law.

### `refraction_shell_from_true`

- **In plain words:** Tells you how much the air bends the light of a star, from the true zenith distance, when you treat the air as a round shell.

- **Call:** `ricemath.astroobs.refraction_shell_from_true(true_zenith, index, radius_ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_zenith` | `double` or `single` array | radians | angle from straight overhead, without the bend | from 0 to pi/2 |
| `index` | `double` or `single` array | none | refractive index of the air at the ground | finite, at least 1 |
| `radius_ratio` | `double` or `single` array | none | planet radius divided by the height of the air shell (one length unit for both) | finite, above 0 |

- **Result:** The refraction, in radians. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside the limits above. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.refraction_shell_from_true(1.0, 1.000277, 6371 / 8.4);
fprintf('%.12g\n', result);
```

```text
0.000429205456464
```

- **Method:** It traces a ray through a spherical shell of air with Snell's law.

### `signal_to_noise_ccd`

- **In plain words:** Tells you the signal-to-noise ratio of a CCD measurement. It counts the noise of the sky estimate and of the digitization.

- **Call:** `ricemath.astroobs.signal_to_noise_ccd(source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `source_rate` | `double` or `single` array | electrons for each time unit | rate of the source | finite, above 0 |
| `sky_rate` | `double` or `single` array | electrons for each pixel for each time unit | rate of the sky | finite, at least 0 |
| `dark_rate` | `double` or `single` array | electrons for each pixel for each time unit | dark rate of the camera | finite, at least 0 |
| `read_noise` | `double` or `single` array | electrons (rms) for each pixel | read-out noise of the camera | finite, at least 0 |
| `digitization_noise` | `double` or `single` array | electrons (rms) for each pixel | noise from the conversion to a number | finite, at least 0 |
| `pixels` | `double` or `single` array | pixels | number of pixels in the aperture | finite, above 0 |
| `sky_pixels` | `double` or `single` array | pixels | number of pixels used to measure the sky | finite, above 0 |
| `exposure` | `double` or `single` array | time unit of the rates | exposure time | finite, above 0 |

- **Result:** The signal-to-noise ratio. It has no unit. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside the limits above. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.signal_to_noise_ccd(100, 5, 0.1, 3, 0.5, 9, 100, 60);
fprintf('%.12g\n', result);
```

```text
62.9226707029
```

- **Method:** It divides the signal by the root of the sum of all noise variances of the CCD equation.

### `exposure_time_ccd`

- **In plain words:** Tells you how long to expose a CCD to reach the signal-to-noise ratio that you want. It counts the noise of the sky estimate and of the digitization.

- **Call:** `ricemath.astroobs.exposure_time_ccd(snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `double` or `single` array | none | wanted ratio | finite, above 0 |
| `source_rate` | `double` or `single` array | electrons for each time unit | rate of the source | finite, above 0 |
| `sky_rate` | `double` or `single` array | electrons for each pixel for each time unit | rate of the sky | finite, at least 0 |
| `dark_rate` | `double` or `single` array | electrons for each pixel for each time unit | dark rate of the camera | finite, at least 0 |
| `read_noise` | `double` or `single` array | electrons (rms) for each pixel | read-out noise of the camera | finite, at least 0 |
| `digitization_noise` | `double` or `single` array | electrons (rms) for each pixel | noise from the conversion to a number | finite, at least 0 |
| `pixels` | `double` or `single` array | pixels | number of pixels in the aperture | finite, above 0 |
| `sky_pixels` | `double` or `single` array | pixels | number of pixels used to measure the sky | finite, above 0 |

- **Result:** The exposure time, in the time unit of the rates. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside the limits above. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.exposure_time_ccd(20, 100, 5, 0.1, 3, 0.5, 9, 100);
fprintf('%.12g\n', result);
```

```text
6.55497231574
```

- **Method:** It solves the CCD signal-to-noise equation, which is a quadratic, for the time.

### `limiting_source_rate_ccd`

- **In plain words:** Tells you the faintest source that a CCD can measure at the wanted ratio in a fixed exposure time. It counts the noise of the sky estimate and of the digitization.

- **Call:** `ricemath.astroobs.limiting_source_rate_ccd(snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `double` or `single` array | none | wanted ratio | finite, above 0 |
| `exposure` | `double` or `single` array | time unit of the rates | exposure time | finite, above 0 |
| `sky_rate` | `double` or `single` array | electrons for each pixel for each time unit | rate of the sky | finite, at least 0 |
| `dark_rate` | `double` or `single` array | electrons for each pixel for each time unit | dark rate of the camera | finite, at least 0 |
| `read_noise` | `double` or `single` array | electrons (rms) for each pixel | read-out noise of the camera | finite, at least 0 |
| `digitization_noise` | `double` or `single` array | electrons (rms) for each pixel | noise from the conversion to a number | finite, at least 0 |
| `pixels` | `double` or `single` array | pixels | number of pixels in the aperture | finite, above 0 |
| `sky_pixels` | `double` or `single` array | pixels | number of pixels used to measure the sky | finite, above 0 |

- **Result:** The source rate, in electrons for each time unit. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when an input is not finite or is outside the limits above. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.limiting_source_rate_ccd(10, 300, 5, 0.1, 3, 0.5, 9, 100);
fprintf('%.12g\n', result);
```

```text
4.26613038498
```

- **Method:** It solves the CCD signal-to-noise equation, which is a quadratic, for the source rate.

### `magnitude_total`

- **In plain words:** Tells you the magnitude of many sources of light that you see as one.

- **Call:** `ricemath.astroobs.magnitude_total(magnitudes)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitudes` | `double` or `single` vector | magnitudes | a row or column vector of magnitudes | finite values, at least 1 value; no broadcasting |

- **Result:** The combined magnitude, as a scalar, in magnitudes. The class is `double`, or `single` when any input is `single`.
- **Errors:** Fails with `ricemath:astroobs:invalid_input` when the vector is empty or holds a value that is not finite. Fails with `ricemath:astroobs:no_value` when the result is not finite. A call with one output throws these identifiers. A call with two outputs returns them in the error struct. Correct the input that `field` names.
- **Example:**

```matlab
result = ricemath.astroobs.magnitude_total([10, 11, 12]);
fprintf('%.12g\n', result);
```

```text
9.5195598831
```

- **Method:** It adds the fluxes of all sources and converts the sum back to a magnitude.

### `dawes_limit`

- **In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

- **Call:** `ricemath.astroobs.dawes_limit(aperture)`
- **Inputs:** `aperture` is the diameter in millimetres, finite and greater than 0. `double` or `single`; a scalar or an array of the same size.
- **Output:** the limit in radians, `116 / D` arcseconds converted to radians.

### `seeing_fwhm_fried`

- **In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

- **Call:** `ricemath.astroobs.seeing_fwhm_fried(wavelength, r0)`
- **Inputs:** `wavelength` and `r0` in one length unit, finite and greater than 0. `double` or `single`; a scalar broadcasts against an array of the same size.
- **Output:** the FWHM in radians, `0.98 * wavelength / r0`.

### `seeing_fwhm_power`

- **In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

- **Call:** `ricemath.astroobs.seeing_fwhm_power(fwhm_ref, wavelength, reference_wavelength)`
- **Inputs:** `fwhm_ref` in radians; the two wavelengths in one unit; all finite and greater than 0. `double` or `single`; a scalar broadcasts against an array of the same size.
- **Output:** the FWHM in radians, `fwhm_ref * (wavelength / reference_wavelength)^(-1/5)`.

### `version`

- **In plain words:** Tells you the version of the library.

- **Call:** `ricemath.astroobs.version()`
- **Inputs:**

This function takes no input.

- **Result:** A character vector, for example `0.1.2`.
- **Errors:** This function gives no error.
- **Example:**

```matlab
fprintf('%s\n', ricemath.astroobs.version());
```

```text
0.1.2
```

- **Method:** It returns the version text of the C library.

### `dust_extinction_ratio`

- **In plain words:** Gives the ratio A(lambda)/A(V) of a dust curve at one wavelength.
- **Call:** `ricemath.astroobs.dust_extinction_ratio(curve, wavelength_um, r_v)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `curve`: 0 CCM 1989, 1 CCM with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar of Gordon 2003 (none). `wavelength_um`: wavelength (micrometre). `r_v`: total to selective extinction (none). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The ratio of the extinction at the wavelength to the extinction in V.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.dust_extinction_ratio(0, 1/1.82, 3.1));
```
```text
1
```

### `dust_extinction_coefficient`

- **In plain words:** Gives A(lambda)/E(B-V) of a dust curve at one wavelength.
- **Call:** `ricemath.astroobs.dust_extinction_coefficient(curve, wavelength_um, r_v)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `curve`: curve number, as for dust_extinction_ratio (none). `wavelength_um`: wavelength (micrometre). `r_v`: total to selective extinction (none). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** Magnitudes of extinction for each magnitude of E(B-V).
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.dust_extinction_coefficient(0, 0.55, 3.1));
```
```text
3.096435
```

### `dust_extinction_magnitude`

- **In plain words:** Gives the extinction in magnitudes at one wavelength for a colour excess.
- **Call:** `ricemath.astroobs.dust_extinction_magnitude(curve, wavelength_um, r_v, colour_excess)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `curve`: curve number, as for dust_extinction_ratio (none). `wavelength_um`: wavelength (micrometre). `r_v`: total to selective extinction (none). `colour_excess`: E(B-V) (magnitude). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The extinction in magnitudes.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.dust_extinction_magnitude(0, 0.55, 3.1, 0.3));
```
```text
0.9289305
```

### `flux_corrected_for_extinction`

- **In plain words:** Gives the flux that a source would have without dust extinction.
- **Call:** `ricemath.astroobs.flux_corrected_for_extinction(flux, extinction_magnitude)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `flux`: observed flux (any flux unit). `extinction_magnitude`: extinction (magnitude). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The corrected flux in the unit of the input.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.flux_corrected_for_extinction(10, 0.5));
```
```text
15.848932
```

### `colour_excess_from_line_ratio`

- **In plain words:** Gives E(B-V) from an observed line ratio, for example the Balmer decrement.
- **Call:** `ricemath.astroobs.colour_excess_from_line_ratio(observed_ratio, intrinsic_ratio, k_numerator, k_denominator)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `observed_ratio`: observed line ratio (none). `intrinsic_ratio`: intrinsic line ratio (none). `k_numerator`: curve value at the first line (none). `k_denominator`: curve value at the second line (none). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The colour excess E(B-V) in magnitudes.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.colour_excess_from_line_ratio(3.5, 2.86, 3.33, 2.53));
```
```text
-0.27406879
```

### `stellar_colour_excess`

- **In plain words:** Gives the stellar colour excess from the nebular one.
- **Call:** `ricemath.astroobs.stellar_colour_excess(nebular_colour_excess, stellar_to_nebular)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `nebular_colour_excess`: nebular E(B-V) (magnitude). `stellar_to_nebular`: ratio of stellar to nebular excess (none). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The stellar E(B-V) in magnitudes.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.stellar_colour_excess(0.4, 0.44));
```
```text
0.176
```

### `air_refractivity`

- **In plain words:** Gives n - 1 of air for a vacuum wavelength.
- **Call:** `ricemath.astroobs.air_refractivity(air_set, vacuum_wavelength)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `air_set`: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999 (none). `vacuum_wavelength`: vacuum wavelength (angstrom). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The value n - 1, without unit.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.air_refractivity(0, 5500));
```
```text
0.00027783764
```

### `air_wavelength_from_vacuum`

- **In plain words:** Changes a vacuum wavelength into the wavelength in air.
- **Call:** `ricemath.astroobs.air_wavelength_from_vacuum(air_set, vacuum_wavelength)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `air_set`: air set, as for air_refractivity (none). `vacuum_wavelength`: vacuum wavelength (angstrom). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The wavelength in air, in angstrom.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.air_wavelength_from_vacuum(0, 5500));
```
```text
5498.4723
```

### `vacuum_wavelength_from_air`

- **In plain words:** Changes a wavelength in air into the vacuum wavelength.
- **Call:** `ricemath.astroobs.vacuum_wavelength_from_air(air_set, air_wavelength)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `air_set`: air set, as for air_refractivity (none). `air_wavelength`: wavelength in air (angstrom). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The vacuum wavelength in angstrom.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.vacuum_wavelength_from_air(0, 5500));
```
```text
5501.5281
```

### `velocity_from_redshift`

- **In plain words:** Gives a velocity from a redshift in one of three conventions.
- **Call:** `ricemath.astroobs.velocity_from_redshift(convention, redshift)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `convention`: 0 radio, 1 optical, 2 relativistic (none). `redshift`: redshift (none). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The velocity in km/s.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.velocity_from_redshift(2, 0.1));
```
```text
28487.066
```

### `redshift_from_velocity`

- **In plain words:** Gives a redshift from a velocity in one of three conventions.
- **Call:** `ricemath.astroobs.redshift_from_velocity(convention, velocity_km_s)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `convention`: 0 radio, 1 optical, 2 relativistic (none). `velocity_km_s`: velocity (km/s). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The redshift, without unit.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.redshift_from_velocity(2, 1000));
```
```text
0.0033412228
```

### `velocity_from_wavelength`

- **In plain words:** Gives a velocity from an observed and a rest wavelength.
- **Call:** `ricemath.astroobs.velocity_from_wavelength(convention, wavelength, rest_wavelength)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `convention`: 0 radio, 1 optical, 2 relativistic (none). `wavelength`: observed wavelength (angstrom). `rest_wavelength`: rest wavelength (angstrom). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The velocity in km/s.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.velocity_from_wavelength(1, 6570, 6562.8));
```
```text
328.90012
```

### `line_width_km_s`

- **In plain words:** Changes a line width into km/s.
- **Call:** `ricemath.astroobs.line_width_km_s(width, wavelength)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `width`: line width (any length unit). `wavelength`: line centre (same unit as width). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The width in km/s.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.line_width_km_s(2, 6562.8));
```
```text
91.361144
```

### `line_width_intrinsic`

- **In plain words:** Removes the width of the instrument from an observed line width.
- **Call:** `ricemath.astroobs.line_width_intrinsic(observed_width, instrumental_width)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `observed_width`: observed width (any unit). `instrumental_width`: instrument width (same unit). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The intrinsic width in the unit of the inputs.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.line_width_intrinsic(5, 3));
```
```text
4
```

### `k_correction_power_law`

- **In plain words:** Gives the K-correction of a power-law spectrum.
- **Call:** `ricemath.astroobs.k_correction_power_law(redshift, spectral_index)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `redshift`: redshift (none). `spectral_index`: spectral index (none). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The K-correction in magnitudes.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.k_correction_power_law(0.5, -0.7));
```
```text
-0.13206844
```

### `log10_nu_l_nu`

- **In plain words:** Gives log10 of nu L_nu in erg/s from a flux density.
- **Call:** `ricemath.astroobs.log10_nu_l_nu(flux_density_jy, wavelength, luminosity_distance_pc)`. This function has no single-precision form of its own: a single input gives a single result that is rounded from the double result.
- **Inputs:** `flux_density_jy`: flux density (Jy). `wavelength`: wavelength (angstrom). `luminosity_distance_pc`: luminosity distance (parsec). A name that is a curve, air set or convention is a whole number (see `docs/c-api.md`).
- **Result:** The log10 of nu L_nu in erg/s.
- **Errors:** Invalid inputs, or an unknown whole number, return `invalid_input`; a result that is not finite returns `no_value`.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.log10_nu_l_nu(1e-3, 5500, 1e8));
```
```text
42.814369
```

### `ozone_column_from_dobson`

- **Call:** `ricemath.astroobs.ozone_column_from_dobson(dobson)`. Single inputs select single precision.
- **Inputs:** Column in Dobson units; finite and nonnegative.
- **Result:** Molecules per square centimetre.
- **Errors:** Invalid inputs return `invalid_input`; a result that is not finite returns `no_value`. Table calls do not extrapolate.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.ozone_column_from_dobson(1));
```
```text
2.6867801e+16
```

### `ozone_optical_depth`

- **Call:** `ricemath.astroobs.ozone_optical_depth(cross_section, dobson)`. Single inputs select single precision.
- **Inputs:** Cross section in cm² per molecule and column in Dobson units; finite and nonnegative.
- **Result:** Dimensionless optical depth.
- **Errors:** Invalid inputs return `invalid_input`; a result that is not finite returns `no_value`. Table calls do not extrapolate.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.ozone_optical_depth(3e-21, 300));
```
```text
0.024181021
```

### `ozone_extinction_magnitude`

- **Call:** `ricemath.astroobs.ozone_extinction_magnitude(optical_depth, airmass)`. Single inputs select single precision.
- **Inputs:** Dimensionless optical depth and airmass; finite and nonnegative.
- **Result:** Extinction in magnitudes.
- **Errors:** Invalid inputs return `invalid_input`; a result that is not finite returns `no_value`. Table calls do not extrapolate.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.ozone_extinction_magnitude(0.1, 2));
```
```text
0.21714724
```

### `ozone_cross_section_interpolated`

- **Call:** `ricemath.astroobs.ozone_cross_section_interpolated(wavelengths, cross_sections, wavelength)`. Single inputs select single precision.
- **Inputs:** Two vectors with equal lengths of at least two entries. Wavelengths are finite, positive and strictly increasing; cross sections are finite and nonnegative in cm² per molecule. The scalar query uses the same wavelength unit and lies inside the table.
- **Result:** Cross section in cm² per molecule.
- **Errors:** Invalid inputs return `invalid_input`; a result that is not finite returns `no_value`. Table calls do not extrapolate.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.ozone_cross_section_interpolated([500, 600], [2e-21, 4e-21], 550));
```
```text
3e-21
```

### `ozone_optical_depth_from_table`

- **Call:** `ricemath.astroobs.ozone_optical_depth_from_table(wavelengths, cross_sections, wavelength, dobson)`. Single inputs select single precision.
- **Inputs:** The same table and scalar query as ozone_cross_section_interpolated, with a finite nonnegative scalar column in Dobson units.
- **Result:** Dimensionless optical depth.
- **Errors:** Invalid inputs return `invalid_input`; a result that is not finite returns `no_value`. Table calls do not extrapolate.
- **Example:**

```matlab
fprintf('%.8g\n', ricemath.astroobs.ozone_optical_depth_from_table([500, 600], [2e-21, 4e-21], 550, 300));
```
```text
0.024181021
```

## Errors

A call with one output throws an error when the C library reports one. The identifiers are:

- `ricemath:astroobs:invalid_input`: an input is outside its range. Check the limits in the section of the function.
- `ricemath:astroobs:no_value`: the inputs are valid, but no finite result exists.
- `ricemath:astroobs:null_pointer`, `ricemath:astroobs:panic` and `ricemath:astroobs:unknown_error`: an internal fault. Report it on the issues page.

The gateway also throws, with the same prefix, for a wrong call: `type` (a class that is not `double` or `single`, or a value that is not real and full), `size` (array sizes that do not match), `nargin`, `nargout`, and `unknown`. A gateway error always throws, also with two outputs.

To catch an error, use `try` and `catch`, and read `caught.identifier`. The quick start shows this.

With two outputs, `[result, err] = ricemath.astroobs.<function>(...)` gives `err = []` on success. On failure, it gives `result = []` and an error struct. An array call gives no partial result. The struct has these fields:

- `status`: the complete C status code. It names the position of the argument.
- `kind_name`: the kind of error, for example `invalid_input`.
- `field`: the name of the core input that is wrong.
- `reason` and `message`: the cause, in words.
- `expected`, `found`, `index`, `expected_value` and `found_value`: they appear only when the C library sets detail bits. The core library sets none today. Counts are `uint64`. Values are `double`.

## Number types

- Use real, full `double` or `single` arrays. Other classes throw a `type` error.
- If all inputs are `double`, the call uses double precision (f64).
- If any input is `single`, the call uses single precision (f32) for every argument and for the result.
- A scalar broadcasts against an array. The arrays must have the same size.
- `langley_fit` and `magnitude_total` take row or column vectors, do not broadcast, and return scalars. The fields of the Langley fit have the class of the call.
- `version()` returns a character vector.
- Angles are in radians. The units and domains are the same as in the [C API](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md#functions-and-units).
- The gateway keeps the bits of the core results through `libm`. Mixed inputs round to single first. To compare bits, use `typecast`, because `%.12g` does not show every bit.

## Accuracy

The test suite replays reference cases through the MATLAB and Octave gateway. It checks that every result has the same bits, the same status code and the same detail fields as the Rust library, in double and in single precision. The largest error of each function against the independent reference is in the [validation report](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/validation-report.json). The gateway adds no error of its own.

The seeing and Dawes limit functions (`dawes_limit`, `seeing_fwhm_fried`, `seeing_fwhm_power`) are built in MATLAB and Octave, with the same bits as the Rust library.

## Settings

The [settings call tables](../matlab/README.md#settings-calls) list all 18 plain
settings forms, the `align`, `key_count` and `info` metadata queries, and the four
`with_u` and `with_propagate` forms for dust extinction and stellar colour excess.
Build both MEX gateways as shown above before packaging. Measured calls accept a
`struct('value', v, 'std_dev', sd)` or an exact double and return the nominal value
and standard deviation; propagated results also include `gradient` and `unavailable`.

The settings are a value. `ricemath_astroobs_settings('default', [])` gives them; a call that changes them returns the new settings. The operations are `get`, `get_named`, `set`, `set_named`, `apply_yaml`, `apply_env_text`, `apply_env_var`, `yaml` (the written text), `fingerprint`, `validate` and `copy`. `ricemath_astroobs_settings_load` reads settings from a file (`'file'`), a struct of variables (`'env'`) or the process (`'process'`), and gives the table of keys (`'describe'`).

A function that has a settings form in the library is called with the settings by `ricemath_astroobs_settings('with', s, 'dawes_limit', 100)`. The selector (curve, air set, convention) comes from the settings. The public wrappers do not change; a call to them gives the same bits as before. The gateway for the settings is the MEX file `ricemath_astroobs_settings_mex`, built from `matlab/src/mex_settings.c`.

The layers, from the first to the last: the defaults, the file that the variable `RICEMATH_CONFIG` names, the variables `RICEMATH_ASTROOBS_*`, the calls of your program, and the settings argument of a call. The package does not look for a file in any folder. The C library reads the config text (`.yml` or `.env`); the package only reads the file and the variables. A call without the settings argument gives the same bits as before. A refused text stops with the error type of the package; the error holds the key and the line. The error has the identifier `ricemath:astroobs:<kind>` and its message holds the key and the line.

## Release notes

Newest first. This list shows only what a user of MATLAB and Octave can see.

- Unreleased: no change for users yet.
- The MATLAB and Octave package is in this repository and in no package registry. You build it from a checkout, as the Install section shows. It has 55 functions in `ricemath.astroobs`, in double and single precision, and a package archive for Octave.
- The library `ricemath-astro-obs` on crates.io holds the 39 core functions that this package wraps.

The full list of changes is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-astro-obs/issues).

## Technical notes

The notes below are for maintainers.

### Layers

One MEX gateway, `matlab/src/mex_core.c`, wraps the C library. `tools/matlab/gen_mex.py` generates the wrappers, the namespace and the adapters in `matlab/generated`. Never edit generated files by hand. Run `python3 -I tools/matlab/gen_mex.py --check` to see drift.

### C export names

Each MATLAB function calls the C export `rm_astroobs_<name>`. The single precision export adds `_f32`, except `version`. The index of the package archive comes from `gen_mex.py --list`.

### Package test

The package test isolates the prefixes, the lists and the XDG configuration in a temporary Octave process. It removes the checkout paths, calls the installed wrappers, uninstalls, and removes the temporary folders.

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the root. It must end with `GATE GREEN`. The checks are:

- `python3 -I tools/matlab/gen_mex.py --check`: generated wrappers and adapters.
- `mh_style matlab`, `mh_lint matlab`, `mh_metric --ci matlab`: miss_hit rules.
- GCC, clang-tidy and cppcheck: lint of the gateway C file, when installed. `mkoctfile --mex`: the build.
- `matlab/tests/run_tests.m`: every `test_*.m`. The replay of the fixtures against the Rust `fixture_results` checks bits, codes and detail fields in both precisions. `test_docs.m` runs each `matlab` block of this page that a `text` block follows, and compares its output with that block. It also checks the API coverage and the drift line diagnostics. `test_pkg.m` checks a temporary build, install and load.

Tests run in under one minute. Without a MATLAB licence, the gate leaves the MATLAB build, the smoke test and `checkcode` to the owner (D54).

Lint exceptions: `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
