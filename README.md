# ricemath-astro-obs

This crate calculates observational astronomy values in Rust.
It gives airmass, Snell refraction, Bouguer extinction, AB and ST magnitudes, CCD signal-to-noise ratio and telescope plate scale.
It is for engineers and scientists.
Each function uses a standard relation of spherical astronomy, photometry or geometrical optics, and fixtures from mpmath at 60 digits check it.

- `no_std`: the `std` feature is the default, and you can turn it off.
- No allocation.
- No unsafe code (`#![forbid(unsafe_code)]`).
- Each function accepts `f32` or `f64`.
- Same bits on every platform: all transcendental math goes through `libm`.
- Each function returns `Result<T, Error>`.

## Install

```sh
cargo add ricemath-astro-obs
```

Or add this line to the `[dependencies]` section of `Cargo.toml`:

```toml
ricemath-astro-obs = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

For JavaScript (Node 22 or later), install the npm package. See [docs/wasm.md](docs/wasm.md).

```sh
npm install @ricemath/astro-obs
```

## Example

This example calculates airmass and the observed magnitude with Bouguer's law:

```rust
use ricemath_astro_obs::{airmass_plane_parallel, airmass_spherical, observed_magnitude};
let zenith = 1.2_f64; // radians
let radius_ratio = 6371.0 / 8.4; // planet radius / atmosphere height
let flat = airmass_plane_parallel(zenith)?;
let spherical = airmass_spherical(zenith, radius_ratio)?;
let outside = 12.0; // magnitude above the atmosphere
let coefficient = 0.2; // magnitudes per unit airmass
let observed = observed_magnitude(outside, coefficient, spherical)?;
assert!(spherical < flat && observed > outside);
Ok::<(), ricemath_astro_obs::Error>(())
```

The test [tests/doc_examples.rs](tests/doc_examples.rs) runs this block.
The example inputs show the API. They are not atmospheric calibration data.

## What you can calculate

- [Calculate airmass with plane-parallel, spherical and Chapman models](docs/guide/airmass-from-zenith-distance.md).
- [Calculate Snell refraction and differential refraction](docs/guide/refraction-from-refractive-index.md).
- [Correct atmospheric extinction and fit a Langley line](docs/guide/extinction-and-langley-fit.md).
- [Convert magnitudes, flux ratios, distances and surface brightness](docs/guide/magnitudes-flux-ratios-and-distances.md).
- [Convert AB and ST magnitudes to flux density](docs/guide/ab-st-magnitudes-and-flux-density.md).
- [Calculate CCD signal-to-noise ratio and exposure time](docs/guide/ccd-signal-to-noise-and-exposure-time.md).
- [Calculate telescope plate scale, field angles and diffraction limits](docs/guide/plate-scale-and-diffraction-limit.md).
- [Calculate zenith distance, parallactic angle and hour angle](docs/guide/zenith-distance-and-parallactic-angle.md).

The [guide index](docs/guide/index.md) maps common questions to these pages.
The function index below and the module rustdoc describe the API.

## Function index

All 39 functions below are re-exported at the crate root in [src/lib.rs](src/lib.rs).
Each returns `Result<T, Error>`, except `langley_fit`, which returns `Result<LineFit<T>, Error>`.
Angles are radians, magnitudes are mag, airmass and ratios are dimensionless.
For focal-plane geometry, use the same length unit for all lengths; for diffraction, wavelength and aperture must share a length unit.
For CCD calculations, choose one time unit: source rate is total electrons/time, sky and dark rates are electrons/pixel/time, read noise is electrons/pixel, and pixels is a count.
Here `f_lambda` means erg s^-1 cm^-2 Å^-1, and `f_nu` means Jy.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `airmass_plane_parallel` | Airmass (ratio) | Zenith (rad) | Plane-parallel secant; excludes the horizon. |
| `airmass_spherical` | Airmass (ratio) | Zenith (rad), planet radius / shell height (ratio) | Homogeneous spherical shell; includes the horizon. |
| `airmass_exponential` | Airmass (ratio) | Zenith (rad), planet radius / scale height (ratio) | Chapman integral for an exponential spherical atmosphere. |
| `refraction_from_apparent` | True minus apparent zenith distance (rad) | Apparent zenith (rad), refractive index (ratio) | Snell's law; a ray may have no solution. |
| `refraction_from_true` | True minus apparent zenith distance (rad) | True zenith (rad), refractive index (ratio) | Snell's law in the reverse direction. |
| `differential_refraction` | Apparent zenith 1 minus apparent zenith 2 (rad) | True zenith (rad), two indices (ratios) | Positive when index 2 is larger. |
| `refraction_tan_series` | Refraction (rad) | Apparent zenith (rad), coefficients a and b (rad) | Caller supplies a tan(z) + b tan³(z). |
| `observed_magnitude` | Observed magnitude (mag) | Outside magnitude (mag), extinction (mag/airmass), airmass (ratio) | Bouguer's law: add extinction. |
| `extra_atmospheric_magnitude` | Outside-atmosphere magnitude (mag) | Observed magnitude (mag), extinction (mag/airmass), airmass (ratio) | Subtract extinction. |
| `transmission` | Transmitted fraction (ratio) | Optical depth per unit airmass (ratio), airmass (ratio) | Exponential attenuation. |
| `extinction_from_optical_depth` | Extinction coefficient (mag/airmass) | Optical depth per unit airmass (ratio) | Accepts either sign. |
| `optical_depth_from_extinction` | Optical depth per unit airmass (ratio) | Extinction coefficient (mag/airmass) | Accepts either sign. |
| `langley_fit` | Slope (mag/airmass), intercept (mag) | Airmass slice (ratios), magnitude slice (mag) | Two-pass least squares; returns `LineFit`. |
| `magnitude_from_flux_ratio` | Magnitude difference (mag) | Flux ratio (ratio) | Positive flux ratio required. |
| `flux_ratio_from_magnitude` | Flux ratio (ratio) | Magnitude difference (mag) | Inverse of magnitude difference. |
| `magnitude_sum` | Combined magnitude (mag) | Two magnitudes (mag) | Adds source fluxes using a stable logarithmic form. |
| `distance_modulus` | Distance modulus (mag) | Distance (pc) | Positive distance required. |
| `distance_from_modulus` | Distance (pc) | Distance modulus (mag) | Inverse of distance modulus. |
| `absolute_magnitude` | Absolute magnitude (mag) | Apparent magnitude (mag), distance (pc) | Subtracts the distance modulus. |
| `magnitude_per_pixel` | Magnitude in one pixel (mag) | Surface brightness (mag/arcsec²), pixel area (arcsec²) | Area and surface brightness must use matching solid-angle units. |
| `count_rate` | Count rate (counts/time) | Magnitude, instrument zero point (mag) | Zero point is the magnitude giving one count per time unit. |
| `ab_magnitude` | AB magnitude (mag) | f_nu (Jy) | Oke and Gunn AB definition. |
| `flux_density_from_ab` | f_nu (Jy) | AB magnitude (mag) | Inverse AB conversion. |
| `st_magnitude` | ST magnitude (mag) | f_lambda (erg s^-1 cm^-2 Å^-1) | ST definition. |
| `flux_density_from_st` | f_lambda (erg s^-1 cm^-2 Å^-1) | ST magnitude (mag) | Inverse ST conversion. |
| `flux_nu_from_lambda` | f_nu (Jy) | f_lambda (erg s^-1 cm^-2 Å^-1), wavelength (Å) | Signed flux is allowed; wavelength must be positive. |
| `flux_lambda_from_nu` | f_lambda (erg s^-1 cm^-2 Å^-1) | f_nu (Jy), wavelength (Å) | Signed flux is allowed; wavelength must be positive. |
| `signal_to_noise` | CCD signal-to-noise ratio (dimensionless) | Source, sky, dark rates; read noise; pixels; exposure (time) | Uses the CCD units defined above; variance must be nonzero. |
| `exposure_time` | Exposure (chosen time unit) | Target SNR (ratio), source, sky, dark rates; read noise; pixels | Quadratic inverse; source rate must be positive. |
| `limiting_source_rate` | Source rate (electrons/time) | Target SNR (ratio), exposure (time), sky, dark rates; read noise; pixels | Quadratic inverse of the CCD equation. |
| `plate_scale` | Central plate scale (rad/length unit) | Focal length (length) | Reciprocal focal length. |
| `angular_size` | Full angular size (rad) | Full size, focal length (same length unit) | Exact centered focal-plane geometry. |
| `size_from_angle` | Full size (length unit of focal length) | Full angle (rad), focal length (length) | Inverse of `angular_size`. |
| `focal_plane_angle` | Signed field angle (rad) | Offset, focal length (same length unit) | Gnomonic projection. |
| `focal_plane_offset` | Signed offset (length unit of focal length) | Field angle (rad), focal length (length) | Inverse gnomonic projection. |
| `diffraction_limit` | First dark-ring angle (rad) | Wavelength, aperture diameter (same length unit) | Airy pattern of a clear circular aperture. |
| `zenith_distance` | Zenith distance (rad) | Hour angle, declination, latitude (rad) | Haversine form near the zenith. |
| `parallactic_angle` | Parallactic angle (rad) | Hour angle, declination, latitude (rad) | From north celestial pole toward zenith; west-positive. |
| `hour_angle_at_zenith_distance` | Nonnegative hour angle (rad) | Zenith distance, declination, latitude (rad) | The two crossings have opposite hour angles. |

## Errors, input rules and float types

The non-exhaustive root type `Error` implements `Display` and `core::error::Error`.
`Error::InvalidInput { name, reason }` identifies a non-finite input or a violated domain rule.
Inputs are checked in argument order. `Error::NoValue { reason }` means valid inputs have no finite result, including overflow.
Underflow may return zero; the fixtures omit results below the smallest normal value.

- Airmass zenith distances are in [0, π/2], excluding π/2 for the plane-parallel model. Radius ratios must be positive and at most `T::MAX / 4`.
- Snell indices must be at least one. Refraction zenith distances are in [0, π/2], excluding π/2 for the tangent series. An apparent ray with n sin(z) > 1 gives `NoValue`.
- Scalar airmass in extinction functions is nonnegative. Transmission also requires nonnegative optical depth; extinction conversions allow either sign. Langley slices must have equal lengths and at least two finite points; identical airmasses give `NoValue`.
- Magnitude flux ratios, distances and pixel areas must be positive. AB/ST logarithms require positive flux; flux-density conversions allow signed flux and require positive wavelength.
- CCD sky and dark rates and read noise are nonnegative. Source rate is nonnegative for SNR and positive for exposure time. Target SNR, pixels and exposure are positive; zero variance gives `NoValue`.
- Focal length, wavelength and aperture are positive; size is nonnegative. Full size angles are in [0, π), and signed offset angles have magnitude less than π/2. An Airy sine above one gives `NoValue`.
- Declination and latitude are in [−π/2, π/2]. Hour angle is finite and west-positive. The inverse zenith-distance function accepts zenith in [0, π]; an unreachable distance gives `NoValue`. Undefined parallactic angles at the zenith or celestial pole give `NoValue`.

All functions accept either `f32` or `f64` through the sealed root trait `Float`.
Choose the type with an input suffix or a type parameter, such as `airmass_spherical::<f32>`.
Angle bounds use the selected type's rounded constants.
The crate allocates nothing and uses `libm` for transcendental math.
For `no_std`, set `default-features = false` on the dependency; `std` is the default feature.

## Accuracy and validation

[The validation report](docs/validation-report.json) covers all 39 functions: f64 has 1,821 fixture rows (442 error rows, 1,352 route X rows); f32 has 1,812 (462 error rows, 1,335 route X rows).
Route O checks defining relations with mpmath at 60 digits; route S independently checks those oracle values with alternate formulas, integrals or roots during fixture generation.
Route X checks available numpy/scipy float64 values; route P tests inverses, limits, monotonicity and symmetries in the Rust tests.
The report's `worst` is abs(result − oracle) / (eps × condition scale), not relative error; each fixture supplies its own bound, and zero-scale cases must match exactly.
These measurements cover the committed fixtures; no comparison with an independent astronomy package or speed measurement is recorded in [PLAN.md](PLAN.md).

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathastroobs`). Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C: the C library itself (`capi/`). It gives the 39 functions in f64 and f32 with the same bits as the Rust result. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly: the C ABI built as a module with no imports, with a small JavaScript wrapper for Node 22 and browsers. Status: complete. Install it with `npm install @ricemath/astro-obs`. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `astroobs`, standard library only, `float32` and `float64`). Status: complete. Install: `go get ricemath.com/astro-obs@latest`. Documentation: https://pkg.go.dev/ricemath.com/astro-obs and [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::AstroObs`, with FFI::Platypus). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel, as Office.js custom functions over the WebAssembly module. Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

