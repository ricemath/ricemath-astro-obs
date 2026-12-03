# WebAssembly module

The `ricemath-astro-obs-wasm` crate exposes a plain C ABI without imports or bindings dependencies.
Build it with:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-astro-obs-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_astro_obs_wasm.wasm`.

## Module ABI

Call `rm_astroobs_wasm_args(count)` to allocate an argument list and obtain its byte address
in the exported `memory`. Write `count` little-endian f64 values there, in the order below.
Call `rm_astroobs_wasm_call(number)` for f64, or `rm_astroobs_wasm_call_f32(number)` for
arguments rounded individually to f32 and results widened to f64. Recreate memory views after
an export that can allocate: memory growth may invalidate an earlier view.

A successful call returns status 0. Read `rm_astroobs_wasm_result_len()` f64 values at
`rm_astroobs_wasm_result_ptr()`. Scalar functions return one value; `langley_fit` returns
slope followed by intercept. Calls clear the preceding result, including on failure.
The maximum argument count is 16,777,216; an allocation request above it returns address 0.

Core errors use the C library status codes: invalid input is `1 + 256 * argument_position`
(positions start at 1), no value is 2, and an unknown core error is 5.
Status 100 means an unknown function number or wrong argument count. Failed calls have
an empty result list. `rm_astroobs_wasm_error_ptr()` points to the last call's C-layout
`RmAstroobsErrorDetail` record. Its field and reason arrays contain zero-terminated text.
See [C API](c-api.md) for the detail record.

`rm_astroobs_wasm_function_count()` returns 53. Function numbers remain stable.
`rm_astroobs_wasm_function_name(number)` returns the address of its zero-terminated name,
or 0 for an unknown number. `rm_astroobs_wasm_status_name(status)` and
`rm_astroobs_wasm_version()` return addresses of zero-terminated text.

| Number | Function | Arguments, in order |
|---|---|---|
| 0 | `airmass_plane_parallel` | `zenith` |
| 1 | `airmass_spherical` | `zenith`, `radius_ratio` |
| 2 | `airmass_exponential` | `zenith`, `radius_ratio` |
| 3 | `refraction_from_apparent` | `apparent_zenith`, `index` |
| 4 | `refraction_from_true` | `true_zenith`, `index` |
| 5 | `differential_refraction` | `true_zenith`, `index_1`, `index_2` |
| 6 | `refraction_tan_series` | `apparent_zenith`, `a`, `b` |
| 7 | `zenith_distance` | `hour_angle`, `declination`, `latitude` |
| 8 | `parallactic_angle` | `hour_angle`, `declination`, `latitude` |
| 9 | `hour_angle_at_zenith_distance` | `zenith`, `declination`, `latitude` |
| 10 | `observed_magnitude` | `magnitude`, `coefficient`, `airmass` |
| 11 | `extra_atmospheric_magnitude` | `magnitude`, `coefficient`, `airmass` |
| 12 | `transmission` | `optical_depth`, `airmass` |
| 13 | `extinction_from_optical_depth` | `optical_depth` |
| 14 | `optical_depth_from_extinction` | `coefficient` |
| 15 | `magnitude_from_flux_ratio` | `ratio` |
| 16 | `flux_ratio_from_magnitude` | `magnitude_difference` |
| 17 | `magnitude_sum` | `magnitude_1`, `magnitude_2` |
| 18 | `distance_modulus` | `distance_pc` |
| 19 | `distance_from_modulus` | `modulus` |
| 20 | `absolute_magnitude` | `magnitude`, `distance_pc` |
| 21 | `magnitude_per_pixel` | `surface_brightness`, `pixel_area` |
| 22 | `count_rate` | `magnitude`, `zero_point` |
| 23 | `ab_magnitude` | `flux_density` |
| 24 | `flux_density_from_ab` | `magnitude` |
| 25 | `st_magnitude` | `flux_density` |
| 26 | `flux_density_from_st` | `magnitude` |
| 27 | `flux_nu_from_lambda` | `flux_density`, `wavelength` |
| 28 | `flux_lambda_from_nu` | `flux_density`, `wavelength` |
| 29 | `plate_scale` | `focal_length` |
| 30 | `angular_size` | `size`, `focal_length` |
| 31 | `size_from_angle` | `angle`, `focal_length` |
| 32 | `focal_plane_angle` | `offset`, `focal_length` |
| 33 | `focal_plane_offset` | `angle`, `focal_length` |
| 34 | `diffraction_limit` | `wavelength`, `aperture` |
| 35 | `signal_to_noise` | `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `pixels`, `exposure` |
| 36 | `exposure_time` | `snr`, `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `pixels` |
| 37 | `limiting_source_rate` | `snr`, `exposure`, `sky_rate`, `dark_rate`, `read_noise`, `pixels` |
| 38 | `langley_fit` | `n`, `airmass[n]`, `magnitude[n]` |
| 39 | `optical_depth_power_law` | `tau_ref`, `wavelength`, `wavelength_ref`, `exponent` |
| 40 | `angstrom_exponent` | `tau_1`, `wavelength_1`, `tau_2`, `wavelength_2` |
| 41 | `rayleigh_optical_depth` | `tau_ref`, `wavelength`, `wavelength_ref`, `pressure`, `pressure_ref` |
| 42 | `zenith_distance_rate` | `hour_angle`, `declination`, `latitude` |
| 43 | `parallactic_angle_rate` | `hour_angle`, `declination`, `latitude` |
| 44 | `magnitude_total` | `magnitudes...` (the entire list, nonempty) |
| 45 | `surface_brightness` | `magnitude`, `pixel_area` |
| 46 | `apparent_magnitude` | `absolute`, `distance_pc` |
| 47 | `magnitude_error_from_snr` | `snr` |
| 48 | `refraction_shell_from_apparent` | `apparent_zenith`, `index`, `radius_ratio` |
| 49 | `refraction_shell_from_true` | `true_zenith`, `index`, `radius_ratio` |
| 50 | `signal_to_noise_ccd` | `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels`, `exposure` |
| 51 | `exposure_time_ccd` | `snr`, `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels` |
| 52 | `limiting_source_rate_ccd` | `snr`, `exposure`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels` |

The slice call `magnitude_total` takes all argument values as magnitudes, with no length prefix.
An empty or nonfinite magnitude slice is a core input error, not status 100.
Angles are radians; other units and domains follow the corresponding Rust core functions.

## Validation

Native unit tests in `wasm/src/lib.rs` compare each numbered call with the direct core
function in both precisions. They check input error codes and fields, wrong counts,
unknown numbers, and clearing a preceding result. To check the module's imports with Node:

```sh
node -e 'const fs = require("node:fs"); const bytes = fs.readFileSync("target/wasm32-unknown-unknown/release/ricemath_astro_obs_wasm.wasm"); console.log(WebAssembly.Module.imports(new WebAssembly.Module(bytes)));'
```

The expected import list is `[]`.
