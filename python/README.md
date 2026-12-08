# pyrmathastroobs

`pyrmathastroobs` calculates observational astronomy values in Python.
It gives airmass, refraction, extinction, magnitudes, CCD signal-to-noise, plate scale and horizon geometry.
It is for astronomers, engineers and scientists.
It uses standard relations of spherical astronomy, photometry and geometrical optics.

## Install

```sh
pip install pyrmathastroobs
```

Read the [install guide](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/python-notes.md).

The package needs CPython 3.11 or later (`requires-python = ">=3.11"`).
The wheels are for these platforms:

- Linux (manylinux and musllinux): x86_64 and aarch64.
- macOS 11.0 or later: x86_64 and arm64.
- Windows: x86_64 (AMD64).

A wheel has no runtime dependency. It uses only the Python standard library.

## Example

This example calculates the airmass and then the observed magnitude:

```python
import pyrmathastroobs as astro

zenith = 1.2  # zenith distance in radians
radius_ratio = 758.0  # planet radius / atmosphere height
airmass = astro.airmass_spherical(zenith, radius_ratio)
observed = astro.observed_magnitude(12.0, 0.2, airmass)  # 0.2 magnitudes per airmass
print(f"airmass: {airmass:.6f}")
print(f"observed magnitude: {observed:.6f}")
```

Output:

```text
airmass: 2.747780
observed magnitude: 12.549556
```

The example inputs show the API. They are not atmospheric calibration data.

## What you can calculate

Angles are radians.
Each function also has an `_f32` form, for example `airmass_spherical_f32`.
The [Python guide](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/python.md) gives the parameters of each function.

**Airmass**

- `airmass_plane_parallel`: plane-parallel secant model.
- `airmass_spherical`: homogeneous spherical shell.
- `airmass_exponential`: exponential spherical atmosphere.

**Refraction**

- `refraction_from_apparent`, `refraction_from_true`: Snell refraction.
- `differential_refraction`: difference between two refractive indices.
- `refraction_tan_series`: tangent series with your coefficients.
- `refraction_shell_from_apparent`, `refraction_shell_from_true`: refraction in a spherical shell.

**Extinction**

- `observed_magnitude`, `extra_atmospheric_magnitude`: add or remove extinction.
- `transmission`: transmitted fraction.
- `extinction_from_optical_depth`, `optical_depth_from_extinction`: unit conversions.
- `langley_fit`: line fit of magnitude against airmass; it returns `LineFit`.
- `optical_depth_power_law`, `angstrom_exponent`: wavelength power law.
- `rayleigh_optical_depth`: Rayleigh optical depth at a given pressure.

**Magnitudes and distances**

- `magnitude_from_flux_ratio`, `flux_ratio_from_magnitude`: flux ratios.
- `magnitude_sum`, `magnitude_total`: combined magnitude of sources.
- `distance_modulus`, `distance_from_modulus`: distances in parsec.
- `absolute_magnitude`, `apparent_magnitude`: distance corrections.
- `surface_brightness`, `magnitude_per_pixel`: extended sources.
- `count_rate`: count rate from a zero point.
- `magnitude_error_from_snr`: magnitude error.

**Flux density**

- `ab_magnitude`, `flux_density_from_ab`: AB system, flux density in Jy.
- `st_magnitude`, `flux_density_from_st`: ST system, flux density in erg s^-1 cm^-2 Å^-1.
- `flux_nu_from_lambda`, `flux_lambda_from_nu`: conversions at a wavelength in angstrom.

**CCD signal-to-noise**

- `signal_to_noise`, `exposure_time`, `limiting_source_rate`: CCD equation and its inverses.
- `signal_to_noise_ccd`, `exposure_time_ccd`, `limiting_source_rate_ccd`: forms with digitization noise and sky pixels.

Count electrons, and use one time unit for all rates and the exposure.

**Plate scale and diffraction**

- `plate_scale`: central plate scale.
- `angular_size`, `size_from_angle`: full size and full angle.
- `focal_plane_angle`, `focal_plane_offset`: signed field angle and offset.
- `diffraction_limit`: first dark ring of a circular aperture.

**Horizon geometry**

- `zenith_distance`, `parallactic_angle`: from hour angle, declination and latitude.
- `hour_angle_at_zenith_distance`: hour angle of a crossing.
- `zenith_distance_rate`, `parallactic_angle_rate`: rates of change.

## Errors and number types

A function raises an exception when it cannot give a result.

- `AstroObsError`: base class of the errors of a calculation.
- `InvalidInputError`: an input is outside its domain. It is also a `ValueError`.
- `NoValueError`: the inputs are valid, but no finite result exists. It is also an `ArithmeticError`.
- `NullPointerError`: a required pointer was null.
- `PanicError`: the library caught a panic.
- `UnknownError`: the status is of an unknown kind.
- `LibraryNotFoundError`: the C library file is absent. It is an `OSError`, not an `AstroObsError`.

An `AstroObsError` has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
It also has `expected`, `found`, `index`, `expected_value` and `found_value`.
A missing argument raises `TypeError`.

Inputs are Python numbers, for example `float` or `int`.
`langley_fit` accepts two sequences, and `magnitude_total` accepts one sequence.
The plain function names calculate in f64.
The `_f32` names round the inputs to f32 and calculate in f32.
Each scalar result is a Python `float`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/validation-report.json) covers 39 of the 53 functions, against reference values from mpmath at 60 digits.
It has 1,821 f64 fixture rows (442 error rows, 1,352 rows also compared with numpy or scipy).
It has 1,812 f32 fixture rows (462 error rows, 1,335 rows also compared with numpy or scipy).
Its `worst` value is abs(result − reference) / (eps × condition scale), not a relative error.
The report does not cover the other 14 functions.

## Rust core

This package calls the Rust crate [`ricemath-astro-obs`](https://crates.io/crates/ricemath-astro-obs).
The crate calculates every result.
The wheel calls it through the compiled pyo3 module `pyrmathastroobs._native_pyo3` (abi3).
The wheel also holds a ctypes layer.
The package uses this layer only when it cannot import the pyo3 module.
The ctypes layer then loads the C library from the path in `RICEMATH_ASTRO_OBS_LIB`.

## Licence

`MIT OR Apache-2.0`
