# MATLAB and Octave functions

## Status

The `ricemath.astroobs` namespace wraps the C library with one MEX gateway.
It is not published, including on MATLAB File Exchange or as an Octave package.
The binary package targets the Octave version, platform, and architecture that built its MEX file.
It contains the prebuilt gateway; installation does not rebuild Rust or the MEX file.
The code is available under MIT OR Apache-2.0; both licence files accompany the package.

## Build with Octave

Use Octave 8 or newer, its development tools (`mkoctfile`), Python 3 for the
binding index, and Rust with the locked dependencies available offline.
From the repository root, the Linux commands used by the gate are:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-astro-obs-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_astro_obs_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_astroobs_mex.mex
```

In Octave, from the same root, try the checkout and build an installable archive:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/pkg');
ricemath.astroobs.airmass_spherical(1.2, 6371 / 8.4)
archive = build_pkg(tempname(), which('ricemath_astroobs_mex'));
pkg('install', '-local', archive);
```

`build_pkg` rejects output inside the checkout, including through symlinks.
It stages the wrapper source, generated namespace, MEX file, DESCRIPTION,
both licences, COPYING, and an INDEX generated from `gen_mex.py --list`.
Its staging folder is removed on exit; the archive remains under the requested
output directory. Python is needed to build the archive, but not to use it.

In a fresh Octave session, use the installed package:

```matlab
pkg load ricemath-astroobs
ricemath.astroobs.airmass_plane_parallel(0)
pkg unload ricemath-astroobs
pkg uninstall -local ricemath-astroobs
```

The package test uses a temporary prefix, architecture prefix, package lists,
and XDG configuration in a separate Octave process. It removes checkout paths
before calling the installed wrappers, then uninstalls and removes its temporary folders.
It writes no package artefact into the checkout.

## Build with MATLAB

Build the Rust static library as above. On Linux, with a configured MATLAB C compiler,
run this from MATLAB at the repository root:

```matlab
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_astro_obs_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_astroobs_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Use the static-library name and system linker flags for your platform.
Build a separate gateway for MATLAB; the Octave MEX binary is not a MATLAB binary.
The gate does not run MATLAB: a MATLAB licence is not available to it.
Running MATLAB `checkcode` is an owner step (D54), along with a MATLAB build and smoke test.

## API

Every table row gives the double C export. Except for `version`, appending `_f32`
selects its single-precision C export. MATLAB calls select the precision from inputs:
all `double` inputs use f64; any `single` input selects f32 for all arguments and results.
Other numeric classes, logical, complex, and sparse arrays raise a type error.
Ordinary functions broadcast scalar arguments against arrays; all nonscalar inputs
must have exactly the same size. The output preserves that size, including empty arrays.
`langley_fit` and `magnitude_total` take row or column vectors, without broadcasting.
Their results are scalar; a Langley fit has `slope` and `intercept` fields of the selected class.
`version()` returns a character vector.

Angles are radians. Units and domains are those of the [C API](c-api.md#functions-and-units).
The arguments below omit the C pointers, lengths, and output/detail arguments.

| C export (double) | MATLAB call | Arguments in order | Result / fields |
|---|---|---|---|
| `rm_astroobs_ab_magnitude` | `ricemath.astroobs.ab_magnitude(flux_density)` | `flux_density` | AB magnitude; mag (input Jy) |
| `rm_astroobs_absolute_magnitude` | `ricemath.astroobs.absolute_magnitude(magnitude, distance_pc)` | `magnitude, distance_pc` | Absolute magnitude; mag |
| `rm_astroobs_airmass_exponential` | `ricemath.astroobs.airmass_exponential(zenith, radius_ratio)` | `zenith, radius_ratio` | Airmass; dimensionless |
| `rm_astroobs_airmass_plane_parallel` | `ricemath.astroobs.airmass_plane_parallel(zenith)` | `zenith` | Airmass; dimensionless |
| `rm_astroobs_airmass_spherical` | `ricemath.astroobs.airmass_spherical(zenith, radius_ratio)` | `zenith, radius_ratio` | Airmass; dimensionless |
| `rm_astroobs_angstrom_exponent` | `ricemath.astroobs.angstrom_exponent(tau_1, wavelength_1, tau_2, wavelength_2)` | `tau_1, wavelength_1, tau_2, wavelength_2` | Angstrom exponent; dimensionless |
| `rm_astroobs_angular_size` | `ricemath.astroobs.angular_size(size, focal_length)` | `size, focal_length` | Full angular size; rad |
| `rm_astroobs_apparent_magnitude` | `ricemath.astroobs.apparent_magnitude(absolute, distance_pc)` | `absolute, distance_pc` | magnitudes. |
| `rm_astroobs_count_rate` | `ricemath.astroobs.count_rate(magnitude, zero_point)` | `magnitude, zero_point` | Counts per time unit of the zero point |
| `rm_astroobs_differential_refraction` | `ricemath.astroobs.differential_refraction(true_zenith, index_1, index_2)` | `true_zenith, index_1, index_2` | Differential refraction; rad |
| `rm_astroobs_diffraction_limit` | `ricemath.astroobs.diffraction_limit(wavelength, aperture)` | `wavelength, aperture` | First dark-ring angle; rad |
| `rm_astroobs_distance_from_modulus` | `ricemath.astroobs.distance_from_modulus(modulus)` | `modulus` | Distance; pc |
| `rm_astroobs_distance_modulus` | `ricemath.astroobs.distance_modulus(distance_pc)` | `distance_pc` | Distance modulus; mag |
| `rm_astroobs_exposure_time` | `ricemath.astroobs.exposure_time(snr, source_rate, sky_rate, dark_rate, read_noise, pixels)` | `snr, source_rate, sky_rate, dark_rate, read_noise, pixels` | Exposure; rate time unit |
| `rm_astroobs_exposure_time_ccd` | `ricemath.astroobs.exposure_time_ccd(snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)` | `snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels` | the rate time unit. |
| `rm_astroobs_extinction_from_optical_depth` | `ricemath.astroobs.extinction_from_optical_depth(optical_depth)` | `optical_depth` | Extinction coefficient; mag/airmass |
| `rm_astroobs_extra_atmospheric_magnitude` | `ricemath.astroobs.extra_atmospheric_magnitude(magnitude, coefficient, airmass)` | `magnitude, coefficient, airmass` | Extra-atmospheric magnitude; mag |
| `rm_astroobs_flux_density_from_ab` | `ricemath.astroobs.flux_density_from_ab(magnitude)` | `magnitude` | Flux density; Jy |
| `rm_astroobs_flux_density_from_st` | `ricemath.astroobs.flux_density_from_st(magnitude)` | `magnitude` | Flux density; erg s^-1 cm^-2 A^-1 |
| `rm_astroobs_flux_lambda_from_nu` | `ricemath.astroobs.flux_lambda_from_nu(flux_density, wavelength)` | `flux_density, wavelength` | Flux density; erg s^-1 cm^-2 A^-1 (input Jy, wavelength A) |
| `rm_astroobs_flux_nu_from_lambda` | `ricemath.astroobs.flux_nu_from_lambda(flux_density, wavelength)` | `flux_density, wavelength` | Flux density; Jy (input erg s^-1 cm^-2 A^-1, wavelength A) |
| `rm_astroobs_flux_ratio_from_magnitude` | `ricemath.astroobs.flux_ratio_from_magnitude(magnitude_difference)` | `magnitude_difference` | Flux ratio; dimensionless |
| `rm_astroobs_focal_plane_angle` | `ricemath.astroobs.focal_plane_angle(offset, focal_length)` | `offset, focal_length` | Field angle; rad |
| `rm_astroobs_focal_plane_offset` | `ricemath.astroobs.focal_plane_offset(angle, focal_length)` | `angle, focal_length` | Offset; focal length unit |
| `rm_astroobs_hour_angle_at_zenith_distance` | `ricemath.astroobs.hour_angle_at_zenith_distance(zenith, declination, latitude)` | `zenith, declination, latitude` | Nonnegative hour angle; rad |
| `rm_astroobs_langley_fit` | `ricemath.astroobs.langley_fit(airmass, magnitude)` | `airmass, magnitude` | Scalar struct: `slope` (mag/airmass), `intercept` (mag) |
| `rm_astroobs_limiting_source_rate` | `ricemath.astroobs.limiting_source_rate(snr, exposure, sky_rate, dark_rate, read_noise, pixels)` | `snr, exposure, sky_rate, dark_rate, read_noise, pixels` | Source rate; electrons per exposure time unit |
| `rm_astroobs_limiting_source_rate_ccd` | `ricemath.astroobs.limiting_source_rate_ccd(snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)` | `snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels` | electrons per time unit. |
| `rm_astroobs_magnitude_error_from_snr` | `ricemath.astroobs.magnitude_error_from_snr(snr)` | `snr` | magnitudes. |
| `rm_astroobs_magnitude_from_flux_ratio` | `ricemath.astroobs.magnitude_from_flux_ratio(ratio)` | `ratio` | Magnitude difference; mag |
| `rm_astroobs_magnitude_per_pixel` | `ricemath.astroobs.magnitude_per_pixel(surface_brightness, pixel_area)` | `surface_brightness, pixel_area` | Pixel magnitude; mag |
| `rm_astroobs_magnitude_sum` | `ricemath.astroobs.magnitude_sum(magnitude_1, magnitude_2)` | `magnitude_1, magnitude_2` | Combined magnitude; mag |
| `rm_astroobs_magnitude_total` | `ricemath.astroobs.magnitude_total(magnitudes)` | `magnitudes` | Combined magnitude; mag |
| `rm_astroobs_observed_magnitude` | `ricemath.astroobs.observed_magnitude(magnitude, coefficient, airmass)` | `magnitude, coefficient, airmass` | Observed magnitude; mag |
| `rm_astroobs_optical_depth_from_extinction` | `ricemath.astroobs.optical_depth_from_extinction(coefficient)` | `coefficient` | Optical depth; dimensionless |
| `rm_astroobs_optical_depth_power_law` | `ricemath.astroobs.optical_depth_power_law(tau_ref, wavelength, wavelength_ref, exponent)` | `tau_ref, wavelength, wavelength_ref, exponent` | Optical depth; dimensionless |
| `rm_astroobs_parallactic_angle` | `ricemath.astroobs.parallactic_angle(hour_angle, declination, latitude)` | `hour_angle, declination, latitude` | Parallactic angle; rad |
| `rm_astroobs_parallactic_angle_rate` | `ricemath.astroobs.parallactic_angle_rate(hour_angle, declination, latitude)` | `hour_angle, declination, latitude` | Parallactic angle rate; rad per rad of hour angle |
| `rm_astroobs_plate_scale` | `ricemath.astroobs.plate_scale(focal_length)` | `focal_length` | Plate scale; rad per length unit |
| `rm_astroobs_rayleigh_optical_depth` | `ricemath.astroobs.rayleigh_optical_depth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref)` | `tau_ref, wavelength, wavelength_ref, pressure, pressure_ref` | Optical depth; dimensionless |
| `rm_astroobs_refraction_from_apparent` | `ricemath.astroobs.refraction_from_apparent(apparent_zenith, index)` | `apparent_zenith, index` | Refraction; rad |
| `rm_astroobs_refraction_from_true` | `ricemath.astroobs.refraction_from_true(true_zenith, index)` | `true_zenith, index` | Refraction; rad |
| `rm_astroobs_refraction_shell_from_apparent` | `ricemath.astroobs.refraction_shell_from_apparent(apparent_zenith, index, radius_ratio)` | `apparent_zenith, index, radius_ratio` | radians. |
| `rm_astroobs_refraction_shell_from_true` | `ricemath.astroobs.refraction_shell_from_true(true_zenith, index, radius_ratio)` | `true_zenith, index, radius_ratio` | radians. |
| `rm_astroobs_refraction_tan_series` | `ricemath.astroobs.refraction_tan_series(apparent_zenith, a, b)` | `apparent_zenith, a, b` | Refraction; rad |
| `rm_astroobs_signal_to_noise` | `ricemath.astroobs.signal_to_noise(source_rate, sky_rate, dark_rate, read_noise, pixels, exposure)` | `source_rate, sky_rate, dark_rate, read_noise, pixels, exposure` | Signal-to-noise ratio; dimensionless |
| `rm_astroobs_signal_to_noise_ccd` | `ricemath.astroobs.signal_to_noise_ccd(source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure)` | `source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure` | dimensionless. |
| `rm_astroobs_size_from_angle` | `ricemath.astroobs.size_from_angle(angle, focal_length)` | `angle, focal_length` | Full size; focal length unit |
| `rm_astroobs_st_magnitude` | `ricemath.astroobs.st_magnitude(flux_density)` | `flux_density` | ST magnitude; mag (input erg s^-1 cm^-2 A^-1) |
| `rm_astroobs_surface_brightness` | `ricemath.astroobs.surface_brightness(magnitude, pixel_area)` | `magnitude, pixel_area` | magnitudes. |
| `rm_astroobs_transmission` | `ricemath.astroobs.transmission(optical_depth, airmass)` | `optical_depth, airmass` | Transmission; dimensionless |
| `rm_astroobs_version` | `ricemath.astroobs.version()` | None | Library version; character vector |
| `rm_astroobs_zenith_distance` | `ricemath.astroobs.zenith_distance(hour_angle, declination, latitude)` | `hour_angle, declination, latitude` | Zenith distance; rad |
| `rm_astroobs_zenith_distance_rate` | `ricemath.astroobs.zenith_distance_rate(hour_angle, declination, latitude)` | `hour_angle, declination, latitude` | Zenith distance rate; rad per rad of hour angle |

### Results and errors

With one output, `result = ricemath.astroobs.<function>(...)` throws on a C error.
With two outputs, `[result, err] = ricemath.astroobs.<function>(...)` returns the
result and `err = []` on success, or `result = []` and an error struct on failure.
An array call fails atomically: it returns no partial result.

The error struct has `status` (the complete C status), `kind_name`, `field`,
`reason`, and `message`. Optional `expected`, `found`, `index`, `expected_value`,
and `found_value` fields appear only when the corresponding C detail bit is set.
Count fields use `uint64`; value fields use `double`. No current core error sets those optional bits.
The C status identifies the C argument position; `field` identifies the core input name.

C failures throw identifiers `ricemath:astroobs:invalid_input`,
`ricemath:astroobs:no_value`, `ricemath:astroobs:null_pointer`,
`ricemath:astroobs:panic`, or `ricemath:astroobs:unknown_error` in the one-output form.
Gateway validation errors always throw, including in the two-output form:
`ricemath:astroobs:type`, `ricemath:astroobs:size`, `ricemath:astroobs:nargin`,
`ricemath:astroobs:nargout`, and `ricemath:astroobs:unknown`.
Generated wrappers also enforce their declared argument counts.

## Bits

The gateway calls the Rust core through the C ABI; it contains no second set of formulas.
Double results retain f64 bits, and single results retain f32 bits. Mixed-precision
calls round every input to single before computing. Compare bit patterns with
`typecast`, rather than decimal printing. The example uses `%.12g` for readable output;
it does not display every result bit. Transcendental calculations use the core's `libm`.

## Lint and tests

Run the full project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

Its final line must be `GATE GREEN`. MATLAB checks include:

- `python3 -I tools/matlab/gen_mex.py --check` verifies generated wrappers and adapters.
- `mh_style matlab`, `mh_lint matlab`, and `mh_metric --ci matlab` enforce miss_hit rules.
- GCC, clang-tidy, and cppcheck check the MEX gateway C code when installed.
- `mkoctfile --mex` builds the gateway against the release static library.
- Native Rust `fixture_results` produces reference bits, codes, and detail fields.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m` through Octave `test()`.
  Fixture replay compares every result bit and error detail in both precisions.
  `test_docs.m` compares this example's code and output and checks API coverage.
  A changed output line fails with its line number. `test_pkg.m` builds, installs,
  loads, calls, and uninstalls the package in temporary storage.

To run the Octave step after building the MEX file:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-astro-obs-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_ASTRO_OBS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

Tests run in under one minute. MATLAB lint exceptions require a reason and use only
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. Generated files are regenerated, never edited by hand.

## Example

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

<!-- expected output of matlab/examples/example.m -->
```text
airmass: 2.74778658921
observed magnitude: 12.5495573178
Langley fit: slope 0.15 intercept 10
exposure: 6.34651629718
plate scale (single): 0.0010000000475
error: 513 invalid_input radius_ratio (empty result: 1)
```
