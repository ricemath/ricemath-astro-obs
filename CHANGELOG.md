# Changelog

## Unreleased

- Python package `python/ricemath_astro_obs` using ctypes, equal-bit replay and thread tests, a checked example and `docs/python.md` (not published; no wheel).

- C library `capi/` (static and shared, 39 functions in f64 and f32, stateless status codes and caller-owned error details; generated header `capi/include/ricemath_astroobs.h`; not published).
- WebAssembly module `wasm/` with a JavaScript wrapper, types, a Node example and `docs/wasm.md` (not published).

## 0.1.0 (not yet published)

- All 39 functions below support `f32` and `f64`, with `no_std`, no allocation and math through `libm`.
- Shared API: sealed `Float` trait, `Error` input checks and `LineFit`.
- `airmass`: `airmass_plane_parallel`, `airmass_spherical`.
- `chapman`: `airmass_exponential`.
- `extinction`: `observed_magnitude`, `extra_atmospheric_magnitude`, `transmission`, `extinction_from_optical_depth`, `optical_depth_from_extinction`, `langley_fit`.
- `fluxdensity`: `ab_magnitude`, `flux_density_from_ab`, `st_magnitude`, `flux_density_from_st`, `flux_nu_from_lambda`, `flux_lambda_from_nu`.
- `horizon`: `zenith_distance`, `parallactic_angle`, `hour_angle_at_zenith_distance`.
- `magnitude`: `magnitude_from_flux_ratio`, `flux_ratio_from_magnitude`, `magnitude_sum`, `distance_modulus`, `distance_from_modulus`, `absolute_magnitude`, `magnitude_per_pixel`, `count_rate`.
- `platescale`: `plate_scale`, `angular_size`, `size_from_angle`, `focal_plane_angle`, `focal_plane_offset`, `diffraction_limit`.
- `refraction`: `refraction_from_apparent`, `refraction_from_true`, `differential_refraction`, `refraction_tan_series`.
- `snr`: `signal_to_noise`, `exposure_time`, `limiting_source_rate`.
- [Validation report](docs/validation-report.json): route O worst condition-scaled errors for every
  function and both types, with fixture, error and route X row counts. The gate checks its output.
- Validation includes independent mpmath routes, numpy/scipy checks and Rust property tests.
- Release metadata, README function table and owner release checklist; publication remains disabled.
