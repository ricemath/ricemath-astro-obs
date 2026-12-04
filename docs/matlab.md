# MATLAB and Octave functions

## Status

The unpublished `ricemath.astroobs` namespace wraps the C library through one MEX gateway.
The package targets its build Octave/platform/architecture and includes both MIT and Apache-2.0 licences.

## Build with Octave

Requires Octave 8+, `mkoctfile`, Python 3 (binding index), and offline Rust dependencies.
From the repository root, run the gate's Linux build commands:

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

`build_pkg` rejects checkout paths, including symlinks; staging is removed after archiving.
The archive contains wrappers, generated namespace, MEX, DESCRIPTION, licences, COPYING,
and INDEX from `gen_mex.py --list`. Python is needed only to build the archive.

In a fresh Octave session:

```matlab
pkg load ricemath-astroobs
ricemath.astroobs.airmass_plane_parallel(0)
```

The package test isolates prefixes, lists, and XDG configuration in a temporary Octave process,
removes checkout paths, calls installed wrappers, uninstalls, and removes temporary folders.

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

Adapt static-library names and linker flags for your platform; build a separate MATLAB gateway.
The gate has no MATLAB licence. MATLAB build, smoke test, and `checkcode` are owner steps (D54).

## API

The table lists double C exports; append `_f32` for single precision except `version`.
All `double` inputs select f64; any `single` input selects f32 for every argument and result.
Only real, full double/single arrays are accepted; scalars broadcast against matching array sizes.
`langley_fit` and `magnitude_total` accept row/column vectors without broadcasting and return
scalars. Fit fields use the selected class; `version()` returns a character vector.

Angles are radians. Units and domains are those of the [C API](c-api.md#functions-and-units).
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

The error struct contains `status` (complete C status), `kind_name`, `field`, `reason`, and
`message`. Optional `expected`, `found`, `index`, `expected_value`, and `found_value` appear
only for set C detail bits; current core errors set none. Counts are `uint64`, values `double`.
Status identifies the C argument position; `field` identifies the core input.
One-output C failures throw `ricemath:astroobs:` identifiers with suffixes `invalid_input`,
`no_value`, `null_pointer`, `panic`, or `unknown_error`. Gateway errors always throw, including
with two outputs: `type`, `size`, `nargin`, `nargout`, or `unknown` under the same prefix.

## Bits

The C gateway preserves core f64/f32 bits through `libm`; mixed inputs round to single first.
Compare bits using `typecast`; the example's `%.12g` does not show every bit.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the root; it must end with `GATE GREEN`. Checks:

- `python3 -I tools/matlab/gen_mex.py --check`: generated wrappers and adapters.
- `mh_style matlab`, `mh_lint matlab`, `mh_metric --ci matlab`: miss_hit rules.
- GCC, clang-tidy, cppcheck: gateway C lint when installed; `mkoctfile --mex`: build.
- Rust `fixture_results`: reference bits, codes, and detail fields for both precisions.
- `matlab/tests/run_tests.m`: every `test_*.m`, including fixture replay, document code/output
  and API coverage, changed-output line diagnostics, and temporary package installation tests.

Tests run in under one minute. Lint exceptions require a reason:
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.
Regenerate generated files; never edit them by hand.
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
