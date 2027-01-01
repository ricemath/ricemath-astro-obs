# Excel XLL

The main Excel page, with every function in plain words, is
[docs/excel.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md).
This page keeps the install and technical text of the native XLL.

## Install

The XLL supports **64-bit Excel for Windows desktop only**. It is not signed
and not published. It is never code-signed; the build has
no signing step or certificate placeholder. It wraps the C library with double
precision (`f64`) results and adds no formulas.

### Build

Run from the checkout root on a host with cargo, the installed
`x86_64-pc-windows-gnu` Rust target and mingw-w64 (`x86_64-w64-mingw32-gcc`).

Build the C static library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-astro-obs-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-astro-obs-capi --lib --crate-type staticlib -- --print native-static-libs
```

Take the native link libraries from Rust's `native-static-libs` output,
then link `excel-xll/src/xll.c` with
`target/x86_64-pc-windows-gnu/release/libricemath_astro_obs_capi.a` using
`x86_64-w64-mingw32-gcc -static-libgcc -shared` and the flags below. Output is
`target/xll/ricemath_astroobs.xll`. No SDK or signing tool is needed.

### Install and unblock

Do these steps by hand on your computer (manual installation on Windows):

1. Copy `ricemath_astroobs.xll` to a trusted folder you control. Keep it there
   while Excel uses it. Close any Excel session that already loaded an older copy.
2. The add-in is not signed and is never signed. For a downloaded file,
   right-click the XLL, select **Properties**, tick **Unblock**, then **Apply**
   and **OK** before adding it to Excel. If it came in a downloaded archive,
   unblock the archive before extracting, or unblock the extracted XLL.
   The checkbox may be absent when Windows has not marked the file as downloaded.
3. In 64-bit Windows Excel, select **File > Options > Add-ins**. At **Manage**,
   select **Excel Add-ins**, then **Go > Browse**. Select the XLL and enable it
   in the add-in list.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Verify the
   file's origin before allowing it. Organizational policy may block unsigned
   add-ins even after Unblock; ask the administrator to approve this installation.
   Do not disable security protections globally.
5. Try `=ASTROOBS.AIRMASS_SPHERICAL(0.5,758)`. Load only the XLL or the Office.js
   route, because their registered names overlap. Disable the add-in in the same
   dialog before removing or replacing its file.

## Which route

Use the [Office.js add-in](excel.md) where supported on Excel web, Mac and
Windows. Use the native XLL on Windows desktop when you want no web server
and faster calculations on large sheets. Both expose the same names,
`ASTROOBS.<ID>`: load only one route in an Excel session to avoid name conflicts.
The XLL cannot run in Excel web or on Mac, or in 32-bit Excel.

## Functions

The numerical worksheet functions are listed below. Arguments appear in formula order;
the last column gives the double-precision C function. The common C output and
error-detail pointers are handled by the XLL; do not pass them in a formula.
There are no enum-valued worksheet inputs. All scalar inputs must be finite.
Angles use radians (convert degrees with `RADIANS`). Length pairs share a unit;
wavelengths in flux-density conversion use angstroms (`A`). CCD rates share a
time unit, with whole-source electrons/time, sky and dark electrons/pixel/time,
and rms read and digitization noise in electrons/pixel. Pixel counts are
numbers of pixels. Surface brightness and pixel area share a solid-angle unit
(the table uses square arcseconds). Refractive indices, optical depths, airmass
and radius ratios are dimensionless.

Ranges are read row by row. `MAGNITUDE_TOTAL` needs at least one numeric cell.
`LANGLEY_FIT` needs equal-length numeric ranges with at least two points; it
returns one row of two cells: slope (mag/airmass), then intercept (mag). Leave
room for the result to spill, or use a two-cell array formula in older Excel.
The XLL accepts numeric and integer range cells; text, blanks, Boolean and error
cells are not silently filtered. Scalar results occupy one cell. Use your
Excel locale's argument separators and decimal separator.

| Excel name | Arguments and units | C function |
|---|---|---|
| `ASTROOBS.OZONE_COLUMN_FROM_DOBSON` | Column in Dobson units; result molecules per cm squared. Inputs must be finite and nonnegative; table wavelengths are positive and strictly increasing, with no extrapolation. | `rm_astroobs_ozone_column_from_dobson` |
| `ASTROOBS.OZONE_OPTICAL_DEPTH` | Cross section in cm squared per molecule; column in Dobson units; result dimensionless. Inputs must be finite and nonnegative; table wavelengths are positive and strictly increasing, with no extrapolation. | `rm_astroobs_ozone_optical_depth` |
| `ASTROOBS.OZONE_EXTINCTION_MAGNITUDE` | Optical depth and airmass dimensionless; result magnitudes. Inputs must be finite and nonnegative; table wavelengths are positive and strictly increasing, with no extrapolation. | `rm_astroobs_ozone_extinction_magnitude` |
| `ASTROOBS.OZONE_CROSS_SECTION_INTERPOLATED` | Positive increasing wavelengths, nonnegative cross sections in cm squared per molecule; scalar query in table unit. Inputs must be finite and nonnegative; table wavelengths are positive and strictly increasing, with no extrapolation. | `rm_astroobs_ozone_cross_section_interpolated` |
| `ASTROOBS.OZONE_OPTICAL_DEPTH_FROM_TABLE` | Positive increasing wavelengths, nonnegative cross sections, query in table unit, column in Dobson units; result dimensionless. Inputs must be finite and nonnegative; table wavelengths are positive and strictly increasing, with no extrapolation. | `rm_astroobs_ozone_optical_depth_from_table` |
| `ASTROOBS.AIRMASS_PLANE_PARALLEL` | `zenith`: Zenith distance in radians, finite in [0, pi/2). | `rm_astroobs_airmass_plane_parallel` |
| `ASTROOBS.AIRMASS_SPHERICAL` | `zenith`: Zenith distance in radians, finite in [0, pi/2].; `radius_ratio`: Planet radius / atmosphere height, dimensionless, finite in (0, Number.MAX_VALUE/4]. | `rm_astroobs_airmass_spherical` |
| `ASTROOBS.AIRMASS_EXPONENTIAL` | `zenith`: Zenith distance in radians, finite in [0, pi/2].; `radius_ratio`: Planet radius / scale height, dimensionless, finite in (0, Number.MAX_VALUE/4]. | `rm_astroobs_airmass_exponential` |
| `ASTROOBS.AIRMASS_YOUNG_IRVINE` | `zenith`: True zenith distance in radians, finite in [0, 80 degrees]. | `rm_astroobs_airmass_young_irvine` |
| `ASTROOBS.AIRMASS_HARDIE` | `zenith`: Apparent zenith distance in radians, finite in [0, 85 degrees]. | `rm_astroobs_airmass_hardie` |
| `ASTROOBS.AIRMASS_ROZENBERG` | `zenith`: Apparent zenith distance in radians, finite in [0, pi/2]. | `rm_astroobs_airmass_rozenberg` |
| `ASTROOBS.AIRMASS_KASTEN_YOUNG` | `zenith`: Apparent zenith distance in radians, finite in [0, pi/2]. | `rm_astroobs_airmass_kasten_young` |
| `ASTROOBS.AIRMASS_YOUNG` | `zenith`: True zenith distance in radians, finite in [0, pi/2]. | `rm_astroobs_airmass_young` |
| `ASTROOBS.AIRMASS_PICKERING` | `zenith`: Apparent zenith distance in radians, finite in [0, pi/2]. | `rm_astroobs_airmass_pickering` |
| `ASTROOBS.OBSERVED_MAGNITUDE` | `magnitude`: Extra-atmospheric magnitude in mag, finite.; `coefficient`: Extinction in mag per unit airmass, finite, either sign.; `airmass`: Dimensionless airmass, finite and at least zero. | `rm_astroobs_observed_magnitude` |
| `ASTROOBS.EXTRA_ATMOSPHERIC_MAGNITUDE` | `magnitude`: Observed magnitude in mag, finite.; `coefficient`: Extinction in mag per unit airmass, finite, either sign.; `airmass`: Dimensionless airmass, finite and at least zero. | `rm_astroobs_extra_atmospheric_magnitude` |
| `ASTROOBS.TRANSMISSION` | `optical_depth`: Dimensionless optical depth, finite and at least zero.; `airmass`: Dimensionless airmass, finite and at least zero. | `rm_astroobs_transmission` |
| `ASTROOBS.EXTINCTION_FROM_OPTICAL_DEPTH` | `optical_depth`: Dimensionless optical depth, finite, either sign. | `rm_astroobs_extinction_from_optical_depth` |
| `ASTROOBS.OPTICAL_DEPTH_FROM_EXTINCTION` | `coefficient`: Extinction in mag per unit airmass, finite, either sign. | `rm_astroobs_optical_depth_from_extinction` |
| `ASTROOBS.OPTICAL_DEPTH_POWER_LAW` | `tau_ref`: Dimensionless reference optical depth, finite and at least zero.; `wavelength`: Target wavelength in a common wavelength unit, finite and above zero.; `wavelength_ref`: Reference wavelength in a common wavelength unit, finite and above zero.; `exponent`: Dimensionless exponent, finite, either sign. | `rm_astroobs_optical_depth_power_law` |
| `ASTROOBS.ANGSTROM_EXPONENT` | `tau_1`: Dimensionless first optical depth, finite and above zero.; `wavelength_1`: First wavelength in a common wavelength unit, finite and above zero.; `tau_2`: Dimensionless second optical depth, finite and above zero.; `wavelength_2`: Second wavelength in a common wavelength unit, finite and above zero. | `rm_astroobs_angstrom_exponent` |
| `ASTROOBS.RAYLEIGH_OPTICAL_DEPTH` | `tau_ref`: Dimensionless reference optical depth, finite and at least zero.; `wavelength`: Target wavelength in a common wavelength unit, finite and above zero.; `wavelength_ref`: Reference wavelength in a common wavelength unit, finite and above zero.; `pressure`: Pressure in the reference pressure unit, finite and at least zero.; `pressure_ref`: Reference pressure in the same unit, finite and above zero. | `rm_astroobs_rayleigh_optical_depth` |
| `ASTROOBS.AB_MAGNITUDE` | `flux_density`: Flux density in Jy, finite and above zero. | `rm_astroobs_ab_magnitude` |
| `ASTROOBS.FLUX_DENSITY_FROM_AB` | `magnitude`: AB magnitude in mag, finite. | `rm_astroobs_flux_density_from_ab` |
| `ASTROOBS.ST_MAGNITUDE` | `flux_density`: Flux density in erg s^-1 cm^-2 A^-1, finite and above zero. | `rm_astroobs_st_magnitude` |
| `ASTROOBS.FLUX_DENSITY_FROM_ST` | `magnitude`: ST magnitude in mag, finite. | `rm_astroobs_flux_density_from_st` |
| `ASTROOBS.FLUX_NU_FROM_LAMBDA` | `flux_density`: Flux density in erg s^-1 cm^-2 A^-1, finite, either sign.; `wavelength`: Wavelength in angstrom, finite and above zero. | `rm_astroobs_flux_nu_from_lambda` |
| `ASTROOBS.FLUX_LAMBDA_FROM_NU` | `flux_density`: Flux density in Jy, finite, either sign.; `wavelength`: Wavelength in angstrom, finite and above zero. | `rm_astroobs_flux_lambda_from_nu` |
| `ASTROOBS.ZENITH_DISTANCE` | `hour_angle`: Westward hour angle in radians, finite.; `declination`: Northward declination in radians, finite in [-pi/2, pi/2].; `latitude`: Northward latitude in radians, finite in [-pi/2, pi/2]. | `rm_astroobs_zenith_distance` |
| `ASTROOBS.PARALLACTIC_ANGLE` | `hour_angle`: Westward hour angle in radians, finite.; `declination`: Northward declination in radians, finite in [-pi/2, pi/2].; `latitude`: Northward latitude in radians, finite in [-pi/2, pi/2]. | `rm_astroobs_parallactic_angle` |
| `ASTROOBS.HOUR_ANGLE_AT_ZENITH_DISTANCE` | `zenith`: Zenith distance in radians, finite in [0, pi].; `declination`: Northward declination in radians, finite in [-pi/2, pi/2].; `latitude`: Northward latitude in radians, finite in [-pi/2, pi/2]. | `rm_astroobs_hour_angle_at_zenith_distance` |
| `ASTROOBS.ZENITH_DISTANCE_RATE` | `hour_angle`: Westward hour angle in radians, finite.; `declination`: Northward declination in radians, finite in [-pi/2, pi/2].; `latitude`: Northward latitude in radians, finite in [-pi/2, pi/2]. | `rm_astroobs_zenith_distance_rate` |
| `ASTROOBS.PARALLACTIC_ANGLE_RATE` | `hour_angle`: Westward hour angle in radians, finite.; `declination`: Northward declination in radians, finite in [-pi/2, pi/2].; `latitude`: Northward latitude in radians, finite in [-pi/2, pi/2]. | `rm_astroobs_parallactic_angle_rate` |
| `ASTROOBS.MAGNITUDE_FROM_FLUX_RATIO` | `ratio`: Dimensionless flux ratio F1/F2, finite and above zero. | `rm_astroobs_magnitude_from_flux_ratio` |
| `ASTROOBS.FLUX_RATIO_FROM_MAGNITUDE` | `magnitude_difference`: Magnitude difference m1-m2 in mag, finite. | `rm_astroobs_flux_ratio_from_magnitude` |
| `ASTROOBS.MAGNITUDE_SUM` | `magnitude_1`: First magnitude in the same system, in mag, finite.; `magnitude_2`: Second magnitude in the same system, in mag, finite. | `rm_astroobs_magnitude_sum` |
| `ASTROOBS.DISTANCE_MODULUS` | `distance_pc`: Distance in parsecs, finite and above zero. | `rm_astroobs_distance_modulus` |
| `ASTROOBS.DISTANCE_FROM_MODULUS` | `modulus`: Distance modulus in mag, finite. | `rm_astroobs_distance_from_modulus` |
| `ASTROOBS.ABSOLUTE_MAGNITUDE` | `magnitude`: Apparent magnitude in mag, finite.; `distance_pc`: Distance in parsecs, finite and above zero. | `rm_astroobs_absolute_magnitude` |
| `ASTROOBS.LANGLEY_FIT` | `airmass`: Dimensionless range, row by row, at least two finite values, either sign.; `magnitude`: Range in mag, row by row, finite values, same count as airmass. | `rm_astroobs_langley_fit` |
| `ASTROOBS.MAGNITUDE_PER_PIXEL` | `surface_brightness`: Brightness in mag per square arcsecond, finite.; `pixel_area`: Area in square arcseconds, finite and above zero. | `rm_astroobs_magnitude_per_pixel` |
| `ASTROOBS.COUNT_RATE` | `magnitude`: Magnitude in mag, finite.; `zero_point`: Magnitude in mag giving one count per time unit, finite. | `rm_astroobs_count_rate` |
| `ASTROOBS.MAGNITUDE_TOTAL` | `magnitudes`: Nonempty range of finite magnitudes in mag in one system, read row by row. | `rm_astroobs_magnitude_total` |
| `ASTROOBS.SURFACE_BRIGHTNESS` | `magnitude`: Magnitude in mag, finite.; `pixel_area`: Area in square arcseconds, finite and above zero. | `rm_astroobs_surface_brightness` |
| `ASTROOBS.APPARENT_MAGNITUDE` | `absolute`: Magnitude in mag, finite.; `distance_pc`: Distance in parsecs, finite and above zero. | `rm_astroobs_apparent_magnitude` |
| `ASTROOBS.MAGNITUDE_ERROR_FROM_SNR` | `snr`: Signal-to-noise ratio, dimensionless, finite and above zero. | `rm_astroobs_magnitude_error_from_snr` |
| `ASTROOBS.PLATE_SCALE` | `focal_length`: Length in the common length unit, finite and above zero. | `rm_astroobs_plate_scale` |
| `ASTROOBS.ANGULAR_SIZE` | `size`: Centred size in the common length unit, finite and at least zero.; `focal_length`: Length in the common length unit, finite and above zero. | `rm_astroobs_angular_size` |
| `ASTROOBS.SIZE_FROM_ANGLE` | `angle`: Angular size in radians, finite in [0, pi).; `focal_length`: Length in the common length unit, finite and above zero. | `rm_astroobs_size_from_angle` |
| `ASTROOBS.FOCAL_PLANE_ANGLE` | `offset`: Offset in the common length unit, finite, either sign.; `focal_length`: Length in the common length unit, finite and above zero. | `rm_astroobs_focal_plane_angle` |
| `ASTROOBS.FOCAL_PLANE_OFFSET` | `angle`: Field angle in radians, finite with absolute value below pi/2.; `focal_length`: Length in the common length unit, finite and above zero. | `rm_astroobs_focal_plane_offset` |
| `ASTROOBS.DIFFRACTION_LIMIT` | `wavelength`: Length in the common length unit, finite and above zero.; `aperture`: Length in the common length unit, finite and above zero. | `rm_astroobs_diffraction_limit` |
| `ASTROOBS.DAWES_LIMIT` | `aperture`: Aperture diameter in millimetres, finite and above zero. | `rm_astroobs_dawes_limit` |
| `ASTROOBS.SEEING_FWHM_FRIED` | `wavelength`: Wavelength in a common length unit, finite and above zero.; `r0`: Fried parameter in the same length unit, finite and above zero. | `rm_astroobs_seeing_fwhm_fried` |
| `ASTROOBS.SEEING_FWHM_POWER` | `fwhm_ref`: Reference FWHM in radians, finite and above zero.; `wavelength`: Target wavelength in a common length unit, finite and above zero.; `reference_wavelength`: Reference wavelength in the same unit, finite and above zero. | `rm_astroobs_seeing_fwhm_power` |
| `ASTROOBS.REFRACTION_FROM_APPARENT` | `apparent_zenith`: Zenith distance in radians, finite in [0, pi/2].; `index`: Refractive index, dimensionless, finite and at least 1. | `rm_astroobs_refraction_from_apparent` |
| `ASTROOBS.REFRACTION_FROM_TRUE` | `true_zenith`: Zenith distance in radians, finite in [0, pi/2].; `index`: Refractive index, dimensionless, finite and at least 1. | `rm_astroobs_refraction_from_true` |
| `ASTROOBS.DIFFERENTIAL_REFRACTION` | `true_zenith`: Zenith distance in radians, finite in [0, pi/2].; `index_1`: Refractive index, dimensionless, finite and at least 1.; `index_2`: Refractive index, dimensionless, finite and at least 1. | `rm_astroobs_differential_refraction` |
| `ASTROOBS.REFRACTION_TAN_SERIES` | `apparent_zenith`: Zenith distance in radians, finite in [0, pi/2).; `a`: First coefficient in radians, finite.; `b`: Cubic coefficient in radians, finite. | `rm_astroobs_refraction_tan_series` |
| `ASTROOBS.REFRACTION_SHELL_FROM_APPARENT` | `apparent_zenith`: Zenith distance in radians, finite in [0, pi/2].; `index`: Refractive index, dimensionless, finite and at least 1.; `radius_ratio`: Planet radius / shell height, dimensionless, finite in (0, Number.MAX_VALUE/4]. | `rm_astroobs_refraction_shell_from_apparent` |
| `ASTROOBS.REFRACTION_SHELL_FROM_TRUE` | `true_zenith`: Zenith distance in radians, finite in [0, pi/2].; `index`: Refractive index, dimensionless, finite and at least 1.; `radius_ratio`: Planet radius / shell height, dimensionless, finite in (0, Number.MAX_VALUE/4]. | `rm_astroobs_refraction_shell_from_true` |
| `ASTROOBS.SIGNAL_TO_NOISE` | `source_rate`: Whole-source electrons per time unit, finite and at least zero.; `sky_rate`: Sky electrons per pixel per time unit, finite and at least zero.; `dark_rate`: Dark electrons per pixel per time unit, finite and at least zero.; `read_noise`: Read noise in electrons rms per pixel, finite and at least zero.; `pixels`: Aperture pixel count, may be fractional, finite and above zero.; `exposure`: Exposure in the rate time unit, finite and above zero. | `rm_astroobs_signal_to_noise` |
| `ASTROOBS.EXPOSURE_TIME` | `snr`: Signal-to-noise ratio, dimensionless, finite and above zero.; `source_rate`: Whole-source electrons per time unit, finite and above zero.; `sky_rate`: Sky electrons per pixel per time unit, finite and at least zero.; `dark_rate`: Dark electrons per pixel per time unit, finite and at least zero.; `read_noise`: Read noise in electrons rms per pixel, finite and at least zero.; `pixels`: Aperture pixel count, may be fractional, finite and above zero. | `rm_astroobs_exposure_time` |
| `ASTROOBS.LIMITING_SOURCE_RATE` | `snr`: Signal-to-noise ratio, dimensionless, finite and above zero.; `exposure`: Exposure in the rate time unit, finite and above zero.; `sky_rate`: Sky electrons per pixel per time unit, finite and at least zero.; `dark_rate`: Dark electrons per pixel per time unit, finite and at least zero.; `read_noise`: Read noise in electrons rms per pixel, finite and at least zero.; `pixels`: Aperture pixel count, may be fractional, finite and above zero. | `rm_astroobs_limiting_source_rate` |
| `ASTROOBS.SIGNAL_TO_NOISE_CCD` | `source_rate`: Whole-source electrons per time unit, finite and at least zero.; `sky_rate`: Sky electrons per pixel per time unit, finite and at least zero.; `dark_rate`: Dark electrons per pixel per time unit, finite and at least zero.; `read_noise`: Read noise in electrons rms per pixel, finite and at least zero.; `digitization_noise`: Digitization noise in electrons rms per pixel, finite and at least zero.; `pixels`: Aperture pixel count, may be fractional, finite and above zero.; `sky_pixels`: Sky-estimate pixel count, finite and above zero.; `exposure`: Exposure in the rate time unit, finite and above zero. | `rm_astroobs_signal_to_noise_ccd` |
| `ASTROOBS.EXPOSURE_TIME_CCD` | `snr`: Signal-to-noise ratio, dimensionless, finite and above zero.; `source_rate`: Whole-source electrons per time unit, finite and above zero.; `sky_rate`: Sky electrons per pixel per time unit, finite and at least zero.; `dark_rate`: Dark electrons per pixel per time unit, finite and at least zero.; `read_noise`: Read noise in electrons rms per pixel, finite and at least zero.; `digitization_noise`: Digitization noise in electrons rms per pixel, finite and at least zero.; `pixels`: Aperture pixel count, may be fractional, finite and above zero.; `sky_pixels`: Sky-estimate pixel count, finite and above zero. | `rm_astroobs_exposure_time_ccd` |
| `ASTROOBS.LIMITING_SOURCE_RATE_CCD` | `snr`: Signal-to-noise ratio, dimensionless, finite and above zero.; `exposure`: Exposure in the rate time unit, finite and above zero.; `sky_rate`: Sky electrons per pixel per time unit, finite and at least zero.; `dark_rate`: Dark electrons per pixel per time unit, finite and at least zero.; `read_noise`: Read noise in electrons rms per pixel, finite and at least zero.; `digitization_noise`: Digitization noise in electrons rms per pixel, finite and at least zero.; `pixels`: Aperture pixel count, may be fractional, finite and above zero.; `sky_pixels`: Sky-estimate pixel count, finite and above zero. | `rm_astroobs_limiting_source_rate_ccd` |


### `OZONE_COLUMN_FROM_DOBSON`

- **Call:** `=ASTROOBS.OZONE_COLUMN_FROM_DOBSON(dobson)`
- **In plain words:** Ozone: Molecules per square centimetre.
- **Inputs:**

| Name | Meaning |
|---|---|
| `dobson` | Ozone column in Dobson units, finite and nonnegative. |

- **Result:** Ozone: Molecules per square centimetre.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. Table calls do not extrapolate. The error names the input.
- **Example:**

```text
=ASTROOBS.OZONE_COLUMN_FROM_DOBSON(1) | 2.68678011180e+16
```

- **Method:** Uses the caller's cross section and column, with linear interpolation for tables.


### `OZONE_OPTICAL_DEPTH`

- **Call:** `=ASTROOBS.OZONE_OPTICAL_DEPTH(cross_section,dobson)`
- **In plain words:** Ozone: Dimensionless optical depth.
- **Inputs:**

| Name | Meaning |
|---|---|
| `cross_section` | Cross section in cm squared per molecule, finite and nonnegative. |
| `dobson` | Ozone column in Dobson units, finite and nonnegative. |

- **Result:** Ozone: Dimensionless optical depth.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. Table calls do not extrapolate. The error names the input.
- **Example:**

```text
=ASTROOBS.OZONE_OPTICAL_DEPTH(3e-21,300) | 0.0241810210062
```

- **Method:** Uses the caller's cross section and column, with linear interpolation for tables.


### `OZONE_EXTINCTION_MAGNITUDE`

- **Call:** `=ASTROOBS.OZONE_EXTINCTION_MAGNITUDE(optical_depth,airmass)`
- **In plain words:** Ozone: Extinction in magnitudes.
- **Inputs:**

| Name | Meaning |
|---|---|
| `optical_depth` | Dimensionless optical depth, finite and nonnegative. |
| `airmass` | Dimensionless airmass, finite and nonnegative. |

- **Result:** Ozone: Extinction in magnitudes.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. Table calls do not extrapolate. The error names the input.
- **Example:**

```text
=ASTROOBS.OZONE_EXTINCTION_MAGNITUDE(0.1,2) | 0.217147240952
```

- **Method:** Uses the caller's cross section and column, with linear interpolation for tables.


### `OZONE_CROSS_SECTION_INTERPOLATED`

- **Call:** `=ASTROOBS.OZONE_CROSS_SECTION_INTERPOLATED(wavelengths,cross_sections,wavelength)`
- **In plain words:** Ozone: Cross section in cm squared per molecule.
- **Inputs:**

| Name | Meaning |
|---|---|
| `wavelengths` | Wavelength range, at least two finite positive values, strictly increasing row by row. |
| `cross_sections` | Cross section range in cm squared per molecule, finite and nonnegative, same count as wavelengths. |
| `wavelength` | Query wavelength in the table unit, finite and inside the table. |

- **Result:** Ozone: Cross section in cm squared per molecule.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. Table calls do not extrapolate. The error names the input.
- **Example:**

```text
=ASTROOBS.OZONE_CROSS_SECTION_INTERPOLATED({500,600},{2e-21,4e-21},550) | 3.00000000000e-21
```

- **Method:** Uses the caller's cross section and column, with linear interpolation for tables.


### `OZONE_OPTICAL_DEPTH_FROM_TABLE`

- **Call:** `=ASTROOBS.OZONE_OPTICAL_DEPTH_FROM_TABLE(wavelengths,cross_sections,wavelength,dobson)`
- **In plain words:** Ozone: Dimensionless optical depth.
- **Inputs:**

| Name | Meaning |
|---|---|
| `wavelengths` | Wavelength range, at least two finite positive values, strictly increasing row by row. |
| `cross_sections` | Cross section range in cm squared per molecule, finite and nonnegative, same count as wavelengths. |
| `wavelength` | Query wavelength in the table unit, finite and inside the table. |
| `dobson` | Ozone column in Dobson units, finite and nonnegative. |

- **Result:** Ozone: Dimensionless optical depth.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. Table calls do not extrapolate. The error names the input.
- **Example:**

```text
=ASTROOBS.OZONE_OPTICAL_DEPTH_FROM_TABLE({500,600},{2e-21,4e-21},550,300) | 0.0241810210062
```

- **Method:** Uses the caller's cross section and column, with linear interpolation for tables.



## Uncertainty

Existing formulas do not change. The functions in this section are new names with `_U` at the end;
a cell holds one number, so the plain name cannot also return a standard deviation. The arguments are
the inputs in the same order as the plain function, then one standard deviation for each input in the
same order. An empty standard deviation cell counts as 0. Plain call and uncertain call:

```text
=ASTROOBS.AIRMASS_SPHERICAL(0.5, 758)
=ASTROOBS.AIRMASS_SPHERICAL_U(0.5, 758, 0.001, 0)
```

The result is one row of three cells: value, std_dev, note. The note cell is empty, or holds the
near_limit warning as text. An unavailable output has `#N/A` in the first two cells and the reason in
the note cell. A refused call (for example a negative std_dev) returns `#NUM!` in the first two cells,
with the reason in the note cell. Each row is the C function with `_u` at the end.

