# Fortran

`fortran/src/ricemath_astro_obs.f90` is generated from `capi/include/ricemath_astroobs.h` by
`python3 -I fortran/tools/gen_fortran.py`. Each function has a generic name for both lanes (`_f64`, `_f32`).

Ozone functions: `ozone_column_from_dobson`, `ozone_optical_depth`, `ozone_extinction_magnitude`,
`ozone_cross_section_interpolated` (arrays `wavelengths`, `cross_sections`, then `wavelength`) and
`ozone_optical_depth_from_table` (the same arrays, then `wavelength`, `dobson`). Each call has the
arguments, then `out`, `status` and an optional `detail`. An invalid input gives status 1 (in the low byte)
and the name of the input in `astroobs_detail_field(detail)`.

Test: `fortran/test/ozone_replay.f90` reads `tests/data/ozone.tsv` and `ozone_f32.tsv` in place, at 16 eps
times scale, and checks the error rows.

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

## Tests in the gate

`fortran/tools/run_tests.sh <library folder> <tests/data folder>` builds the ozone replay and the
measured conformance test with `gfortran -Wall -Wextra -Werror`, links them to the C library and runs
them. `tools/gate.sh` runs it with `target/release` and `tests/data`; a missing `gfortran` stops the gate.
Output of a green run: `ozone_replay ozone.tsv: rows=77 error-rows=31 skipped=1 failed=0`, then
`CONFORMANCE OK 95 rows`. One ozone row (lists of different length) cannot go through the flat table and is skipped.

## Dust and spectrum functions

The Fortran module does not have the 16 functions of dust curves and spectrum conventions yet (`dust_extinction_ratio`, `dust_extinction_coefficient`, `dust_extinction_magnitude`, `flux_corrected_for_extinction`, `colour_excess_from_line_ratio`, `stellar_colour_excess`, `air_refractivity`, `air_wavelength_from_vacuum`, `vacuum_wavelength_from_air`, `velocity_from_redshift`, `redshift_from_velocity`, `velocity_from_wavelength`, `line_width_km_s`, `line_width_intrinsic`, `k_correction_power_law` and `log10_nu_l_nu`). The reason: nine of them take a whole number that picks the curve, the air set or the velocity convention, and none of them has a single-precision form, but the generated entries of The Fortran module give each function a double and a single form. Call them from the C library, which has them.

## Settings

Settings are not available here. The record of settings and its config text are in the Rust crate, the C library and the packages for Python, R, Perl, Java, C# and MATLAB.
