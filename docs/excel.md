# ricemath-astro-obs, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

This library does the sums that an observer of the night sky needs. It answers questions like these: how much of a star's light does the air take away? How long must the camera expose to get a clean picture? How big is one pixel on the sky? Amateur astronomers, students, and people who write software for telescopes use it. For example, you plan to take a picture of a faint galaxy low in the sky. You give the library the angle of the galaxy and the numbers of your camera. It tells you how much light the air takes away and how long you must expose. You can then plan the night before you go outside. Each function takes plain numbers and gives back one number or an error.

In Excel, you type a formula such as `=ASTROOBS.PLATE_SCALE(1000)` in a cell. The library adds 56 functions with the prefix `ASTROOBS.`. You can use them in any workbook, like the built-in functions.

## Install

There are two ways to add the functions. Choose one. Do not load both in one Excel session, because the names are the same.

| Way | Choose it when | Needs |
|---|---|---|
| **Office add-in** (Office.js and WebAssembly) | You use Excel on the web, on a Mac, or on Windows. | An Excel with `CustomFunctionsRuntime 1.1` and `SharedRuntime 1.1`, and a local HTTPS web server. |
| **XLL** (a native file) | You use 64-bit Excel for Windows desktop and want no web server. | 64-bit Excel for Windows. It does not work in Excel on the web, on a Mac or in 32-bit Excel. |

Both ways give the same 56 names and the same results. The steps for the XLL are in [the XLL guide](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel-xll.md). Neither way is in a package registry or in an app store: you build from a checkout of [the repository](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md). The steps below are for the Office add-in.

There is no import line. When the add-in is loaded, the names `ASTROOBS.<NAME>` work in every cell.

Steps (these steps are not run by the gate):

1. Use an Excel host with the manifest's `CustomFunctionsRuntime 1.1` and
   `SharedRuntime 1.1` requirements and custom-function sideload support.
   Install the `wasm32-unknown-unknown` Rust target if needed, and build locally:

   ```sh
   nice -n 10 cargo build --offline --locked --release -j 2 --target wasm32-unknown-unknown -p ricemath-astro-obs-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_astro_obs_wasm.wasm target/wasm/ricemath_astro_obs_wasm.wasm
   ```

2. Put the host TypeScript tools on `PATH` as described below. Check metadata and
   the manifest, then build the static assets:

   ```sh
   node excel/tools/addin.mjs functions-json --check
   node excel/tools/addin.mjs check-manifest
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build copies the module from `target/wasm/` when present. A message
   `SKIPPED: wasm module is not built` means you must build it and repeat this
   step before sideloading.

3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`,
   using a certificate trusted by your Excel host. Choose and configure the
   HTTPS server yourself. The `https://localhost:3000/` URLs in the manifest are
   sideload placeholders, not a deployed service. Preserve the directory layout;
   the runtime page is `/excel/src/functions.html`.
4. In a supported Excel host, choose **Insert > Add-ins > Upload My Add-in** and
   select `target/excel/dist/excel/manifest.xml`. Wait for the runtime to load,
   then enter `=ASTROOBS.AIRMASS_PLANE_PARALLEL(0.5)` in a cell.
5. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
   command is an owner check with separately installed tooling and network
   access. The gate performs only its local manifest checks. It does not run
   the online validator, serve HTTPS, open Excel or publish anything.

The library has no runtime dependency. Node 22 or later runs the checks.

## Quick start

**A result.** Type this formula in a cell and press Enter:

```text
=ASTROOBS.PLATE_SCALE(1000)
```

The cell shows the plate scale of a telescope with a focal length of 1000 mm, in radians for each millimetre. The checked output is:

```text
=ASTROOBS.PLATE_SCALE(1000) | 0.00100000000000
```

**An error.** Type a value that is not allowed. A focal length of 0 is not allowed:

```text
=ASTROOBS.PLATE_SCALE(0)
```

The cell shows `#NUM!`. When you hover over the cell, Excel shows the reason. The checked output is:

```text
=ASTROOBS.PLATE_SCALE(0) | #NUM!: focal_length: must be finite and greater than 0
```

The first part of each line is the formula. The part after `|` is the cell value (12 significant digits) or the error with its hover message.

## Functions

Every function takes numbers and gives one number, except `LANGLEY_FIT`, which gives two cells. Use a common length unit for lengths in one formula. Angles are radians. To change degrees to radians, use `RADIANS`. CCD rates share one time unit: source rates are total electrons for each time unit, sky and dark rates are electrons for each pixel for each time unit, and read and digitization noise are rms electrons for each pixel. `A^-1` in a flux unit means per angstrom. Formula examples use comma separators and decimal points. Use the separators of your Excel language if they differ.

Ranges: `MAGNITUDE_TOTAL` reads one nonempty range. `LANGLEY_FIT` reads two ranges of equal length with at least two points. Ranges are read row by row. `LANGLEY_FIT` fills one row of two cells: the slope (mag per airmass), then the intercept (mag). Leave the cell on the right empty.