The `pyrmathastroobs` package uses ctypes to call the C library with f64 and f32 results.
The PyPI package is `pyrmathastroobs` (platform wheels with the C library inside); see [docs/python.md](docs/python.md) for setup and a checked example.
The Perl binding uses FFI::Platypus to call the C library; see [docs/perl.md](docs/perl.md).
- MATLAB/Octave functions use the C library through a MEX gateway; see [docs/matlab.md](docs/matlab.md).
- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows desktop, as an XLL. Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave, through one MEX gateway. Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The specs ([airmass](spec/airmass.yaml), [Chapman](spec/chapman.yaml), [refraction](spec/refraction.yaml), [extinction](spec/extinction.yaml), [magnitude](spec/magnitude.yaml), [flux density](spec/fluxdensity.yaml), [SNR](spec/snr.yaml), [plate scale](spec/platescale.yaml), [horizon](spec/horizon.yaml)), the [provenance record](PROVENANCE.md) and [NOTICE](NOTICE) record these sources:

- Chapman, S. (1931), absorption of radiation by an exponential atmosphere at grazing incidence: Chapman integral; `read: none`, locator `missing`.
- Oke, J. B. and Gunn, J. E. (1983), AB magnitude system: AB definition; `read: none`, locator `missing`.
- Howell, S. B., *Handbook of CCD Astronomy*: CCD equation; `read: none`, locator `missing`.
- Astropy (BSD-3-Clause), named by the plan: not installed or read; `read: none`, locator `missing`; no code copied.
- Standard relations of spherical astronomy, photometry and geometrical optics: `read: none`, locator `missing`.
- mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause): called for reference values only; source code not read. Specs record `read: none` for the cited numpy/scipy route X values.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml).
