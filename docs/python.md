# Python binding

## Install

```sh
pip install pyrmathastroobs
```

```python
import pyrmathastroobs
```

The package needs CPython 3.11 or later.
The wheels are for these platforms:

- Linux (manylinux and musllinux): x86_64 and aarch64.
- macOS 11.0 or later: x86_64 and arm64.
- Windows: x86_64 (AMD64).

To build from source, install a Rust toolchain and maturin.
Then run these commands from the root of a checkout:

```sh
(cd python && maturin build --release --locked --out ../target/wheels)
pip install target/wheels/pyrmathastroobs-*.whl
```

`python/pyproject.toml` sets `bindings = "pyo3"` and `module-name = "pyrmathastroobs._native_pyo3"`.

## Status

The `pyrmathastroobs` package is in `python/pyrmathastroobs`.
maturin builds its platform wheels (`pyrmathastroobs-0.1.2-cp311-abi3-<platform>.whl`).
The wheel uses the compiled pyo3 module `pyrmathastroobs._native_pyo3` (abi3).
It also holds the ctypes layer (`_native.py`, `_functions.py`, `_errors.py`).
The package uses this layer only when it cannot import the pyo3 module.
At runtime, the package uses only the Python standard library.
Local tests use pytest and ruff.

The gate builds the wheel offline and installs it in a fresh virtual environment.
It checks that `pyrmathastroobs._native_pyo3` is the module in use.
It runs the fixture replay (`python/tests/test_replay.py`) through it, with equal bits for f64 and f32.
`.github/workflows/wheels.yml` builds the wheels with maturin-action.
That workflow publishes nothing and uses no secret.

The ctypes layer loads the C library from `RICEMATH_ASTRO_OBS_LIB` when it is set.
If not, it looks in `_lib/` next to `_native.py`, then in `target/release/` of the checkout.
`cargo build --release -p ricemath-astro-obs-capi` builds that library.
The maturin wheel holds no C library.

## pyo3 module

`python/pyo3` builds the extension module `pyrmathastroobs._native_pyo3` (pyo3, abi3). It has
every public function of the ctypes layer, with the same names, parameter names, f64 and f32
forms, status codes and error classes. Slice inputs go through the buffer protocol (an
`array.array` or `memoryview` of the lane type is read directly; other items are converted
one by one, as in the ctypes layer); there is no numpy dependency. The math runs with the
GIL released. When `_native_pyo3` is in the package, `import pyrmathastroobs` uses it and
`pyrmathastroobs.BACKEND` is `"pyo3"`; else the package uses ctypes and `BACKEND` is `"ctypes"`.
With the pyo3 module, `__version__` is the installed distribution version (`"unknown"` in a
checkout). `python/tests/test_bdd_pyo3_parity.py` checks the parity.

## Call overhead

One scalar call, measured with `timeit` (best of 5 runs of 200000 calls, CPython 3.14, Linux
x86_64, release build). The pyo3 module is about 20 times faster per call than ctypes, because
ctypes converts each argument and builds the output pointers in Python:

| call | pyo3 | ctypes |
| --- | --- | --- |
| `airmass_plane_parallel(0.5)` | 338 ns | 6295 ns |
| `signal_to_noise` (6 arguments) | 353 ns | 9451 ns |

Both layers return the same bits; the difference is only the call cost.

## Why ctypes

ctypes calls the existing C ABI without a Python extension or a second copy of
the formulas. The Rust core computes every result. The package declares argument
and result types, owns each output buffer, and converts C status codes to Python
exceptions. See [the C guide](c-api.md) for the ABI and input domains.

## Setup