<!-- excel-u-table -->
| Excel name | Arguments | C function |
|---|---|---|
| `ASTROOBS.AIRMASS_PLANE_PARALLEL_U` | `zenith`, `zenith_std_dev` | `rm_astroobs_airmass_plane_parallel_u` |
| `ASTROOBS.AIRMASS_SPHERICAL_U` | `zenith`, `radius_ratio`, `zenith_std_dev`, `radius_ratio_std_dev` | `rm_astroobs_airmass_spherical_u` |
| `ASTROOBS.AIRMASS_EXPONENTIAL_U` | `zenith`, `radius_ratio`, `zenith_std_dev`, `radius_ratio_std_dev` | `rm_astroobs_airmass_exponential_u` |
| `ASTROOBS.OBSERVED_MAGNITUDE_U` | `magnitude`, `coefficient`, `airmass`, `magnitude_std_dev`, `coefficient_std_dev`, `airmass_std_dev` | `rm_astroobs_observed_magnitude_u` |
| `ASTROOBS.REFRACTION_FROM_APPARENT_U` | `apparent_zenith`, `index`, `apparent_zenith_std_dev`, `index_std_dev` | `rm_astroobs_refraction_from_apparent_u` |
| `ASTROOBS.REFRACTION_FROM_TRUE_U` | `true_zenith`, `index`, `true_zenith_std_dev`, `index_std_dev` | `rm_astroobs_refraction_from_true_u` |
| `ASTROOBS.DIFFERENTIAL_REFRACTION_U` | `true_zenith`, `index_1`, `index_2`, `true_zenith_std_dev`, `index_1_std_dev`, `index_2_std_dev` | `rm_astroobs_differential_refraction_u` |
| `ASTROOBS.REFRACTION_TAN_SERIES_U` | `apparent_zenith`, `a`, `b`, `apparent_zenith_std_dev`, `a_std_dev`, `b_std_dev` | `rm_astroobs_refraction_tan_series_u` |
| `ASTROOBS.ZENITH_DISTANCE_U` | `hour_angle`, `declination`, `latitude`, `hour_angle_std_dev`, `declination_std_dev`, `latitude_std_dev` | `rm_astroobs_zenith_distance_u` |
| `ASTROOBS.PARALLACTIC_ANGLE_U` | `hour_angle`, `declination`, `latitude`, `hour_angle_std_dev`, `declination_std_dev`, `latitude_std_dev` | `rm_astroobs_parallactic_angle_u` |
| `ASTROOBS.HOUR_ANGLE_AT_ZENITH_DISTANCE_U` | `zenith`, `declination`, `latitude`, `zenith_std_dev`, `declination_std_dev`, `latitude_std_dev` | `rm_astroobs_hour_angle_at_zenith_distance_u` |
| `ASTROOBS.EXTRA_ATMOSPHERIC_MAGNITUDE_U` | `magnitude`, `coefficient`, `airmass`, `magnitude_std_dev`, `coefficient_std_dev`, `airmass_std_dev` | `rm_astroobs_extra_atmospheric_magnitude_u` |
| `ASTROOBS.TRANSMISSION_U` | `optical_depth`, `airmass`, `optical_depth_std_dev`, `airmass_std_dev` | `rm_astroobs_transmission_u` |
| `ASTROOBS.EXTINCTION_FROM_OPTICAL_DEPTH_U` | `optical_depth`, `optical_depth_std_dev` | `rm_astroobs_extinction_from_optical_depth_u` |
| `ASTROOBS.OPTICAL_DEPTH_FROM_EXTINCTION_U` | `coefficient`, `coefficient_std_dev` | `rm_astroobs_optical_depth_from_extinction_u` |
| `ASTROOBS.MAGNITUDE_FROM_FLUX_RATIO_U` | `ratio`, `ratio_std_dev` | `rm_astroobs_magnitude_from_flux_ratio_u` |
| `ASTROOBS.FLUX_RATIO_FROM_MAGNITUDE_U` | `magnitude_difference`, `magnitude_difference_std_dev` | `rm_astroobs_flux_ratio_from_magnitude_u` |
| `ASTROOBS.MAGNITUDE_SUM_U` | `magnitude_1`, `magnitude_2`, `magnitude_1_std_dev`, `magnitude_2_std_dev` | `rm_astroobs_magnitude_sum_u` |
| `ASTROOBS.DISTANCE_MODULUS_U` | `distance_pc`, `distance_pc_std_dev` | `rm_astroobs_distance_modulus_u` |
| `ASTROOBS.DISTANCE_FROM_MODULUS_U` | `modulus`, `modulus_std_dev` | `rm_astroobs_distance_from_modulus_u` |
| `ASTROOBS.ABSOLUTE_MAGNITUDE_U` | `magnitude`, `distance_pc`, `magnitude_std_dev`, `distance_pc_std_dev` | `rm_astroobs_absolute_magnitude_u` |
| `ASTROOBS.MAGNITUDE_PER_PIXEL_U` | `surface_brightness`, `pixel_area`, `surface_brightness_std_dev`, `pixel_area_std_dev` | `rm_astroobs_magnitude_per_pixel_u` |
| `ASTROOBS.COUNT_RATE_U` | `magnitude`, `zero_point`, `magnitude_std_dev`, `zero_point_std_dev` | `rm_astroobs_count_rate_u` |
| `ASTROOBS.AB_MAGNITUDE_U` | `flux_density`, `flux_density_std_dev` | `rm_astroobs_ab_magnitude_u` |
| `ASTROOBS.FLUX_DENSITY_FROM_AB_U` | `magnitude`, `magnitude_std_dev` | `rm_astroobs_flux_density_from_ab_u` |
| `ASTROOBS.ST_MAGNITUDE_U` | `flux_density`, `flux_density_std_dev` | `rm_astroobs_st_magnitude_u` |
| `ASTROOBS.FLUX_DENSITY_FROM_ST_U` | `magnitude`, `magnitude_std_dev` | `rm_astroobs_flux_density_from_st_u` |
| `ASTROOBS.FLUX_NU_FROM_LAMBDA_U` | `flux_density`, `wavelength`, `flux_density_std_dev`, `wavelength_std_dev` | `rm_astroobs_flux_nu_from_lambda_u` |
| `ASTROOBS.FLUX_LAMBDA_FROM_NU_U` | `flux_density`, `wavelength`, `flux_density_std_dev`, `wavelength_std_dev` | `rm_astroobs_flux_lambda_from_nu_u` |
| `ASTROOBS.PLATE_SCALE_U` | `focal_length`, `focal_length_std_dev` | `rm_astroobs_plate_scale_u` |
| `ASTROOBS.ANGULAR_SIZE_U` | `size`, `focal_length`, `size_std_dev`, `focal_length_std_dev` | `rm_astroobs_angular_size_u` |
| `ASTROOBS.SIZE_FROM_ANGLE_U` | `angle`, `focal_length`, `angle_std_dev`, `focal_length_std_dev` | `rm_astroobs_size_from_angle_u` |
| `ASTROOBS.FOCAL_PLANE_ANGLE_U` | `offset`, `focal_length`, `offset_std_dev`, `focal_length_std_dev` | `rm_astroobs_focal_plane_angle_u` |
| `ASTROOBS.FOCAL_PLANE_OFFSET_U` | `angle`, `focal_length`, `angle_std_dev`, `focal_length_std_dev` | `rm_astroobs_focal_plane_offset_u` |
| `ASTROOBS.DIFFRACTION_LIMIT_U` | `wavelength`, `aperture`, `wavelength_std_dev`, `aperture_std_dev` | `rm_astroobs_diffraction_limit_u` |
| `ASTROOBS.DAWES_LIMIT_U` | `aperture`, `aperture_std_dev` | `rm_astroobs_dawes_limit_u` |
| `ASTROOBS.SEEING_FWHM_FRIED_U` | `wavelength`, `r0`, `wavelength_std_dev`, `r0_std_dev` | `rm_astroobs_seeing_fwhm_fried_u` |
| `ASTROOBS.SEEING_FWHM_POWER_U` | `fwhm_ref`, `wavelength`, `reference_wavelength`, `fwhm_ref_std_dev`, `wavelength_std_dev`, `reference_wavelength_std_dev` | `rm_astroobs_seeing_fwhm_power_u` |
| `ASTROOBS.SIGNAL_TO_NOISE_U` | `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `pixels`, `exposure`, `source_rate_std_dev`, `sky_rate_std_dev`, `dark_rate_std_dev`, `read_noise_std_dev`, `pixels_std_dev`, `exposure_std_dev` | `rm_astroobs_signal_to_noise_u` |
| `ASTROOBS.EXPOSURE_TIME_U` | `snr`, `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `pixels`, `snr_std_dev`, `source_rate_std_dev`, `sky_rate_std_dev`, `dark_rate_std_dev`, `read_noise_std_dev`, `pixels_std_dev` | `rm_astroobs_exposure_time_u` |
| `ASTROOBS.LIMITING_SOURCE_RATE_U` | `snr`, `exposure`, `sky_rate`, `dark_rate`, `read_noise`, `pixels`, `snr_std_dev`, `exposure_std_dev`, `sky_rate_std_dev`, `dark_rate_std_dev`, `read_noise_std_dev`, `pixels_std_dev` | `rm_astroobs_limiting_source_rate_u` |
| `ASTROOBS.OPTICAL_DEPTH_POWER_LAW_U` | `tau_ref`, `wavelength`, `wavelength_ref`, `exponent`, `tau_ref_std_dev`, `wavelength_std_dev`, `wavelength_ref_std_dev`, `exponent_std_dev` | `rm_astroobs_optical_depth_power_law_u` |
| `ASTROOBS.ANGSTROM_EXPONENT_U` | `tau_1`, `wavelength_1`, `tau_2`, `wavelength_2`, `tau_1_std_dev`, `wavelength_1_std_dev`, `tau_2_std_dev`, `wavelength_2_std_dev` | `rm_astroobs_angstrom_exponent_u` |
| `ASTROOBS.RAYLEIGH_OPTICAL_DEPTH_U` | `tau_ref`, `wavelength`, `wavelength_ref`, `pressure`, `pressure_ref`, `tau_ref_std_dev`, `wavelength_std_dev`, `wavelength_ref_std_dev`, `pressure_std_dev`, `pressure_ref_std_dev` | `rm_astroobs_rayleigh_optical_depth_u` |
| `ASTROOBS.ZENITH_DISTANCE_RATE_U` | `hour_angle`, `declination`, `latitude`, `hour_angle_std_dev`, `declination_std_dev`, `latitude_std_dev` | `rm_astroobs_zenith_distance_rate_u` |
| `ASTROOBS.PARALLACTIC_ANGLE_RATE_U` | `hour_angle`, `declination`, `latitude`, `hour_angle_std_dev`, `declination_std_dev`, `latitude_std_dev` | `rm_astroobs_parallactic_angle_rate_u` |
| `ASTROOBS.SURFACE_BRIGHTNESS_U` | `magnitude`, `pixel_area`, `magnitude_std_dev`, `pixel_area_std_dev` | `rm_astroobs_surface_brightness_u` |
| `ASTROOBS.APPARENT_MAGNITUDE_U` | `absolute`, `distance_pc`, `absolute_std_dev`, `distance_pc_std_dev` | `rm_astroobs_apparent_magnitude_u` |
| `ASTROOBS.MAGNITUDE_ERROR_FROM_SNR_U` | `snr`, `snr_std_dev` | `rm_astroobs_magnitude_error_from_snr_u` |
| `ASTROOBS.REFRACTION_SHELL_FROM_APPARENT_U` | `apparent_zenith`, `index`, `radius_ratio`, `apparent_zenith_std_dev`, `index_std_dev`, `radius_ratio_std_dev` | `rm_astroobs_refraction_shell_from_apparent_u` |
| `ASTROOBS.REFRACTION_SHELL_FROM_TRUE_U` | `true_zenith`, `index`, `radius_ratio`, `true_zenith_std_dev`, `index_std_dev`, `radius_ratio_std_dev` | `rm_astroobs_refraction_shell_from_true_u` |
| `ASTROOBS.SIGNAL_TO_NOISE_CCD_U` | `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels`, `exposure`, `source_rate_std_dev`, `sky_rate_std_dev`, `dark_rate_std_dev`, `read_noise_std_dev`, `digitization_noise_std_dev`, `pixels_std_dev`, `sky_pixels_std_dev`, `exposure_std_dev` | `rm_astroobs_signal_to_noise_ccd_u` |
| `ASTROOBS.EXPOSURE_TIME_CCD_U` | `snr`, `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels`, `snr_std_dev`, `source_rate_std_dev`, `sky_rate_std_dev`, `dark_rate_std_dev`, `read_noise_std_dev`, `digitization_noise_std_dev`, `pixels_std_dev`, `sky_pixels_std_dev` | `rm_astroobs_exposure_time_ccd_u` |
| `ASTROOBS.LIMITING_SOURCE_RATE_CCD_U` | `snr`, `exposure`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels`, `snr_std_dev`, `exposure_std_dev`, `sky_rate_std_dev`, `dark_rate_std_dev`, `read_noise_std_dev`, `digitization_noise_std_dev`, `pixels_std_dev`, `sky_pixels_std_dev` | `rm_astroobs_limiting_source_rate_ccd_u` |
| `ASTROOBS.OZONE_COLUMN_FROM_DOBSON_U` | `dobson`, `dobson_std_dev` | `rm_astroobs_ozone_column_from_dobson_u` |
| `ASTROOBS.OZONE_OPTICAL_DEPTH_U` | `cross_section`, `dobson`, `cross_section_std_dev`, `dobson_std_dev` | `rm_astroobs_ozone_optical_depth_u` |
| `ASTROOBS.OZONE_EXTINCTION_MAGNITUDE_U` | `optical_depth`, `airmass`, `optical_depth_std_dev`, `airmass_std_dev` | `rm_astroobs_ozone_extinction_magnitude_u` |
<!-- /excel-u-table -->

## Errors

Invalid numeric inputs and a relation with no value return `#NUM!` (Excel error
enum `xlerrNum = 36`). A range coercion failure, nonnumeric range cell, allocation
failure or other binding failure returns `#VALUE!` (`xlerrValue = 15`). Unequal
Langley lengths and empty ranges return `#NUM!`. Scalar argument conversion is
performed by Excel before the exported UDF is called. The XLL returns cell error
codes, without the Office.js hover-detail messages. See the [C API](c-api.md)
for core input rules and status codes.

