# C library

`capi/` is a thin layer over the Rust crate: the 53 functions below return the same
result bits in `double` (f64) and `float` (f32). It adds no formulas and allocates
nothing. `unsafe` is confined to the C boundary; the Rust core forbids it.
The library is not published.

## Build and link

Build the static and shared libraries and use the generated header:

```sh
cargo build --release -p ricemath-astro-obs-capi
python3 -I tools/gen_capi.py
```

On Linux, link a C99 program statically:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_astro_obs_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_astro_obs_capi -o prog
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" ./prog
```

For a firmware target, the gate builds only the `no_std` static library:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-astro-obs-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

Install that Rust target before building. Link only one Rust static library into a
firmware image. With `std`, an unwinding panic is caught and returns kind `panic`;
it does not write `out`. The `no_std` build has no unwinding; its panic handler loops.

## Functions and units

`rm_astroobs_<function>` uses `double`; `rm_astroobs_<function>_f32` uses `float`.
Arguments follow the Rust function order, then `out`, then `detail`. Each computing
function returns `int32_t` status. The table omits the common prefix and suffix and
lists C inputs in order. Scalar inputs have the selected precision; scalar `out`
is a pointer to that precision. `detail` is always `rm_astroobs_error_detail *`.
Angles are radians. See the [Rust API input rules](../README.md#errors-input-rules-and-float-types)
for domains; C calls use those same checks.

| Function | C inputs in order | Result written to `out`; unit |
|---|---|---|
| `airmass_plane_parallel` | `zenith` | Airmass; dimensionless |
| `airmass_spherical` | `zenith, radius_ratio` | Airmass; dimensionless |
| `airmass_exponential` | `zenith, radius_ratio` | Airmass; dimensionless |
| `refraction_from_apparent` | `apparent_zenith, index` | Refraction; rad |
| `refraction_from_true` | `true_zenith, index` | Refraction; rad |
| `differential_refraction` | `true_zenith, index_1, index_2` | Differential refraction; rad |
| `refraction_tan_series` | `apparent_zenith, a, b` | Refraction; rad |
| `zenith_distance` | `hour_angle, declination, latitude` | Zenith distance; rad |
| `parallactic_angle` | `hour_angle, declination, latitude` | Parallactic angle; rad |
| `hour_angle_at_zenith_distance` | `zenith, declination, latitude` | Nonnegative hour angle; rad |
| `observed_magnitude` | `magnitude, coefficient, airmass` | Observed magnitude; mag |
| `extra_atmospheric_magnitude` | `magnitude, coefficient, airmass` | Extra-atmospheric magnitude; mag |
| `transmission` | `optical_depth, airmass` | Transmission; dimensionless |
| `extinction_from_optical_depth` | `optical_depth` | Extinction coefficient; mag/airmass |
| `optical_depth_from_extinction` | `coefficient` | Optical depth; dimensionless |
| `magnitude_from_flux_ratio` | `ratio` | Magnitude difference; mag |
| `flux_ratio_from_magnitude` | `magnitude_difference` | Flux ratio; dimensionless |
| `magnitude_sum` | `magnitude_1, magnitude_2` | Combined magnitude; mag |
| `distance_modulus` | `distance_pc` | Distance modulus; mag |
| `distance_from_modulus` | `modulus` | Distance; pc |
| `absolute_magnitude` | `magnitude, distance_pc` | Absolute magnitude; mag |
| `magnitude_per_pixel` | `surface_brightness, pixel_area` | Pixel magnitude; mag |
| `count_rate` | `magnitude, zero_point` | Counts per time unit of the zero point |
| `ab_magnitude` | `flux_density` | AB magnitude; mag (input Jy) |
| `flux_density_from_ab` | `magnitude` | Flux density; Jy |
| `st_magnitude` | `flux_density` | ST magnitude; mag (input erg s^-1 cm^-2 A^-1) |
| `flux_density_from_st` | `magnitude` | Flux density; erg s^-1 cm^-2 A^-1 |
| `flux_nu_from_lambda` | `flux_density, wavelength` | Flux density; Jy (input erg s^-1 cm^-2 A^-1, wavelength A) |
| `flux_lambda_from_nu` | `flux_density, wavelength` | Flux density; erg s^-1 cm^-2 A^-1 (input Jy, wavelength A) |
| `plate_scale` | `focal_length` | Plate scale; rad per length unit |
| `angular_size` | `size, focal_length` | Full angular size; rad |
| `size_from_angle` | `angle, focal_length` | Full size; focal length unit |
| `focal_plane_angle` | `offset, focal_length` | Field angle; rad |
| `focal_plane_offset` | `angle, focal_length` | Offset; focal length unit |
| `diffraction_limit` | `wavelength, aperture` | First dark-ring angle; rad |
| `signal_to_noise` | `source_rate, sky_rate, dark_rate, read_noise, pixels, exposure` | Signal-to-noise ratio; dimensionless |
| `exposure_time` | `snr, source_rate, sky_rate, dark_rate, read_noise, pixels` | Exposure; rate time unit |
| `limiting_source_rate` | `snr, exposure, sky_rate, dark_rate, read_noise, pixels` | Source rate; electrons per exposure time unit |
| `langley_fit` | `const double *airmass, size_t airmass_len, const double *magnitude, size_t magnitude_len` (use `const float *` for f32) | Fitted line; structs below |
| `optical_depth_power_law` | `tau_ref, wavelength, wavelength_ref, exponent` | Optical depth; dimensionless |
| `angstrom_exponent` | `tau_1, wavelength_1, tau_2, wavelength_2` | Angstrom exponent; dimensionless |
| `rayleigh_optical_depth` | `tau_ref, wavelength, wavelength_ref, pressure, pressure_ref` | Optical depth; dimensionless |
| `zenith_distance_rate` | `hour_angle, declination, latitude` | Zenith distance rate; rad per rad of hour angle |
| `parallactic_angle_rate` | `hour_angle, declination, latitude` | Parallactic angle rate; rad per rad of hour angle |
| `surface_brightness` | `magnitude, pixel_area` | magnitudes. |
| `apparent_magnitude` | `absolute, distance_pc` | magnitudes. |
| `magnitude_error_from_snr` | `snr` | magnitudes. |
| `refraction_shell_from_apparent` | `apparent_zenith, index, radius_ratio` | radians. |
| `refraction_shell_from_true` | `true_zenith, index, radius_ratio` | radians. |
| `signal_to_noise_ccd` | `source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure` | dimensionless. |
| `exposure_time_ccd` | `snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels` | the rate time unit. |
| `limiting_source_rate_ccd` | `snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels` | electrons per time unit. |
| `magnitude_total` | `const double *magnitudes, size_t magnitudes_len` (use `const float *` for f32) | Combined magnitude; mag |

Radius ratio is planet radius divided by atmosphere height (spherical) or scale
height (exponential). Refractive indices and airmass are dimensionless; extinction
coefficients use mag/airmass. Surface brightness and pixel area must use the same
solid-angle unit. Geometry lengths use one caller-selected unit; wavelength and
aperture must match. CCD source rates are electrons/time, sky and dark rates are
electrons/time/pixel, read noise is rms electrons/pixel, and pixels is a count.

`rm_astroobs_langley_fit` takes each array as a pointer and length, followed by
`rm_astroobs_line_fit *out` and `detail`; the f32 version takes
`rm_astroobs_line_fit_f32 *out`. An invalid element identifies the array pointer's
C position, not the element index. Unequal lengths identify `magnitude` (position 2).

The result structs have fields in this order:

```c
typedef struct rm_astroobs_line_fit {
    double slope;
    double intercept;
} rm_astroobs_line_fit;
typedef struct rm_astroobs_line_fit_f32 {
    float slope;
    float intercept;
} rm_astroobs_line_fit_f32;
```

`slope` is mag/airmass; `intercept` is the extra-atmospheric magnitude in mag.

## Status codes and memory rules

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

## Example

The C99 program is [capi/examples/example.c](../capi/examples/example.c). Build it
with the Linux commands above, replacing `prog.c` with `capi/examples/example.c`.
The gate builds it against both libraries and compares their output with this block.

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