From the repository root, build the shared library and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-astro-obs-capi
PYTHONPATH=python python3 python/examples/example.py
```

In a checkout without `_lib/`, the default library is
`target/release/libricemath_astro_obs_capi.so` on Linux, `libricemath_astro_obs_capi.dylib` on macOS,
or `ricemath_astro_obs_capi.dll` on Windows. To use another build, set
`RICEMATH_ASTRO_OBS_LIB` to the shared library path before importing the package:

```sh
PYTHONPATH=python RICEMATH_ASTRO_OBS_LIB=/absolute/path/libricemath_astro_obs_capi.so python3 python/examples/example.py
```

`PYTHONPATH` locates the Python package; `RICEMATH_ASTRO_OBS_LIB` selects the
native library. A missing file raises `LibraryNotFoundError` at import time.

## API

Every computing function has two versions: the plain name calls f64, and `_f32`
calls f32. Inputs and results use Python `float`; the f32 version rounds inputs
to C float and widens results exactly to Python float. Angles are radians.
Lengths and CCD rates follow the [C function units](c-api.md#functions-and-units).
Calls accept positional or keyword arguments with the parameter names below.
The user passes no output pointer, length argument, or detail pointer.
`langley_fit` accepts two sequences; `magnitude_total` accepts one sequence.
The binding creates C arrays and passes their lengths for these calls.

The table lists every computing name in `__all__`, including each f32 variant.
The parameter list applies to both versions in a row. Each scalar result is a
`float`; both Langley versions return the immutable `LineFit` dataclass.

| Python names | C functions | Parameters | Python result |
|---|---|---|---|
| `airmass_plane_parallel`, `airmass_plane_parallel_f32` | `rm_astroobs_airmass_plane_parallel`, `rm_astroobs_airmass_plane_parallel_f32` | `zenith` | `float` |
| `airmass_spherical`, `airmass_spherical_f32` | `rm_astroobs_airmass_spherical`, `rm_astroobs_airmass_spherical_f32` | `zenith, radius_ratio` | `float` |
| `airmass_exponential`, `airmass_exponential_f32` | `rm_astroobs_airmass_exponential`, `rm_astroobs_airmass_exponential_f32` | `zenith, radius_ratio` | `float` |
| `airmass_young_irvine`, `airmass_young_irvine_f32` | `rm_astroobs_airmass_young_irvine`, `rm_astroobs_airmass_young_irvine_f32` | `zenith` | `float` |
| `airmass_hardie`, `airmass_hardie_f32` | `rm_astroobs_airmass_hardie`, `rm_astroobs_airmass_hardie_f32` | `zenith` | `float` |
| `airmass_rozenberg`, `airmass_rozenberg_f32` | `rm_astroobs_airmass_rozenberg`, `rm_astroobs_airmass_rozenberg_f32` | `zenith` | `float` |
| `airmass_kasten_young`, `airmass_kasten_young_f32` | `rm_astroobs_airmass_kasten_young`, `rm_astroobs_airmass_kasten_young_f32` | `zenith` | `float` |
| `airmass_young`, `airmass_young_f32` | `rm_astroobs_airmass_young`, `rm_astroobs_airmass_young_f32` | `zenith` | `float` |
| `airmass_pickering`, `airmass_pickering_f32` | `rm_astroobs_airmass_pickering`, `rm_astroobs_airmass_pickering_f32` | `zenith` | `float` |
| `observed_magnitude`, `observed_magnitude_f32` | `rm_astroobs_observed_magnitude`, `rm_astroobs_observed_magnitude_f32` | `magnitude, coefficient, airmass` | `float` |
| `extra_atmospheric_magnitude`, `extra_atmospheric_magnitude_f32` | `rm_astroobs_extra_atmospheric_magnitude`, `rm_astroobs_extra_atmospheric_magnitude_f32` | `magnitude, coefficient, airmass` | `float` |
| `transmission`, `transmission_f32` | `rm_astroobs_transmission`, `rm_astroobs_transmission_f32` | `optical_depth, airmass` | `float` |
| `extinction_from_optical_depth`, `extinction_from_optical_depth_f32` | `rm_astroobs_extinction_from_optical_depth`, `rm_astroobs_extinction_from_optical_depth_f32` | `optical_depth` | `float` |
| `optical_depth_from_extinction`, `optical_depth_from_extinction_f32` | `rm_astroobs_optical_depth_from_extinction`, `rm_astroobs_optical_depth_from_extinction_f32` | `coefficient` | `float` |
| `langley_fit`, `langley_fit_f32` | `rm_astroobs_langley_fit`, `rm_astroobs_langley_fit_f32` | `airmass, magnitude` | `LineFit` |
| `optical_depth_power_law`, `optical_depth_power_law_f32` | `rm_astroobs_optical_depth_power_law`, `rm_astroobs_optical_depth_power_law_f32` | `tau_ref, wavelength, wavelength_ref, exponent` | `float` |
| `angstrom_exponent`, `angstrom_exponent_f32` | `rm_astroobs_angstrom_exponent`, `rm_astroobs_angstrom_exponent_f32` | `tau_1, wavelength_1, tau_2, wavelength_2` | `float` |
| `rayleigh_optical_depth`, `rayleigh_optical_depth_f32` | `rm_astroobs_rayleigh_optical_depth`, `rm_astroobs_rayleigh_optical_depth_f32` | `tau_ref, wavelength, wavelength_ref, pressure, pressure_ref` | `float` |
| `ab_magnitude`, `ab_magnitude_f32` | `rm_astroobs_ab_magnitude`, `rm_astroobs_ab_magnitude_f32` | `flux_density` | `float` |
| `flux_density_from_ab`, `flux_density_from_ab_f32` | `rm_astroobs_flux_density_from_ab`, `rm_astroobs_flux_density_from_ab_f32` | `magnitude` | `float` |
| `st_magnitude`, `st_magnitude_f32` | `rm_astroobs_st_magnitude`, `rm_astroobs_st_magnitude_f32` | `flux_density` | `float` |
| `flux_density_from_st`, `flux_density_from_st_f32` | `rm_astroobs_flux_density_from_st`, `rm_astroobs_flux_density_from_st_f32` | `magnitude` | `float` |
| `flux_nu_from_lambda`, `flux_nu_from_lambda_f32` | `rm_astroobs_flux_nu_from_lambda`, `rm_astroobs_flux_nu_from_lambda_f32` | `flux_density, wavelength` | `float` |
| `flux_lambda_from_nu`, `flux_lambda_from_nu_f32` | `rm_astroobs_flux_lambda_from_nu`, `rm_astroobs_flux_lambda_from_nu_f32` | `flux_density, wavelength` | `float` |
| `zenith_distance`, `zenith_distance_f32` | `rm_astroobs_zenith_distance`, `rm_astroobs_zenith_distance_f32` | `hour_angle, declination, latitude` | `float` |
| `parallactic_angle`, `parallactic_angle_f32` | `rm_astroobs_parallactic_angle`, `rm_astroobs_parallactic_angle_f32` | `hour_angle, declination, latitude` | `float` |
| `hour_angle_at_zenith_distance`, `hour_angle_at_zenith_distance_f32` | `rm_astroobs_hour_angle_at_zenith_distance`, `rm_astroobs_hour_angle_at_zenith_distance_f32` | `zenith, declination, latitude` | `float` |
| `zenith_distance_rate`, `zenith_distance_rate_f32` | `rm_astroobs_zenith_distance_rate`, `rm_astroobs_zenith_distance_rate_f32` | `hour_angle, declination, latitude` | `float` |
| `parallactic_angle_rate`, `parallactic_angle_rate_f32` | `rm_astroobs_parallactic_angle_rate`, `rm_astroobs_parallactic_angle_rate_f32` | `hour_angle, declination, latitude` | `float` |
| `magnitude_from_flux_ratio`, `magnitude_from_flux_ratio_f32` | `rm_astroobs_magnitude_from_flux_ratio`, `rm_astroobs_magnitude_from_flux_ratio_f32` | `ratio` | `float` |
| `flux_ratio_from_magnitude`, `flux_ratio_from_magnitude_f32` | `rm_astroobs_flux_ratio_from_magnitude`, `rm_astroobs_flux_ratio_from_magnitude_f32` | `magnitude_difference` | `float` |
| `magnitude_sum`, `magnitude_sum_f32` | `rm_astroobs_magnitude_sum`, `rm_astroobs_magnitude_sum_f32` | `magnitude_1, magnitude_2` | `float` |
| `distance_modulus`, `distance_modulus_f32` | `rm_astroobs_distance_modulus`, `rm_astroobs_distance_modulus_f32` | `distance_pc` | `float` |
| `distance_from_modulus`, `distance_from_modulus_f32` | `rm_astroobs_distance_from_modulus`, `rm_astroobs_distance_from_modulus_f32` | `modulus` | `float` |
| `absolute_magnitude`, `absolute_magnitude_f32` | `rm_astroobs_absolute_magnitude`, `rm_astroobs_absolute_magnitude_f32` | `magnitude, distance_pc` | `float` |
| `magnitude_per_pixel`, `magnitude_per_pixel_f32` | `rm_astroobs_magnitude_per_pixel`, `rm_astroobs_magnitude_per_pixel_f32` | `surface_brightness, pixel_area` | `float` |
| `count_rate`, `count_rate_f32` | `rm_astroobs_count_rate`, `rm_astroobs_count_rate_f32` | `magnitude, zero_point` | `float` |
| `magnitude_total`, `magnitude_total_f32` | `rm_astroobs_magnitude_total`, `rm_astroobs_magnitude_total_f32` | `magnitudes` | `float` |
| `surface_brightness`, `surface_brightness_f32` | `rm_astroobs_surface_brightness`, `rm_astroobs_surface_brightness_f32` | `magnitude, pixel_area` | `float` |
| `apparent_magnitude`, `apparent_magnitude_f32` | `rm_astroobs_apparent_magnitude`, `rm_astroobs_apparent_magnitude_f32` | `absolute, distance_pc` | `float` |
| `magnitude_error_from_snr`, `magnitude_error_from_snr_f32` | `rm_astroobs_magnitude_error_from_snr`, `rm_astroobs_magnitude_error_from_snr_f32` | `snr` | `float` |
| `plate_scale`, `plate_scale_f32` | `rm_astroobs_plate_scale`, `rm_astroobs_plate_scale_f32` | `focal_length` | `float` |
| `angular_size`, `angular_size_f32` | `rm_astroobs_angular_size`, `rm_astroobs_angular_size_f32` | `size, focal_length` | `float` |
| `size_from_angle`, `size_from_angle_f32` | `rm_astroobs_size_from_angle`, `rm_astroobs_size_from_angle_f32` | `angle, focal_length` | `float` |
| `focal_plane_angle`, `focal_plane_angle_f32` | `rm_astroobs_focal_plane_angle`, `rm_astroobs_focal_plane_angle_f32` | `offset, focal_length` | `float` |
| `focal_plane_offset`, `focal_plane_offset_f32` | `rm_astroobs_focal_plane_offset`, `rm_astroobs_focal_plane_offset_f32` | `angle, focal_length` | `float` |
| `diffraction_limit`, `diffraction_limit_f32` | `rm_astroobs_diffraction_limit`, `rm_astroobs_diffraction_limit_f32` | `wavelength, aperture` | `float` |
| `dawes_limit`, `dawes_limit_f32` | `rm_astroobs_dawes_limit`, `rm_astroobs_dawes_limit_f32` | `aperture` | `float` |
| `seeing_fwhm_fried`, `seeing_fwhm_fried_f32` | `rm_astroobs_seeing_fwhm_fried`, `rm_astroobs_seeing_fwhm_fried_f32` | `wavelength, r0` | `float` |
| `seeing_fwhm_power`, `seeing_fwhm_power_f32` | `rm_astroobs_seeing_fwhm_power`, `rm_astroobs_seeing_fwhm_power_f32` | `fwhm_ref, wavelength, reference_wavelength` | `float` |
| `refraction_from_apparent`, `refraction_from_apparent_f32` | `rm_astroobs_refraction_from_apparent`, `rm_astroobs_refraction_from_apparent_f32` | `apparent_zenith, index` | `float` |
| `refraction_from_true`, `refraction_from_true_f32` | `rm_astroobs_refraction_from_true`, `rm_astroobs_refraction_from_true_f32` | `true_zenith, index` | `float` |
| `differential_refraction`, `differential_refraction_f32` | `rm_astroobs_differential_refraction`, `rm_astroobs_differential_refraction_f32` | `true_zenith, index_1, index_2` | `float` |
| `refraction_tan_series`, `refraction_tan_series_f32` | `rm_astroobs_refraction_tan_series`, `rm_astroobs_refraction_tan_series_f32` | `apparent_zenith, a, b` | `float` |
| `refraction_shell_from_apparent`, `refraction_shell_from_apparent_f32` | `rm_astroobs_refraction_shell_from_apparent`, `rm_astroobs_refraction_shell_from_apparent_f32` | `apparent_zenith, index, radius_ratio` | `float` |
| `refraction_shell_from_true`, `refraction_shell_from_true_f32` | `rm_astroobs_refraction_shell_from_true`, `rm_astroobs_refraction_shell_from_true_f32` | `true_zenith, index, radius_ratio` | `float` |
| `signal_to_noise`, `signal_to_noise_f32` | `rm_astroobs_signal_to_noise`, `rm_astroobs_signal_to_noise_f32` | `source_rate, sky_rate, dark_rate, read_noise, pixels, exposure` | `float` |
| `exposure_time`, `exposure_time_f32` | `rm_astroobs_exposure_time`, `rm_astroobs_exposure_time_f32` | `snr, source_rate, sky_rate, dark_rate, read_noise, pixels` | `float` |
| `limiting_source_rate`, `limiting_source_rate_f32` | `rm_astroobs_limiting_source_rate`, `rm_astroobs_limiting_source_rate_f32` | `snr, exposure, sky_rate, dark_rate, read_noise, pixels` | `float` |
| `signal_to_noise_ccd`, `signal_to_noise_ccd_f32` | `rm_astroobs_signal_to_noise_ccd`, `rm_astroobs_signal_to_noise_ccd_f32` | `source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure` | `float` |
| `exposure_time_ccd`, `exposure_time_ccd_f32` | `rm_astroobs_exposure_time_ccd`, `rm_astroobs_exposure_time_ccd_f32` | `snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels` | `float` |
| `limiting_source_rate_ccd`, `limiting_source_rate_ccd_f32` | `rm_astroobs_limiting_source_rate_ccd`, `rm_astroobs_limiting_source_rate_ccd_f32` | `snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels` | `float` |

The remaining public names describe results and failures:

| Python name | C equivalent | Meaning |
|---|---|---|
| `LineFit` | `rm_astroobs_line_fit`, `rm_astroobs_line_fit_f32` | Frozen dataclass with `slope: float` and `intercept: float`; magnitude = intercept + slope * airmass. |
| `Kind` | `rm_astroobs_error_kind` | IntEnum: OK=0, INVALID_INPUT=1, NO_VALUE=2, NULL_POINTER=3, PANIC=4, UNKNOWN_ERROR=5. |
| `AstroObsError` | Nonzero C status and `rm_astroobs_error_detail` | Base class of native-call errors. |
| `InvalidInputError` | Kind 1 | Also a `ValueError`; an input violates its domain. |
| `NoValueError` | Kind 2 | Also an `ArithmeticError`; valid inputs have no finite result. |
| `NullPointerError` | Kind 3 | A required C pointer was null. |
| `PanicError` | Kind 4 | The C boundary caught an unwinding panic. |
| `UnknownError` | Other nonzero kinds | Unrecognized native status. |
| `NearLimitWarning` | No C call | A `UserWarning` raised when an uncertain input lies within two deviations of a branch limit; the result is still returned. |
| `LibraryNotFoundError` | No C call | An `OSError` raised when the selected shared library file is absent. |

Every `AstroObsError` copies the detail of its own call and has these fields:

| Field | Python type | Meaning |
|---|---|---|
| status | int | Full C status code; zero means success and is never raised. |
| kind | int | Low-byte kind, from `rm_astroobs_error_kind`. |
| kind_name | str | ASCII kind name, from `rm_astroobs_error_kind_name`. |
| name | str | Core input name from C `field`; empty when absent. |
| reason | str | Native error reason, decoded as UTF-8. |
| position | int or None | Zero-based C argument position encoded in status, when present. |
| expected, found, index | int or None | Numeric details, present only when the corresponding C `set` bit is set. |
| expected_value, found_value | float or None | Floating details, present only when their C `set` bits are set. |
| `ozone_column_from_dobson` | `rm_astroobs_ozone_column_from_dobson` |
| `ozone_column_from_dobson_f32` | `rm_astroobs_ozone_column_from_dobson_f32` |
| `ozone_optical_depth` | `rm_astroobs_ozone_optical_depth` |
| `ozone_optical_depth_f32` | `rm_astroobs_ozone_optical_depth_f32` |
| `ozone_extinction_magnitude` | `rm_astroobs_ozone_extinction_magnitude` |
| `ozone_extinction_magnitude_f32` | `rm_astroobs_ozone_extinction_magnitude_f32` |
| `ozone_cross_section_interpolated` | `rm_astroobs_ozone_cross_section_interpolated` |
| `ozone_cross_section_interpolated_f32` | `rm_astroobs_ozone_cross_section_interpolated_f32` |
| `ozone_optical_depth_from_table` | `rm_astroobs_ozone_optical_depth_from_table` |
| `ozone_optical_depth_from_table_f32` | `rm_astroobs_ozone_optical_depth_from_table_f32` |
| `dust_extinction_ratio` | `rm_astroobs_dust_extinction_ratio` |
| `dust_extinction_coefficient` | `rm_astroobs_dust_extinction_coefficient` |
| `dust_extinction_magnitude` | `rm_astroobs_dust_extinction_magnitude` |
| `flux_corrected_for_extinction` | `rm_astroobs_flux_corrected_for_extinction` |
| `colour_excess_from_line_ratio` | `rm_astroobs_colour_excess_from_line_ratio` |
| `stellar_colour_excess` | `rm_astroobs_stellar_colour_excess` |
| `air_refractivity` | `rm_astroobs_air_refractivity` |
| `air_wavelength_from_vacuum` | `rm_astroobs_air_wavelength_from_vacuum` |
| `vacuum_wavelength_from_air` | `rm_astroobs_vacuum_wavelength_from_air` |
| `velocity_from_redshift` | `rm_astroobs_velocity_from_redshift` |
| `redshift_from_velocity` | `rm_astroobs_redshift_from_velocity` |
| `velocity_from_wavelength` | `rm_astroobs_velocity_from_wavelength` |
| `line_width_km_s` | `rm_astroobs_line_width_km_s` |
| `line_width_intrinsic` | `rm_astroobs_line_width_intrinsic` |
| `k_correction_power_law` | `rm_astroobs_k_correction_power_law` |
| `log10_nu_l_nu` | `rm_astroobs_log10_nu_l_nu` |

Argument binding can also raise Python `TypeError`, for example for a missing
required argument. See [C error details](c-api.md) for status and detail layout.

## Threads

The C library has no state between calls. Each Python call creates its own
output storage and detail struct. ctypes.CDLL releases the Python interpreter
lock during native calls, so threads can execute those calls concurrently.
Do not mutate a caller-owned input sequence while another thread copies it.

`python/tests/test_threads.py::test_threads_equal_serial_bits_and_errors` uses
`ThreadPoolExecutor(max_workers=8)` to run every R-line argument set four times,
in both precisions. It compares each value bit for bit with a serial run and
compares each error class, status, and name. The test must finish within 20 seconds.

## Equal bits

The binding adds no floating-point formulas. Its results equal the Rust core
bits at the chosen precision, including signed zero. An f32 result is widened
exactly to Python float; it need not equal the corresponding f64 calculation.
`python/tests/test_replay.py` checks every native fixture outcome, including
both `LineFit` fields and error statuses and input names.

To reproduce the replay and example tests without regenerating fixtures:

```sh
mkdir -p target/python
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-astro-obs-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python RICEMATH_ASTRO_OBS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q python/tests
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
```

## Example

Run [python/examples/example.py](../python/examples/example.py) with the setup
command above. It calls spherical and exponential airmass, refraction, Langley
fit, AB magnitude, exposure time, f32 airmass, and an invalid radius ratio.
The example imports only `sys` and the package and writes with `sys.stdout.write`.
`python/tests/test_example.py` runs it in a subprocess, compares its output with
this block, and compares this block with the C example in [docs/c-api.md](c-api.md).
The same test checks the required guide sections and every `__all__` table name.

<!-- expected output of python/examples/example.py -->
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

## Same names with measured values

Every function that takes real numbers also takes a measured value in place of a
number, with the same name and the same order of arguments. A measured value has
a number `nominal`, a number `std_dev`, and `-`, `+` and `*` that work with plain
numbers. The call `airmass_spherical(1.2, 758.0)` and the call
`airmass_spherical(Measured(1.2, 0.001), 758.0)` sit side by side in the
[README of the package](../python/README.md#same-names-with-measured-values),
with output.

Plain calls do not change: a call with plain numbers gives the same `float` with
the same bits, and the binding does not look at `nominal` or `std_dev` for it.
A measured result has the plain `nominal` bits. A shared measured input keeps its
correlation when the type gives `covariance(other)`. The binding raises its error
classes for an invalid input and `NearLimitWarning` near a limit or a corner. The
four functions that take sequences do not take measured values.

## Ozone

### ozone_column_from_dobson

`ozone_column_from_dobson(dobson)`

**Inputs:** Dobson units, finite and nonnegative.

**Result:** Molecules per square centimetre.

**Errors:** `InvalidInputError` for inputs outside the domain; `NoValueError` for a result that is not finite. Table calls do not extrapolate.

**Example:** `a.ozone_column_from_dobson(1.0)` gives `2.686780111798444e+16`. Add `_f32` to the function name for single precision.

### ozone_optical_depth

`ozone_optical_depth(cross_section, dobson)`

**Inputs:** Cross section in cm² per molecule and column in Dobson units; finite and nonnegative.

**Result:** Dimensionless optical depth.

**Errors:** `InvalidInputError` for inputs outside the domain; `NoValueError` for a result that is not finite. Table calls do not extrapolate.

**Example:** `a.ozone_optical_depth(3e-21, 300.0)` gives `0.024181021006185997`. Add `_f32` to the function name for single precision.

### ozone_extinction_magnitude

`ozone_extinction_magnitude(optical_depth, airmass)`

**Inputs:** Dimensionless optical depth and airmass, finite and nonnegative.

**Result:** Extinction in magnitudes.

**Errors:** `InvalidInputError` for inputs outside the domain; `NoValueError` for a result that is not finite. Table calls do not extrapolate.

**Example:** `a.ozone_extinction_magnitude(0.1, 2.0)` gives `0.21714724095162594`. Add `_f32` to the function name for single precision.

### ozone_cross_section_interpolated

`ozone_cross_section_interpolated(wavelengths, cross_sections, wavelength)`

**Inputs:** Two arrays with at least two entries and equal lengths. Wavelengths are finite, positive and strictly increasing. Cross sections are finite and nonnegative in cm² per molecule. The query uses the same wavelength unit and lies inside the table.

**Result:** Cross section in cm² per molecule.

**Errors:** `InvalidInputError` for inputs outside the domain; `NoValueError` for a result that is not finite. Table calls do not extrapolate.

**Example:** `a.ozone_cross_section_interpolated([500, 600], [2e-21, 4e-21], 550)` gives `2.9999999999999995e-21`. Add `_f32` to the function name for single precision.

### ozone_optical_depth_from_table

`ozone_optical_depth_from_table(wavelengths, cross_sections, wavelength, dobson)`

**Inputs:** The same table and query as ozone_cross_section_interpolated, with a finite nonnegative column in Dobson units.

**Result:** Dimensionless optical depth.

**Errors:** `InvalidInputError` for inputs outside the domain; `NoValueError` for a result that is not finite. Table calls do not extrapolate.

**Example:** `a.ozone_optical_depth_from_table([500, 600], [2e-21, 4e-21], 550, 300)` gives `0.024181021006185993`. Add `_f32` to the function name for single precision.