## The declarations

`excel-xll/src/xll_abi.h` contains our own interoperability declarations, written
from public Excel C API reference facts as recorded in [PROVENANCE.md](../PROVENANCE.md).
No Microsoft SDK file is in the tree or fetched by the build. No Microsoft SDK
header, sample code or documentation text is copied. The declarations are project
code under the repository's `MIT OR Apache-2.0` licence, not a redistributed SDK.
This guide introduces no additional formula citation.

Compile-time size checks pin the Win64 layout: pointers are 8 bytes, `XCHAR` is
2 bytes, the `XLOPER12` type tag is at offset 24 and the operand is 32 bytes.
The declarations use `WINAPI`/`__stdcall` for callbacks and exports. Registration
uses `Q` operands, `B` double inputs and `$` for thread-safe UDFs. Range coercion
uses Excel-owned temporaries released by `xlFree`; returned operands use
thread-local storage and are consumed before the next call on that thread.

The ABI enum numbers are interoperability constants, not worksheet arguments:

| Enum | Number |
|---|---|
| `xltypeNum`, `xltypeStr`, `xltypeBool` | `0x0001`, `0x0002`, `0x0004` |
| `xltypeErr`, `xltypeMulti` | `0x0010`, `0x0040` |
| `xltypeMissing`, `xltypeNil`, `xltypeInt` | `0x0080`, `0x0100`, `0x0800` |
| `xlbitXLFree`, `xlbitDLLFree` | `0x1000`, `0x4000` |
| `xlerrValue`, `xlerrNum`, `xlretSuccess` | `15`, `36`, `0` |
| `xlSpecial`, `xlFree` | `0x4000`, `0x4000` |
| `xlCoerce`, `xlGetName`, `xlfRegister` | `0x4002`, `0x4009`, `149` |