| Function | What it does | Method |
|---|---|---|
| [`ASTROOBS.OZONE_COLUMN_FROM_DOBSON`](#ozone_column_from_dobson) | Ozone: Molecules per square centimetre. | `ozone_column_from_dobson` in the core library |
| [`ASTROOBS.OZONE_OPTICAL_DEPTH`](#ozone_optical_depth) | Ozone: Dimensionless optical depth. | `ozone_optical_depth` in the core library |
| [`ASTROOBS.OZONE_EXTINCTION_MAGNITUDE`](#ozone_extinction_magnitude) | Ozone: Extinction in magnitudes. | `ozone_extinction_magnitude` in the core library |
| [`ASTROOBS.OZONE_CROSS_SECTION_INTERPOLATED`](#ozone_cross_section_interpolated) | Ozone: Cross section in cm squared per molecule. | `ozone_cross_section_interpolated` in the core library |
| [`ASTROOBS.OZONE_OPTICAL_DEPTH_FROM_TABLE`](#ozone_optical_depth_from_table) | Ozone: Dimensionless optical depth. | `ozone_optical_depth_from_table` in the core library |
| [`ASTROOBS.AIRMASS_PLANE_PARALLEL`](#airmass_plane_parallel) | Airmass of a plane-parallel atmosphere. | `airmass_plane_parallel` in the core library |
| [`ASTROOBS.AIRMASS_SPHERICAL`](#airmass_spherical) | Airmass of a homogeneous spherical atmosphere. | `airmass_spherical` in the core library |
| [`ASTROOBS.AIRMASS_EXPONENTIAL`](#airmass_exponential) | Airmass of an exponential spherical atmosphere. | `airmass_exponential` in the core library |
| [`ASTROOBS.AIRMASS_YOUNG_IRVINE`](#airmass_young_irvine) | Airmass by the Young and Irvine fit. | `airmass_young_irvine` in the core library |
| [`ASTROOBS.AIRMASS_HARDIE`](#airmass_hardie) | Airmass by the Hardie formula. | `airmass_hardie` in the core library |
| [`ASTROOBS.AIRMASS_ROZENBERG`](#airmass_rozenberg) | Airmass by the Rozenberg formula. | `airmass_rozenberg` in the core library |
| [`ASTROOBS.AIRMASS_KASTEN_YOUNG`](#airmass_kasten_young) | Airmass by the Kasten and Young formula. | `airmass_kasten_young` in the core library |
| [`ASTROOBS.AIRMASS_YOUNG`](#airmass_young) | Airmass by the Young formula. | `airmass_young` in the core library |
| [`ASTROOBS.AIRMASS_PICKERING`](#airmass_pickering) | Airmass by the Pickering formula. | `airmass_pickering` in the core library |
| [`ASTROOBS.OBSERVED_MAGNITUDE`](#observed_magnitude) | Observed magnitude after atmospheric extinction. | `observed_magnitude` in the core library |
| [`ASTROOBS.EXTRA_ATMOSPHERIC_MAGNITUDE`](#extra_atmospheric_magnitude) | Remove atmospheric extinction. | `extra_atmospheric_magnitude` in the core library |
| [`ASTROOBS.TRANSMISSION`](#transmission) | Fraction of flux transmitted through the atmosphere. | `transmission` in the core library |
| [`ASTROOBS.EXTINCTION_FROM_OPTICAL_DEPTH`](#extinction_from_optical_depth) | Convert optical depth to an extinction coefficient. | `extinction_from_optical_depth` in the core library |
| [`ASTROOBS.OPTICAL_DEPTH_FROM_EXTINCTION`](#optical_depth_from_extinction) | Convert an extinction coefficient to optical depth. | `optical_depth_from_extinction` in the core library |
| [`ASTROOBS.OPTICAL_DEPTH_POWER_LAW`](#optical_depth_power_law) | Scale optical depth by a wavelength power law. | `optical_depth_power_law` in the core library |
| [`ASTROOBS.ANGSTROM_EXPONENT`](#angstrom_exponent) | Find the power-law exponent from two optical depths. | `angstrom_exponent` in the core library |
| [`ASTROOBS.RAYLEIGH_OPTICAL_DEPTH`](#rayleigh_optical_depth) | Scale Rayleigh optical depth by wavelength and pressure. | `rayleigh_optical_depth` in the core library |
| [`ASTROOBS.AB_MAGNITUDE`](#ab_magnitude) | AB magnitude from flux density. | `ab_magnitude` in the core library |
| [`ASTROOBS.FLUX_DENSITY_FROM_AB`](#flux_density_from_ab) | Flux density from AB magnitude. | `flux_density_from_ab` in the core library |
| [`ASTROOBS.ST_MAGNITUDE`](#st_magnitude) | ST magnitude from flux density. | `st_magnitude` in the core library |
| [`ASTROOBS.FLUX_DENSITY_FROM_ST`](#flux_density_from_st) | Flux density from ST magnitude. | `flux_density_from_st` in the core library |
| [`ASTROOBS.FLUX_NU_FROM_LAMBDA`](#flux_nu_from_lambda) | Convert wavelength flux density to frequency flux density. | `flux_nu_from_lambda` in the core library |
| [`ASTROOBS.FLUX_LAMBDA_FROM_NU`](#flux_lambda_from_nu) | Convert frequency flux density to wavelength flux density. | `flux_lambda_from_nu` in the core library |
| [`ASTROOBS.ZENITH_DISTANCE`](#zenith_distance) | Zenith distance of an object. | `zenith_distance` in the core library |
| [`ASTROOBS.PARALLACTIC_ANGLE`](#parallactic_angle) | Parallactic angle of an object. | `parallactic_angle` in the core library |
| [`ASTROOBS.HOUR_ANGLE_AT_ZENITH_DISTANCE`](#hour_angle_at_zenith_distance) | Hour angle at a specified zenith distance. | `hour_angle_at_zenith_distance` in the core library |
| [`ASTROOBS.ZENITH_DISTANCE_RATE`](#zenith_distance_rate) | Zenith distance derivative with respect to westward hour angle. | `zenith_distance_rate` in the core library |
| [`ASTROOBS.PARALLACTIC_ANGLE_RATE`](#parallactic_angle_rate) | Parallactic angle derivative with respect to westward hour angle. | `parallactic_angle_rate` in the core library |
| [`ASTROOBS.MAGNITUDE_FROM_FLUX_RATIO`](#magnitude_from_flux_ratio) | Magnitude difference from a flux ratio. | `magnitude_from_flux_ratio` in the core library |
| [`ASTROOBS.FLUX_RATIO_FROM_MAGNITUDE`](#flux_ratio_from_magnitude) | Flux ratio from a magnitude difference. | `flux_ratio_from_magnitude` in the core library |
| [`ASTROOBS.MAGNITUDE_SUM`](#magnitude_sum) | Combined magnitude of two sources. | `magnitude_sum` in the core library |
| [`ASTROOBS.DISTANCE_MODULUS`](#distance_modulus) | Distance modulus from distance. | `distance_modulus` in the core library |
| [`ASTROOBS.DISTANCE_FROM_MODULUS`](#distance_from_modulus) | Distance from distance modulus. | `distance_from_modulus` in the core library |
| [`ASTROOBS.ABSOLUTE_MAGNITUDE`](#absolute_magnitude) | Absolute magnitude from apparent magnitude and distance. | `absolute_magnitude` in the core library |
| [`ASTROOBS.LANGLEY_FIT`](#langley_fit) | Fit magnitudes against airmass with a least-squares line. | `langley_fit` in the core library |
| [`ASTROOBS.MAGNITUDE_PER_PIXEL`](#magnitude_per_pixel) | Magnitude of a pixel from surface brightness. | `magnitude_per_pixel` in the core library |
| [`ASTROOBS.COUNT_RATE`](#count_rate) | Count rate from an instrument zero point. | `count_rate` in the core library |
| [`ASTROOBS.MAGNITUDE_TOTAL`](#magnitude_total) | Combined magnitude of a range of sources. | `magnitude_total` in the core library |
| [`ASTROOBS.SURFACE_BRIGHTNESS`](#surface_brightness) | Surface brightness from pixel magnitude. | `surface_brightness` in the core library |
| [`ASTROOBS.APPARENT_MAGNITUDE`](#apparent_magnitude) | Apparent magnitude without extinction. | `apparent_magnitude` in the core library |
| [`ASTROOBS.MAGNITUDE_ERROR_FROM_SNR`](#magnitude_error_from_snr) | First-order magnitude error in the high-SNR approximation. | `magnitude_error_from_snr` in the core library |
| [`ASTROOBS.PLATE_SCALE`](#plate_scale) | On-axis plate scale. | `plate_scale` in the core library |
| [`ASTROOBS.ANGULAR_SIZE`](#angular_size) | Angular size of a centred focal-plane length. | `angular_size` in the core library |
| [`ASTROOBS.SIZE_FROM_ANGLE`](#size_from_angle) | Focal-plane size from angular size. | `size_from_angle` in the core library |
| [`ASTROOBS.FOCAL_PLANE_ANGLE`](#focal_plane_angle) | Field angle of a focal-plane offset. | `focal_plane_angle` in the core library |
| [`ASTROOBS.FOCAL_PLANE_OFFSET`](#focal_plane_offset) | Focal-plane offset from field angle. | `focal_plane_offset` in the core library |
| [`ASTROOBS.DIFFRACTION_LIMIT`](#diffraction_limit) | Angular radius of the first dark Airy ring. | `diffraction_limit` in the core library |
| [`ASTROOBS.DAWES_LIMIT`](#dawes_limit) | Empirical double-star angular limit from aperture diameter. | `dawes_limit` in the core library |
| [`ASTROOBS.SEEING_FWHM_FRIED`](#seeing_fwhm_fried) | Long-exposure seeing FWHM from the Fried parameter. | `seeing_fwhm_fried` in the core library |
| [`ASTROOBS.SEEING_FWHM_POWER`](#seeing_fwhm_power) | Seeing FWHM scaled with wavelength. | `seeing_fwhm_power` in the core library |
| [`ASTROOBS.REFRACTION_FROM_APPARENT`](#refraction_from_apparent) | Plane-parallel refraction from apparent zenith distance. | `refraction_from_apparent` in the core library |
| [`ASTROOBS.REFRACTION_FROM_TRUE`](#refraction_from_true) | Plane-parallel refraction from true zenith distance. | `refraction_from_true` in the core library |
| [`ASTROOBS.DIFFERENTIAL_REFRACTION`](#differential_refraction) | Differential refraction at two refractive indices. | `differential_refraction` in the core library |
| [`ASTROOBS.REFRACTION_TAN_SERIES`](#refraction_tan_series) | Two-term tangent refraction series with caller coefficients. | `refraction_tan_series` in the core library |
| [`ASTROOBS.REFRACTION_SHELL_FROM_APPARENT`](#refraction_shell_from_apparent) | Homogeneous shell refraction from apparent zenith distance. | `refraction_shell_from_apparent` in the core library |
| [`ASTROOBS.REFRACTION_SHELL_FROM_TRUE`](#refraction_shell_from_true) | Homogeneous shell refraction from true zenith distance. | `refraction_shell_from_true` in the core library |
| [`ASTROOBS.SIGNAL_TO_NOISE`](#signal_to_noise) | Signal-to-noise ratio. | `signal_to_noise` in the core library |
| [`ASTROOBS.EXPOSURE_TIME`](#exposure_time) | Exposure for a requested signal-to-noise ratio. | `exposure_time` in the core library |
| [`ASTROOBS.LIMITING_SOURCE_RATE`](#limiting_source_rate) | Faintest source rate for a requested signal-to-noise ratio. | `limiting_source_rate` in the core library |
| [`ASTROOBS.SIGNAL_TO_NOISE_CCD`](#signal_to_noise_ccd) | Signal-to-noise ratio including digitization and sky-estimate noise. | `signal_to_noise_ccd` in the core library |
| [`ASTROOBS.EXPOSURE_TIME_CCD`](#exposure_time_ccd) | Exposure for a requested signal-to-noise ratio including digitization and sky-estimate noise. | `exposure_time_ccd` in the core library |
| [`ASTROOBS.LIMITING_SOURCE_RATE_CCD`](#limiting_source_rate_ccd) | Faintest source rate for a requested signal-to-noise ratio including digitization and sky-estimate noise. | `limiting_source_rate_ccd` in the core library |
| [`ASTROOBS.DUST_EXTINCTION_RATIO`](#dust_extinction_ratio) | Extinction A(lambda)/A(V) of a dust curve. | `dust_extinction_ratio` in the core library |
| [`ASTROOBS.DUST_EXTINCTION_COEFFICIENT`](#dust_extinction_coefficient) | Extinction k = R_V A(lambda)/A(V) for each unit of E(B-V). | `dust_extinction_coefficient` in the core library |
| [`ASTROOBS.DUST_EXTINCTION_MAGNITUDE`](#dust_extinction_magnitude) | Extinction k E(B-V) at a wavelength. | `dust_extinction_magnitude` in the core library |
| [`ASTROOBS.FLUX_CORRECTED_FOR_EXTINCTION`](#flux_corrected_for_extinction) | Flux corrected for dust extinction. | `flux_corrected_for_extinction` in the core library |
| [`ASTROOBS.COLOUR_EXCESS_FROM_LINE_RATIO`](#colour_excess_from_line_ratio) | E(B-V) from an observed line ratio such as the Balmer decrement. | `colour_excess_from_line_ratio` in the core library |
| [`ASTROOBS.STELLAR_COLOUR_EXCESS`](#stellar_colour_excess) | Stellar E(B-V) from the nebular E(B-V). | `stellar_colour_excess` in the core library |
| [`ASTROOBS.AIR_REFRACTIVITY`](#air_refractivity) | Refractivity n - 1 of air. | `air_refractivity` in the core library |
| [`ASTROOBS.AIR_WAVELENGTH_FROM_VACUUM`](#air_wavelength_from_vacuum) | Air wavelength for a vacuum wavelength. | `air_wavelength_from_vacuum` in the core library |
| [`ASTROOBS.VACUUM_WAVELENGTH_FROM_AIR`](#vacuum_wavelength_from_air) | Vacuum wavelength for an air wavelength. | `vacuum_wavelength_from_air` in the core library |
| [`ASTROOBS.VELOCITY_FROM_REDSHIFT`](#velocity_from_redshift) | Velocity of a redshift in a Doppler convention. | `velocity_from_redshift` in the core library |
| [`ASTROOBS.REDSHIFT_FROM_VELOCITY`](#redshift_from_velocity) | Redshift of a velocity in a Doppler convention. | `redshift_from_velocity` in the core library |
| [`ASTROOBS.VELOCITY_FROM_WAVELENGTH`](#velocity_from_wavelength) | Velocity of a line from its wavelength and rest wavelength. | `velocity_from_wavelength` in the core library |
| [`ASTROOBS.LINE_WIDTH_KM_S`](#line_width_km_s) | Width of a line in km/s. | `line_width_km_s` in the core library |
| [`ASTROOBS.LINE_WIDTH_INTRINSIC`](#line_width_intrinsic) | Intrinsic line width after the instrument width is removed in quadrature. | `line_width_intrinsic` in the core library |
| [`ASTROOBS.K_CORRECTION_POWER_LAW`](#k_correction_power_law) | K correction of a power-law spectrum. | `k_correction_power_law` in the core library |
| [`ASTROOBS.LOG10_NU_L_NU`](#log10_nu_l_nu) | Log10 of nu L_nu from a flux density. | `log10_nu_l_nu` in the core library |

### `AIRMASS_PLANE_PARALLEL`

- **In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

- **Call:** `=ASTROOBS.AIRMASS_PLANE_PARALLEL(zenith)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | number | radians | Zenith distance in radians | finite in [0, pi/2) |

- **Result:** A number. The airmass. It has no unit. It is 1 straight overhead.

- **Errors:** Fails with `#NUM!` (invalid input) when `zenith` is not a finite number, is below 0, or is pi/2 or more. Fails with `#NUM!` (no value) when the result is too large for the number type. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.AIRMASS_PLANE_PARALLEL(0.5) | 1.13949392732
  ```

- **Method:** It returns 1 divided by the cosine of the zenith angle.

### `AIRMASS_SPHERICAL`

- **In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

- **Call:** `=ASTROOBS.AIRMASS_SPHERICAL(zenith,radius_ratio)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | number | radians | Zenith distance in radians | finite in [0, pi/2] |
  | `radius_ratio` | number | none | Planet radius / atmosphere height, dimensionless | finite in (0, Number.MAX_VALUE/4] |

- **Result:** A number. The airmass. It has no unit.

- **Errors:** Fails with `#NUM!` (invalid input) when `zenith` or `radius_ratio` is outside its range. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.AIRMASS_SPHERICAL(0.5,800) | 1.13928172304
  ```

- **Method:** It finds the length of a straight line through a round shell of air and divides it by the shell height.

### `AIRMASS_EXPONENTIAL`

- **In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

- **Call:** `=ASTROOBS.AIRMASS_EXPONENTIAL(zenith,radius_ratio)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | number | radians | Zenith distance in radians | finite in [0, pi/2] |
  | `radius_ratio` | number | none | Planet radius / scale height, dimensionless | finite in (0, Number.MAX_VALUE/4] |

- **Result:** A number. The airmass. It has no unit. It is exactly 1 straight overhead.

- **Errors:** Fails with `#NUM!` (invalid input) when `zenith` or `radius_ratio` is outside its range. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.AIRMASS_EXPONENTIAL(0.5,800) | 1.13907088577
  ```

- **Method:** It adds up the air density along the ray with a numerical integral.

### `AIRMASS_YOUNG_IRVINE`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

- **Call:** `=ASTROOBS.AIRMASS_YOUNG_IRVINE(zenith)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | number | radians | Zenith distance in radians (true) | finite in [0, 80 degrees] |

- **Result:** A number. The airmass. It has no unit. It is 1 straight overhead.

- **Errors:** Fails with `#NUM!` (invalid input) when `zenith` is not a finite number, is below 0, or is above 80 degrees. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.AIRMASS_YOUNG_IRVINE(0.5) | 1.13908583388
  ```

- **Method:** It uses the Young and Irvine (1967) fit in the secant of the true zenith distance.

### `AIRMASS_HARDIE`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

- **Call:** `=ASTROOBS.AIRMASS_HARDIE(zenith)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | number | radians | Zenith distance in radians (apparent) | finite in [0, 85 degrees] |

- **Result:** A number. The airmass. It has no unit. It is 1 straight overhead.

- **Errors:** Fails with `#NUM!` (invalid input) when `zenith` is not a finite number, is below 0, or is above 85 degrees. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.AIRMASS_HARDIE(0.5) | 1.13918237135
  ```

- **Method:** It uses the Hardie polynomial in the secant of the apparent zenith distance.

### `AIRMASS_ROZENBERG`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

- **Call:** `=ASTROOBS.AIRMASS_ROZENBERG(zenith)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | number | radians | Zenith distance in radians (apparent) | finite in [0, pi/2] |

- **Result:** A number. The airmass. It has no unit. It is 1 straight overhead.

- **Errors:** Fails with `#NUM!` (invalid input) when `zenith` is not a finite number, is below 0, or is above pi/2. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.AIRMASS_ROZENBERG(0.5) | 1.13949184312
  ```

- **Method:** It uses the Rozenberg formula for the apparent zenith distance.

### `AIRMASS_KASTEN_YOUNG`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

- **Call:** `=ASTROOBS.AIRMASS_KASTEN_YOUNG(zenith)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | number | radians | Zenith distance in radians (apparent) | finite in [0, pi/2] |

- **Result:** A number. The airmass. It has no unit. It is 1 straight overhead.

- **Errors:** Fails with `#NUM!` (invalid input) when `zenith` is not a finite number, is below 0, or is above pi/2. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.AIRMASS_KASTEN_YOUNG(0.5) | 1.13882662485
  ```

- **Method:** It uses the Kasten and Young (1989) formula for the apparent zenith distance.

### `AIRMASS_YOUNG`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

- **Call:** `=ASTROOBS.AIRMASS_YOUNG(zenith)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | number | radians | Zenith distance in radians (true) | finite in [0, pi/2] |

- **Result:** A number. The airmass. It has no unit. It is 1 straight overhead.

- **Errors:** Fails with `#NUM!` (invalid input) when `zenith` is not a finite number, is below 0, or is above pi/2. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.AIRMASS_YOUNG(0.5) | 1.13896928918
  ```

- **Method:** It uses the Young (1994) formula for the true zenith distance.

### `AIRMASS_PICKERING`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

- **Call:** `=ASTROOBS.AIRMASS_PICKERING(zenith)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | number | radians | Zenith distance in radians (apparent) | finite in [0, pi/2] |

- **Result:** A number. The airmass. It has no unit. It is 1 straight overhead.

- **Errors:** Fails with `#NUM!` (invalid input) when `zenith` is not a finite number, is below 0, or is above pi/2. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.AIRMASS_PICKERING(0.5) | 1.13890786571
  ```

- **Method:** It uses the Pickering (2002) formula for the apparent zenith distance.

### `OBSERVED_MAGNITUDE`

- **In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

- **Call:** `=ASTROOBS.OBSERVED_MAGNITUDE(magnitude,coefficient,airmass)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | number | mag | Extra-atmospheric magnitude in mag | finite |
  | `coefficient` | number | mag per airmass | Extinction in mag per unit airmass | finite, either sign |
  | `airmass` | number | none | Dimensionless airmass | finite and at least zero |

- **Result:** A number. The magnitude seen from the ground, in magnitudes.

- **Errors:** Fails with `#NUM!` (invalid input) when an input is not finite, or `airmass` is below 0. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.OBSERVED_MAGNITUDE(12,0.2,1.5) | 12.3000000000
  ```

- **Method:** It adds the coefficient times the airmass to the magnitude.

### `EXTRA_ATMOSPHERIC_MAGNITUDE`

- **In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

- **Call:** `=ASTROOBS.EXTRA_ATMOSPHERIC_MAGNITUDE(magnitude,coefficient,airmass)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | number | mag | Observed magnitude in mag | finite |
  | `coefficient` | number | mag per airmass | Extinction in mag per unit airmass | finite, either sign |
  | `airmass` | number | none | Dimensionless airmass | finite and at least zero |

- **Result:** A number. The magnitude above the air, in magnitudes.

- **Errors:** Fails with `#NUM!` (invalid input) when an input is not finite, or `airmass` is below 0. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.EXTRA_ATMOSPHERIC_MAGNITUDE(12.3,0.2,1.5) | 12.0000000000
  ```

- **Method:** It subtracts the coefficient times the airmass from the magnitude.

### `TRANSMISSION`

- **In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

- **Call:** `=ASTROOBS.TRANSMISSION(optical_depth,airmass)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `optical_depth` | number | none | Dimensionless optical depth | finite and at least zero |
  | `airmass` | number | none | Dimensionless airmass | finite and at least zero |

- **Result:** A number. A number from 0 to 1. It has no unit.

- **Errors:** Fails with `#NUM!` (invalid input) when `optical_depth` or `airmass` is not finite or is below 0. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.TRANSMISSION(0.1,1.5) | 0.860707976425
  ```

- **Method:** It returns e raised to minus the optical depth times the airmass.

### `EXTINCTION_FROM_OPTICAL_DEPTH`

- **In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

- **Call:** `=ASTROOBS.EXTINCTION_FROM_OPTICAL_DEPTH(optical_depth)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `optical_depth` | number | none | Dimensionless optical depth | finite, either sign |

- **Result:** A number. The extinction coefficient, in magnitudes for each unit of airmass.

- **Errors:** Fails with `#NUM!` (invalid input) when `optical_depth` is not finite. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.EXTINCTION_FROM_OPTICAL_DEPTH(0.1) | 0.108573620476
  ```

- **Method:** It multiplies the optical depth by 2.5 times the base-10 logarithm of e.

### `OPTICAL_DEPTH_FROM_EXTINCTION`

- **In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

- **Call:** `=ASTROOBS.OPTICAL_DEPTH_FROM_EXTINCTION(coefficient)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coefficient` | number | mag per airmass | Extinction in mag per unit airmass | finite, either sign |

- **Result:** A number. The optical depth. It has no unit.

- **Errors:** Fails with `#NUM!` (invalid input) when `coefficient` is not finite. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.OPTICAL_DEPTH_FROM_EXTINCTION(0.1) | 0.0921034037198
  ```

- **Method:** It multiplies the coefficient by 0.4 times the natural logarithm of 10.

### `OPTICAL_DEPTH_POWER_LAW`

- **In plain words:** Tells you the optical depth of the air at one colour, when you know it at another colour. It uses a power law.

- **Call:** `=ASTROOBS.OPTICAL_DEPTH_POWER_LAW(tau_ref,wavelength,wavelength_ref,exponent)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau_ref` | number | none | Dimensionless reference optical depth | finite and at least zero |
  | `wavelength` | number | common wavelength unit | Target wavelength in a common wavelength unit | finite and above zero |
  | `wavelength_ref` | number | common wavelength unit | Reference wavelength in a common wavelength unit | finite and above zero |
  | `exponent` | number | none | Dimensionless exponent | finite, either sign |

- **Result:** A number. Scale optical depth by a wavelength power law.

- **Errors:** Gives `#NUM!` when an input (`tau_ref`, `wavelength`, `wavelength_ref`, `exponent`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.OPTICAL_DEPTH_POWER_LAW(0.1,700,550,1.3) | 0.0730876577686
  ```

- **Method:** Scale optical depth by a wavelength power law.

### `ANGSTROM_EXPONENT`

- **In plain words:** Tells you the exponent of the power law that links the optical depth at two colours.

- **Call:** `=ASTROOBS.ANGSTROM_EXPONENT(tau_1,wavelength_1,tau_2,wavelength_2)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau_1` | number | none | Dimensionless first optical depth | finite and above zero |
  | `wavelength_1` | number | common wavelength unit | First wavelength in a common wavelength unit | finite and above zero |
  | `tau_2` | number | none | Dimensionless second optical depth | finite and above zero |
  | `wavelength_2` | number | common wavelength unit | Second wavelength in a common wavelength unit | finite and above zero |

- **Result:** A number. Find the power-law exponent from two optical depths.

- **Errors:** Gives `#NUM!` when an input (`tau_1`, `wavelength_1`, `tau_2`, `wavelength_2`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.ANGSTROM_EXPONENT(0.2,400,0.1,800) | 1.00000000000
  ```

- **Method:** Find the power-law exponent from two optical depths.

### `RAYLEIGH_OPTICAL_DEPTH`

- **In plain words:** Tells you the optical depth that the gas of the air causes at one colour and one pressure, from a known value.

- **Call:** `=ASTROOBS.RAYLEIGH_OPTICAL_DEPTH(tau_ref,wavelength,wavelength_ref,pressure,pressure_ref)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau_ref` | number | none | Dimensionless reference optical depth | finite and at least zero |
  | `wavelength` | number | common wavelength unit | Target wavelength in a common wavelength unit | finite and above zero |
  | `wavelength_ref` | number | common wavelength unit | Reference wavelength in a common wavelength unit | finite and above zero |
  | `pressure` | number | common pressure unit | Pressure in the reference pressure unit | finite and at least zero |
  | `pressure_ref` | number | none | Reference pressure in the same unit | finite and above zero |

- **Result:** A number. Scale Rayleigh optical depth by wavelength and pressure.

- **Errors:** Gives `#NUM!` when an input (`tau_ref`, `wavelength`, `wavelength_ref`, `pressure`, `pressure_ref`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.RAYLEIGH_OPTICAL_DEPTH(0.1,450,550,900,1013) | 0.198259390611
  ```

- **Method:** Scale Rayleigh optical depth by wavelength and pressure.

### `AB_MAGNITUDE`

- **In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

- **Call:** `=ASTROOBS.AB_MAGNITUDE(flux_density)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density` | number | Jy | Flux density in Jy | finite and above zero |

- **Result:** A number. The AB magnitude, in magnitudes.

- **Errors:** Fails with `#NUM!` (invalid input) when `flux_density` is not finite or is 0 or below. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.AB_MAGNITUDE(0.5) | 9.65257498916
  ```

- **Method:** It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.

### `FLUX_DENSITY_FROM_AB`

- **In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

- **Call:** `=ASTROOBS.FLUX_DENSITY_FROM_AB(magnitude)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | number | mag | AB magnitude in mag | finite |

- **Result:** A number. The flux density per unit of frequency, in jansky.

- **Errors:** Fails with `#NUM!` (invalid input) when `magnitude` is not finite. Fails with `#NUM!` (no value) when the result is too large or not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.FLUX_DENSITY_FROM_AB(20) | 0.0000363078054770
  ```

- **Method:** It raises 10 to the power of 0.4 times (8.90 minus the magnitude).

### `ST_MAGNITUDE`

- **In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

- **Call:** `=ASTROOBS.ST_MAGNITUDE(flux_density)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density` | number | erg s^-1 cm^-2 A^-1 | Flux density in erg s^-1 cm^-2 A^-1 | finite and above zero |

- **Result:** A number. The ST magnitude, in magnitudes.

- **Errors:** Fails with `#NUM!` (invalid input) when `flux_density` is not finite or is 0 or below. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.ST_MAGNITUDE(3.6e-9) | 0.00924374808178
  ```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.

### `FLUX_DENSITY_FROM_ST`

- **In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

- **Call:** `=ASTROOBS.FLUX_DENSITY_FROM_ST(magnitude)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | number | mag | ST magnitude in mag | finite |

- **Result:** A number. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

- **Errors:** Fails with `#NUM!` (invalid input) when `magnitude` is not finite. Fails with `#NUM!` (no value) when the result is too large or not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.FLUX_DENSITY_FROM_ST(21) | 1.44543977075e-17
  ```

- **Method:** It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).

### `FLUX_NU_FROM_LAMBDA`

- **In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

- **Call:** `=ASTROOBS.FLUX_NU_FROM_LAMBDA(flux_density,wavelength)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density` | number | erg s^-1 cm^-2 A^-1 | Flux density in erg s^-1 cm^-2 A^-1 | finite, either sign |
  | `wavelength` | number | angstrom | Wavelength in angstrom | finite and above zero |

- **Result:** A number. The flux density per unit of frequency, in jansky.

- **Errors:** Fails with `#NUM!` (invalid input) when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.FLUX_NU_FROM_LAMBDA(1e-9,5500) | 1009.03138797
  ```

- **Method:** It multiplies by the wavelength squared and a fixed unit factor.

### `FLUX_LAMBDA_FROM_NU`

- **In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

- **Call:** `=ASTROOBS.FLUX_LAMBDA_FROM_NU(flux_density,wavelength)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flux_density` | number | Jy | Flux density in Jy | finite, either sign |
  | `wavelength` | number | angstrom | Wavelength in angstrom | finite and above zero |

- **Result:** A number. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

- **Errors:** Fails with `#NUM!` (invalid input) when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.FLUX_LAMBDA_FROM_NU(0.5,5500) | 4.95524723967e-13
  ```

- **Method:** It divides by the wavelength squared and a fixed unit factor.

### `ZENITH_DISTANCE`

- **In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

- **Call:** `=ASTROOBS.ZENITH_DISTANCE(hour_angle,declination,latitude)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | number | radians | Westward hour angle in radians | finite |
  | `declination` | number | radians | Northward declination in radians | finite in [-pi/2, pi/2] |
  | `latitude` | number | radians | Northward latitude in radians | finite in [-pi/2, pi/2] |

- **Result:** A number. The zenith distance, in radians, from 0 to pi.

- **Errors:** Fails with `#NUM!` (invalid input) when an input is not finite or is outside its range. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.ZENITH_DISTANCE(0.3,0.2,0.7) | 0.565906384520
  ```

- **Method:** It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.

### `PARALLACTIC_ANGLE`

- **In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

- **Call:** `=ASTROOBS.PARALLACTIC_ANGLE(hour_angle,declination,latitude)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | number | radians | Westward hour angle in radians | finite |
  | `declination` | number | radians | Northward declination in radians | finite in [-pi/2, pi/2] |
  | `latitude` | number | radians | Northward latitude in radians | finite in [-pi/2, pi/2] |

- **Result:** A number. The parallactic angle, in radians, from minus pi to pi.

- **Errors:** Fails with `#NUM!` (invalid input) when an input is not finite or is outside its range. Fails with `#NUM!` (no value) when the object is at the zenith, where the angle has no value, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.PARALLACTIC_ANGLE(0.3,0.2,0.7) | 0.435152234944
  ```

- **Method:** It takes the arctangent of two parts of the direction of the zenith.

### `HOUR_ANGLE_AT_ZENITH_DISTANCE`

- **In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

- **Call:** `=ASTROOBS.HOUR_ANGLE_AT_ZENITH_DISTANCE(zenith,declination,latitude)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | number | radians | Zenith distance in radians | finite in [0, pi] |
  | `declination` | number | radians | Northward declination in radians | finite in [-pi/2, pi/2] |
  | `latitude` | number | radians | Northward latitude in radians | finite in [-pi/2, pi/2] |

- **Result:** A number. The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.

- **Errors:** Fails with `#NUM!` (invalid input) when an input is not finite or is outside its range. Fails with `#NUM!` (no value) when the object never reaches that zenith distance at this latitude. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.HOUR_ANGLE_AT_ZENITH_DISTANCE(1,0.2,0.7) | 0.988371287299
  ```

- **Method:** It solves the spherical law of cosines for the hour angle.

### `ZENITH_DISTANCE_RATE`

- **In plain words:** Tells you how fast the zenith distance of an object changes when the hour angle grows.

- **Call:** `=ASTROOBS.ZENITH_DISTANCE_RATE(hour_angle,declination,latitude)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | number | radians | Westward hour angle in radians | finite |
  | `declination` | number | radians | Northward declination in radians | finite in [-pi/2, pi/2] |
  | `latitude` | number | radians | Northward latitude in radians | finite in [-pi/2, pi/2] |

- **Result:** A number. Zenith distance derivative with respect to westward hour angle.

- **Errors:** Gives `#NUM!` when an input (`hour_angle`, `declination`, `latitude`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.ZENITH_DISTANCE_RATE(0.3,0.2,0.7) | 0.413145550503
  ```

- **Method:** Zenith distance derivative with respect to westward hour angle.

### `PARALLACTIC_ANGLE_RATE`

- **In plain words:** Tells you how fast the parallactic angle of an object changes when the hour angle grows.

- **Call:** `=ASTROOBS.PARALLACTIC_ANGLE_RATE(hour_angle,declination,latitude)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | number | radians | Westward hour angle in radians | finite |
  | `declination` | number | radians | Northward declination in radians | finite in [-pi/2, pi/2] |
  | `latitude` | number | radians | Northward latitude in radians | finite in [-pi/2, pi/2] |

- **Result:** A number. Parallactic angle derivative with respect to westward hour angle.

- **Errors:** Gives `#NUM!` when an input (`hour_angle`, `declination`, `latitude`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.PARALLACTIC_ANGLE_RATE(0.3,0.2,0.7) | 1.20044696109
  ```

- **Method:** Parallactic angle derivative with respect to westward hour angle.

### `MAGNITUDE_FROM_FLUX_RATIO`

- **In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

- **Call:** `=ASTROOBS.MAGNITUDE_FROM_FLUX_RATIO(ratio)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ratio` | number | none | Dimensionless flux ratio F1/F2 | finite and above zero |

- **Result:** A number. The magnitude of the first source minus the magnitude of the second, in magnitudes.

- **Errors:** Fails with `#NUM!` (invalid input) when `ratio` is not finite or is 0 or below. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.MAGNITUDE_FROM_FLUX_RATIO(2) | -0.752574989160
  ```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the ratio.

### `FLUX_RATIO_FROM_MAGNITUDE`

- **In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

- **Call:** `=ASTROOBS.FLUX_RATIO_FROM_MAGNITUDE(magnitude_difference)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude_difference` | number | mag | Magnitude difference m1-m2 in mag | finite |

- **Result:** A number. The flux of the first source divided by the flux of the second. No unit.

- **Errors:** Fails with `#NUM!` (invalid input) when `magnitude_difference` is not finite. Fails with `#NUM!` (no value) when the result is too large or not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.FLUX_RATIO_FROM_MAGNITUDE(1) | 0.398107170553
  ```

- **Method:** It raises 10 to the power of minus 0.4 times the difference.

### `MAGNITUDE_SUM`

- **In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

- **Call:** `=ASTROOBS.MAGNITUDE_SUM(magnitude_1,magnitude_2)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude_1` | number | mag | First magnitude in the same system, in mag | finite |
  | `magnitude_2` | number | mag | Second magnitude in the same system, in mag | finite |

- **Result:** A number. The magnitude of both sources together, in magnitudes.

- **Errors:** Fails with `#NUM!` (invalid input) when an input is not finite. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.MAGNITUDE_SUM(10,11) | 9.63614884223
  ```

- **Method:** It adds the two fluxes and changes the sum back into a magnitude.

### `DISTANCE_MODULUS`

- **In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

- **Call:** `=ASTROOBS.DISTANCE_MODULUS(distance_pc)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `distance_pc` | number | parsecs | Distance in parsecs | finite and above zero |

- **Result:** A number. The distance modulus, in magnitudes.

- **Errors:** Fails with `#NUM!` (invalid input) when `distance_pc` is not finite or is 0 or below. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.DISTANCE_MODULUS(100) | 5.00000000000
  ```

- **Method:** It returns 5 times the base-10 logarithm of the distance, minus 5.

### `DISTANCE_FROM_MODULUS`

- **In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

- **Call:** `=ASTROOBS.DISTANCE_FROM_MODULUS(modulus)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `modulus` | number | mag | Distance modulus in mag | finite |

- **Result:** A number. The distance, in parsec.

- **Errors:** Fails with `#NUM!` (invalid input) when `modulus` is not finite. Fails with `#NUM!` (no value) when the result is too large or not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.DISTANCE_FROM_MODULUS(5) | 100.000000000
  ```

- **Method:** It returns 10 raised to the power of (modulus plus 5) divided by 5.

### `ABSOLUTE_MAGNITUDE`

- **In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

- **Call:** `=ASTROOBS.ABSOLUTE_MAGNITUDE(magnitude,distance_pc)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | number | mag | Apparent magnitude in mag | finite |
  | `distance_pc` | number | parsecs | Distance in parsecs | finite and above zero |

- **Result:** A number. The absolute magnitude, in magnitudes.

- **Errors:** Fails with `#NUM!` (invalid input) when `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.ABSOLUTE_MAGNITUDE(4.8,10) | 4.80000000000
  ```

- **Method:** It subtracts the distance modulus from the apparent magnitude.

### `LANGLEY_FIT`

- **In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

- **Call:** `=ASTROOBS.LANGLEY_FIT(airmass,magnitude)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `airmass` | range of numbers | none | Dimensionless range, row by row | at least two finite values, either sign |
  | `magnitude` | range of numbers | mag | Range in mag, row by row | finite values, same count as airmass |

- **Result:** A row of two cells (numbers): the slope in mag per airmass, then the intercept in mag.

- **Errors:** Fails with `#NUM!` (invalid input) when the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. Fails with `#NUM!` (no value) when all airmass values are equal or the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.LANGLEY_FIT({1,1.5,2,2.5},{12.3,12.4,12.5,12.6}) | 0.200000000000, 12.1000000000
  ```

- **Method:** It fits a straight line to the points with least squares.

### `MAGNITUDE_PER_PIXEL`

- **In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

- **Call:** `=ASTROOBS.MAGNITUDE_PER_PIXEL(surface_brightness,pixel_area)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surface_brightness` | number | mag per square arcsecond | Brightness in mag per square arcsecond | finite |
  | `pixel_area` | number | square arcseconds | Area in square arcseconds | finite and above zero |

- **Result:** A number. The magnitude of one pixel, in magnitudes.

- **Errors:** Fails with `#NUM!` (invalid input) when `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.MAGNITUDE_PER_PIXEL(21,0.25) | 22.5051499783
  ```

- **Method:** It adds 2.5 times the base-10 logarithm of the pixel area.

### `COUNT_RATE`

- **In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

- **Call:** `=ASTROOBS.COUNT_RATE(magnitude,zero_point)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | number | mag | Magnitude in mag | finite |
  | `zero_point` | number | mag | Magnitude in mag giving one count per time unit | finite |

- **Result:** A number. The count rate, in counts for each time unit of the zero point.

- **Errors:** Fails with `#NUM!` (invalid input) when an input is not finite. Fails with `#NUM!` (no value) when the result is too large or not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.COUNT_RATE(15,25) | 10000.0000000
  ```

- **Method:** It raises 10 to the power of 0.4 times (zero point minus magnitude).

### `MAGNITUDE_TOTAL`

- **In plain words:** Tells you the magnitude of the sum of the light of several stars. You give the magnitudes in a range of cells.

- **Call:** `=ASTROOBS.MAGNITUDE_TOTAL(magnitudes)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitudes` | range of numbers | mag | Nonempty range of finite magnitudes in mag in one system, read row by row | finite |

- **Result:** A number. Combined magnitude of a range of sources.

- **Errors:** Gives `#NUM!` when an input (`magnitudes`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.MAGNITUDE_TOTAL({10,11,12}) | 9.51955988310
  ```

- **Method:** Combined magnitude of a range of sources.

### `SURFACE_BRIGHTNESS`

- **In plain words:** Tells you the brightness of the sky in magnitudes for each square arcsecond, from the magnitude of one pixel and the area of that pixel.

- **Call:** `=ASTROOBS.SURFACE_BRIGHTNESS(magnitude,pixel_area)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | number | mag | Magnitude in mag | finite |
  | `pixel_area` | number | square arcseconds | Area in square arcseconds | finite and above zero |

- **Result:** A number. Surface brightness from pixel magnitude.

- **Errors:** Gives `#NUM!` when an input (`magnitude`, `pixel_area`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.SURFACE_BRIGHTNESS(18,0.25) | 16.4948500217
  ```

- **Method:** Surface brightness from pixel magnitude.

### `APPARENT_MAGNITUDE`

- **In plain words:** Tells you how bright an object looks, from its absolute magnitude and its distance.

- **Call:** `=ASTROOBS.APPARENT_MAGNITUDE(absolute,distance_pc)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `absolute` | number | mag | Magnitude in mag | finite |
  | `distance_pc` | number | parsecs | Distance in parsecs | finite and above zero |

- **Result:** A number. Apparent magnitude without extinction.

- **Errors:** Gives `#NUM!` when an input (`absolute`, `distance_pc`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.APPARENT_MAGNITUDE(4.8,10) | 4.80000000000
  ```

- **Method:** Apparent magnitude without extinction.

### `MAGNITUDE_ERROR_FROM_SNR`

- **In plain words:** Tells you the size of the error of a magnitude, from the signal-to-noise ratio.

- **Call:** `=ASTROOBS.MAGNITUDE_ERROR_FROM_SNR(snr)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | number | none | Signal-to-noise ratio, dimensionless | finite and above zero |

- **Result:** A number. First-order magnitude error in the high-SNR approximation.

- **Errors:** Gives `#NUM!` when an input (`snr`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.MAGNITUDE_ERROR_FROM_SNR(50) | 0.0217147240952
  ```

- **Method:** First-order magnitude error in the high-SNR approximation.

### `PLATE_SCALE`

- **In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

- **Call:** `=ASTROOBS.PLATE_SCALE(focal_length)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | number | common length unit | Length in the common length unit | finite and above zero |

- **Result:** A number. Radians for each unit of length.

- **Errors:** Fails with `#NUM!` (invalid input) when `focal_length` is not finite or is 0 or below. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.PLATE_SCALE(1000) | 0.00100000000000
  ```

- **Method:** It returns 1 divided by the focal length.

### `ANGULAR_SIZE`

- **In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

- **Call:** `=ASTROOBS.ANGULAR_SIZE(size,focal_length)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `size` | number | common length unit | Centred size in the common length unit | finite and at least zero |
  | `focal_length` | number | common length unit | Length in the common length unit | finite and above zero |

- **Result:** A number. The angle, in radians.

- **Errors:** Fails with `#NUM!` (invalid input) when `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.ANGULAR_SIZE(10,1000) | 0.00999991666792
  ```

- **Method:** It returns 2 times the arctangent of the size divided by twice the focal length.

### `SIZE_FROM_ANGLE`

- **In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

- **Call:** `=ASTROOBS.SIZE_FROM_ANGLE(angle,focal_length)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | number | radians | Angular size in radians | finite in [0, pi) |
  | `focal_length` | number | common length unit | Length in the common length unit | finite and above zero |

- **Result:** A number. The length on the sensor, in the unit of `focal_length`.

- **Errors:** Fails with `#NUM!` (invalid input) when `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.SIZE_FROM_ANGLE(0.01,1000) | 10.0000833342
  ```

- **Method:** It returns 2 times the focal length times the tangent of half the angle.

### `FOCAL_PLANE_ANGLE`

- **In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

- **Call:** `=ASTROOBS.FOCAL_PLANE_ANGLE(offset,focal_length)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `offset` | number | common length unit | Offset in the common length unit | finite, either sign |
  | `focal_length` | number | common length unit | Length in the common length unit | finite and above zero |

- **Result:** A number. The angle from the axis, in radians.

- **Errors:** Fails with `#NUM!` (invalid input) when `offset` is not finite, or `focal_length` is not finite or is 0 or below. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.FOCAL_PLANE_ANGLE(5,1000) | 0.00499995833396
  ```

- **Method:** It returns the arctangent of the offset divided by the focal length.

### `FOCAL_PLANE_OFFSET`

- **In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

- **Call:** `=ASTROOBS.FOCAL_PLANE_OFFSET(angle,focal_length)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | number | radians | Field angle in radians | finite with absolute value below pi/2 |
  | `focal_length` | number | common length unit | Length in the common length unit | finite and above zero |

- **Result:** A number. The signed distance from the centre, in the unit of `focal_length`.

- **Errors:** Fails with `#NUM!` (invalid input) when `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.FOCAL_PLANE_OFFSET(0.005,1000) | 5.00004166708
  ```

- **Method:** It returns the focal length times the tangent of the angle.

### `DIFFRACTION_LIMIT`

- **In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

- **Call:** `=ASTROOBS.DIFFRACTION_LIMIT(wavelength,aperture)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavelength` | number | common length unit | Length in the common length unit | finite and above zero |
  | `aperture` | number | common length unit | Length in the common length unit | finite and above zero |

- **Result:** A number. The radius of the first dark ring of the blur of a point, in radians.

- **Errors:** Fails with `#NUM!` (invalid input) when `wavelength` or `aperture` is not finite or is 0 or below. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.DIFFRACTION_LIMIT(0.00055,200) | 0.00000335409220099
  ```

- **Method:** It returns 1.22 times the wavelength divided by the aperture.

### `DAWES_LIMIT`

- **In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

- **Call:** `=ASTROOBS.DAWES_LIMIT(aperture)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `aperture` | number | millimetres | Aperture diameter | finite and above zero |

- **Result:** Angular separation in radians.
- **Errors:** Fails with `#NUM!` when aperture is not finite or is 0 or below. The hover message names the input.
- **Example:**

  ```text
  =ASTROOBS.DAWES_LIMIT(200) | 0.00000281191935044
  ```

- **Method:** Returns 116 divided by aperture in arcseconds, converted to radians.

### `SEEING_FWHM_FRIED`

- **In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

- **Call:** `=ASTROOBS.SEEING_FWHM_FRIED(wavelength,r0)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavelength` | number | common length unit | Observing wavelength | finite and above zero |
  | `r0` | number | common length unit | Fried parameter at the observing wavelength | finite and above zero |

- **Result:** Seeing FWHM in radians.
- **Errors:** Fails with `#NUM!` when either input is not finite or is 0 or below. The hover message names the input.
- **Example:**

  ```text
  =ASTROOBS.SEEING_FWHM_FRIED(0.00055,0.1) | 0.00539000000000
  ```

- **Method:** Returns 0.98 times wavelength divided by the Fried parameter.

### `SEEING_FWHM_POWER`

- **In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

- **Call:** `=ASTROOBS.SEEING_FWHM_POWER(fwhm_ref,wavelength,reference_wavelength)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fwhm_ref` | number | radians | Reference FWHM | finite and above zero |
  | `wavelength` | number | common length unit | Target wavelength | finite and above zero |
  | `reference_wavelength` | number | common length unit | Reference wavelength | finite and above zero |

- **Result:** Scaled seeing FWHM in radians.
- **Errors:** Fails with `#NUM!` when an input is not finite or is 0 or below. The hover message names the input.
- **Example:**

  ```text
  =ASTROOBS.SEEING_FWHM_POWER(0.000001,0.00055,0.0005) | 9.81118495726e-7
  ```

- **Method:** Multiplies the reference FWHM by the wavelength ratio to the power -1/5.

### `REFRACTION_FROM_APPARENT`

- **In plain words:** Tells you how much the air lifts a star, when you know where you see it.

- **Call:** `=ASTROOBS.REFRACTION_FROM_APPARENT(apparent_zenith,index)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `apparent_zenith` | number | radians | Zenith distance in radians | finite in [0, pi/2] |
  | `index` | number | none | Refractive index, dimensionless | finite and at least 1 |

- **Result:** A number. The size of the bend, in radians.

- **Errors:** Fails with `#NUM!` (invalid input) when `apparent_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.REFRACTION_FROM_APPARENT(1,1.0003) | 0.000467392446707
  ```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `REFRACTION_FROM_TRUE`

- **In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

- **Call:** `=ASTROOBS.REFRACTION_FROM_TRUE(true_zenith,index)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `true_zenith` | number | radians | Zenith distance in radians | finite in [0, pi/2] |
  | `index` | number | none | Refractive index, dimensionless | finite and at least 1 |

- **Result:** A number. The size of the bend, in radians.

- **Errors:** Fails with `#NUM!` (invalid input) when `true_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.REFRACTION_FROM_TRUE(1,1.0003) | 0.000466912446633
  ```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `DIFFERENTIAL_REFRACTION`

- **In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

- **Call:** `=ASTROOBS.DIFFERENTIAL_REFRACTION(true_zenith,index_1,index_2)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `true_zenith` | number | radians | Zenith distance in radians | finite in [0, pi/2] |
  | `index_1` | number | none | Refractive index, dimensionless | finite and at least 1 |
  | `index_2` | number | none | Refractive index, dimensionless | finite and at least 1 |

- **Result:** A number. The difference between the two bends, in radians. It changes sign when you swap the colours.

- **Errors:** Fails with `#NUM!` (invalid input) when `true_zenith` is outside its range, or an index is below 1 or not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.DIFFERENTIAL_REFRACTION(1,1.0003,1.0004) | 0.000155499930154
  ```

- **Method:** It subtracts the two refraction values.

### `REFRACTION_TAN_SERIES`

- **In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

- **Call:** `=ASTROOBS.REFRACTION_TAN_SERIES(apparent_zenith,a,b)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `apparent_zenith` | number | radians | Zenith distance in radians | finite in [0, pi/2) |
  | `a` | number | radians | First coefficient in radians | finite |
  | `b` | number | radians | Cubic coefficient in radians | finite |

- **Result:** A number. The size of the bend, in radians.

- **Errors:** Fails with `#NUM!` (invalid input) when `apparent_zenith` is outside its range, or `a` or `b` is not finite. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.REFRACTION_TAN_SERIES(1,0.0002,-3e-7) | 0.000310348288407
  ```

- **Method:** It returns a times the tangent of the zenith angle plus b times its cube.

### `REFRACTION_SHELL_FROM_APPARENT`

- **In plain words:** Tells you how much the air bends the light, from the apparent zenith distance. It treats the air as a thin round shell.

- **Call:** `=ASTROOBS.REFRACTION_SHELL_FROM_APPARENT(apparent_zenith,index,radius_ratio)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `apparent_zenith` | number | radians | Zenith distance in radians | finite in [0, pi/2] |
  | `index` | number | none | Refractive index, dimensionless | finite and at least 1 |
  | `radius_ratio` | number | none | Planet radius / shell height, dimensionless | finite in (0, Number.MAX_VALUE/4] |

- **Result:** A number. Homogeneous shell refraction from apparent zenith distance.

- **Errors:** Gives `#NUM!` when an input (`apparent_zenith`, `index`, `radius_ratio`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.REFRACTION_SHELL_FROM_APPARENT(1,1.0003,800) | 0.000465401207556
  ```

- **Method:** Homogeneous shell refraction from apparent zenith distance.

### `REFRACTION_SHELL_FROM_TRUE`

- **In plain words:** Tells you how much the air bends the light, from the true zenith distance. It treats the air as a thin round shell.

- **Call:** `=ASTROOBS.REFRACTION_SHELL_FROM_TRUE(true_zenith,index,radius_ratio)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `true_zenith` | number | radians | Zenith distance in radians | finite in [0, pi/2] |
  | `index` | number | none | Refractive index, dimensionless | finite and at least 1 |
  | `radius_ratio` | number | none | Planet radius / shell height, dimensionless | finite in (0, Number.MAX_VALUE/4] |

- **Result:** A number. Homogeneous shell refraction from true zenith distance.

- **Errors:** Gives `#NUM!` when an input (`true_zenith`, `index`, `radius_ratio`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.REFRACTION_SHELL_FROM_TRUE(1,1.0003,800) | 0.000464928143937
  ```

- **Method:** Homogeneous shell refraction from true zenith distance.

### `SIGNAL_TO_NOISE`

- **In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

- **Call:** `=ASTROOBS.SIGNAL_TO_NOISE(source_rate,sky_rate,dark_rate,read_noise,pixels,exposure)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `source_rate` | number | electrons per time unit | Whole-source electrons per time unit | finite and at least zero |
  | `sky_rate` | number | electrons per pixel per time unit | Sky electrons per pixel per time unit | finite and at least zero |
  | `dark_rate` | number | electrons per pixel per time unit | Dark electrons per pixel per time unit | finite and at least zero |
  | `read_noise` | number | electrons rms per pixel | Read noise in electrons rms per pixel | finite and at least zero |
  | `pixels` | number | none | Aperture pixel count, may be fractional | finite and above zero |
  | `exposure` | number | common time unit | Exposure in the rate time unit | finite and above zero |

- **Result:** A number. The signal-to-noise ratio. It has no unit.

- **Errors:** Fails with `#NUM!` (invalid input) when an input is not finite or is outside its range. Fails with `#NUM!` (no value) when all noise and the source are 0, or the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.SIGNAL_TO_NOISE(100,20,0.01,5,25,60) | 31.3453784646
  ```

- **Method:** It divides the source count by the square root of the total variance of the counts.

### `EXPOSURE_TIME`

- **In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

- **Call:** `=ASTROOBS.EXPOSURE_TIME(snr,source_rate,sky_rate,dark_rate,read_noise,pixels)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | number | none | Signal-to-noise ratio, dimensionless | finite and above zero |
  | `source_rate` | number | electrons per time unit | Whole-source electrons per time unit | finite and above zero |
  | `sky_rate` | number | electrons per pixel per time unit | Sky electrons per pixel per time unit | finite and at least zero |
  | `dark_rate` | number | electrons per pixel per time unit | Dark electrons per pixel per time unit | finite and at least zero |
  | `read_noise` | number | electrons rms per pixel | Read noise in electrons rms per pixel | finite and at least zero |
  | `pixels` | number | none | Aperture pixel count, may be fractional | finite and above zero |

- **Result:** A number. The exposure time, in the time unit of the rates.

- **Errors:** Fails with `#NUM!` (invalid input) when an input is not finite or is outside its range. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.EXPOSURE_TIME(10,100,20,0.01,5,25) | 6.90733519652
  ```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the time.

### `LIMITING_SOURCE_RATE`

- **In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

- **Call:** `=ASTROOBS.LIMITING_SOURCE_RATE(snr,exposure,sky_rate,dark_rate,read_noise,pixels)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | number | none | Signal-to-noise ratio, dimensionless | finite and above zero |
  | `exposure` | number | common time unit | Exposure in the rate time unit | finite and above zero |
  | `sky_rate` | number | electrons per pixel per time unit | Sky electrons per pixel per time unit | finite and at least zero |
  | `dark_rate` | number | electrons per pixel per time unit | Dark electrons per pixel per time unit | finite and at least zero |
  | `read_noise` | number | electrons rms per pixel | Read noise in electrons rms per pixel | finite and at least zero |
  | `pixels` | number | none | Aperture pixel count, may be fractional | finite and above zero |

- **Result:** A number. The source rate, in electrons for each time unit from the whole source.

- **Errors:** Fails with `#NUM!` (invalid input) when an input is not finite or is outside its range. Fails with `#NUM!` (no value) when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.LIMITING_SOURCE_RATE(10,60,20,0.01,5,25) | 30.0190414035
  ```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the source rate.

### `SIGNAL_TO_NOISE_CCD`

- **In plain words:** Tells you the signal-to-noise ratio of a camera measurement. It counts the digitization noise and the noise of the sky estimate.

- **Call:** `=ASTROOBS.SIGNAL_TO_NOISE_CCD(source_rate,sky_rate,dark_rate,read_noise,digitization_noise,pixels,sky_pixels,exposure)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `source_rate` | number | electrons per time unit | Whole-source electrons per time unit | finite and at least zero |
  | `sky_rate` | number | electrons per pixel per time unit | Sky electrons per pixel per time unit | finite and at least zero |
  | `dark_rate` | number | electrons per pixel per time unit | Dark electrons per pixel per time unit | finite and at least zero |
  | `read_noise` | number | electrons rms per pixel | Read noise in electrons rms per pixel | finite and at least zero |
  | `digitization_noise` | number | electrons rms per pixel | Digitization noise in electrons rms per pixel | finite and at least zero |
  | `pixels` | number | none | Aperture pixel count, may be fractional | finite and above zero |
  | `sky_pixels` | number | none | Sky-estimate pixel count | finite and above zero |
  | `exposure` | number | common time unit | Exposure in the rate time unit | finite and above zero |

- **Result:** A number. Signal-to-noise ratio including digitization and sky-estimate noise.

- **Errors:** Gives `#NUM!` when an input (`source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels`, `exposure`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.SIGNAL_TO_NOISE_CCD(100,20,0.01,5,0.3,25,100,60) | 28.5059554160
  ```

- **Method:** Signal-to-noise ratio including digitization and sky-estimate noise.

### `EXPOSURE_TIME_CCD`

- **In plain words:** Tells you how long the camera must expose to reach a signal-to-noise ratio. It counts the digitization noise and the noise of the sky estimate.

- **Call:** `=ASTROOBS.EXPOSURE_TIME_CCD(snr,source_rate,sky_rate,dark_rate,read_noise,digitization_noise,pixels,sky_pixels)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | number | none | Signal-to-noise ratio, dimensionless | finite and above zero |
  | `source_rate` | number | electrons per time unit | Whole-source electrons per time unit | finite and above zero |
  | `sky_rate` | number | electrons per pixel per time unit | Sky electrons per pixel per time unit | finite and at least zero |
  | `dark_rate` | number | electrons per pixel per time unit | Dark electrons per pixel per time unit | finite and at least zero |
  | `read_noise` | number | electrons rms per pixel | Read noise in electrons rms per pixel | finite and at least zero |
  | `digitization_noise` | number | electrons rms per pixel | Digitization noise in electrons rms per pixel | finite and at least zero |
  | `pixels` | number | none | Aperture pixel count, may be fractional | finite and above zero |
  | `sky_pixels` | number | none | Sky-estimate pixel count | finite and above zero |

- **Result:** A number. Exposure for a requested signal-to-noise ratio including digitization and sky-estimate noise.

- **Errors:** Gives `#NUM!` when an input (`snr`, `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.EXPOSURE_TIME_CCD(10,100,20,0.01,5,0.3,25,100) | 8.20832859687
  ```

- **Method:** Exposure for a requested signal-to-noise ratio including digitization and sky-estimate noise.

### `LIMITING_SOURCE_RATE_CCD`

- **In plain words:** Tells you the faintest source rate that gives a signal-to-noise ratio in one exposure. It counts the digitization noise and the noise of the sky estimate.

- **Call:** `=ASTROOBS.LIMITING_SOURCE_RATE_CCD(snr,exposure,sky_rate,dark_rate,read_noise,digitization_noise,pixels,sky_pixels)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | number | none | Signal-to-noise ratio, dimensionless | finite and above zero |
  | `exposure` | number | common time unit | Exposure in the rate time unit | finite and above zero |
  | `sky_rate` | number | electrons per pixel per time unit | Sky electrons per pixel per time unit | finite and at least zero |
  | `dark_rate` | number | electrons per pixel per time unit | Dark electrons per pixel per time unit | finite and at least zero |
  | `read_noise` | number | electrons rms per pixel | Read noise in electrons rms per pixel | finite and at least zero |
  | `digitization_noise` | number | electrons rms per pixel | Digitization noise in electrons rms per pixel | finite and at least zero |
  | `pixels` | number | none | Aperture pixel count, may be fractional | finite and above zero |
  | `sky_pixels` | number | none | Sky-estimate pixel count | finite and above zero |

- **Result:** A number. Faintest source rate for a requested signal-to-noise ratio including digitization and sky-estimate noise.

- **Errors:** Gives `#NUM!` when an input (`snr`, `exposure`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels`) is outside its limits, or when the result is not finite. The hover message names the input. Change that input to a value inside its limits.

- **Example:**

  ```text
  =ASTROOBS.LIMITING_SOURCE_RATE_CCD(10,60,20,0.01,5,0.3,25,100) | 33.4624837718
  ```

- **Method:** Faintest source rate for a requested signal-to-noise ratio including digitization and sky-estimate noise.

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

### `DUST_EXTINCTION_RATIO`

- **Call:** `=ASTROOBS.DUST_EXTINCTION_RATIO(curve,wavelength_um,r_v)`
- **In plain words:** Extinction A(lambda)/A(V) of a dust curve.
- **Inputs:**

| Name | Meaning |
|---|---|
| `curve` | Curve number: 0 CCM 1989, 1 CCM with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). |
| `wavelength_um` | Wavelength in micron, finite and above zero, inside the curve. |
| `r_v` | Ratio R_V, finite and above zero. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.DUST_EXTINCTION_RATIO(0,0.5,3.1) | 1.12224687890
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `DUST_EXTINCTION_COEFFICIENT`

- **Call:** `=ASTROOBS.DUST_EXTINCTION_COEFFICIENT(curve,wavelength_um,r_v)`
- **In plain words:** Extinction k = R_V A(lambda)/A(V) for each unit of E(B-V).
- **Inputs:**

| Name | Meaning |
|---|---|
| `curve` | Curve number as for DUST_EXTINCTION_RATIO. |
| `wavelength_um` | Wavelength in micron, finite and above zero, inside the curve. |
| `r_v` | Ratio R_V, finite and above zero. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.DUST_EXTINCTION_COEFFICIENT(0,0.5,3.1) | 3.47896532459
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `DUST_EXTINCTION_MAGNITUDE`

- **Call:** `=ASTROOBS.DUST_EXTINCTION_MAGNITUDE(curve,wavelength_um,r_v,colour_excess)`
- **In plain words:** Extinction k E(B-V) at a wavelength.
- **Inputs:**

| Name | Meaning |
|---|---|
| `curve` | Curve number as for DUST_EXTINCTION_RATIO. |
| `wavelength_um` | Wavelength in micron, finite and above zero, inside the curve. |
| `r_v` | Ratio R_V, finite and above zero. |
| `colour_excess` | E(B-V) in mag, finite. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.DUST_EXTINCTION_MAGNITUDE(0,0.5,3.1,0.3) | 1.04368959738
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `FLUX_CORRECTED_FOR_EXTINCTION`

- **Call:** `=ASTROOBS.FLUX_CORRECTED_FOR_EXTINCTION(flux,extinction_magnitude)`
- **In plain words:** Flux corrected for dust extinction.
- **Inputs:**

| Name | Meaning |
|---|---|
| `flux` | Observed flux, finite. |
| `extinction_magnitude` | Extinction in mag, finite. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.FLUX_CORRECTED_FOR_EXTINCTION(1,0.5) | 1.58489319246
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `COLOUR_EXCESS_FROM_LINE_RATIO`

- **Call:** `=ASTROOBS.COLOUR_EXCESS_FROM_LINE_RATIO(observed_ratio,intrinsic_ratio,k_numerator,k_denominator)`
- **In plain words:** E(B-V) from an observed line ratio such as the Balmer decrement.
- **Inputs:**

| Name | Meaning |
|---|---|
| `observed_ratio` | Observed ratio, finite and above zero. |
| `intrinsic_ratio` | Intrinsic ratio, finite and above zero. |
| `k_numerator` | k at the numerator line, finite. |
| `k_denominator` | k at the denominator line, finite and not equal to k_numerator. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.COLOUR_EXCESS_FROM_LINE_RATIO(3.5,2.86,3.33,4.6) | 0.172641754373
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `STELLAR_COLOUR_EXCESS`

- **Call:** `=ASTROOBS.STELLAR_COLOUR_EXCESS(nebular_colour_excess,stellar_to_nebular)`
- **In plain words:** Stellar E(B-V) from the nebular E(B-V).
- **Inputs:**

| Name | Meaning |
|---|---|
| `nebular_colour_excess` | Nebular E(B-V) in mag, finite. |
| `stellar_to_nebular` | Factor, finite and above zero; Calzetti 2000 uses 0.44. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.STELLAR_COLOUR_EXCESS(1,0.44) | 0.440000000000
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `AIR_REFRACTIVITY`

- **Call:** `=ASTROOBS.AIR_REFRACTIVITY(set,vacuum_wavelength)`
- **In plain words:** Refractivity n - 1 of air.
- **Inputs:**

| Name | Meaning |
|---|---|
| `set` | Set number: 0 Ciddor 1996, 1 Peck and Reeder 1972, 2 Edlen 1953, 3 IUGG 1999. |
| `vacuum_wavelength` | Vacuum wavelength in angstrom, finite and at least 2000. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.AIR_REFRACTIVITY(0,5000) | 0.000278973810602
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `AIR_WAVELENGTH_FROM_VACUUM`

- **Call:** `=ASTROOBS.AIR_WAVELENGTH_FROM_VACUUM(set,vacuum_wavelength)`
- **In plain words:** Air wavelength for a vacuum wavelength.
- **Inputs:**

| Name | Meaning |
|---|---|
| `set` | Set number as for AIR_REFRACTIVITY. |
| `vacuum_wavelength` | Vacuum wavelength in angstrom, finite and at least 2000. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.AIR_WAVELENGTH_FROM_VACUUM(0,5000) | 4998.60551997
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `VACUUM_WAVELENGTH_FROM_AIR`

- **Call:** `=ASTROOBS.VACUUM_WAVELENGTH_FROM_AIR(set,air_wavelength)`
- **In plain words:** Vacuum wavelength for an air wavelength.
- **Inputs:**

| Name | Meaning |
|---|---|
| `set` | Set number as for AIR_REFRACTIVITY. |
| `air_wavelength` | Air wavelength in angstrom, finite and at least 2000. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.VACUUM_WAVELENGTH_FROM_AIR(0,5000) | 5001.39485068
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `VELOCITY_FROM_REDSHIFT`

- **Call:** `=ASTROOBS.VELOCITY_FROM_REDSHIFT(convention,redshift)`
- **In plain words:** Velocity of a redshift in a Doppler convention.
- **Inputs:**

| Name | Meaning |
|---|---|
| `convention` | Convention number: 0 radio, 1 optical, 2 relativistic. |
| `redshift` | Redshift, finite and above -1. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.VELOCITY_FROM_REDSHIFT(1,0.1) | 29979.2458000
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `REDSHIFT_FROM_VELOCITY`

- **Call:** `=ASTROOBS.REDSHIFT_FROM_VELOCITY(convention,velocity_km_s)`
- **In plain words:** Redshift of a velocity in a Doppler convention.
- **Inputs:**

| Name | Meaning |
|---|---|
| `convention` | Convention number as for VELOCITY_FROM_REDSHIFT. |
| `velocity_km_s` | Velocity in km/s, finite and inside the limit of the convention. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.REDSHIFT_FROM_VELOCITY(1,29979.2458) | 0.100000000000
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `VELOCITY_FROM_WAVELENGTH`

- **Call:** `=ASTROOBS.VELOCITY_FROM_WAVELENGTH(convention,wavelength,rest_wavelength)`
- **In plain words:** Velocity of a line from its wavelength and rest wavelength.
- **Inputs:**

| Name | Meaning |
|---|---|
| `convention` | Convention number as for VELOCITY_FROM_REDSHIFT. |
| `wavelength` | Observed wavelength, finite and above zero. |
| `rest_wavelength` | Rest wavelength in the same unit, finite and above zero. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.VELOCITY_FROM_WAVELENGTH(1,6570,6562.8) | 328.900118486
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `LINE_WIDTH_KM_S`

- **Call:** `=ASTROOBS.LINE_WIDTH_KM_S(width,wavelength)`
- **In plain words:** Width of a line in km/s.
- **Inputs:**

| Name | Meaning |
|---|---|
| `width` | Width, finite and at least zero. |
| `wavelength` | Wavelength in the same unit, finite and above zero. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.LINE_WIDTH_KM_S(2,6563) | 91.3583598964
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `LINE_WIDTH_INTRINSIC`

- **Call:** `=ASTROOBS.LINE_WIDTH_INTRINSIC(observed_width,instrumental_width)`
- **In plain words:** Intrinsic line width after the instrument width is removed in quadrature.
- **Inputs:**

| Name | Meaning |
|---|---|
| `observed_width` | Observed width, finite and above zero. |
| `instrumental_width` | Instrumental width in the same unit, from zero to the observed width. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.LINE_WIDTH_INTRINSIC(3,1) | 2.82842712475
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `K_CORRECTION_POWER_LAW`

- **Call:** `=ASTROOBS.K_CORRECTION_POWER_LAW(redshift,spectral_index)`
- **In plain words:** K correction of a power-law spectrum.
- **Inputs:**

| Name | Meaning |
|---|---|
| `redshift` | Redshift, finite and above -1. |
| `spectral_index` | Spectral index, finite. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.K_CORRECTION_POWER_LAW(0.5,0) | -0.440228147639
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.

### `LOG10_NU_L_NU`

- **Call:** `=ASTROOBS.LOG10_NU_L_NU(flux_density_jy,wavelength,luminosity_distance_pc)`
- **In plain words:** Log10 of nu L_nu from a flux density.
- **Inputs:**

| Name | Meaning |
|---|---|
| `flux_density_jy` | Flux density in Jy, finite and above zero. |
| `wavelength` | Wavelength in angstrom, finite and above zero. |
| `luminosity_distance_pc` | Luminosity distance in pc, finite and above zero. |

- **Result:** See the description.
- **Errors:** `#NUM!` for an input outside its range or a result that is not finite. A curve, set or convention number that is not listed gives `#VALUE!`. The error names the input.
- **Example:**

```text
=ASTROOBS.LOG10_NU_L_NU(1,5500,1000000) | 41.8143689679
```

- **Method:** Calls the core function of the same name; a curve, set or convention is a number.


## Errors

| Failure | Cell | Hover message |
|---|---|---|
| Invalid input (including a non-finite value or violated range) | `#NUM!` | Input name and the core reason. |
| Valid inputs with no value (including overflow, an unreachable geometry or a degenerate fit) | `#NUM!` | Core reason; no input name when none is supplied. |
| Other WebAssembly wrapper errors (including bad calls and panic status) | `#VALUE!` | Wrapper reason, with an input name when supplied. |

The message has the form `input: reason`, or just `reason` if no input is named.
Excel shows the error code in the cell and the supplied message on hover.
For example, `=ASTROOBS.PLATE_SCALE(0)` gives `#NUM!` and names `focal_length`.
`#N/A` is available in the error factory but no current wrapper status maps to it.
Exceptions that are not `AstroObsError` propagate without this mapping; workbook
input errors and host loading errors are handled by Excel itself.

Each function section above lists its own errors. For a wrong number of arguments or a value that is not a number, Excel gives its own error before the library runs.

## Number types

All calculations use double precision (64-bit floating point, the type `f64` in Rust). Excel numbers are doubles, so no conversion loses digits. There is no single precision (`f32`) version in Excel. Ranges are read row by row.

## Accuracy

The Excel results were compared with the results of the Rust library for the same inputs. The test compares the bits of each number. The largest difference is zero: the bits are equal. The display of 12 significant digits in this page only rounds what you see. The Rust library itself was checked against independent high-precision values: [the validation report](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/validation-report.json) lists the worst error of each function that has reference values.

Not in this language: dawes_limit, seeing_fwhm_fried, seeing_fwhm_power, airmass_young_irvine, airmass_hardie, airmass_rozenberg, airmass_kasten_young, airmass_young, airmass_pickering

## Uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md): when to use it, warnings, and unavailable outputs.

Existing formulas do not change. A formula that you wrote before keeps its name, its arguments and its result. This section is only for readers who want a standard deviation with the result.

A cell holds one number, so the same name cannot also return a standard deviation. For each function below there is a second function with `_U` at the end of the name. Its arguments are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. A standard deviation has the unit of its input. An empty standard deviation cell counts as 0, which means that the input is exact.

The plain call and the uncertain call, side by side:

```text
=ASTROOBS.AIRMASS_SPHERICAL(0.5, 758)
=ASTROOBS.AIRMASS_SPHERICAL_U(0.5, 758, 0.001, 0)
```

The `_U` function returns one row of three cells: the value (the same number as the plain function), the standard deviation, and a note. The note cell is empty, or it has the `near_limit` warning as text. That warning means that the input plus or minus 2 standard deviations leaves the range of the function; the result is still complete. When an output is unavailable, the first two cells show `#N/A` and the note cell gives the reason. A standard deviation that is negative or not finite gives the same error as a bad input, with the reason in the error text. Leave room for the three cells to spill, or use a three-cell array formula in older Excel.

These functions have a `_U` version in this release:

<!-- excel-u-table -->
| Excel name | Arguments | Plain function |
|---|---|---|
| `ASTROOBS.AIRMASS_PLANE_PARALLEL_U` | `zenith`, `zenith_std_dev` | `AIRMASS_PLANE_PARALLEL` |
| `ASTROOBS.AIRMASS_SPHERICAL_U` | `zenith`, `radius_ratio`, `zenith_std_dev`, `radius_ratio_std_dev` | `AIRMASS_SPHERICAL` |
| `ASTROOBS.AIRMASS_EXPONENTIAL_U` | `zenith`, `radius_ratio`, `zenith_std_dev`, `radius_ratio_std_dev` | `AIRMASS_EXPONENTIAL` |
| `ASTROOBS.OBSERVED_MAGNITUDE_U` | `magnitude`, `coefficient`, `airmass`, `magnitude_std_dev`, `coefficient_std_dev`, `airmass_std_dev` | `OBSERVED_MAGNITUDE` |
| `ASTROOBS.REFRACTION_FROM_APPARENT_U` | `apparent_zenith`, `index`, `apparent_zenith_std_dev`, `index_std_dev` | `REFRACTION_FROM_APPARENT` |
| `ASTROOBS.REFRACTION_FROM_TRUE_U` | `true_zenith`, `index`, `true_zenith_std_dev`, `index_std_dev` | `REFRACTION_FROM_TRUE` |
| `ASTROOBS.DIFFERENTIAL_REFRACTION_U` | `true_zenith`, `index_1`, `index_2`, `true_zenith_std_dev`, `index_1_std_dev`, `index_2_std_dev` | `DIFFERENTIAL_REFRACTION` |
| `ASTROOBS.REFRACTION_TAN_SERIES_U` | `apparent_zenith`, `a`, `b`, `apparent_zenith_std_dev`, `a_std_dev`, `b_std_dev` | `REFRACTION_TAN_SERIES` |
| `ASTROOBS.ZENITH_DISTANCE_U` | `hour_angle`, `declination`, `latitude`, `hour_angle_std_dev`, `declination_std_dev`, `latitude_std_dev` | `ZENITH_DISTANCE` |
| `ASTROOBS.PARALLACTIC_ANGLE_U` | `hour_angle`, `declination`, `latitude`, `hour_angle_std_dev`, `declination_std_dev`, `latitude_std_dev` | `PARALLACTIC_ANGLE` |
| `ASTROOBS.HOUR_ANGLE_AT_ZENITH_DISTANCE_U` | `zenith`, `declination`, `latitude`, `zenith_std_dev`, `declination_std_dev`, `latitude_std_dev` | `HOUR_ANGLE_AT_ZENITH_DISTANCE` |
| `ASTROOBS.EXTRA_ATMOSPHERIC_MAGNITUDE_U` | `magnitude`, `coefficient`, `airmass`, `magnitude_std_dev`, `coefficient_std_dev`, `airmass_std_dev` | `EXTRA_ATMOSPHERIC_MAGNITUDE` |
| `ASTROOBS.TRANSMISSION_U` | `optical_depth`, `airmass`, `optical_depth_std_dev`, `airmass_std_dev` | `TRANSMISSION` |
| `ASTROOBS.EXTINCTION_FROM_OPTICAL_DEPTH_U` | `optical_depth`, `optical_depth_std_dev` | `EXTINCTION_FROM_OPTICAL_DEPTH` |
| `ASTROOBS.OPTICAL_DEPTH_FROM_EXTINCTION_U` | `coefficient`, `coefficient_std_dev` | `OPTICAL_DEPTH_FROM_EXTINCTION` |
| `ASTROOBS.MAGNITUDE_FROM_FLUX_RATIO_U` | `ratio`, `ratio_std_dev` | `MAGNITUDE_FROM_FLUX_RATIO` |
| `ASTROOBS.FLUX_RATIO_FROM_MAGNITUDE_U` | `magnitude_difference`, `magnitude_difference_std_dev` | `FLUX_RATIO_FROM_MAGNITUDE` |
| `ASTROOBS.MAGNITUDE_SUM_U` | `magnitude_1`, `magnitude_2`, `magnitude_1_std_dev`, `magnitude_2_std_dev` | `MAGNITUDE_SUM` |
| `ASTROOBS.DISTANCE_MODULUS_U` | `distance_pc`, `distance_pc_std_dev` | `DISTANCE_MODULUS` |
| `ASTROOBS.DISTANCE_FROM_MODULUS_U` | `modulus`, `modulus_std_dev` | `DISTANCE_FROM_MODULUS` |
| `ASTROOBS.ABSOLUTE_MAGNITUDE_U` | `magnitude`, `distance_pc`, `magnitude_std_dev`, `distance_pc_std_dev` | `ABSOLUTE_MAGNITUDE` |
| `ASTROOBS.MAGNITUDE_PER_PIXEL_U` | `surface_brightness`, `pixel_area`, `surface_brightness_std_dev`, `pixel_area_std_dev` | `MAGNITUDE_PER_PIXEL` |
| `ASTROOBS.COUNT_RATE_U` | `magnitude`, `zero_point`, `magnitude_std_dev`, `zero_point_std_dev` | `COUNT_RATE` |
| `ASTROOBS.AB_MAGNITUDE_U` | `flux_density`, `flux_density_std_dev` | `AB_MAGNITUDE` |
| `ASTROOBS.FLUX_DENSITY_FROM_AB_U` | `magnitude`, `magnitude_std_dev` | `FLUX_DENSITY_FROM_AB` |
| `ASTROOBS.ST_MAGNITUDE_U` | `flux_density`, `flux_density_std_dev` | `ST_MAGNITUDE` |
| `ASTROOBS.FLUX_DENSITY_FROM_ST_U` | `magnitude`, `magnitude_std_dev` | `FLUX_DENSITY_FROM_ST` |
| `ASTROOBS.FLUX_NU_FROM_LAMBDA_U` | `flux_density`, `wavelength`, `flux_density_std_dev`, `wavelength_std_dev` | `FLUX_NU_FROM_LAMBDA` |
| `ASTROOBS.FLUX_LAMBDA_FROM_NU_U` | `flux_density`, `wavelength`, `flux_density_std_dev`, `wavelength_std_dev` | `FLUX_LAMBDA_FROM_NU` |
| `ASTROOBS.PLATE_SCALE_U` | `focal_length`, `focal_length_std_dev` | `PLATE_SCALE` |
| `ASTROOBS.ANGULAR_SIZE_U` | `size`, `focal_length`, `size_std_dev`, `focal_length_std_dev` | `ANGULAR_SIZE` |
| `ASTROOBS.SIZE_FROM_ANGLE_U` | `angle`, `focal_length`, `angle_std_dev`, `focal_length_std_dev` | `SIZE_FROM_ANGLE` |
| `ASTROOBS.FOCAL_PLANE_ANGLE_U` | `offset`, `focal_length`, `offset_std_dev`, `focal_length_std_dev` | `FOCAL_PLANE_ANGLE` |
| `ASTROOBS.FOCAL_PLANE_OFFSET_U` | `angle`, `focal_length`, `angle_std_dev`, `focal_length_std_dev` | `FOCAL_PLANE_OFFSET` |
| `ASTROOBS.DIFFRACTION_LIMIT_U` | `wavelength`, `aperture`, `wavelength_std_dev`, `aperture_std_dev` | `DIFFRACTION_LIMIT` |
| `ASTROOBS.DAWES_LIMIT_U` | `aperture`, `aperture_std_dev` | `DAWES_LIMIT` |
| `ASTROOBS.SEEING_FWHM_FRIED_U` | `wavelength`, `r0`, `wavelength_std_dev`, `r0_std_dev` | `SEEING_FWHM_FRIED` |
| `ASTROOBS.SEEING_FWHM_POWER_U` | `fwhm_ref`, `wavelength`, `reference_wavelength`, `fwhm_ref_std_dev`, `wavelength_std_dev`, `reference_wavelength_std_dev` | `SEEING_FWHM_POWER` |
| `ASTROOBS.SIGNAL_TO_NOISE_U` | `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `pixels`, `exposure`, `source_rate_std_dev`, `sky_rate_std_dev`, `dark_rate_std_dev`, `read_noise_std_dev`, `pixels_std_dev`, `exposure_std_dev` | `SIGNAL_TO_NOISE` |
| `ASTROOBS.EXPOSURE_TIME_U` | `snr`, `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `pixels`, `snr_std_dev`, `source_rate_std_dev`, `sky_rate_std_dev`, `dark_rate_std_dev`, `read_noise_std_dev`, `pixels_std_dev` | `EXPOSURE_TIME` |
| `ASTROOBS.LIMITING_SOURCE_RATE_U` | `snr`, `exposure`, `sky_rate`, `dark_rate`, `read_noise`, `pixels`, `snr_std_dev`, `exposure_std_dev`, `sky_rate_std_dev`, `dark_rate_std_dev`, `read_noise_std_dev`, `pixels_std_dev` | `LIMITING_SOURCE_RATE` |
| `ASTROOBS.OPTICAL_DEPTH_POWER_LAW_U` | `tau_ref`, `wavelength`, `wavelength_ref`, `exponent`, `tau_ref_std_dev`, `wavelength_std_dev`, `wavelength_ref_std_dev`, `exponent_std_dev` | `OPTICAL_DEPTH_POWER_LAW` |
| `ASTROOBS.ANGSTROM_EXPONENT_U` | `tau_1`, `wavelength_1`, `tau_2`, `wavelength_2`, `tau_1_std_dev`, `wavelength_1_std_dev`, `tau_2_std_dev`, `wavelength_2_std_dev` | `ANGSTROM_EXPONENT` |
| `ASTROOBS.RAYLEIGH_OPTICAL_DEPTH_U` | `tau_ref`, `wavelength`, `wavelength_ref`, `pressure`, `pressure_ref`, `tau_ref_std_dev`, `wavelength_std_dev`, `wavelength_ref_std_dev`, `pressure_std_dev`, `pressure_ref_std_dev` | `RAYLEIGH_OPTICAL_DEPTH` |
| `ASTROOBS.ZENITH_DISTANCE_RATE_U` | `hour_angle`, `declination`, `latitude`, `hour_angle_std_dev`, `declination_std_dev`, `latitude_std_dev` | `ZENITH_DISTANCE_RATE` |
| `ASTROOBS.PARALLACTIC_ANGLE_RATE_U` | `hour_angle`, `declination`, `latitude`, `hour_angle_std_dev`, `declination_std_dev`, `latitude_std_dev` | `PARALLACTIC_ANGLE_RATE` |
| `ASTROOBS.SURFACE_BRIGHTNESS_U` | `magnitude`, `pixel_area`, `magnitude_std_dev`, `pixel_area_std_dev` | `SURFACE_BRIGHTNESS` |
| `ASTROOBS.APPARENT_MAGNITUDE_U` | `absolute`, `distance_pc`, `absolute_std_dev`, `distance_pc_std_dev` | `APPARENT_MAGNITUDE` |
| `ASTROOBS.MAGNITUDE_ERROR_FROM_SNR_U` | `snr`, `snr_std_dev` | `MAGNITUDE_ERROR_FROM_SNR` |
| `ASTROOBS.REFRACTION_SHELL_FROM_APPARENT_U` | `apparent_zenith`, `index`, `radius_ratio`, `apparent_zenith_std_dev`, `index_std_dev`, `radius_ratio_std_dev` | `REFRACTION_SHELL_FROM_APPARENT` |
| `ASTROOBS.REFRACTION_SHELL_FROM_TRUE_U` | `true_zenith`, `index`, `radius_ratio`, `true_zenith_std_dev`, `index_std_dev`, `radius_ratio_std_dev` | `REFRACTION_SHELL_FROM_TRUE` |
| `ASTROOBS.SIGNAL_TO_NOISE_CCD_U` | `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels`, `exposure`, `source_rate_std_dev`, `sky_rate_std_dev`, `dark_rate_std_dev`, `read_noise_std_dev`, `digitization_noise_std_dev`, `pixels_std_dev`, `sky_pixels_std_dev`, `exposure_std_dev` | `SIGNAL_TO_NOISE_CCD` |
| `ASTROOBS.EXPOSURE_TIME_CCD_U` | `snr`, `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels`, `snr_std_dev`, `source_rate_std_dev`, `sky_rate_std_dev`, `dark_rate_std_dev`, `read_noise_std_dev`, `digitization_noise_std_dev`, `pixels_std_dev`, `sky_pixels_std_dev` | `EXPOSURE_TIME_CCD` |
| `ASTROOBS.LIMITING_SOURCE_RATE_CCD_U` | `snr`, `exposure`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels`, `snr_std_dev`, `exposure_std_dev`, `sky_rate_std_dev`, `dark_rate_std_dev`, `read_noise_std_dev`, `digitization_noise_std_dev`, `pixels_std_dev`, `sky_pixels_std_dev` | `LIMITING_SOURCE_RATE_CCD` |
| `ASTROOBS.OZONE_COLUMN_FROM_DOBSON_U` | `dobson`, `dobson_std_dev` | `OZONE_COLUMN_FROM_DOBSON` |
| `ASTROOBS.OZONE_OPTICAL_DEPTH_U` | `cross_section`, `dobson`, `cross_section_std_dev`, `dobson_std_dev` | `OZONE_OPTICAL_DEPTH` |
| `ASTROOBS.OZONE_EXTINCTION_MAGNITUDE_U` | `optical_depth`, `airmass`, `optical_depth_std_dev`, `airmass_std_dev` | `OZONE_EXTINCTION_MAGNITUDE` |
<!-- /excel-u-table -->

The other functions of the library that take numbers (32 of them) have no `_U` version yet; they are the next group. Every function that has a number result is available in Excel, so no function is missing from the add-in. The functions with a range input (`LANGLEY_FIT`, `MAGNITUDE_TOTAL`, `OZONE_CROSS_SECTION_INTERPOLATED`, `OZONE_OPTICAL_DEPTH_FROM_TABLE`) are not in scope for uncertainty.

## Settings

Settings are not available here. The record of settings and its config text are in the Rust crate, the C library and the packages for Python, R, Perl, Java, C# and MATLAB.


## Release notes

The Excel add-in has no release of its own. It is in this repository and in no package registry. The Rust library under it has these releases, newest first:

- **Unreleased:** no change for users yet.
- **0.1.1 (2026-12-08):** a README for users, with install steps and a table of functions.
- **0.1.0 (2026-12-07):** the first release, with 39 functions in `f32` and `f64`, an error that names the wrong input, and the same results on every platform.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/CHANGELOG.md).

## Help

If a result looks wrong or a formula fails, open an issue at [the issues page](https://github.com/ricemath/ricemath-astro-obs/issues). Give the formula, the values and the result you expected.

## Technical notes

This part is for people who maintain the add-in. The XLL (native file) has its own technical text in [the XLL guide](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel-xll.md).

### Status

Nothing is published: no AppSource listing or npm package. The Office.js add-in
uses the WebAssembly wrapper; the native XLL chain follows in later work.
The package in `excel/` is private and has no runtime dependency.

### How it works

`excel/manifest.xml` selects the `ASTROOBS` namespace and the shared runtime page
`excel/src/functions.html`. That page loads Office.js and `register.js`.
After `Office.onReady`, the runtime fetches its sibling
`ricemath_astro_obs_wasm.wasm`, loads it through `wasm/js/astro-obs.js`, calls
`setEngine`, installs the Excel error factory and associates every ID with its
TypeScript function.

`excel/generated/functions.json` is generated from the JSDoc in
`excel/src/functions.ts`; it supplies names, descriptions and parameter/result
shapes to Excel. Do not edit the generated metadata by hand. The build preserves
relative imports and rewrites `.ts` imports to `.js`.

Each function calls the wrapper's `f64` member. The Rust core uses `libm` for
transcendental math, and the existing replay tests compare the unformatted Excel
results with native Rust result bits. Displaying 12 significant digits in the
example below rounds the display only. The Node tests need no running Excel.
See [the WebAssembly guide](wasm.md) for the module ABI and validation routes.

### Lint and tests

Host tool installation is an owner step, outside the repository and the gate:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another tool prefix. No `node_modules` directory,
lock file or runtime npm dependency is required in this repository. Node 22 with
TypeScript stripping support runs the erasable TypeScript directly.

Run the project checks from the checkout root:

```sh
nice -n 10 tools/gate.sh
```

The gate checks generated `functions.json` against JSDoc; runs strict `tsc
--noEmit` on the source and Node tests; checks ESLint with
`typescript-eslint` strict type checking and Prettier; validates the local
manifest; runs all `excel/tests/*.test.ts` over the built WebAssembly module;
and builds the static add-in into `target/excel/dist`. It never installs npm
tools. Missing tools or a missing WebAssembly target produce explicit `SKIPPED:`
messages; inspect them even when the final line is `GATE GREEN`.

Lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>` on the
smallest applicable line. The gate rejects unnamed rules and missing reasons.
The TypeScript uses erasable syntax and no runtime dependency.

To run the Excel tests alone after the WebAssembly gate step has produced the
module and native reference results:

```sh
RICEMATH_ASTRO_OBS_WASM="$PWD/target/wasm/ricemath_astro_obs_wasm.wasm" RICEMATH_ASTRO_OBS_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
```

The existing tests cover dispatch, errors, range shapes, all 56 registrations,
metadata and manifest validation, the build layout, and f64 fixture replay with
equal result bits. `excel/tests/docs.test.ts` runs the example, compares every
output line with the block below, checks the source block and all function IDs,
and checks the document sections. Its mutation checks change each displayed line
in memory and require a failure naming that document line. Missing and extra
output lines must also fail.

### Example

Run from the checkout root with a built module as the first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_astro_obs_wasm.wasm
```

The numeric rows show five modules with 12 significant digits. The error rows
show the cell code followed by its hover message. The final row deliberately
simulates a wrapper failure through the same error mapper: valid `PLATE_SCALE`
inputs ordinarily succeed. The example does not require Office.js or Excel.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Value (12 significant digits) or error: hover message
=ASTROOBS.AIRMASS_PLANE_PARALLEL(0.5) | 1.13949392732
=ASTROOBS.DISTANCE_MODULUS(100) | 5.00000000000
=ASTROOBS.PLATE_SCALE(1000) | 0.00100000000000
=ASTROOBS.ZENITH_DISTANCE(0.3,0.2,0.7) | 0.565906384520
=ASTROOBS.SIGNAL_TO_NOISE(100,20,0.01,5,25,60) | 31.3453784646
=ASTROOBS.PLATE_SCALE(0) | #NUM!: focal_length: must be finite and greater than 0
=ASTROOBS.PLATE_SCALE(1000) [simulated wrapper failure] | #VALUE!: simulated wrapper failure
```

The complete example source is checked against this block:

```ts
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { AstroObsError, load, STATUS } from "../../wasm/js/astro-obs.js";
import { call, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

function cell(fn: () => number): string {
  try {
    return fn().toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!):/.test(error.message)) throw error;
    return error.message;
  }
}

export async function example(module: string): Promise<string> {
  setEngine(await load(await readFile(module)));
  const rows: [string, () => number][] = [
    ["=ASTROOBS.AIRMASS_PLANE_PARALLEL(0.5)", (): number => functions.airmass_plane_parallel(0.5)],
    ["=ASTROOBS.DISTANCE_MODULUS(100)", (): number => functions.distance_modulus(100)],
    ["=ASTROOBS.PLATE_SCALE(1000)", (): number => functions.plate_scale(1000)],
    [
      "=ASTROOBS.ZENITH_DISTANCE(0.3,0.2,0.7)",
      (): number => functions.zenith_distance(0.3, 0.2, 0.7),
    ],
    [
      "=ASTROOBS.SIGNAL_TO_NOISE(100,20,0.01,5,25,60)",
      (): number => functions.signal_to_noise(100, 20, 0.01, 5, 25, 60),
    ],
    ["=ASTROOBS.PLATE_SCALE(0)", (): number => functions.plate_scale(0)],
    [
      "=ASTROOBS.PLATE_SCALE(1000) [simulated wrapper failure]",
      (): number =>
        call((): never => {
          throw new AstroObsError(STATUS.BAD_CALL, "BAD_CALL", "", "simulated wrapper failure");
        }),
    ],
  ];
  return (
    [
      "Formula | Value (12 significant digits) or error: hover message",
      ...rows.map(([formula, fn]: [string, () => number]): string => `${formula} | ${cell(fn)}`),
    ].join("\n") + "\n"
  );
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const module = process.argv[2];
  if (!module)
    throw new Error("usage: node --experimental-strip-types excel/examples/example.ts <module>");
  process.stdout.write(await example(module));
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
