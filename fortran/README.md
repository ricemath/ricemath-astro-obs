# Fortran

- **Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

`fortran/src/ricemath_astro_obs.f90` is generated from `capi/include/ricemath_astroobs.h` by
`python3 -I fortran/tools/gen_fortran.py`. Each function has a generic name for both lanes (`_f64`, `_f32`).

Ozone functions: `ozone_column_from_dobson`, `ozone_optical_depth`, `ozone_extinction_magnitude`,
`ozone_cross_section_interpolated` (arrays `wavelengths`, `cross_sections`, then `wavelength`) and
`ozone_optical_depth_from_table` (the same arrays, then `wavelength`, `dobson`). Each call has the
arguments, then `out`, `status` and an optional `detail`. An invalid input gives status 1 (in the low byte)
and the name of the input in `astroobs_detail_field(detail)`.

Test: `fortran/test/ozone_replay.f90` reads `tests/data/ozone.tsv` and `ozone_f32.tsv` in place, at 16 eps
times scale, and checks the error rows.

## Example

This complete program uses the module, calls two functions and reads one error. Save it as `example.f90`.

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_astro_obs
  implicit none
  real(c_double) :: plane, sphere
  integer(c_int32_t) :: status
  type(astroobs_error_detail) :: detail

  call airmass_plane_parallel(0.0_c_double, plane, status)
  call airmass_spherical(0.5_c_double, 758.0_c_double, sphere, status)
  print '(a, f10.6)', 'plane parallel, zenith 0:   ', plane
  print '(a, f10.6)', 'spherical, zenith 0.5 rad:  ', sphere
  call airmass_plane_parallel(2.0_c_double, plane, status, detail)
  if (iand(status, 255_c_int32_t) /= astroobs_ok) then
    print '(a)', 'error in input: '//astroobs_detail_field(detail)
  end if
end program example
```

The output is:

```text
plane parallel, zenith 0:     1.000000
spherical, zenith 0.5 rad:    1.139270
error in input: zenith
```

Compile and run it (`ricemath_astro_obs.f90` is in `fortran/src/`; the C library is `libricemath_astro_obs_capi`):

```sh
gfortran -Wall -Wextra -o example fortran/src/ricemath_astro_obs.f90 example.f90 -L<folder of the C library> -lricemath_astro_obs_capi
./example
```

Test: `tests/fortran_readme_example.rs` takes the program and the output from this section, compiles and runs the program with the C library that the gate built, and fails when the output differs.

## Numbers with an uncertainty

The plain calls above do not change: same arguments, same results (bit for bit), same status codes
and error detail. This section is optional.

Each function that has a `_propagate` export in the C library has one more specific under its generic
name. It takes one `type(astroobs_measured)` (value, then `std_dev`, same unit as the value) for every
input, in the plain argument order. It returns `type(astroobs_propagated)`: `value`, `std_dev`, the
full `gradient` (first `n` entries, one per input), the integer `note` and the name `input` that the
note names. The last arguments are `out, status`, an optional `detail` and an optional `corr`, the
`n` by `n` correlation matrix (omitted means independent inputs). The measured lane is double
precision only, as the C `_propagate` exports are.

```fortran
use ricemath_astro_obs
real(c_double) :: x
type(astroobs_propagated) :: p
integer(c_int32_t) :: status

call airmass_spherical(0.5_c_double, 758.0_c_double, x, status)            ! plain call
call airmass_spherical(astroobs_measured(0.5_c_double, 1.0d-3), &          ! paired measured call
  astroobs_exact(758.0_c_double), p, status)