## Example

The harness calls exported UDFs from airmass, flux density and SNR, and prints
numbers with `%.12g` (12 significant digits). The inputs are equivalent to:

```text
=ASTROOBS.AIRMASS_SPHERICAL(0.5,758)
=ASTROOBS.AB_MAGNITUDE(3631)
=ASTROOBS.EXPOSURE_TIME(10,100,5,0.1,3,9)
=ASTROOBS.AIRMASS_PLANE_PARALLEL(-1)
```

The last input deliberately returns `#NUM!`. These four lines are checked against
the marked block; the harness prints its replay and final test summary separately.

<!-- expected output of the XLL harness example -->
```text
airmass_spherical: 1.13926998512
ab_magnitude: -6.56222822304e-05
exposure_time: 1.88802071626
airmass_plane_parallel: #NUM!
```

## Dust and spectrum functions

The XLL has the 16 functions of dust curves and spectrum conventions. Each takes numbers only and
returns one number. An invalid input gives `#NUM!`, as the other functions do.

Nine of them start with a whole number that picks the curve, the air set or the velocity convention.
Type a number, not a name. A number that is not whole, or that the C library does not know, gives
`#NUM!`. Curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003).
Air set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. Convention: 0 radio, 1 optical,
2 relativistic.

None of the 16 functions has a form with an uncertainty (`_U`), because the C library has no
`_propagate` export for them. None takes a callback. The XLL has no single-precision form, as for all
functions.

