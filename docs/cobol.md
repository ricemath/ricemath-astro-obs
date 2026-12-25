# COBOL

The COBOL binding calls the C library (`libricemath_astro_obs_capi`) with GnuCOBOL 3 or later. More on the
generated entries and on the tests in the gate is in `cobol/README.md`.

## Plain call

`RMCALL64` (double) and `RMCALL32` (single) take the function name, the count of numbers, one table of
numbers, a table of results, the error detail and a status. Status 0 is success. This program is
`cobol/tests/page_plain.cob`:

```cobol
      *> Page example: a plain call of plate_scale (focal length 1000.0) through RMCALL64.
      *> Build: see docs/cobol.md.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAGE-PLAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY RMASTRO.
       01 WS-NAME PIC X(40) VALUE "plate_scale".
       01 WS-N BINARY-LONG VALUE 1.
       01 WS-ARGS.
          05 WS-A COMP-2 OCCURS 64.
       01 WS-OUTS.
          05 WS-OUT COMP-2 OCCURS 2.
       01 WS-RC BINARY-LONG.
       PROCEDURE DIVISION.
           MOVE 1000.0 TO WS-A(1)
           CALL STATIC "RMCALL64" USING WS-NAME WS-N WS-ARGS WS-OUTS
              RM-ASTROOBS-ERROR-DETAIL WS-RC
           DISPLAY "status " WS-RC " value " WS-OUT(1)
           STOP RUN.
```

Build and run (from the repository root, after `cargo build --release -p ricemath-astro-obs-capi`):

```
cobc -x -free -I cobol/copy -o target/page_plain cobol/tests/page_plain.cob cobol/src/RMCALL64.cob \
  -L target/release -l ricemath_astro_obs_capi -Q -Wl,-rpath,$PWD/target/release
target/page_plain
```

Output:

```
status +0000000000 value 0.001
```

## Call with an uncertainty

`RMUNC64` is the `-U` entry. Put each input as a pair (value, standard deviation) in the plain argument order;
`RMU-HAS-CORR` 0 means independent inputs. The value is the same as the plain result. This program is
`cobol/tests/page_uncertain.cob`:

```cobol
      *> Page example: the same call of plate_scale with an uncertainty (focal length 1000.0,
      *> standard deviation 2.0) through RMUNC64.
      *> Build: see docs/cobol.md.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAGE-UNCERTAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY RMASTRO.
           COPY RMASTROU.
       PROCEDURE DIVISION.
           MOVE "plate_scale" TO RMU-NAME
           MOVE 1000.0 TO RMU-V(1)
           MOVE 2.0 TO RMU-U(1)
           MOVE 0 TO RMU-HAS-CORR
           CALL STATIC "RMUNC64" USING RMU-NAME RMU-PAIRS RMU-CORR
              RMU-HAS-CORR RMU-VALUE RMU-STD-DEV RMU-NOTE RMU-GRAD
              RMU-NOTE-TEXT RM-ASTROOBS-ERROR-DETAIL RMU-RC
           DISPLAY "status " RMU-RC " value " RMU-VALUE
              " std_dev " RMU-STD-DEV
           DISPLAY "gradient " RMU-G(1)
           STOP RUN.
```

Build and run:

```
cobc -x -free -I cobol/copy -o target/page_uncertain cobol/tests/page_uncertain.cob cobol/src/RMUNC64.cob \
  -L target/release -l ricemath_astro_obs_capi -Q -Wl,-rpath,$PWD/target/release
target/page_uncertain
```

Output:

```
status +0000000000 value 0.001 std_dev 2E-6
gradient -1E-6
```

## Functions with a -U entry

Each of these 57 functions can be called by name through `RMUNC64`. A function with a single-precision
form uses the same entry. A status of 0 can come with a note (`near_limit`, `unavailable`): read `RMU-NOTE-TEXT`
after each call.

- `airmass_plane_parallel`
- `airmass_spherical`
- `airmass_exponential`
- `observed_magnitude`
- `extra_atmospheric_magnitude`
- `transmission`
- `extinction_from_optical_depth`
- `optical_depth_from_extinction`
- `optical_depth_power_law`
- `angstrom_exponent`
- `rayleigh_optical_depth`
- `ab_magnitude`
- `flux_density_from_ab`
- `st_magnitude`
- `flux_density_from_st`
- `flux_nu_from_lambda`
- `flux_lambda_from_nu`
- `zenith_distance`
- `parallactic_angle`
- `hour_angle_at_zenith_distance`
- `zenith_distance_rate`
- `parallactic_angle_rate`
- `magnitude_from_flux_ratio`
- `flux_ratio_from_magnitude`
- `magnitude_sum`
- `distance_modulus`
- `distance_from_modulus`
- `absolute_magnitude`
- `magnitude_per_pixel`
- `count_rate`
- `surface_brightness`
- `apparent_magnitude`
- `magnitude_error_from_snr`
- `ozone_column_from_dobson`
- `ozone_optical_depth`
- `ozone_extinction_magnitude`
- `plate_scale`
- `angular_size`
- `size_from_angle`
- `focal_plane_angle`
- `focal_plane_offset`
- `diffraction_limit`
- `refraction_from_apparent`
- `refraction_from_true`
- `differential_refraction`
- `refraction_tan_series`
- `refraction_shell_from_apparent`
- `refraction_shell_from_true`
- `dawes_limit`
- `seeing_fwhm_fried`
- `seeing_fwhm_power`
- `signal_to_noise`
- `exposure_time`
- `limiting_source_rate`
- `signal_to_noise_ccd`
- `exposure_time_ccd`
- `limiting_source_rate_ccd`