print *, p%value, p%std_dev, p%gradient(1:p%n)
if (p%note /= astroobs_note_none) print *, astroobs_note_text(p)           ! e.g. near_limit: zenith
```

`astroobs_exact(v)` is an input with deviation zero. A negative, infinite or NaN `std_dev` gives the
invalid input status and `astroobs_detail_field(detail)` is `std_dev`; a bad nominal value or a core
failure gives the plain status and reason. `note` is the kind (1 `near_limit`, 2 `unavailable`) plus
256 times the 1-based input position; read it after every call, because status 0 can come with a
note. `astroobs_note_kind_text(note)` gives the kind alone. A failed call leaves `out` unchanged.

Test: `fortran/test/uncertain_conformance.f90` (with the generated `uncertain_dispatch.f90`) replays
`tests/data/uncertain_reference.tsv`; `cargo test --test fortran_uncertain` builds and runs it.

## Dust and spectrum functions

The module has the 16 functions of dust curves and spectrum conventions: `dust_extinction_ratio`,
`dust_extinction_coefficient`, `dust_extinction_magnitude`, `flux_corrected_for_extinction`,
`colour_excess_from_line_ratio`, `stellar_colour_excess`, `air_refractivity`,
`air_wavelength_from_vacuum`, `vacuum_wavelength_from_air`, `velocity_from_redshift`,
`redshift_from_velocity`, `velocity_from_wavelength`, `line_width_km_s`, `line_width_intrinsic`,
`k_correction_power_law` and `log10_nu_l_nu`. Each has a double-precision form only, because the C
library has no single-precision form for them. The generic name has one specific (`_f64`).

Nine of them start with a whole number (`integer(c_int32_t)`) that picks the curve, the air set or the
velocity convention. Curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon
2003). Air set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. Convention: 0 radio,
1 optical, 2 relativistic. A number that names nothing gives status 1 and `astroobs_detail_field(detail)`
is `curve`, `set` or `convention`.

```fortran
real(c_double) :: n1
integer(c_int32_t) :: status
call air_refractivity(0_c_int32_t, 5000.0_c_double, n1, status)   ! Ciddor 1996, angstrom
```

None of the 16 has a `_propagate` export, so none has a measured form. None takes a callback.

Test: `fortran/test/spectrum_replay.f90` reads `tests/data/spectrum.tsv` in place (128 rows, relative
tolerance 1e-13), checks the dust and line functions by identity and gives one invalid input to each
of the 16 functions. `tests/fortran_xll_coverage.rs` reads the C header and fails, naming the function,
when the module has no specific for it.

## Settings and calls with settings

`type(astroobs_settings)` owns its opaque C settings block. Call
`settings_default(settings, status[, detail])` before using it. Storage is allocated using
`settings_size()` and aligned using `settings_align()`; it is released with the Fortran value.
Assignment copies the block, so the copy can be changed independently. An uninitialized block
returns the C null-pointer status. Settings are explicit arguments; these calls read no file or
process environment.

Settings operations use the following names. All subroutines end with `status[, detail]`, with
`integer(c_int32_t)` status and optional `type(astroobs_error_detail)` detail.

| Name | Arguments before status and detail | Result |
| --- | --- | --- |
| `settings_default` | `settings` | Initialize or reset the block |
| `settings_size()` | none; function | Bytes, `integer(c_size_t)` |
| `settings_align()` | none; function | Alignment, `integer(c_size_t)` |
| `settings_key_count()` | none; function | Metadata row count, `integer(c_size_t)` |
| `settings_info` | `index, out` | Zero-based `integer(c_size_t)` index; `type(astroobs_key_info)` output |
| `settings_get` | `settings, key, out` | Number, `real(c_double)` |
| `settings_set` | `settings, key, value` | Set a number, `real(c_double)` |
| `settings_set_named` | `settings, key, name` | Select a named curve, air index or velocity convention |
| `settings_get_named` | `settings, key, buffer, out_len` | Name in a character buffer; length is `integer(c_size_t)` |
| `settings_apply_yaml` | `settings, text, out_count` | Apply YAML text; count is `integer(c_size_t)` |
| `settings_apply_env_text` | `settings, text, out_count` | Apply environment-variable text; count is `integer(c_size_t)` |
| `settings_apply_env_var` | `settings, name, value, out_applied` | Apply one variable; hit flag is `integer(c_int32_t)` |
| `settings_write_yaml` | `settings, buffer, out_len` | Write YAML to a character buffer; length is `integer(c_size_t)` |
| `settings_fingerprint` | `settings, out` | Unsigned 64-bit fingerprint bits in `integer(c_int64_t)` |
| `settings_validate` | `settings` | Validate the block |

Keys, names, input text and output buffers are ordinary Fortran character strings. No trailing
NUL is needed. A successful output string is padded with spaces. A buffer that is too small gives
the C error status and leaves the Fortran buffer unchanged. Numerical and metadata outputs must
be variables, since the C API leaves them unchanged on failure. `astroobs_key_info` is the C
metadata record: `kind`, `default_value`, `min`, `max`, and C character arrays `key`, `default_name`,
`unit`, `citation`, `locator`, `text`.

Each call below takes `settings` first, then the listed double-precision arguments, then
`out, status[, detail]`. `out` is `real(c_double)`. Each generic also exposes a specific name ending in `_f64`.
These exports have no single-precision lane.
Their units and validation rules are those of their corresponding plain calls.

| Name | Arguments between settings and out |
| --- | --- |
| `ab_magnitude_with` | `flux_density` |
| `flux_density_from_ab_with` | `magnitude` |
| `st_magnitude_with` | `flux_density` |
| `flux_density_from_st_with` | `magnitude` |
| `air_refractivity_with` | `vacuum_wavelength` |
| `air_wavelength_from_vacuum_with` | `vacuum_wavelength` |
| `vacuum_wavelength_from_air_with` | `air_wavelength` |
| `velocity_from_redshift_with` | `redshift` |
| `redshift_from_velocity_with` | `velocity_km_s` |
| `velocity_from_wavelength_with` | `wavelength, rest_wavelength` |
| `dust_extinction_ratio_with` | `wavelength_um` |
| `dust_extinction_coefficient_with` | `wavelength_um` |
| `dust_extinction_magnitude_with` | `wavelength_um, colour_excess` |
| `stellar_colour_excess_with` | `nebular_colour_excess` |
| `rayleigh_optical_depth_with` | `tau_ref, wavelength, wavelength_ref, pressure, pressure_ref` |
| `dawes_limit_with` | `aperture` |
| `seeing_fwhm_fried_with` | `wavelength, r0` |
| `seeing_fwhm_power_with` | `fwhm_ref, wavelength, reference_wavelength` |

`dust_extinction_magnitude_with` also accepts `astroobs_measured` for `colour_excess`;
`stellar_colour_excess_with` accepts it for `nebular_colour_excess`. These specifics return
`astroobs_propagated`, with the same `out, status[, detail, corr]` ending as the existing measured
calls. Only the colour-excess input is measured; the wavelength stays a plain double. The optional
correlation matrix is 1 by 1. Uncertainty in settings constants also contributes to the output.
Both calls expose the same measured specific under explicit names ending in `_u` and
`_propagate`: `dust_extinction_magnitude_with_u`, `dust_extinction_magnitude_with_propagate`,
`stellar_colour_excess_with_u`, `stellar_colour_excess_with_propagate`. All four use the propagate
C export and return the full gradient, following the module's existing measured convention.

Tests: `fortran/test/settings_replay.f90` replays inputs from `tests/data/uncertain_reference.tsv`
against the plain calls with default settings and checks settings operations and measured forms.
`fortran/test/spectrum_replay.f90` also replays the settings-selected calls against the independent
values in `tests/data/spectrum.tsv`. Run both through
`bash fortran/tools/run_tests.sh target/debug tests/data` after building the C library.

## Functions

Each function below has a generic name. Types are given for the double-precision form; the single-precision form has the same arguments with `c_float`.

### airmass_plane_parallel

- **In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.
- **Call:** `call airmass_plane_parallel(zenith, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `zenith` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `zenith`: angle from straight overhead, in radians. At least 0 and less than pi/2 (about 1.5708).
- **Result:** The airmass. It has no unit. It is 1 straight overhead.
- **It fails when:** Fails with `InvalidInput` when `zenith` is not a finite number, is below 0, or is pi/2 or more. Fails with `NoValue` when the result is too large for the number type.

### airmass_spherical

- **In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.
- **Call:** `call airmass_spherical(zenith, radius_ratio, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `zenith` is `real(c_double), intent(in)`; `radius_ratio` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including pi/2.
  - `radius_ratio`: planet radius divided by the height of the air shell. It has no unit. It must be above 0 and at most the largest number of the type divided by 4. Use one length unit for both lengths.
- **Result:** The airmass. It has no unit.
- **It fails when:** Fails with `InvalidInput` when `zenith` or `radius_ratio` is outside its range. Fails with `NoValue` when the result is not finite.

### airmass_exponential

- **In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.
- **Call:** `call airmass_exponential(zenith, radius_ratio, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `zenith` is `real(c_double), intent(in)`; `radius_ratio` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including pi/2.
  - `radius_ratio`: planet radius divided by the scale height (the height over which the air density falls by a factor of e). It has no unit. It must be above 0 and at most the largest number of the type divided by 4.
- **Result:** The airmass. It has no unit. It is exactly 1 straight overhead.
- **It fails when:** Fails with `InvalidInput` when `zenith` or `radius_ratio` is outside its range. Fails with `NoValue` when the result is not finite.

### airmass_young_irvine

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.
- **Call:** `call airmass_young_irvine(zenith, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `zenith` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `zenith`: angle from straight overhead, in radians. `zenith` from 0 to 80 degrees, including both.
- **Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation.
- **It fails when:** Fails with `InvalidInput` when `zenith` is outside its range or is not finite. Fails with `NoValue` when the result is not finite.

### airmass_hardie

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.
- **Call:** `call airmass_hardie(zenith, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `zenith` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `zenith`: angle from straight overhead, in radians. `zenith` from 0 to 85 degrees, including both.
- **Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation.
- **It fails when:** Fails with `InvalidInput` when `zenith` is outside its range or is not finite. Fails with `NoValue` when the result is not finite.

### airmass_rozenberg

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.
- **Call:** `call airmass_rozenberg(zenith, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `zenith` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `zenith`: angle from straight overhead, in radians. `zenith` from 0 to pi/2 radians, including both.
- **Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation.
- **It fails when:** Fails with `InvalidInput` when `zenith` is outside its range or is not finite. Fails with `NoValue` when the result is not finite.

### airmass_kasten_young

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.
- **Call:** `call airmass_kasten_young(zenith, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `zenith` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `zenith`: angle from straight overhead, in radians. `zenith` from 0 to pi/2 radians, including both.
- **Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation.
- **It fails when:** Fails with `InvalidInput` when `zenith` is outside its range or is not finite. Fails with `NoValue` when the result is not finite.

### airmass_young

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.
- **Call:** `call airmass_young(zenith, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `zenith` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `zenith`: angle from straight overhead, in radians. `zenith` from 0 to pi/2 radians, including both.
- **Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation.
- **It fails when:** Fails with `InvalidInput` when `zenith` is outside its range or is not finite. Fails with `NoValue` when the result is not finite.

### airmass_pickering

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.
- **Call:** `call airmass_pickering(zenith, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `zenith` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `zenith`: angle from straight overhead, in radians. `zenith` from 0 to pi/2 radians, including both.
- **Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation.
- **It fails when:** Fails with `InvalidInput` when `zenith` is outside its range or is not finite. Fails with `NoValue` when the result is not finite.

### observed_magnitude

- **In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.
- **Call:** `call observed_magnitude(magnitude, coefficient, airmass, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `magnitude` is `real(c_double), intent(in)`; `coefficient` is `real(c_double), intent(in)`; `airmass` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `magnitude`: brightness above the air, in magnitudes. Any finite number.
  - `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
  - `airmass`: no unit. Finite and at least 0.
- **Result:** The magnitude seen from the ground, in magnitudes.
- **It fails when:** Fails with `InvalidInput` when an input is not finite, or `airmass` is below 0. Fails with `NoValue` when the result is not finite.

### extra_atmospheric_magnitude

- **In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.
- **Call:** `call extra_atmospheric_magnitude(magnitude, coefficient, airmass, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `magnitude` is `real(c_double), intent(in)`; `coefficient` is `real(c_double), intent(in)`; `airmass` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `magnitude`: measured brightness, in magnitudes. Any finite number.
  - `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
  - `airmass`: no unit. Finite and at least 0.
- **Result:** The magnitude above the air, in magnitudes.
- **It fails when:** Fails with `InvalidInput` when an input is not finite, or `airmass` is below 0. Fails with `NoValue` when the result is not finite.

### transmission

- **In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.
- **Call:** `call transmission(optical_depth, airmass, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `optical_depth` is `real(c_double), intent(in)`; `airmass` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `optical_depth`: how opaque the air is. No unit. Finite and at least 0.
  - `airmass`: no unit. Finite and at least 0.
- **Result:** A number from 0 to 1. It has no unit.
- **It fails when:** Fails with `InvalidInput` when `optical_depth` or `airmass` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

### extinction_from_optical_depth

- **In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.
- **Call:** `call extinction_from_optical_depth(optical_depth, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `optical_depth` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `optical_depth`: how opaque the air is. No unit. Any finite number, also below 0.
- **Result:** The extinction coefficient, in magnitudes for each unit of airmass.
- **It fails when:** Fails with `InvalidInput` when `optical_depth` is not finite. Fails with `NoValue` when the result is not finite.

### optical_depth_from_extinction

- **In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.
- **Call:** `call optical_depth_from_extinction(coefficient, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `coefficient` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
- **Result:** The optical depth. It has no unit.
- **It fails when:** Fails with `InvalidInput` when `coefficient` is not finite. Fails with `NoValue` when the result is not finite.

### optical_depth_power_law

- **In plain words:** Tells you how thick the haze is at one color of light, when you know how thick it is at another color. Use it for dust and smoke in the air.
- **Call:** `call optical_depth_power_law(tau_ref, wavelength, wavelength_ref, exponent, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `tau_ref` is `real(c_double), intent(in)`; `wavelength` is `real(c_double), intent(in)`; `wavelength_ref` is `real(c_double), intent(in)`; `exponent` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `tau_ref`: optical depth at the reference color. Finite and at least 0.
  - `wavelength`: the color you want, in any length unit. Finite and above 0.
  - `wavelength_ref`: the reference color, in the same unit. Finite and above 0.
  - `exponent`: the Angstrom exponent. It has no unit. Finite, and it may be negative.
- **Result:** The optical depth at `wavelength`. It has no unit.
- **It fails when:** Fails with `InvalidInput` when `tau_ref` is not finite or is below 0, when a wavelength is not finite or is not above 0, or when `exponent` is not finite. The inputs are checked in that order. Fails with `NoValue` when the result is not finite.

### angstrom_exponent

- **In plain words:** Tells you how fast the haze changes with color, from two optical depths measured at two colors.
- **Call:** `call angstrom_exponent(tau_1, wavelength_1, tau_2, wavelength_2, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `tau_1` is `real(c_double), intent(in)`; `wavelength_1` is `real(c_double), intent(in)`; `tau_2` is `real(c_double), intent(in)`; `wavelength_2` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `tau_1`: optical depth at the first color. Finite and above 0.
  - `wavelength_1`: the first color, in any length unit. Finite and above 0.
  - `tau_2`: optical depth at the second color. Finite and above 0.
  - `wavelength_2`: the second color, in the same unit. Finite and above 0.
- **Result:** The Angstrom exponent. It has no unit and it may be negative.
- **It fails when:** Fails with `InvalidInput` when a depth or a wavelength is not finite or is not above 0. The inputs are checked in argument order. Fails with `NoValue` when the two wavelengths are equal, or when the result is not finite.

**Example:**

```fortran
use iso_c_binding
use ricemath_astro_obs
real(c_double) :: x
integer(c_int32_t) :: status
call angstrom_exponent(0.3_c_double, 400.0_c_double, 0.1_c_double, 800.0_c_double, x, status)
print '(A,I0,A,F0.9)', 'status ', status, ', result ', x
```

Output:

```text
status 0, result 1.584962501
```

### rayleigh_optical_depth

- **In plain words:** Tells you how much the air molecules themselves dim the light at one color, scaled from a known value for a given air pressure.
- **Call:** `call rayleigh_optical_depth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `tau_ref` is `real(c_double), intent(in)`; `wavelength` is `real(c_double), intent(in)`; `wavelength_ref` is `real(c_double), intent(in)`; `pressure` is `real(c_double), intent(in)`; `pressure_ref` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `tau_ref`: optical depth at the reference color and pressure. Finite and at least 0.
  - `wavelength`: the color you want, in any length unit. Finite and above 0.
  - `wavelength_ref`: the reference color, in the same unit. Finite and above 0.
  - `pressure`: the air pressure at your site, in any pressure unit. Finite and at least 0.
  - `pressure_ref`: the reference pressure, in the same unit. Finite and above 0.
- **Result:** The optical depth at `wavelength` and `pressure`. It has no unit.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

### langley_fit

- **In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.
- **Call:** `call langley_fit(airmass, magnitude, slope, intercept, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: . `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `airmass`: a list of airmass values. No unit. Finite. At least 2 values. They must not all be equal.
  - `magnitude`: a list of measured magnitudes, one for each airmass value. Finite. It must have the same length as `airmass`.
- **Result:** A `LineFit` with a `slope` (the extinction, in magnitudes for each unit of airmass) and an `intercept` (the magnitude above the air).
- **It fails when:** Fails with `InvalidInput` when the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. Fails with `NoValue` when all airmass values are equal or the result is not finite.

### ab_magnitude

- **In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.
- **Call:** `call ab_magnitude(flux_density, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `flux_density` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `flux_density`: flux density per unit of frequency, in jansky. Finite and above 0.
- **Result:** The AB magnitude, in magnitudes.
- **It fails when:** Fails with `InvalidInput` when `flux_density` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

### flux_density_from_ab

- **In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.
- **Call:** `call flux_density_from_ab(magnitude, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `magnitude` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `magnitude`: AB magnitude. Any finite number.
- **Result:** The flux density per unit of frequency, in jansky.
- **It fails when:** Fails with `InvalidInput` when `magnitude` is not finite. Fails with `NoValue` when the result is too large or not finite.

### st_magnitude

- **In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.
- **Call:** `call st_magnitude(flux_density, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `flux_density` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `flux_density`: flux density per unit of wavelength, in erg per second per square centimetre per angstrom. Finite and above 0.
- **Result:** The ST magnitude, in magnitudes.
- **It fails when:** Fails with `InvalidInput` when `flux_density` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

### flux_density_from_st

- **In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.
- **Call:** `call flux_density_from_st(magnitude, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `magnitude` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `magnitude`: ST magnitude. Any finite number.
- **Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.
- **It fails when:** Fails with `InvalidInput` when `magnitude` is not finite. Fails with `NoValue` when the result is too large or not finite.

### flux_nu_from_lambda

- **In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.
- **Call:** `call flux_nu_from_lambda(flux_density, wavelength, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `flux_density` is `real(c_double), intent(in)`; `wavelength` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `flux_density`: per unit of wavelength, in erg per second per square centimetre per angstrom. Any finite number, also below 0.
  - `wavelength`: in angstrom. Finite and above 0.
- **Result:** The flux density per unit of frequency, in jansky.
- **It fails when:** Fails with `InvalidInput` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

### flux_lambda_from_nu

- **In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.
- **Call:** `call flux_lambda_from_nu(flux_density, wavelength, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `flux_density` is `real(c_double), intent(in)`; `wavelength` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `flux_density`: per unit of frequency, in jansky. Any finite number, also below 0.
  - `wavelength`: in angstrom. Finite and above 0.
- **Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.
- **It fails when:** Fails with `InvalidInput` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

### zenith_distance

- **In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.
- **Call:** `call zenith_distance(hour_angle, declination, latitude, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `hour_angle` is `real(c_double), intent(in)`; `declination` is `real(c_double), intent(in)`; `latitude` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `hour_angle`: how far the object is west of the north-south line in the sky, in radians. Finite. West is positive.
  - `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
  - `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.
- **Result:** The zenith distance, in radians, from 0 to pi.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

### parallactic_angle

- **In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.
- **Call:** `call parallactic_angle(hour_angle, declination, latitude, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `hour_angle` is `real(c_double), intent(in)`; `declination` is `real(c_double), intent(in)`; `latitude` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `hour_angle`: how far the object is west of the north-south line in the sky, in radians. Finite. West is positive.
  - `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
  - `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.
- **Result:** The parallactic angle, in radians, from minus pi to pi.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the object is at the zenith, where the angle has no value, or when the result is not finite.

### hour_angle_at_zenith_distance

- **In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.
- **Call:** `call hour_angle_at_zenith_distance(zenith, declination, latitude, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `zenith` is `real(c_double), intent(in)`; `declination` is `real(c_double), intent(in)`; `latitude` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `zenith`: wanted zenith distance, in radians. From 0 to pi.
  - `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
  - `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.
- **Result:** The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the object never reaches that zenith distance at this latitude.

### zenith_distance_rate

- **In plain words:** Tells you how fast the angle from straight overhead changes as the sky turns, for an object at a given place.
- **Call:** `call zenith_distance_rate(hour_angle, declination, latitude, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `hour_angle` is `real(c_double), intent(in)`; `declination` is `real(c_double), intent(in)`; `latitude` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `hour_angle`: in radians. Finite.
  - `declination`: in radians, from -pi/2 to pi/2.
  - `latitude`: in radians, from -pi/2 to pi/2.
- **Result:** The change of the zenith angle for each radian of hour angle. Multiply by the rate of the hour angle to get a change for each time unit. A positive value means the angle grows.
- **It fails when:** Fails with `InvalidInput` when an input is outside its range, checked in argument order. Fails with `NoValue` when the object is at the zenith, when the denominator vanishes at the nadir, or when the result is not finite.

### parallactic_angle_rate

- **In plain words:** Tells you how fast the picture turns on a telescope with an altitude and azimuth mount, as the sky moves.
- **Call:** `call parallactic_angle_rate(hour_angle, declination, latitude, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `hour_angle` is `real(c_double), intent(in)`; `declination` is `real(c_double), intent(in)`; `latitude` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `hour_angle`: in radians. Finite.
  - `declination`: in radians, from -pi/2 to pi/2.
  - `latitude`: in radians, from -pi/2 to pi/2.
- **Result:** The change of the parallactic angle for each radian of hour angle. Multiply by the rate of the hour angle to get the field turn for each time unit.
- **It fails when:** Fails with `InvalidInput` when an input is outside its range, checked in argument order. Fails with `NoValue` when both direction parts are zero, or when the result is not finite.

### magnitude_from_flux_ratio

- **In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.
- **Call:** `call magnitude_from_flux_ratio(ratio, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `ratio` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `ratio`: flux of the first source divided by flux of the second. No unit. Finite and above 0.
- **Result:** The magnitude of the first source minus the magnitude of the second, in magnitudes.
- **It fails when:** Fails with `InvalidInput` when `ratio` is not finite or is 0 or below.

### flux_ratio_from_magnitude

- **In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.
- **Call:** `call flux_ratio_from_magnitude(magnitude_difference, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `magnitude_difference` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `magnitude_difference`: magnitude of the first source minus magnitude of the second, in magnitudes. Any finite number.
- **Result:** The flux of the first source divided by the flux of the second. No unit.
- **It fails when:** Fails with `InvalidInput` when `magnitude_difference` is not finite. Fails with `NoValue` when the result is too large or not finite.

### magnitude_sum

- **In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.
- **Call:** `call magnitude_sum(magnitude_1, magnitude_2, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `magnitude_1` is `real(c_double), intent(in)`; `magnitude_2` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `magnitude_1`: in magnitudes. Finite.
  - `magnitude_2`: in magnitudes, in the same system. Finite.
- **Result:** The magnitude of both sources together, in magnitudes.
- **It fails when:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is not finite.

### magnitude_total

- **In plain words:** Tells you the magnitude of several sources that you cannot tell apart, when they share one magnitude system.
- **Call:** `call magnitude_total(magnitudes, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `magnitudes`: a list of magnitudes. It must not be empty. Each one is finite.
- **Result:** The magnitude of the sum of all the light.
- **It fails when:** Fails with `InvalidInput` when the list is empty or when a magnitude is not finite. Fails with `NoValue` when the result is not finite.

### distance_modulus

- **In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.
- **Call:** `call distance_modulus(distance_pc, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `distance_pc` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `distance_pc`: distance in parsec (1 parsec is about 3.26 light years). Finite and above 0.
- **Result:** The distance modulus, in magnitudes.
- **It fails when:** Fails with `InvalidInput` when `distance_pc` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

### distance_from_modulus

- **In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.
- **Call:** `call distance_from_modulus(modulus, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `modulus` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `modulus`: apparent magnitude minus absolute magnitude, in magnitudes. Finite.
- **Result:** The distance, in parsec.
- **It fails when:** Fails with `InvalidInput` when `modulus` is not finite. Fails with `NoValue` when the result is too large or not finite.

### absolute_magnitude

- **In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.
- **Call:** `call absolute_magnitude(magnitude, distance_pc, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `magnitude` is `real(c_double), intent(in)`; `distance_pc` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `magnitude`: apparent magnitude, in magnitudes. Finite.
  - `distance_pc`: distance in parsec. Finite and above 0.
- **Result:** The absolute magnitude, in magnitudes.
- **It fails when:** Fails with `InvalidInput` when `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

### apparent_magnitude

- **In plain words:** Tells you how bright a star looks from Earth, when you know its true brightness and its distance.
- **Call:** `call apparent_magnitude(absolute, distance_pc, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `absolute` is `real(c_double), intent(in)`; `distance_pc` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `absolute`: the absolute magnitude. Finite.
  - `distance_pc`: the distance in parsecs. Finite and above 0.
- **Result:** The apparent magnitude, with no extinction from the air.
- **It fails when:** Fails with `InvalidInput` when `absolute` is not finite, or when `distance_pc` is not finite or is not above 0. Fails with `NoValue` when the result overflows.

### magnitude_per_pixel

- **In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.
- **Call:** `call magnitude_per_pixel(surface_brightness, pixel_area, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `surface_brightness` is `real(c_double), intent(in)`; `pixel_area` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `surface_brightness`: magnitudes for each square arcsecond. Finite.
  - `pixel_area`: area of one pixel, in square arcseconds. Finite and above 0.
- **Result:** The magnitude of one pixel, in magnitudes.
- **It fails when:** Fails with `InvalidInput` when `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

### surface_brightness

- **In plain words:** Tells you how bright a patch of sky or a faint extended object is for each square arcsecond, from the magnitude in one pixel.
- **Call:** `call surface_brightness(magnitude, pixel_area, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `magnitude` is `real(c_double), intent(in)`; `pixel_area` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `magnitude`: the magnitude of the light in one pixel. Finite.
  - `pixel_area`: the area of one pixel, in square arcseconds. Finite and above 0.
- **Result:** The magnitude for each square arcsecond.
- **It fails when:** Fails with `InvalidInput` when `magnitude` is not finite, or when `pixel_area` is not finite or is not above 0. Fails with `NoValue` when the result overflows.

### magnitude_error_from_snr

- **In plain words:** Tells you how much error a magnitude has, from the signal-to-noise ratio of the measurement. Use it for a bright source.
- **Call:** `call magnitude_error_from_snr(snr, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `snr` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `snr`: the signal-to-noise ratio. Finite and above 0.
- **Result:** The size of the error in magnitudes.
- **It fails when:** Fails with `InvalidInput` when `snr` is not finite or is not above 0. Fails with `NoValue` when the result overflows.

### count_rate

- **In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.
- **Call:** `call count_rate(magnitude, zero_point, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `magnitude` is `real(c_double), intent(in)`; `zero_point` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `magnitude`: of the source, in magnitudes. Finite.
  - `zero_point`: the magnitude that gives 1 count in one time unit. Finite.
- **Result:** The count rate, in counts for each time unit of the zero point.
- **It fails when:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is too large or not finite.

### plate_scale

- **In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.
- **Call:** `call plate_scale(focal_length, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `focal_length` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `focal_length`: length of the telescope focus. Finite and above 0. The result uses the same unit.
- **Result:** Radians for each unit of length.
- **It fails when:** Fails with `InvalidInput` when `focal_length` is not finite or is 0 or below.

### angular_size

- **In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.
- **Call:** `call angular_size(size, focal_length, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `size` is `real(c_double), intent(in)`; `focal_length` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `size`: length of the pixel or sensor, centred on the axis. Finite and at least 0.
  - `focal_length`: in the same unit as `size`. Finite and above 0.
- **Result:** The angle, in radians.
- **It fails when:** Fails with `InvalidInput` when `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below.

### size_from_angle

- **In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.
- **Call:** `call size_from_angle(angle, focal_length, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `angle` is `real(c_double), intent(in)`; `focal_length` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `angle`: in radians, at least 0 and less than pi.
  - `focal_length`: above 0. The result uses its unit.
- **Result:** The length on the sensor, in the unit of `focal_length`.
- **It fails when:** Fails with `InvalidInput` when `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below.

### focal_plane_angle

- **In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.
- **Call:** `call focal_plane_angle(offset, focal_length, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `offset` is `real(c_double), intent(in)`; `focal_length` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `offset`: signed distance from the centre of the sensor. Any finite number.
  - `focal_length`: in the same unit. Finite and above 0.
- **Result:** The angle from the axis, in radians.
- **It fails when:** Fails with `InvalidInput` when `offset` is not finite, or `focal_length` is not finite or is 0 or below.

### focal_plane_offset

- **In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.
- **Call:** `call focal_plane_offset(angle, focal_length, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `angle` is `real(c_double), intent(in)`; `focal_length` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `angle`: in radians, between minus pi/2 and pi/2, not including the ends.
  - `focal_length`: above 0. The result uses its unit.
- **Result:** The signed distance from the centre, in the unit of `focal_length`.
- **It fails when:** Fails with `InvalidInput` when `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below.

### diffraction_limit

- **In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.
- **Call:** `call diffraction_limit(wavelength, aperture, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `wavelength` is `real(c_double), intent(in)`; `aperture` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `wavelength`: of the light. Finite and above 0.
  - `aperture`: diameter of the telescope opening, in the same unit as the wavelength. Finite and above 0.
- **Result:** The radius of the first dark ring of the blur of a point, in radians.
- **It fails when:** Fails with `InvalidInput` when `wavelength` or `aperture` is not finite or is 0 or below.

### refraction_from_apparent

- **In plain words:** Tells you how much the air lifts a star, when you know where you see it.
- **Call:** `call refraction_from_apparent(apparent_zenith, index, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `apparent_zenith` is `real(c_double), intent(in)`; `index` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `apparent_zenith`: seen zenith distance, in radians, from 0 to pi/2.
  - `index`: refractive index of the air at the ground. No unit. At least 1 (air is about 1.0003).
- **Result:** The size of the bend, in radians.
- **It fails when:** Fails with `InvalidInput` when `apparent_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite.

### refraction_from_true

- **In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.
- **Call:** `call refraction_from_true(true_zenith, index, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `true_zenith` is `real(c_double), intent(in)`; `index` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `true_zenith`: true zenith distance, in radians, from 0 to pi/2.
  - `index`: refractive index of the air at the ground. At least 1.
- **Result:** The size of the bend, in radians.
- **It fails when:** Fails with `InvalidInput` when `true_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite.

### differential_refraction

- **In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.
- **Call:** `call differential_refraction(true_zenith, index_1, index_2, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `true_zenith` is `real(c_double), intent(in)`; `index_1` is `real(c_double), intent(in)`; `index_2` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `true_zenith`: in radians, from 0 to pi/2.
  - `index_1`: refractive index for the first colour. At least 1.
  - `index_2`: refractive index for the second colour. At least 1.
- **Result:** The difference between the two bends, in radians. It changes sign when you swap the colours.
- **It fails when:** Fails with `InvalidInput` when `true_zenith` is outside its range, or an index is below 1 or not finite.

### refraction_tan_series

- **In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.
- **Call:** `call refraction_tan_series(apparent_zenith, a, b, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `apparent_zenith` is `real(c_double), intent(in)`; `a` is `real(c_double), intent(in)`; `b` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `apparent_zenith`: in radians, at least 0 and less than pi/2.
  - `a`: first coefficient, in radians. Finite.
  - `b`: second coefficient, in radians. Finite.
- **Result:** The size of the bend, in radians.
- **It fails when:** Fails with `InvalidInput` when `apparent_zenith` is outside its range, or `a` or `b` is not finite. Fails with `NoValue` when the result is not finite.

### refraction_shell_from_apparent

- **In plain words:** Tells you how much the air bends the light, when the air is a round shell of equal density, from the angle that you see.
- **Call:** `call refraction_shell_from_apparent(apparent_zenith, index, radius_ratio, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `apparent_zenith` is `real(c_double), intent(in)`; `index` is `real(c_double), intent(in)`; `radius_ratio` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `apparent_zenith`: the angle you see, in radians, from 0 to pi/2.
  - `index`: the refractive index of the air. At least 1, and finite.
  - `radius_ratio`: the radius of the planet divided by the height of the air shell. Above 0, and finite.
- **Result:** The bend, in radians: the true zenith angle minus the apparent one.
- **It fails when:** Fails with `InvalidInput` when an input is outside its range, checked in argument order. Fails with `NoValue` when no ray can reach you at that angle, or when the result is not finite.

### refraction_shell_from_true

- **In plain words:** Tells you how much the air bends the light, when the air is a round shell of equal density, from the true angle of the object.
- **Call:** `call refraction_shell_from_true(true_zenith, index, radius_ratio, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `true_zenith` is `real(c_double), intent(in)`; `index` is `real(c_double), intent(in)`; `radius_ratio` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `true_zenith`: the true angle, in radians, from 0 to pi/2.
  - `index`: the refractive index of the air. At least 1, and finite.
  - `radius_ratio`: the radius of the planet divided by the height of the air shell. Above 0, and finite.
- **Result:** The bend, in radians: the true zenith angle minus the apparent one.
- **It fails when:** Fails with `InvalidInput` when an input is outside its range, checked in argument order. Fails with `NoValue` when the final bend is not finite.

### signal_to_noise

- **In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.
- **Call:** `call signal_to_noise(source_rate, sky_rate, dark_rate, read_noise, pixels, exposure, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `source_rate` is `real(c_double), intent(in)`; `sky_rate` is `real(c_double), intent(in)`; `dark_rate` is `real(c_double), intent(in)`; `read_noise` is `real(c_double), intent(in)`; `pixels` is `real(c_double), intent(in)`; `exposure` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `source_rate`: electrons for each time unit from the whole source. Finite and at least 0.
  - `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
  - `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
  - `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
  - `pixels`: number of pixels in the aperture. A part of a pixel is allowed. Finite and above 0.
  - `exposure`: time, in the time unit of the rates. Finite and above 0.
- **Result:** The signal-to-noise ratio. It has no unit.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when all noise and the source are 0, or the result is not finite.

### exposure_time

- **In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.
- **Call:** `call exposure_time(snr, source_rate, sky_rate, dark_rate, read_noise, pixels, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `snr` is `real(c_double), intent(in)`; `source_rate` is `real(c_double), intent(in)`; `sky_rate` is `real(c_double), intent(in)`; `dark_rate` is `real(c_double), intent(in)`; `read_noise` is `real(c_double), intent(in)`; `pixels` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `snr`: wanted ratio. Finite and above 0.
  - `source_rate`: electrons for each time unit. Finite and above 0.
  - `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
  - `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
  - `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
  - `pixels`: number of pixels in the aperture. A part of a pixel is allowed. Finite and above 0.
- **Result:** The exposure time, in the time unit of the rates.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

### limiting_source_rate

- **In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.
- **Call:** `call limiting_source_rate(snr, exposure, sky_rate, dark_rate, read_noise, pixels, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `snr` is `real(c_double), intent(in)`; `exposure` is `real(c_double), intent(in)`; `sky_rate` is `real(c_double), intent(in)`; `dark_rate` is `real(c_double), intent(in)`; `read_noise` is `real(c_double), intent(in)`; `pixels` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `snr`: wanted ratio. Finite and above 0.
  - `exposure`: time, in the time unit of the rates. Finite and above 0.
  - `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
  - `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
  - `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
  - `pixels`: number of pixels in the aperture. A part of a pixel is allowed. Finite and above 0.
- **Result:** The source rate, in electrons for each time unit from the whole source.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

### signal_to_noise_ccd

- **In plain words:** Tells you how clean a measurement is on a camera, when the sky level is itself measured with noise and the count is rounded to whole numbers.
- **Call:** `call signal_to_noise_ccd(source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `source_rate` is `real(c_double), intent(in)`; `sky_rate` is `real(c_double), intent(in)`; `dark_rate` is `real(c_double), intent(in)`; `read_noise` is `real(c_double), intent(in)`; `digitization_noise` is `real(c_double), intent(in)`; `pixels` is `real(c_double), intent(in)`; `sky_pixels` is `real(c_double), intent(in)`; `exposure` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `source_rate`: electrons for each time unit from the whole source. Finite and at least 0.
  - `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
  - `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
  - `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
  - `digitization_noise`: electrons (rms) for each pixel from rounding to whole counts. Finite and at least 0.
  - `pixels`: number of pixels in the aperture. Above 0.
  - `sky_pixels`: number of pixels used to measure the sky level. Above 0.
  - `exposure`: time, in the time unit of the rates. Above 0.
- **Result:** The signal-to-noise ratio. It has no unit.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range, checked in argument order. Fails with `NoValue` when the variance is zero or when the result is not finite.

### exposure_time_ccd

- **In plain words:** Tells you how long to expose a camera to reach a wanted ratio, when the sky level is measured with noise and the count is rounded.
- **Call:** `call exposure_time_ccd(snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `snr` is `real(c_double), intent(in)`; `source_rate` is `real(c_double), intent(in)`; `sky_rate` is `real(c_double), intent(in)`; `dark_rate` is `real(c_double), intent(in)`; `read_noise` is `real(c_double), intent(in)`; `digitization_noise` is `real(c_double), intent(in)`; `pixels` is `real(c_double), intent(in)`; `sky_pixels` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `snr`: wanted ratio. Above 0.
  - `source_rate`: electrons for each time unit from the whole source. Above 0.
  - `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
  - `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
  - `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
  - `digitization_noise`: electrons (rms) for each pixel from rounding to whole counts. Finite and at least 0.
  - `pixels`: number of pixels in the aperture. Above 0.
  - `sky_pixels`: number of pixels used to measure the sky level. Above 0.
- **Result:** The exposure time, in the time unit of the rates.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range, checked in argument order. Fails with `NoValue` when the effective noise is not finite or when the result is not finite.

### limiting_source_rate_ccd

- **In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed time, when the sky level is measured with noise and the count is rounded.
- **Call:** `call limiting_source_rate_ccd(snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `snr` is `real(c_double), intent(in)`; `exposure` is `real(c_double), intent(in)`; `sky_rate` is `real(c_double), intent(in)`; `dark_rate` is `real(c_double), intent(in)`; `read_noise` is `real(c_double), intent(in)`; `digitization_noise` is `real(c_double), intent(in)`; `pixels` is `real(c_double), intent(in)`; `sky_pixels` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `snr`: wanted ratio. Above 0.
  - `exposure`: time, in the time unit of the rates. Above 0.
  - `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
  - `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
  - `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
  - `digitization_noise`: electrons (rms) for each pixel from rounding to whole counts. Finite and at least 0.
  - `pixels`: number of pixels in the aperture. Above 0.
  - `sky_pixels`: number of pixels used to measure the sky level. Above 0.
- **Result:** The source rate, in electrons for each time unit from the whole source.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range, checked in argument order. Fails with `NoValue` when the effective noise is not finite or when the result is not finite.

### dawes_limit

- **In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).
- **Call:** `call dawes_limit(aperture, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `aperture` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `aperture`: diameter of the telescope opening, in millimetres. Finite and above 0.
- **Result:** The Dawes limit, the smallest angle between two stars that can just be told apart, in radians. It is 116 divided by the aperture in millimetres, in arcseconds.
- **It fails when:** Fails with `InvalidInput` when `aperture` is not finite or is 0 or below.

### seeing_fwhm_fried

- **In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).
- **Call:** `call seeing_fwhm_fried(wavelength, r0, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `wavelength` is `real(c_double), intent(in)`; `r0` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `wavelength`: of the light. Finite and above 0. Same length unit as `r0`.
  - `r0`: the Fried coherence length of the air at the wavelength. Finite and above 0.
- **Result:** The full width at half maximum of the star image, in radians. It is 0.98 times `wavelength` divided by `r0`.
- **It fails when:** Fails with `InvalidInput` when `wavelength` or `r0` is not finite or is 0 or below.

### seeing_fwhm_power

- **In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.
- **Call:** `call seeing_fwhm_power(fwhm_ref, wavelength, reference_wavelength, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `fwhm_ref` is `real(c_double), intent(in)`; `wavelength` is `real(c_double), intent(in)`; `reference_wavelength` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `fwhm_ref`: star width measured at the reference wavelength, in radians. Finite and above 0.
  - `wavelength`: the wavelength you want. Finite and above 0. Same unit as `reference_wavelength`.
  - `reference_wavelength`: the wavelength of the measurement. Finite and above 0.
- **Result:** The star width at `wavelength`, in radians. It scales as the wavelength to the power minus one fifth.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is 0 or below.

### ozone_column_from_dobson

- **In plain words:** Changes an ozone column in Dobson units into molecules for each square centimetre. This function is in the Rust crate module `ricemath_astro_obs::ozone`.
- **Call:** `call ozone_column_from_dobson(dobson, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `dobson` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `dobson`: the ozone column, in Dobson units. Finite and 0 or above.
- **Result:** The column, in molecules per square centimetre. One Dobson unit is about 2.6868e16 molecules per square centimetre.
- **It fails when:** Fails with `InvalidInput` when `dobson` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

### ozone_optical_depth

- **In plain words:** Gives the optical depth of ozone for one wavelength, when you give the cross section of the molecule and the column. The crate has no cross-section data: you give it.
- **Call:** `call ozone_optical_depth(cross_section, dobson, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `cross_section` is `real(c_double), intent(in)`; `dobson` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `cross_section`: cross section of one ozone molecule, in square centimetres. Finite and 0 or above.
  - `dobson`: the ozone column, in Dobson units. Finite and 0 or above.
- **Result:** The optical depth, with no unit. A column of 0 gives 0.
- **It fails when:** Fails with `InvalidInput` when `cross_section` or `dobson` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

### ozone_cross_section_interpolated

- **In plain words:** Reads the cross section of ozone at a wavelength from your table, with a straight line between two table points.
- **Call:** `call ozone_cross_section_interpolated(wavelengths, cross_sections, wavelength, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `wavelength` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `wavelengths`: the table wavelengths, in one unit of your choice. At least 2 values, finite, each above the one before.
  - `cross_sections`: the cross sections of the table, in square centimetres. Same length as `wavelengths`. Finite and 0 or above.
  - `wavelength`: the wavelength you want, in the unit of the table. Finite, from the first to the last table wavelength.
- **Result:** The cross section at `wavelength`, in square centimetres. At a table point it is the table value.
- **It fails when:** Fails with `InvalidInput` when a table rule is broken or `wavelength` is outside the table. Fails with `NoValue` when the result is not finite.

### ozone_optical_depth_from_table

- **In plain words:** Gives the optical depth of ozone at a wavelength, when you give a table of cross sections and the column.
- **Call:** `call ozone_optical_depth_from_table(wavelengths, cross_sections, wavelength, dobson, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `wavelength` is `real(c_double), intent(in)`; `dobson` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `wavelengths`: the table wavelengths, as in `ozone_cross_section_interpolated`.
  - `cross_sections`: the table cross sections, in square centimetres.
  - `wavelength`: the wavelength you want, in the unit of the table.
  - `dobson`: the ozone column, in Dobson units. Finite and 0 or above.
- **Result:** The optical depth, with no unit.
- **It fails when:** Fails with `InvalidInput` for the reasons of `ozone_cross_section_interpolated`, or when `dobson` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

### ozone_extinction_magnitude

- **In plain words:** Gives the dimming in magnitudes that an optical depth causes at an airmass.
- **Call:** `call ozone_extinction_magnitude(optical_depth, airmass, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `optical_depth` is `real(c_double), intent(in)`; `airmass` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `optical_depth`: the optical depth, with no unit. Finite and 0 or above.
  - `airmass`: the airmass of the observation. Finite and 1 or above.
- **Result:** The extinction, in magnitudes. An optical depth of 0 gives 0.
- **It fails when:** Fails with `InvalidInput` when `optical_depth` is not finite or is below 0, or `airmass` is not finite or is below 1. Fails with `NoValue` when the result is not finite.

### dust_extinction_ratio

- **In plain words:** Gives A(lambda) / A(V) for a curve (`CCM89`, `CCM89_ODONNELL94` or `CALZETTI00` or `SMC_BAR_G03`, valid 3.3 <= x < 8.4 per micron) at a wavelength in micron. A wavelength outside the range of the curve is an error. Example: `dust_extinction_ratio(&CCM89.into(), 1.0 / 1.82, 3.1)` gives 1.
- **Call:** `call dust_extinction_ratio(curve, wavelength_um, r_v, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `curve` is `integer(c_int32_t), intent(in)`; `wavelength_um` is `real(c_double), intent(in)`; `r_v` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `curve`: which dust curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). A number that names nothing is an error.
  - `wavelength_um`: wavelength in micron. Finite and above 0, inside the range of the curve.
  - `r_v`: the ratio of total to selective extinction. Finite and above 0 (3.1 is the usual value).
- **Result:** The ratio A(lambda) / A(V). It has no unit.
- **It fails when:** Fails with `InvalidInput` when `wavelength_um` or `r_v` is not finite or not above 0, when the wavelength is outside the range of the curve, or when `curve` names no curve.

### dust_extinction_coefficient

- **In plain words:** Gives k(lambda) = A(lambda) / E(B-V), that is `r_v` times [dust_extinction_ratio](#dust_extinction_ratio). Example: `dust_extinction_coefficient(&CCM89.into(), 0.55, 3.1)` gives about 3.1.
- **Call:** `call dust_extinction_coefficient(curve, wavelength_um, r_v, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `curve` is `integer(c_int32_t), intent(in)`; `wavelength_um` is `real(c_double), intent(in)`; `r_v` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `curve`: which dust curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). A number that names nothing is an error.
  - `wavelength_um`: wavelength in micron. Finite and above 0, inside the range of the curve.
  - `r_v`: the ratio of total to selective extinction. Finite and above 0.
- **Result:** The value k(lambda) = A(lambda) / E(B-V), in magnitudes for each magnitude of E(B-V). It is `r_v` times the ratio.
- **It fails when:** Fails with `InvalidInput` for the same inputs as `dust_extinction_ratio`.

### dust_extinction_magnitude

- **In plain words:** Gives the extinction in magnitudes, k(lambda) E(B-V), for any finite colour excess. Example: `dust_extinction_magnitude(&CCM89.into(), 0.55, 3.1, 0.1)`.
- **Call:** `call dust_extinction_magnitude(curve, wavelength_um, r_v, colour_excess, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `curve` is `integer(c_int32_t), intent(in)`; `wavelength_um` is `real(c_double), intent(in)`; `r_v` is `real(c_double), intent(in)`; `colour_excess` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `curve`: which dust curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). A number that names nothing is an error.
  - `wavelength_um`: wavelength in micron. Finite and above 0, inside the range of the curve.
  - `r_v`: the ratio of total to selective extinction. Finite and above 0.
  - `colour_excess`: the colour excess E(B-V), in magnitudes. Any finite number.
- **Result:** The extinction k(lambda) E(B-V), in magnitudes.
- **It fails when:** Fails with `InvalidInput` for the same inputs as `dust_extinction_ratio`, or when `colour_excess` is not finite.

### flux_corrected_for_extinction

- **In plain words:** Multiplies a flux by 10^(0.4 A), the flux before the dust. Any flux unit. Example: `flux_corrected_for_extinction(1.0, 2.5)` gives 10.
- **Call:** `call flux_corrected_for_extinction(flux, extinction_magnitude, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `flux` is `real(c_double), intent(in)`; `extinction_magnitude` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `flux`: the flux that you measured, in any unit. Finite.
  - `extinction_magnitude`: the extinction A, in magnitudes. Finite.
- **Result:** The flux before the dust, in the unit of `flux`. It is the flux times 10 to the power 0.4 A.
- **It fails when:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is not finite.

### colour_excess_from_line_ratio

- **In plain words:** Gives E(B-V) from an observed and an intrinsic line ratio (for the Balmer decrement H-alpha over H-beta) and the k values of the two lines. Equal k values are an error. Example: `colour_excess_from_line_ratio(2.86, 2.86, 2.5, 3.6)` gives 0.
- **Call:** `call colour_excess_from_line_ratio(observed_ratio, intrinsic_ratio, k_numerator, k_denominator, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `observed_ratio` is `real(c_double), intent(in)`; `intrinsic_ratio` is `real(c_double), intent(in)`; `k_numerator` is `real(c_double), intent(in)`; `k_denominator` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `observed_ratio`: the ratio of the two lines that you measured. Finite and above 0.
  - `intrinsic_ratio`: the ratio of the two lines without dust. Finite and above 0.
  - `k_numerator`: the value k of the line in the numerator. Finite.
  - `k_denominator`: the value k of the line in the denominator. Finite and not equal to `k_numerator`.
- **Result:** The colour excess E(B-V), in magnitudes. A negative result is given as it is.
- **It fails when:** Fails with `InvalidInput` when a ratio is not above 0, when a k is not finite, or when the two k values are equal.

### stellar_colour_excess

- **In plain words:** Gives the stellar colour excess as the nebular colour excess times a factor; `STELLAR_TO_NEBULAR_CALZETTI00` is 0.44. Example: `stellar_colour_excess(1.0, STELLAR_TO_NEBULAR_CALZETTI00)` gives 0.44.
- **Call:** `call stellar_colour_excess(nebular_colour_excess, stellar_to_nebular, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `nebular_colour_excess` is `real(c_double), intent(in)`; `stellar_to_nebular` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `nebular_colour_excess`: the colour excess of the gas, in magnitudes. Finite.
  - `stellar_to_nebular`: the factor from the gas to the stars. Finite and above 0.
- **Result:** The colour excess of the stars, in magnitudes. It is `nebular_colour_excess` times `stellar_to_nebular`.
- **It fails when:** Fails with `InvalidInput` when `nebular_colour_excess` is not finite or `stellar_to_nebular` is not above 0.

### air_refractivity

- **In plain words:** Gives n - 1 of air (not n) at a vacuum wavelength in angstrom (at least 2000) for a named set: `AIR_CIDDOR_1996`, `AIR_PECK_REEDER`, `AIR_EDLEN_1953` or `AIR_IUGG_1999`. 1 plus the result is the `index` of `refraction_from_true`. The sets do not all describe the same air: convert back with the set that converted. Example: `air_refractivity(&AIR_CIDDOR_1996, 5000.0)` gives about 2.79e-4.
- **Call:** `call air_refractivity(set, vacuum_wavelength, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `set` is `integer(c_int32_t), intent(in)`; `vacuum_wavelength` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `set`: which air set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. A number that names nothing is an error.
  - `vacuum_wavelength`: the wavelength in angstrom. Finite and at least 2000.
- **Result:** The refractivity n - 1 of air. It has no unit. 1 plus the result is the index for `refraction_from_true`.
- **It fails when:** Fails with `InvalidInput` when the wavelength is not finite or is below 2000 angstrom. Fails with `NoValue` when n - 1 is not finite or is below 0.

### air_wavelength_from_vacuum

- **In plain words:** Gives the air wavelength (angstrom) of a vacuum wavelength: vacuum / n. Sets that give n from the air wavelength are solved by iteration. Example: `air_wavelength_from_vacuum(&AIR_IUGG_1999, 5000.0)` gives about 4998.6.
- **Call:** `call air_wavelength_from_vacuum(set, vacuum_wavelength, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `set` is `integer(c_int32_t), intent(in)`; `vacuum_wavelength` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `set`: which air set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. A number that names nothing is an error.
  - `vacuum_wavelength`: the wavelength in angstrom. Finite and at least 2000.
- **Result:** The wavelength in air, in angstrom.
- **It fails when:** Fails with `InvalidInput` when the wavelength is not finite or is below 2000 angstrom. Fails with `NoValue` when the result is not finite or the iteration does not end.

### vacuum_wavelength_from_air

- **In plain words:** Gives the vacuum wavelength (angstrom) of an air wavelength: air * n. Use the set that made the air wavelength. Example: `vacuum_wavelength_from_air(&AIR_EDLEN_1953, 6562.8)` gives about 6564.6.
- **Call:** `call vacuum_wavelength_from_air(set, air_wavelength, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `set` is `integer(c_int32_t), intent(in)`; `air_wavelength` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `set`: which air set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. A number that names nothing is an error.
  - `air_wavelength`: the wavelength in air, in angstrom. Finite and at least 2000.
- **Result:** The wavelength in vacuum, in angstrom.
- **It fails when:** Fails with `InvalidInput` when the wavelength is not finite or is below 2000 angstrom. Fails with `NoValue` when the result is not finite or the iteration does not end.

### velocity_from_redshift

- **In plain words:** Gives the velocity in km/s of a redshift z (above -1) for `VelocityConvention::Radio`, `Optical` or `Relativistic`; a positive velocity is a receding source. Example: `velocity_from_redshift(VelocityConvention::Radio, 1.0)` gives 149896.229.
- **Call:** `call velocity_from_redshift(convention, redshift, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `convention` is `integer(c_int32_t), intent(in)`; `redshift` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `convention`: which velocity convention: 0 radio, 1 optical, 2 relativistic. A number that names nothing is an error.
  - `redshift`: the redshift z. Finite and above -1.
- **Result:** The velocity, in kilometres per second. A positive value means that the source moves away.
- **It fails when:** Fails with `InvalidInput` when `redshift` is not finite or is not above -1. Fails with `NoValue` when the result is too large.

### redshift_from_velocity

- **In plain words:** The inverse of [velocity_from_redshift](#velocity_from_redshift). To change a velocity from one convention to another, take the redshift with the first and the velocity with the second. Example: `redshift_from_velocity(VelocityConvention::Optical, 29979.2458)` gives 0.1.
- **Call:** `call redshift_from_velocity(convention, velocity_km_s, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `convention` is `integer(c_int32_t), intent(in)`; `velocity_km_s` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `convention`: which velocity convention: 0 radio, 1 optical, 2 relativistic. A number that names nothing is an error.
  - `velocity_km_s`: the velocity, in kilometres per second. Finite and inside the range of the convention (below the speed of light).
- **Result:** The redshift z. It has no unit.
- **It fails when:** Fails with `InvalidInput` when the velocity is not finite or is outside the range of the convention. Fails with `NoValue` when the result is too large.

### velocity_from_wavelength

- **In plain words:** Gives the velocity in km/s of a vacuum wavelength against a rest wavelength (same unit) for a convention. Example: `velocity_from_wavelength(VelocityConvention::Optical, 6600.0, 6562.8)` gives about 1699 km/s.
- **Call:** `call velocity_from_wavelength(convention, wavelength, rest_wavelength, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `convention` is `integer(c_int32_t), intent(in)`; `wavelength` is `real(c_double), intent(in)`; `rest_wavelength` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `convention`: which velocity convention: 0 radio, 1 optical, 2 relativistic. A number that names nothing is an error.
  - `wavelength`: the observed wavelength, in vacuum. Finite and above 0.
  - `rest_wavelength`: the wavelength at rest, in the same unit. Finite and above 0.
- **Result:** The velocity, in kilometres per second.
- **It fails when:** Fails with `InvalidInput` when a wavelength is not finite or is not above 0. Fails with `NoValue` when the result is too large.

### line_width_km_s

- **In plain words:** Gives the width of a line in km/s: C times width / wavelength. First order, for a width much smaller than the wavelength. Example: `line_width_km_s(1.0, 5000.0)` gives 59.958 km/s.
- **Call:** `call line_width_km_s(width, wavelength, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `width` is `real(c_double), intent(in)`; `wavelength` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `width`: the width of the line. Finite and at least 0.
  - `wavelength`: the wavelength of the line, in the unit of `width`. Finite and above 0.
- **Result:** The width of the line, in kilometres per second.
- **It fails when:** Fails with `InvalidInput` when `width` is not finite or is below 0, or when `wavelength` is not finite or is not above 0. Fails with `NoValue` when the result is too large.

### line_width_intrinsic

- **In plain words:** Removes the instrument width in quadrature from the observed width (same unit and kind). An instrument width above the observed one is an error. Example: `line_width_intrinsic(5.0, 3.0)` gives 4.
- **Call:** `call line_width_intrinsic(observed_width, instrumental_width, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `observed_width` is `real(c_double), intent(in)`; `instrumental_width` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `observed_width`: the width that you measured. Finite and above 0.
  - `instrumental_width`: the width of the instrument, of the same kind and in the same unit. Finite and at least 0.
- **Result:** The width of the line without the instrument, in the unit of the inputs.
- **It fails when:** Fails with `InvalidInput` when `observed_width` is not above 0 or `instrumental_width` is below 0 or not finite. Fails with `NoValue` when the instrument width is more than the observed width.

### k_correction_power_law

- **In plain words:** Gives K = -2.5 (1 + alpha) log10(1 + z) in magnitudes for a power law L_nu proportional to nu^alpha, in the sense m = M + DM + K. For f_lambda proportional to lambda^beta, alpha = -2 - beta. Example: `k_correction_power_law(1.0, 0.0)` gives -0.7526.
- **Call:** `call k_correction_power_law(redshift, spectral_index, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `redshift` is `real(c_double), intent(in)`; `spectral_index` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `redshift`: the redshift z. Finite and above -1.
  - `spectral_index`: the index alpha of the power law. Finite.
- **Result:** The K-correction, in magnitudes.
- **It fails when:** Fails with `InvalidInput` when `redshift` is not finite or is not above -1, or when `spectral_index` is not finite. Fails with `NoValue` when the result is not finite.

### log10_nu_l_nu

- **In plain words:** Gives log10 of nu L_nu in erg/s from the observed flux density in jansky, the observed wavelength in angstrom and the luminosity distance in parsec. The redshift cancels, so it is no argument. Example: `log10_nu_l_nu(1.0, 5000.0, 1.0e6)` adds 1 when the flux density grows by 10.
- **Call:** `call log10_nu_l_nu(flux_density_jy, wavelength, luminosity_distance_pc, out, status[, detail])`. The generic name takes the `c_double` form or the `c_float` form.
The types are: `flux_density_jy` is `real(c_double), intent(in)`; `wavelength` is `real(c_double), intent(in)`; `luminosity_distance_pc` is `real(c_double), intent(in)`; `out` is `real(c_double), intent(out)`. `detail` is an optional `type(astroobs_error_detail)`.
- **Inputs:**
  - `flux_density_jy`: the flux density, in jansky. Finite and above 0.
  - `wavelength`: the observed wavelength, in angstrom. Finite and above 0.
  - `luminosity_distance_pc`: the luminosity distance, in parsec. Finite and above 0.
- **Result:** The logarithm to base 10 of nu times L_nu, with L_nu in erg per second.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is not above 0. Fails with `NoValue` when the result is not finite.

Not in this language: `dust_extinction_ratio_with`, `dust_extinction_coefficient_with`, `dust_extinction_magnitude_with`, `stellar_colour_excess_with`, `air_refractivity_with`, `air_wavelength_from_vacuum_with`, `vacuum_wavelength_from_air_with`, `velocity_from_redshift_with`, `redshift_from_velocity_with`, `velocity_from_wavelength_with`, `ab_magnitude_with`, `flux_density_from_ab_with`, `st_magnitude_with`, `flux_density_from_st_with`, `dawes_limit_with`, `seeing_fwhm_fried_with`, `seeing_fwhm_power_with`, `rayleigh_optical_depth_with`.

Not in this language: airmass_plane_parallel_batch, observed_magnitude_batch, signal_to_noise_batch.

The batch calls are available in Rust, C and Python.

## Release notes

This page names every function of the Fortran module: a section for each one, and one line for the functions that this language does not have.

## Technical notes

### Tests in the gate

`fortran/tools/run_tests.sh <library folder> <tests/data folder>` builds the ozone replay and the
measured conformance test with `gfortran -Wall -Wextra -Werror`, links them to the C library and runs
them. `tools/gate.sh` runs it with `target/release` and `tests/data`; a missing `gfortran` stops the gate.
Output of a green run: `ozone_replay ozone.tsv: rows=77 error-rows=31 skipped=1 failed=0`, then
`CONFORMANCE OK 95 rows`. One ozone row (lists of different length) cannot go through the flat table and is skipped.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