| Excel name | Help and arguments | C function |
|---|---|---|
| `ASTROOBS.DUST_EXTINCTION_RATIO` | Result: dimensionless (wavelength in micrometre). Curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). Arguments: curve, wavelength_um, r_v. | `rm_astroobs_dust_extinction_ratio` |
| `ASTROOBS.DUST_EXTINCTION_COEFFICIENT` | Result: dimensionless (wavelength in micrometre). Curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). Arguments: curve, wavelength_um, r_v. | `rm_astroobs_dust_extinction_coefficient` |
| `ASTROOBS.DUST_EXTINCTION_MAGNITUDE` | Result: magnitudes (wavelength in micrometre). Curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). Arguments: curve, wavelength_um, r_v, colour_excess. | `rm_astroobs_dust_extinction_magnitude` |
| `ASTROOBS.FLUX_CORRECTED_FOR_EXTINCTION` | Result: the unit of the flux. Arguments: flux, extinction_magnitude. | `rm_astroobs_flux_corrected_for_extinction` |
| `ASTROOBS.COLOUR_EXCESS_FROM_LINE_RATIO` | Result: magnitudes. Arguments: observed_ratio, intrinsic_ratio, k_numerator, k_denominator. | `rm_astroobs_colour_excess_from_line_ratio` |
| `ASTROOBS.STELLAR_COLOUR_EXCESS` | Result: magnitudes. Arguments: nebular_colour_excess, stellar_to_nebular. | `rm_astroobs_stellar_colour_excess` |
| `ASTROOBS.AIR_REFRACTIVITY` | Result: dimensionless (vacuum wavelength in angstrom). Set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. Arguments: set, vacuum_wavelength. | `rm_astroobs_air_refractivity` |
| `ASTROOBS.AIR_WAVELENGTH_FROM_VACUUM` | Result: angstrom. Set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. Arguments: set, vacuum_wavelength. | `rm_astroobs_air_wavelength_from_vacuum` |
| `ASTROOBS.VACUUM_WAVELENGTH_FROM_AIR` | Result: angstrom. Set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. Arguments: set, air_wavelength. | `rm_astroobs_vacuum_wavelength_from_air` |
| `ASTROOBS.VELOCITY_FROM_REDSHIFT` | Result: km/s. Convention: 0 radio, 1 optical, 2 relativistic. Arguments: convention, redshift. | `rm_astroobs_velocity_from_redshift` |
| `ASTROOBS.REDSHIFT_FROM_VELOCITY` | Result: dimensionless. Convention: 0 radio, 1 optical, 2 relativistic. Arguments: convention, velocity_km_s. | `rm_astroobs_redshift_from_velocity` |
| `ASTROOBS.VELOCITY_FROM_WAVELENGTH` | Result: km/s (wavelengths in angstrom). Convention: 0 radio, 1 optical, 2 relativistic. Arguments: convention, wavelength, rest_wavelength. | `rm_astroobs_velocity_from_wavelength` |
| `ASTROOBS.LINE_WIDTH_KM_S` | Result: km/s (width and wavelength in one unit). Arguments: width, wavelength. | `rm_astroobs_line_width_km_s` |
| `ASTROOBS.LINE_WIDTH_INTRINSIC` | Result: the unit of the widths. Arguments: observed_width, instrumental_width. | `rm_astroobs_line_width_intrinsic` |
| `ASTROOBS.K_CORRECTION_POWER_LAW` | Result: magnitudes. Arguments: redshift, spectral_index. | `rm_astroobs_k_correction_power_law` |
| `ASTROOBS.LOG10_NU_L_NU` | Result: the log10 of nu L_nu in erg/s (flux density in Jy, wavelength in angstrom, distance in parsec). Arguments: flux_density_jy, wavelength, luminosity_distance_pc. | `rm_astroobs_log10_nu_l_nu` |

## Settings

The settings record is not available as a worksheet value: cells cannot own its aligned opaque
C pointer across recalculations. Config parsing, mutation and functions that consume that pointer
are excluded in [language coverage](language-coverage.md), including their C number forms.
The number forms of this language come with their own task. The stateless metadata functions are:

| Excel name | Arguments and result | C function |
|---|---|---|
| `ASTROOBS.VERSION` | No arguments; linked library version as text. | `rm_astroobs_version` |
| `ASTROOBS.SETTINGS_ALIGN` | No arguments; C settings alignment in bytes. | `rm_astroobs_settings_align` |
| `ASTROOBS.SETTINGS_KEY_COUNT` | No arguments; number of settings keys. | `rm_astroobs_settings_key_count` |
| `ASTROOBS.SETTINGS_INFO` | Zero-based index; one row of ten cells: kind, default value, min, max, key, default name, unit, citation, locator, text. Invalid indices give `#NUM!`. | `rm_astroobs_settings_info` |

For example, `=ASTROOBS.SETTINGS_INFO(0)` describes the first key. Leave ten cells free for its
result. No metadata call creates or changes settings. The record of settings and its config text are in the Rust crate, the C library and the packages for Python, R, Perl, Java, C# and MATLAB.

## Technical notes

### Build in the gate

Install prerequisites before the offline gate. Wine
is needed to run the harness.

```sh
nice -n 10 tools/gate.sh
```

The gate builds `target/xll/harness.exe` from
`excel-xll/tests/harness.c` with `-Wl,--export-all-symbols` and the same static
library and native link libraries. The included `replay.h` and `docs.h` are
compiled and linted as part of that translation unit. A successful gate exits zero and ends with `GATE GREEN`; check for
skipped XLL steps if a prerequisite is absent.

### Lint and tests

The cross compiler uses these flags, with warnings treated as errors:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion
-Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes
-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference
-Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src
```

The gate runs `clang-tidy --config-file=excel-xll/.clang-tidy --quiet`
with `--target=x86_64-w64-mingw32 -std=c11`, both project include directories
and the mingw system include directory. It runs cppcheck with
`--platform=win64 --enable=warning,style,performance,portability --error-exitcode=1
--inline-suppr --std=c11 --quiet` and both include directories. Each checks
`excel-xll/src/xll.c` and `excel-xll/tests/harness.c`, including their headers and
included test headers. A justified exception uses only
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
Do not weaken lint settings.

The harness supplies Excel's callback, loads the real XLL, verifies registrations,
checks exported UDFs against C result bits and replays f64 fixtures against native
reference results. It also checks errors, range shapes and registration failures.
After the gate has built the binaries, run its harness step from the checkout root:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-astro-obs-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_astroobs.xll target/xll/fixture_results.tsv tests/fixtures
```

The private wine prefix is `target/xll/wine`; the DLL overrides disable Mono and
HTML engine loading. No Excel installation is needed for this harness. This is
an ABI and calculation test; the Excel installation is not part of it.
`excel-xll/tests/docs.h` checks that each registered name occurs exactly once in
the function table and compares the example above line by line. Missing, extra
or changed example lines fail with the first differing document line. Missing
documentation fails. It also checks the unsigned-install wording and absence of
unfinished-work markers.
