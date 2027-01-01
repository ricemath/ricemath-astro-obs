# ricemath-astro-obs

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

## In plain words

This library does the sums that a person who watches the night sky needs. It tells you how much light the air takes from a star. It tells you how long a camera must look at a faint object. It tells you how much sky one pixel covers. Each function has a plain `f64` form, a `name_f32` form that calculates in `f64` and rounds once, a `name_u` form for measured numbers, and a `name_ratio` form for integers and exact ratios. For example, `airmass_plane_parallel(pi / 3)` and its `_f32` form give `2.0`; `airmass_plane_parallel_u` gives measured results; `plate_scale_ratio(2_i64)` gives the exact ratio `1/2`. An integer that `f64` cannot hold is an error. The full list is in `docs/number-forms.tsv`.

The Fortran and COBOL pages offer every function of this page. The gate builds and runs their tests against the C library (`CONFORMANCE OK 95 rows` for Fortran, `CONFORMANCE OK` and `NOTE EXAMPLE OK` for COBOL). In COBOL, `langley_fit` takes the airmass list and then the magnitude list of equal length in one table; the result is the slope (magnitude per airmass) or the intercept (magnitude).

**What you can do with it:**
- Find how far an object is from straight overhead, and when it is high enough to observe: [zenith_distance](#zenith_distance), [hour_angle_at_zenith_distance](#hour_angle_at_zenith_distance).
- Find how much air the light of a star crosses: [airmass_plane_parallel](#airmass_plane_parallel), [airmass_spherical](#airmass_spherical), [airmass_exponential](#airmass_exponential).
- Predict or remove the loss of starlight in the air, and measure it from one night of data: [observed_magnitude](#observed_magnitude), [extra_atmospheric_magnitude](#extra_atmospheric_magnitude), [langley_fit](#langley_fit).
- Find how far the air bends starlight, and how far it spreads two colours: [refraction_from_true](#refraction_from_true), [differential_refraction](#differential_refraction).
- Change between brightness scales and distances: [magnitude_sum](#magnitude_sum), [distance_modulus](#distance_modulus), [ab_magnitude](#ab_magnitude), [flux_nu_from_lambda](#flux_nu_from_lambda).
- Link the length of a telescope to the angles in a picture: [plate_scale](#plate_scale), [angular_size](#angular_size), [diffraction_limit](#diffraction_limit).
- Plan an exposure: [signal_to_noise](#signal_to_noise), [exposure_time](#exposure_time), [limiting_source_rate](#limiting_source_rate).
- Add the loss of light by ozone: [ozone_column_from_dobson](#ozone_column_from_dobson), [ozone_optical_depth_from_table](#ozone_optical_depth_from_table), [ozone_extinction_magnitude](#ozone_extinction_magnitude).

**Who uses it:**
- Amateur astronomers, who must decide how long to expose a picture of a faint galaxy.
- Observatory staff, who must find the time window in which a target is below an airmass limit.
- Students in an astronomy laboratory, who calibrate star brightness with a [Langley plot](https://en.wikipedia.org/wiki/Langley_extrapolation).
- Optics engineers, who check whether a telescope can split a close pair of stars with the [Dawes limit](https://en.wikipedia.org/wiki/Dawes%27_limit).
- Instrument designers, who choose a focal length and a pixel size and compare them with the [diffraction limit](https://en.wikipedia.org/wiki/Angular_resolution) and the blur of the air.
- Programmers of telescope control software, who need these formulas in a small library with no dependency but `libm`.

**Main topics:**
- [Air mass](https://en.wikipedia.org/wiki/Air_mass_(astronomy)): how much air a ray crosses. The library has a flat model, a round model and a model with air that thins with height.
- [Extinction](https://en.wikipedia.org/wiki/Extinction_(astronomy)) and [optical depth](https://en.wikipedia.org/wiki/Optical_depth): the loss of light in the air, in magnitudes or as a fraction.
- [Magnitude](https://en.wikipedia.org/wiki/Apparent_magnitude) and [absolute magnitude](https://en.wikipedia.org/wiki/Absolute_magnitude): the number scale for brightness and the way to compare stars at one distance.
- [Spectral flux density](https://en.wikipedia.org/wiki/Spectral_flux_density) and the [AB magnitude](https://en.wikipedia.org/wiki/AB_magnitude) system: brightness as power for each area and each unit of colour.
- [Hour angle](https://en.wikipedia.org/wiki/Hour_angle) and [parallactic angle](https://en.wikipedia.org/wiki/Parallactic_angle): where an object is in the sky for an observer at one latitude.
- [Atmospheric refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction): the bend of light in the air, from [Snell's law](https://en.wikipedia.org/wiki/Snell's_law).
- [Plate scale](https://en.wikipedia.org/wiki/Plate_scale) and [angular resolution](https://en.wikipedia.org/wiki/Angular_resolution): how many arcseconds one pixel covers, and the smallest detail a telescope can show.
- [Astronomical seeing](https://en.wikipedia.org/wiki/Astronomical_seeing): the blur that moving air gives to a star.
- [Signal-to-noise ratio](https://en.wikipedia.org/wiki/Signal-to-noise_ratio): how clean a measurement with a [CCD](https://en.wikipedia.org/wiki/Charge-coupled_device) is, and the exposure that you need.
- [Ozone](https://en.wikipedia.org/wiki/Ozone) and the [Dobson unit](https://en.wikipedia.org/wiki/Dobson_unit): the loss of light by the ozone layer.

**A short worked example:** A star has a magnitude of 10 above the air. It stands 60 degrees from the <abbr title="The point in the sky straight above you.">zenith</abbr>. That angle is pi/3 radians. The function `airmass_plane_parallel` gives an airmass of about 2, because 1 divided by the cosine of 60 degrees is 2. The extinction at your site is 0.2 magnitudes for each unit of airmass. The function `observed_magnitude` adds 0.2 times 2 to 10. The star looks like magnitude 10.4 from the ground. It is 0.4 magnitudes fainter, so a camera needs more exposure.

**A small example** (the numbers come from the doc tests of the library):

```rust
use ricemath_astro_obs::{airmass_plane_parallel, observed_magnitude, exposure_time};
// A star 60 degrees (pi/3 radians) from straight overhead, in a flat sheet of air.
let x = airmass_plane_parallel(core::f64::consts::FRAC_PI_3)?;   // 2.0, to within 1e-15
// A star of magnitude 12 above the air. The air takes 0.5 magnitude for each unit of airmass. The airmass is 2.
let seen = observed_magnitude(12.0_f64, 0.5, 2.0)?;               // 13.0
// A source of 4 electrons per time unit, no other noise, signal-to-noise ratio of 2.
let t = exposure_time(2.0_f64, 4.0, 0.0, 0.0, 0.0, 1.0)?;         // 1.0 time unit
```

The star looks one magnitude fainter than it is. Each function takes plain numbers and gives back one number or an error.

![Flat sheet of air: the slanted ray crosses 1 / cos z times as much air as the vertical ray](../images/airmass-geometry.svg)

## Words to know

- **[Zenith](https://en.wikipedia.org/wiki/Zenith):** The point in the sky straight above you.
- **[Zenith distance](https://en.wikipedia.org/wiki/Zenith):** The angle between an object and the zenith.
- **[Airmass](https://en.wikipedia.org/wiki/Air_mass_(astronomy)):** The amount of air that light crosses, compared with the amount straight overhead.
- **[Magnitude](https://en.wikipedia.org/wiki/Apparent_magnitude):** A number for the brightness of a star. A lower number means a brighter star.
- **[Extinction](https://en.wikipedia.org/wiki/Extinction_(astronomy)):** The loss of light in the air.
- **[Optical depth](https://en.wikipedia.org/wiki/Optical_depth):** A number for how opaque the air is.
- **[Refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction):** The bend of light in the air.
- **[Flux density](https://en.wikipedia.org/wiki/Spectral_flux_density):** The power of light for each unit of area and each unit of colour.
- **[Jansky](https://en.wikipedia.org/wiki/Jansky):** A unit of flux density. 1 jansky is 1e-23 erg per second per square centimetre per hertz.
- **[AB and ST magnitude](https://en.wikipedia.org/wiki/AB_magnitude):** Two systems that tie a magnitude to a flux density.
- **[Hour angle](https://en.wikipedia.org/wiki/Hour_angle):** How far an object is west of the north-south line in the sky.
- **[Declination](https://en.wikipedia.org/wiki/Declination):** How far an object is north of the sky equator.
- **[Latitude](https://en.wikipedia.org/wiki/Latitude):** How far the observer is north of the Earth equator.
- **[Parallactic angle](https://en.wikipedia.org/wiki/Parallactic_angle):** The tilt of the up direction of the sky at an object.
- **[Plate scale](https://en.wikipedia.org/wiki/Plate_scale):** The angle of sky for each unit of length on the sensor.
- **[Focal length](https://en.wikipedia.org/wiki/Focal_length):** The distance from the lens or mirror to the sensor.
- **[Signal-to-noise ratio](https://en.wikipedia.org/wiki/Signal-to-noise_ratio):** The size of the signal divided by the size of the random noise.
- **[Read noise](https://en.wikipedia.org/wiki/Signal-to-noise_ratio_(imaging)):** The random error that the camera adds when it reads a pixel.
- **[Dark rate](https://en.wikipedia.org/wiki/Dark_current_(physics)):** The count that the camera makes with no light, from its own heat.
- **[Parsec](https://en.wikipedia.org/wiki/Parsec):** A unit of distance. 1 parsec is about 3.26 light years.
- **[Radian](https://en.wikipedia.org/wiki/Radian):** A unit of angle. 1 radian is about 57.3 degrees.
- **[Scale height](https://en.wikipedia.org/wiki/Scale_height):** The height over which the air density falls by a factor of e.
- **[Cross section](https://en.wikipedia.org/wiki/Cross_section_(physics)):** The effective area of a molecule for absorbing light.
- **[Dobson unit](https://en.wikipedia.org/wiki/Dobson_unit):** A unit for the amount of ozone above you. 1 Dobson unit is about 2.6868e16 molecules above each square centimetre.
- **[Seeing](https://en.wikipedia.org/wiki/Astronomical_seeing):** The blur that moving air gives to a star.
- **[Fried length (r0)](https://en.wikipedia.org/wiki/Fried_parameter):** The width of a patch of air over which the light wave stays nearly flat.
- **[FWHM](https://en.wikipedia.org/wiki/Full_width_at_half_maximum):** The full width of a star image at half of its peak height.
- **[Airy pattern](https://en.wikipedia.org/wiki/Airy_disk):** The bright disc and dark rings that a perfect telescope makes from a star.
- **[Dawes limit](https://en.wikipedia.org/wiki/Dawes'_limit):** A rule of thumb for the closest pair of stars that a telescope can split.
- **[Zero point](https://en.wikipedia.org/wiki/Zero_point_(photometry)):** The magnitude that gives 1 count in one time unit on your camera.
- **<abbr title="root mean square: the typical size of a random error">rms</abbr>:** The root mean square, a typical size of a random error.
- **InvalidInput:** An error. An input is outside its allowed range.
- **NoValue:** An error. The inputs are valid, but no finite result exists.

## How the parts fit together

- **Groups:** The page has groups for airmass, extinction, flux and magnitude systems, position in the sky, magnitudes and brightness, telescope scale and optics, refraction, signal and noise, and seeing with ozone.
- **Usual order:** Find the angle of the object from the zenith first. Turn it into an airmass. Use the airmass with an extinction coefficient to correct a magnitude. Then plan the exposure with the signal and noise functions.

![Map of the function groups and the usual order of calls](../images/calls-map.svg)

- **Position.** Start with [zenith_distance](#zenith_distance) when you know the hour angle, the declination and the latitude. Use [hour_angle_at_zenith_distance](#hour_angle_at_zenith_distance) the other way round, to find the time window. [parallactic_angle](#parallactic_angle) gives the tilt of the sky at the object.
- **Airmass.** Pass the zenith distance to one airmass function. Use [airmass_plane_parallel](#airmass_plane_parallel) away from the horizon. Use [airmass_spherical](#airmass_spherical) or [airmass_exponential](#airmass_exponential) near the horizon. The last one is the most realistic.
- **Loss of light.** Pass the airmass to [observed_magnitude](#observed_magnitude), [extra_atmospheric_magnitude](#extra_atmospheric_magnitude) or [transmission](#transmission). Find the coefficient from a night of data with [langley_fit](#langley_fit). Change between the coefficient and the optical depth with [extinction_from_optical_depth](#extinction_from_optical_depth) and [optical_depth_from_extinction](#optical_depth_from_extinction). Ozone has its own group: [ozone_column_from_dobson](#ozone_column_from_dobson), [ozone_optical_depth](#ozone_optical_depth), [ozone_cross_section_interpolated](#ozone_cross_section_interpolated), [ozone_optical_depth_from_table](#ozone_optical_depth_from_table) and [ozone_extinction_magnitude](#ozone_extinction_magnitude).
- **Bend of the light.** [refraction_from_apparent](#refraction_from_apparent) and [refraction_from_true](#refraction_from_true) are the same step from two starting points. [differential_refraction](#differential_refraction) compares two colours. [refraction_tan_series](#refraction_tan_series) uses coefficients that you give.
- **Brightness.** [magnitude_from_flux_ratio](#magnitude_from_flux_ratio) and [flux_ratio_from_magnitude](#flux_ratio_from_magnitude) are a pair. So are [distance_modulus](#distance_modulus) and [distance_from_modulus](#distance_from_modulus), [ab_magnitude](#ab_magnitude) and [flux_density_from_ab](#flux_density_from_ab), [st_magnitude](#st_magnitude) and [flux_density_from_st](#flux_density_from_st), [flux_nu_from_lambda](#flux_nu_from_lambda) and [flux_lambda_from_nu](#flux_lambda_from_nu). Use [magnitude_sum](#magnitude_sum), [absolute_magnitude](#absolute_magnitude), [magnitude_per_pixel](#magnitude_per_pixel) and [count_rate](#count_rate) for the rest.
- **Telescope scale and blur.** [plate_scale](#plate_scale) and [angular_size](#angular_size) turn a length on the sensor into an angle. [size_from_angle](#size_from_angle), [focal_plane_angle](#focal_plane_angle) and [focal_plane_offset](#focal_plane_offset) go the other way. [diffraction_limit](#diffraction_limit), [dawes_limit](#dawes_limit), [seeing_fwhm_fried](#seeing_fwhm_fried) and [seeing_fwhm_power](#seeing_fwhm_power) give the smallest detail that you can see.
- **Signal and noise.** The count rate from [count_rate](#count_rate) feeds [signal_to_noise](#signal_to_noise). Use [exposure_time](#exposure_time) or [limiting_source_rate](#limiting_source_rate) when you want the time or the faintest source.

- **Seeing alternatives.** [seeing_fwhm_fried](#seeing_fwhm_fried) and [seeing_fwhm_power](#seeing_fwhm_power) give the star width in two ways.

![Flat focal plane: the offset on the sensor is f times tan of the angle in the sky](../images/focal-plane.svg)

## Languages that have the six air mass formulas

The functions `airmass_young_irvine`, `airmass_hardie`, `airmass_rozenberg`, `airmass_kasten_young`, `airmass_young` and `airmass_pickering` are in Rust, Go, Ada, JavaScript and the Excel add-in. Each takes a zenith angle in radians and returns the airmass. The Go page has an example whose output the gate checks.

## Languages that have the dust and spectrum functions

The dust functions (`dust_extinction_ratio` to `stellar_colour_excess`) and the spectrum functions (`air_refractivity` to `log10_nu_l_nu`) are in Rust, Go, JavaScript and TypeScript, the Excel add-in, Fortran, COBOL and the Excel XLL. Go takes a curve, an air set or a velocity convention as a value. JavaScript, Excel, Fortran, COBOL and the Excel XLL take it as a number (COBOL has named constants and only the double form): curve 0 to 3 (`CCM89`, `CCM89_ODONNELL94`, `CALZETTI00`, `SMC_BAR_G03`), air set 0 to 3 (Ciddor, Peck and Reeder, Edlen, IUGG), convention 0 to 2 (radio, optical, relativistic). Each language page has an example whose output the gate checks: [Go](../go.md), [JavaScript](../../wasm/js/README.md) and [Excel](../excel.md). Ada has them in the packages `Ricemath_Astro_Obs.Dust` and `Ricemath_Astro_Obs.Spectrum`: see [Ada](../ada.md).

## Settings

Some choices are a matter of opinion: which dust curve, which air formula, which zero point of the AB system. The library holds them in one record, the settings, with a default and a citation for each. You can change a value in your program, in a `.yml` file, in a `.env` file or in an environment variable. The grammar is on the [settings page](settings.md).

The C library has the record as a block of memory that you own (`rm_astroobs_settings_default` and the calls after it). The Python package has the class `Settings` and the object `settings`, and the functions that have a `_with` form in Rust take `settings=`. With the default settings every one of them gives the same bits as the function without settings.

## Airmass

[Airmass](https://en.wikipedia.org/wiki/Air_mass_(astronomy)) tells you how much air the light of a star crosses, compared with the air above you.

### airmass_plane_parallel

**In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

**More detail:** [Airmass](https://en.wikipedia.org/wiki/Air_mass_(astronomy)) compares the length of air that light crosses with the length straight overhead. If the air is a flat sheet, a ray at zenith distance z crosses `1 / cos z` times as much air as a ray from the [zenith](https://en.wikipedia.org/wiki/Zenith). At 60 degrees (pi/3 radians) the result is 2. The value grows without limit as z nears pi/2, so the function rejects pi/2 and above. Real air is curved, so this simple model gives too large a value near the horizon.

**How it fits:** Near the horizon, use [airmass_spherical](#airmass_spherical) or [airmass_exponential](#airmass_exponential) instead. Get the zenith distance from [zenith_distance](#zenith_distance). Pass the airmass to [observed_magnitude](#observed_magnitude) or [transmission](#transmission).

**Inputs:**
- `zenith`: angle from straight overhead, in radians. At least 0 and less than pi/2 (about 1.5708).

**Result:** The airmass. It has no unit. It is 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not a finite number, is below 0, or is pi/2 or more. Fails with `NoValue` when the result is too large for the number type.

**Method:** It returns 1 divided by the cosine of the zenith angle.
**Sources:** method in `docs/methods/airmass.md#airmass_plane_parallel`; definition; no source text was read.

### airmass_spherical

**In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

**More detail:** The air is a shell of equal density around the planet. Its height is H and the planet radius is R. With r = R / H and c = cos z, the straight ray crosses a chord of the shell: `sqrt((r c)^2 + 2 r + 1) - r c`. At the horizon the result is `sqrt(2 r + 1)`. For a large r it tends to the flat-sheet value `1 / cos z`. With r = 758, the value used in the doc tests, the horizon airmass is about 38.9.

**How it fits:** For air that thins with height, use [airmass_exponential](#airmass_exponential). For a flat sheet, use [airmass_plane_parallel](#airmass_plane_parallel). Pass the result to [observed_magnitude](#observed_magnitude) or [transmission](#transmission).

**Inputs:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including pi/2.
- `radius_ratio`: planet radius divided by the height of the air shell. It has no unit. It must be above 0 and at most the largest number of the type divided by 4. Use one length unit for both lengths.

**Result:** The airmass. It has no unit.

**It fails when:** Fails with `InvalidInput` when `zenith` or `radius_ratio` is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It finds the length of a straight line through a round shell of air and divides it by the shell height.
**Sources:** method in `docs/methods/airmass.md#airmass_spherical`; derived; no source text was read.

### airmass_exponential

**In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

**More detail:** Real air gets thinner with height. Here the density falls as `exp(-h)`, with h in [scale heights](https://en.wikipedia.org/wiki/Scale_height). The airmass is the integral of that density along the straight ray, compared with the vertical value 1 (the [Chapman function](https://en.wikipedia.org/wiki/Chapman_function)). The code sums it with a double-exponential rule (the family of [tanh-sinh quadrature](https://en.wikipedia.org/wiki/Tanh-sinh_quadrature)), and halves the step until two levels agree. The result at z = 0 is exactly 1. At the horizon with a large ratio r the result is near `sqrt(pi r / 2)`.

**How it fits:** This is the most realistic of the three airmass functions. Compare it with [airmass_spherical](#airmass_spherical) and [airmass_plane_parallel](#airmass_plane_parallel). Pass the result to [observed_magnitude](#observed_magnitude) or [transmission](#transmission).

**Inputs:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including pi/2.
- `radius_ratio`: planet radius divided by the scale height (the height over which the air density falls by a factor of e). It has no unit. It must be above 0 and at most the largest number of the type divided by 4.

**Result:** The airmass. It has no unit. It is exactly 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` or `radius_ratio` is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It adds up the air density along the ray with a numerical integral.
**Sources:** method in `docs/methods/chapman.md#airmass_exponential`; derived; Chapman (1931, none).

### airmass_young_irvine

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

**More detail:** This is the fit of Young and Irvine (1967) for a true zenith angle, which is the angle to the geometric position of the star before refraction. Above 80 degrees the fit is refused. The result has no unit. The angle is `zenith` in radians.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. `zenith` from 0 to 80 degrees, including both.

**Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation.

**It fails when:** Fails with `InvalidInput` when `zenith` is outside its range or is not finite. Fails with `NoValue` when the result is not finite.

**Example:** `let x = airmass_young_irvine(0.0_f64)?; // 1.0`

**Method:** A fixed formula from the published fit, evaluated in the type `T`. Accuracy: see `docs/expansion/air-mass-formulas.md`.
**Sources:** method in `docs/methods/airmass.md#airmass_young_irvine`; published; Young (1967, none), Wikipedia contributors (2026, via).

### airmass_hardie

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

**More detail:** This is the fit of Hardie (1962) for an apparent zenith angle, which is the angle after refraction. With `t = sec z - 1` the airmass is `sec z - 0.0018167 t - 0.002875 t^2 - 0.0008083 t^3`. Above 85 degrees the fit is refused. The result has no unit. The angle is `zenith` in radians.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. `zenith` from 0 to 85 degrees, including both.

**Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation.

**It fails when:** Fails with `InvalidInput` when `zenith` is outside its range or is not finite. Fails with `NoValue` when the result is not finite.

**Example:** `let x = airmass_hardie(core::f64::consts::FRAC_PI_3)?; // about 1.9945`

**Method:** A fixed formula from the published fit, evaluated in the type `T`. Accuracy: see `docs/expansion/air-mass-formulas.md`.
**Sources:** method in `docs/methods/airmass.md#airmass_hardie`; published; Wikipedia contributors (2026, via).

### airmass_rozenberg

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

**More detail:** This is the fit of Rozenberg (1966) for an apparent zenith angle: `1 / (cos z + 0.025 exp(-11 cos z))`. At the horizon `cos z` is 0, so the result is `1 / 0.025 = 40`. The result has no unit. The angle is `zenith` in radians.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. `zenith` from 0 to pi/2 radians, including both.

**Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation.

**It fails when:** Fails with `InvalidInput` when `zenith` is outside its range or is not finite. Fails with `NoValue` when the result is not finite.

**Example:** `let x = airmass_rozenberg(core::f64::consts::FRAC_PI_2)?; // 40.0`

**Method:** A fixed formula from the published fit, evaluated in the type `T`. Accuracy: see `docs/expansion/air-mass-formulas.md`.
**Sources:** method in `docs/methods/airmass.md#airmass_rozenberg`; published; Wikipedia contributors (2026, via).

### airmass_kasten_young

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

**More detail:** This is the fit of Kasten and Young (1989) for an apparent zenith angle: `1 / (cos z + 0.50572 (96.07995 - z_deg)^-1.6364)`, where `z_deg` is the zenith angle in degrees. At the horizon the result is about 37.9. The result has no unit. The angle is `zenith` in radians.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. `zenith` from 0 to pi/2 radians, including both.

**Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation.

**It fails when:** Fails with `InvalidInput` when `zenith` is outside its range or is not finite. Fails with `NoValue` when the result is not finite.

**Example:** `let x = airmass_kasten_young(core::f64::consts::FRAC_PI_3)?; // about 1.9943`

**Method:** A fixed formula from the published fit, evaluated in the type `T`. Accuracy: see `docs/expansion/air-mass-formulas.md`.
**Sources:** method in `docs/methods/airmass.md#airmass_kasten_young`; published; Kasten (1989, none), Wikipedia contributors (2026, via).

### airmass_young

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

**More detail:** This is the fit of Young (1994) for a true zenith angle, a ratio of two cubic polynomials in `c = cos z`. At the horizon the result is about 31.7. The result has no unit. The angle is `zenith` in radians.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. `zenith` from 0 to pi/2 radians, including both.

**Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation.

**It fails when:** Fails with `InvalidInput` when `zenith` is outside its range or is not finite. Fails with `NoValue` when the result is not finite.

**Example:** `let x = airmass_young(core::f64::consts::FRAC_PI_3)?; // about 1.9916`

**Method:** A fixed formula from the published fit, evaluated in the type `T`. Accuracy: see `docs/expansion/air-mass-formulas.md`.
**Sources:** method in `docs/methods/airmass.md#airmass_young`; published; Young (1994, none), Wikipedia contributors (2026, via).

### airmass_pickering

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

**More detail:** This is the fit of Pickering (2002) for an apparent zenith angle: `1 / sin(h + 244 / (165 + 47 h^1.1))`, with `h = 90 - z_deg` and the sine argument in degrees. At the horizon the result is about 38.8. The result has no unit. The angle is `zenith` in radians.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. `zenith` from 0 to pi/2 radians, including both.

**Result:** The airmass. It has no unit. It is 1 straight overhead, within the fit error stated in the function's documentation.

**It fails when:** Fails with `InvalidInput` when `zenith` is outside its range or is not finite. Fails with `NoValue` when the result is not finite.

**Example:** `let x = airmass_pickering(core::f64::consts::FRAC_PI_3)?; // about 1.9932`

**Method:** A fixed formula from the published fit, evaluated in the type `T`. Accuracy: see `docs/expansion/air-mass-formulas.md`.
**Sources:** method in `docs/methods/airmass.md#airmass_pickering`; published; Wikipedia contributors (2026, via).

## Extinction

[Extinction](https://en.wikipedia.org/wiki/Extinction_(astronomy)) is the loss of starlight in the air. It makes stars look fainter than they are.

### observed_magnitude

**In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

**More detail:** A star looks fainter through air, so its [magnitude](https://en.wikipedia.org/wiki/Apparent_magnitude) number grows. [Extinction](https://en.wikipedia.org/wiki/Extinction_(astronomy)) adds `k X` magnitudes, where k is the coefficient for one airmass and X is the airmass. For a star of magnitude 12, k = 0.5 and X = 2, the result is 13. The coefficient may be negative.

**How it fits:** Find the airmass with [airmass_plane_parallel](#airmass_plane_parallel), [airmass_spherical](#airmass_spherical) or [airmass_exponential](#airmass_exponential). Find k with [langley_fit](#langley_fit). The reverse step is [extra_atmospheric_magnitude](#extra_atmospheric_magnitude).

**Inputs:**
- `magnitude`: brightness above the air, in magnitudes. Any finite number.
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
- `airmass`: no unit. Finite and at least 0.

**Result:** The magnitude seen from the ground, in magnitudes.

**It fails when:** Fails with `InvalidInput` when an input is not finite, or `airmass` is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It adds the coefficient times the airmass to the magnitude.
**Sources:** method in `docs/methods/extinction.md#observed_magnitude`; definition; no source text was read.

### extra_atmospheric_magnitude

**In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

**More detail:** This step removes the loss of light in the air. It subtracts `k X` from the measured [magnitude](https://en.wikipedia.org/wiki/Apparent_magnitude). For a measured magnitude of 13, k = 0.5 and X = 2, the result is 12. This is the usual way to put measurements from different nights on one scale. The coefficient may be negative.

**How it fits:** Find k with [langley_fit](#langley_fit) or [optical_depth_from_extinction](#optical_depth_from_extinction). Find the airmass with [airmass_exponential](#airmass_exponential) or the other airmass functions. The reverse step is [observed_magnitude](#observed_magnitude).

**Inputs:**
- `magnitude`: measured brightness, in magnitudes. Any finite number.
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
- `airmass`: no unit. Finite and at least 0.

**Result:** The magnitude above the air, in magnitudes.

**It fails when:** Fails with `InvalidInput` when an input is not finite, or `airmass` is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts the coefficient times the airmass from the magnitude.
**Sources:** method in `docs/methods/extinction.md#extra_atmospheric_magnitude`; definition; no source text was read.

### transmission

**In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

**More detail:** The result is the part of the light that arrives. It follows the [Beer–Lambert law](https://en.wikipedia.org/wiki/Beer–Lambert_law): `exp(-tau X)`, with tau the [optical depth](https://en.wikipedia.org/wiki/Optical_depth) and X the airmass. An optical depth of 0 gives 1, that is, no loss. A very large `tau X` gives 0, because the number underflows.

**How it fits:** Get the airmass from [airmass_exponential](#airmass_exponential) or the other airmass functions. Get tau from [optical_depth_from_extinction](#optical_depth_from_extinction) or [ozone_optical_depth](#ozone_optical_depth). To state the same loss in magnitudes, use [extinction_from_optical_depth](#extinction_from_optical_depth).

**Inputs:**
- `optical_depth`: how opaque the air is. No unit. Finite and at least 0.
- `airmass`: no unit. Finite and at least 0.

**Result:** A number from 0 to 1. It has no unit.

**It fails when:** Fails with `InvalidInput` when `optical_depth` or `airmass` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It returns e raised to minus the optical depth times the airmass.
**Sources:** method in `docs/methods/extinction.md#transmission`; definition; no source text was read.

### extinction_from_optical_depth

**In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

**More detail:** The loss of light in magnitudes is `-2.5 log10(exp(-tau X))`, which is `2.5 log10(e) tau X`. So one airmass costs `2.5 log10(e) tau`, about 1.0857 tau, magnitudes. For tau = 1 the result is `2.5 / ln 10`. The input may be negative. See [extinction](https://en.wikipedia.org/wiki/Extinction_(astronomy)) and [optical depth](https://en.wikipedia.org/wiki/Optical_depth).

**How it fits:** Use it with [observed_magnitude](#observed_magnitude) or [extra_atmospheric_magnitude](#extra_atmospheric_magnitude). The reverse step is [optical_depth_from_extinction](#optical_depth_from_extinction). For the light fraction, use [transmission](#transmission).

**Inputs:**
- `optical_depth`: how opaque the air is. No unit. Any finite number, also below 0.

**Result:** The extinction coefficient, in magnitudes for each unit of airmass.

**It fails when:** Fails with `InvalidInput` when `optical_depth` is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies the optical depth by 2.5 times the base-10 logarithm of e.
**Sources:** method in `docs/methods/extinction.md#extinction_from_optical_depth`; derived; no source text was read.

### optical_depth_from_extinction

**In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

**More detail:** This is the reverse of [extinction_from_optical_depth](#extinction_from_optical_depth). The result is `0.4 ln(10) k`, about 0.9210 k. A coefficient of 1 magnitude for each airmass gives an [optical depth](https://en.wikipedia.org/wiki/Optical_depth) of about 0.92. The input may be negative.

**How it fits:** Use the result with [transmission](#transmission) to find the part of the light that arrives. Get k from [langley_fit](#langley_fit).

**Inputs:**
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.

**Result:** The optical depth. It has no unit.

**It fails when:** Fails with `InvalidInput` when `coefficient` is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies the coefficient by 0.4 times the natural logarithm of 10.
**Sources:** method in `docs/methods/extinction.md#optical_depth_from_extinction`; derived; no source text was read.

### optical_depth_power_law

**In plain words:** Tells you how thick the haze is at one color of light, when you know how thick it is at another color. Use it for dust and smoke in the air.

**Inputs:**
- `tau_ref`: optical depth at the reference color. Finite and at least 0.
- `wavelength`: the color you want, in any length unit. Finite and above 0.
- `wavelength_ref`: the reference color, in the same unit. Finite and above 0.
- `exponent`: the Angstrom exponent. It has no unit. Finite, and it may be negative.

**Result:** The optical depth at `wavelength`. It has no unit.

**It fails when:** Fails with `InvalidInput` when `tau_ref` is not finite or is below 0, when a wavelength is not finite or is not above 0, or when `exponent` is not finite. The inputs are checked in that order. Fails with `NoValue` when the result is not finite.

**Method:** It returns `tau_ref` times the exponential of minus the exponent times the natural log of `wavelength` over `wavelength_ref`.

**More detail:** At the same color the result is `tau_ref`. For a positive exponent the haze is thinner at longer wavelengths.

**How it fits:** `angstrom_exponent` gives the exponent from two measured depths. `rayleigh_optical_depth` covers the air itself. `transmission` turns the result into a light fraction.
**Sources:** method in `docs/methods/extinction.md#optical_depth_power_law`; definition; no source text was read.

### angstrom_exponent

**In plain words:** Tells you how fast the haze changes with color, from two optical depths measured at two colors.

**Inputs:**
- `tau_1`: optical depth at the first color. Finite and above 0.
- `wavelength_1`: the first color, in any length unit. Finite and above 0.
- `tau_2`: optical depth at the second color. Finite and above 0.
- `wavelength_2`: the second color, in the same unit. Finite and above 0.

**Result:** The Angstrom exponent. It has no unit and it may be negative.

**It fails when:** Fails with `InvalidInput` when a depth or a wavelength is not finite or is not above 0. The inputs are checked in argument order. Fails with `NoValue` when the two wavelengths are equal, or when the result is not finite.

**Method:** It returns minus the natural log of `tau_1` over `tau_2`, divided by the natural log of `wavelength_1` over `wavelength_2`.

**More detail:** Equal wavelengths have no exponent, so the call fails. Swapping the two pairs gives the same result.

**How it fits:** It is the inverse of `optical_depth_power_law`. A fit of the exponent from two colors lets you predict a third color.
**Sources:** method in `docs/methods/extinction.md#angstrom_exponent`; derived; no source text was read.

### rayleigh_optical_depth

**In plain words:** Tells you how much the air molecules themselves dim the light at one color, scaled from a known value for a given air pressure.

**Inputs:**
- `tau_ref`: optical depth at the reference color and pressure. Finite and at least 0.
- `wavelength`: the color you want, in any length unit. Finite and above 0.
- `wavelength_ref`: the reference color, in the same unit. Finite and above 0.
- `pressure`: the air pressure at your site, in any pressure unit. Finite and at least 0.
- `pressure_ref`: the reference pressure, in the same unit. Finite and above 0.

**Result:** The optical depth at `wavelength` and `pressure`. It has no unit.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It returns `tau_ref` times (`wavelength_ref` over `wavelength`) to the power 4, times `pressure` over `pressure_ref`.

**More detail:** Zero pressure gives zero depth. Blue light is dimmed much more than red light.

**How it fits:** `optical_depth_power_law` is the same law with a free exponent, used for dust. `transmission` turns a depth into a light fraction.
**Sources:** method in `docs/methods/extinction.md#rayleigh_optical_depth`; textbook; no source text was read; still in the gap list: the lambda^-4 law and the proportionality to the pressure are textbook statements; no source was read.

### langley_fit

**In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

**More detail:** Measure one steady star at several heights in the sky and plot its magnitude against the airmass. The points lie near a line `m = intercept + slope X`: the slope is the extinction coefficient and the intercept is the magnitude above the air. This is a [Langley extrapolation](https://en.wikipedia.org/wiki/Langley_extrapolation). The code fits the line by [least squares](https://en.wikipedia.org/wiki/Linear_least_squares): `slope = sum((X - mx)(m - my)) / sum((X - mx)^2)` and `intercept = my - slope mx`. For airmass 1 and 2 with magnitudes 12.5 and 13 the slope is 0.5 and the intercept is 12.

**How it fits:** Get the airmass values from [airmass_plane_parallel](#airmass_plane_parallel) or [airmass_exponential](#airmass_exponential), with zenith distances from [zenith_distance](#zenith_distance). Pass the slope to [observed_magnitude](#observed_magnitude) or [extra_atmospheric_magnitude](#extra_atmospheric_magnitude).

**Inputs:**
- `airmass`: a list of airmass values. No unit. Finite. At least 2 values. They must not all be equal.
- `magnitude`: a list of measured magnitudes, one for each airmass value. Finite. It must have the same length as `airmass`.

**Result:** A `LineFit` with a `slope` (the extinction, in magnitudes for each unit of airmass) and an `intercept` (the magnitude above the air).

**It fails when:** Fails with `InvalidInput` when the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. Fails with `NoValue` when all airmass values are equal or the result is not finite.

**Method:** It fits a straight line to the points with least squares.
**Sources:** method in `docs/methods/extinction.md#langley_fit`; derived; no source text was read.

## Flux density and magnitude systems

[Flux density](https://en.wikipedia.org/wiki/Spectral_flux_density) is the power of light that reaches you for each unit of area and each unit of colour. These functions change it into a magnitude and back.

### ab_magnitude

**In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

**More detail:** The [AB magnitude](https://en.wikipedia.org/wiki/AB_magnitude) ties a magnitude to a [flux density](https://en.wikipedia.org/wiki/Spectral_flux_density) per unit of frequency. The definition is `m_AB = -2.5 log10(f_nu / (erg s^-1 cm^-2 Hz^-1)) - 48.60`. With the flux density in [jansky](https://en.wikipedia.org/wiki/Jansky) this becomes `8.90 - 2.5 log10(f_nu / Jy)`. A source of 3631 jansky has an AB magnitude of about 0. The flux density must be above 0.

**How it fits:** The reverse step is [flux_density_from_ab](#flux_density_from_ab). For a flux density per unit of wavelength, use [st_magnitude](#st_magnitude), or change it first with [flux_nu_from_lambda](#flux_nu_from_lambda).

**Inputs:**
- `flux_density`: flux density per unit of frequency, in jansky. Finite and above 0.

**Result:** The AB magnitude, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.
**Sources:** method in `docs/methods/fluxdensity.md#ab_magnitude`; constants; Oke (1983, none); still in the gap list: the zero point (48.60 in cgs, 8.90 for jansky) is not traced to a source that was read.

### flux_density_from_ab

**In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

**More detail:** This is the reverse of [ab_magnitude](#ab_magnitude). The result is `10^(0.4 (8.90 - m))` in [jansky](https://en.wikipedia.org/wiki/Jansky). An AB magnitude of 8.90 gives 1 jansky. Each 5 magnitudes fainter divides the flux density by 100. A very small magnitude can make the result too large for the number type, and then the error is `NoValue`.

**How it fits:** Use [ab_magnitude](#ab_magnitude) to go the other way. To get the flux density per unit of wavelength, pass the result and the wavelength to [flux_lambda_from_nu](#flux_lambda_from_nu).

**Inputs:**
- `magnitude`: AB magnitude. Any finite number.

**Result:** The flux density per unit of frequency, in jansky.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of 0.4 times (8.90 minus the magnitude).
**Sources:** method in `docs/methods/fluxdensity.md#flux_density_from_ab`; constants; Oke (1983, none); still in the gap list: the zero point is not traced to a source that was read.

### st_magnitude

**In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

**More detail:** The ST magnitude ties a magnitude to a [flux density](https://en.wikipedia.org/wiki/Spectral_flux_density) per unit of wavelength. The definition is `m_ST = -2.5 log10(f_lambda / (erg s^-1 cm^-2 A^-1)) - 21.10`. Here A is the [angstrom](https://en.wikipedia.org/wiki/Ångström). In the AB system the flux density is per unit of frequency instead. The flux density must be above 0.

**How it fits:** The reverse step is [flux_density_from_st](#flux_density_from_st). For a flux density per unit of frequency, use [ab_magnitude](#ab_magnitude), or change it first with [flux_lambda_from_nu](#flux_lambda_from_nu).

**Inputs:**
- `flux_density`: flux density per unit of wavelength, in erg per second per square centimetre per angstrom. Finite and above 0.

**Result:** The ST magnitude, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.
**Sources:** method in `docs/methods/fluxdensity.md#st_magnitude`; constants; no source text was read; still in the gap list: the zero point 21.10 is not traced to a source that was read.

### flux_density_from_st

**In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

**More detail:** This is the reverse of [st_magnitude](#st_magnitude). The result is `10^(-0.4 (m + 21.10))` per angstrom. An ST magnitude of -21.10 gives a flux density of 1. A very small magnitude can make the result too large for the number type, and then the error is `NoValue`. See [spectral flux density](https://en.wikipedia.org/wiki/Spectral_flux_density).

**How it fits:** Use [st_magnitude](#st_magnitude) to go the other way. To get the flux density per unit of frequency, pass the result and the wavelength to [flux_nu_from_lambda](#flux_nu_from_lambda).

**Inputs:**
- `magnitude`: ST magnitude. Any finite number.

**Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).
**Sources:** method in `docs/methods/fluxdensity.md#flux_density_from_st`; constants; no source text was read; still in the gap list: the zero point 21.10 is not traced to a source that was read.

### flux_nu_from_lambda

**In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

**More detail:** A [spectrum](https://en.wikipedia.org/wiki/Spectral_flux_density) can be given per unit of wavelength or per unit of frequency. The two are linked by `f_nu = f_lambda lambda^2 / c`. The code multiplies by the wavelength (in angstrom) twice and by the fixed factor 33356.4, which also changes the unit to jansky. The flux density may be negative, because a measured flux can be.

**How it fits:** The reverse step is [flux_lambda_from_nu](#flux_lambda_from_nu). Pass the result to [ab_magnitude](#ab_magnitude). For the per-wavelength system use [st_magnitude](#st_magnitude) directly.

**Inputs:**
- `flux_density`: per unit of wavelength, in erg per second per square centimetre per angstrom. Any finite number, also below 0.
- `wavelength`: in angstrom. Finite and above 0.

**Result:** The flux density per unit of frequency, in jansky.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies by the wavelength squared and a fixed unit factor.
**Sources:** method in `docs/methods/fluxdensity.md#flux_nu_from_lambda`; derived; no source text was read.

### flux_lambda_from_nu

**In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

**More detail:** This is the reverse of [flux_nu_from_lambda](#flux_nu_from_lambda). The code divides by the wavelength twice and by the same fixed factor, about 33356.4. The flux density may be negative. See [spectral flux density](https://en.wikipedia.org/wiki/Spectral_flux_density).

**How it fits:** Use [flux_nu_from_lambda](#flux_nu_from_lambda) to go the other way. Pass the result to [st_magnitude](#st_magnitude).

**Inputs:**
- `flux_density`: per unit of frequency, in jansky. Any finite number, also below 0.
- `wavelength`: in angstrom. Finite and above 0.

**Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It divides by the wavelength squared and a fixed unit factor.
**Sources:** method in `docs/methods/fluxdensity.md#flux_lambda_from_nu`; derived; no source text was read.

## Position of an object in the sky

These functions use the place of an object in the sky and the place of the observer on Earth. All angles are in radians.

### zenith_distance

**In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

**More detail:** Picture the triangle of the celestial pole, the [zenith](https://en.wikipedia.org/wiki/Zenith) and the object. Its sides are 90 degrees minus the latitude, the zenith distance and 90 degrees minus the declination. The [spherical law of cosines](https://en.wikipedia.org/wiki/Spherical_law_of_cosines) gives `cos z = sin(lat) sin(dec) + cos(lat) cos(dec) cos(h)`. The code uses the equivalent [haversine](https://en.wikipedia.org/wiki/Haversine_formula) form, because the cosine form loses digits near the zenith. The result is from 0 to pi radians. An object at hour angle 0 and declination 0, seen from latitude 0, gives 0.

**How it fits:** Pass the result to [airmass_plane_parallel](#airmass_plane_parallel), [airmass_spherical](#airmass_spherical) or [airmass_exponential](#airmass_exponential). To go the other way, from a wanted zenith distance to a time, use [hour_angle_at_zenith_distance](#hour_angle_at_zenith_distance).

**Inputs:**
- `hour_angle`: how far the object is west of the north-south line in the sky, in radians. Finite. West is positive.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The zenith distance, in radians, from 0 to pi.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.
**Sources:** method in `docs/methods/horizon.md#zenith_distance`; derived; no source text was read.

### parallactic_angle

**In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

**More detail:** The [parallactic angle](https://en.wikipedia.org/wiki/Parallactic_angle) is the angle at the object between the direction to the celestial pole and the direction to the zenith. It is positive when the object is west of the meridian, and it lies in the range -pi to pi. The code takes the arctangent of two parts, `y = sin h cos lat` and `x = sin(lat - dec) + 2 cos lat sin dec sin^2(h/2)`. On the meridian, with the object south of the zenith, the angle is 0. At the zenith or at the pole the angle has no value.

**How it fits:** Use it with [differential_refraction](#differential_refraction): the air splits colours along the line to the zenith. Find how high the object is with [zenith_distance](#zenith_distance).

**Inputs:**
- `hour_angle`: how far the object is west of the north-south line in the sky, in radians. Finite. West is positive.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The parallactic angle, in radians, from minus pi to pi.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the object is at the zenith, where the angle has no value, or when the result is not finite.

**Method:** It takes the arctangent of two parts of the direction of the zenith.
**Sources:** method in `docs/methods/horizon.md#parallactic_angle`; derived; no source text was read.

### hour_angle_at_zenith_distance

**In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

**More detail:** This function inverts [zenith_distance](#zenith_distance). It solves the [spherical law of cosines](https://en.wikipedia.org/wiki/Spherical_law_of_cosines) for the [hour angle](https://en.wikipedia.org/wiki/Hour_angle) with the [haversine](https://en.wikipedia.org/wiki/Haversine_formula) form. The result is from 0 to pi. The object stands at that zenith distance at the hour angle `+h` and at `-h`, so the window in which it is high enough is the span from `-h` to `+h`. A full turn of 2 pi radians is 24 hours of hour angle. If the object never reaches that zenith distance at this latitude, there is no value.

**How it fits:** Find the zenith distance for a chosen airmass limit first. For the flat-sheet model of [airmass_plane_parallel](#airmass_plane_parallel) it is `acos(1 / airmass)`. Check the result with [zenith_distance](#zenith_distance).

**Inputs:**
- `zenith`: wanted zenith distance, in radians. From 0 to pi.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the object never reaches that zenith distance at this latitude.

**Method:** It solves the spherical law of cosines for the hour angle.
**Sources:** method in `docs/methods/horizon.md#hour_angle_at_zenith_distance`; derived; no source text was read.

### zenith_distance_rate

**In plain words:** Tells you how fast the angle from straight overhead changes as the sky turns, for an object at a given place.

**Inputs:**
- `hour_angle`: in radians. Finite.
- `declination`: in radians, from -pi/2 to pi/2.
- `latitude`: in radians, from -pi/2 to pi/2.

**Result:** The change of the zenith angle for each radian of hour angle. Multiply by the rate of the hour angle to get a change for each time unit. A positive value means the angle grows.

**It fails when:** Fails with `InvalidInput` when an input is outside its range, checked in argument order. Fails with `NoValue` when the object is at the zenith, when the denominator vanishes at the nadir, or when the result is not finite.

**Method:** It takes the derivative of the zenith angle formula with respect to the hour angle.

**More detail:** At the zenith the rate is not defined, so the call fails.

**How it fits:** It is the rate form of `zenith_distance`. `parallactic_angle_rate` is the matching rate of the turn of the field.
**Sources:** method in `docs/methods/horizon.md#zenith_distance_rate`; derived; no source text was read.

### parallactic_angle_rate

**In plain words:** Tells you how fast the picture turns on a telescope with an altitude and azimuth mount, as the sky moves.

**Inputs:**
- `hour_angle`: in radians. Finite.
- `declination`: in radians, from -pi/2 to pi/2.
- `latitude`: in radians, from -pi/2 to pi/2.

**Result:** The change of the parallactic angle for each radian of hour angle. Multiply by the rate of the hour angle to get the field turn for each time unit.

**It fails when:** Fails with `InvalidInput` when an input is outside its range, checked in argument order. Fails with `NoValue` when both direction parts are zero, or when the result is not finite.

**Method:** It takes the derivative of the parallactic angle formula with respect to the hour angle. It stays smooth where the angle itself jumps.

**More detail:** Near the zenith the turn is very fast, and exactly at the zenith it is not defined.

**How it fits:** It is the rate form of `parallactic_angle`. `zenith_distance_rate` is the matching change of the zenith angle.
**Sources:** method in `docs/methods/horizon.md#parallactic_angle_rate`; derived; no source text was read.

## Magnitudes and brightness

A [magnitude](https://en.wikipedia.org/wiki/Apparent_magnitude) is a number for brightness. A star that is 5 magnitudes lower is 100 times brighter.

### magnitude_from_flux_ratio

**In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

**More detail:** The [magnitude scale](https://en.wikipedia.org/wiki/Apparent_magnitude) is logarithmic. A flux ratio of 100 is 5 magnitudes, and the brighter source has the lower number. The result is `-2.5 log10(ratio)`. A ratio of 100 gives -5. A ratio of 1 gives 0.

**How it fits:** The reverse step is [flux_ratio_from_magnitude](#flux_ratio_from_magnitude). To add two sources, use [magnitude_sum](#magnitude_sum).

**Inputs:**
- `ratio`: flux of the first source divided by flux of the second. No unit. Finite and above 0.

**Result:** The magnitude of the first source minus the magnitude of the second, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `ratio` is not finite or is 0 or below.

**Method:** It returns minus 2.5 times the base-10 logarithm of the ratio.
**Sources:** method in `docs/methods/magnitude.md#magnitude_from_flux_ratio`; definition; no source text was read.

### flux_ratio_from_magnitude

**In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

**More detail:** This is the reverse of [magnitude_from_flux_ratio](#magnitude_from_flux_ratio). The result is `10^(-0.4 dm)`. A difference of 2.5 magnitudes gives a ratio of 0.1. A difference of -5 gives 100. A very large difference can make the result too large for the number type. See [magnitude](https://en.wikipedia.org/wiki/Apparent_magnitude).

**How it fits:** Use [magnitude_from_flux_ratio](#magnitude_from_flux_ratio) to go the other way. Use the ratio with [count_rate](#count_rate) when you compare counts.

**Inputs:**
- `magnitude_difference`: magnitude of the first source minus magnitude of the second, in magnitudes. Any finite number.

**Result:** The flux of the first source divided by the flux of the second. No unit.

**It fails when:** Fails with `InvalidInput` when `magnitude_difference` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of minus 0.4 times the difference.
**Sources:** method in `docs/methods/magnitude.md#flux_ratio_from_magnitude`; definition; no source text was read.

### magnitude_sum

**In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

**More detail:** Two sources that you cannot see apart add their fluxes. The code works out the fainter flux relative to the brighter one and returns `lo - 2.5 log10(e) ln(1 + exp(-0.4 d))`. Here `lo` is the smaller magnitude and `d` is the difference. This form does not overflow for large negative magnitudes. Two stars of magnitude 10 give `10 - 2.5 log10(2)`, about 9.25, so the pair is brighter than each star. See [magnitude](https://en.wikipedia.org/wiki/Apparent_magnitude).

**How it fits:** To compare two sources, use [magnitude_from_flux_ratio](#magnitude_from_flux_ratio). To go from a magnitude to a flux ratio, use [flux_ratio_from_magnitude](#flux_ratio_from_magnitude). Both magnitudes must be in the same system.

**Inputs:**
- `magnitude_1`: in magnitudes. Finite.
- `magnitude_2`: in magnitudes, in the same system. Finite.

**Result:** The magnitude of both sources together, in magnitudes.

**It fails when:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It adds the two fluxes and changes the sum back into a magnitude.
**Sources:** method in `docs/methods/magnitude.md#magnitude_sum`; derived; no source text was read.

### magnitude_total

**In plain words:** Tells you the magnitude of several sources that you cannot tell apart, when they share one magnitude system.

**Inputs:**
- `magnitudes`: a list of magnitudes. It must not be empty. Each one is finite.

**Result:** The magnitude of the sum of all the light.

**It fails when:** Fails with `InvalidInput` when the list is empty or when a magnitude is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It adds the fluxes of the sources, each relative to the first source, with a log step that avoids overflow, and turns the sum back into a magnitude.

**More detail:** The total is brighter than the brightest source, so it is a smaller number. Four equal sources give a result 1.5 magnitudes brighter than one.

**How it fits:** It is the many-source form of `magnitude_sum`, which takes two.
**Sources:** method in `docs/methods/magnitude.md#magnitude_total`; derived; no source text was read.

### distance_modulus

**In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

**More detail:** The [distance modulus](https://en.wikipedia.org/wiki/Distance_modulus) is the apparent magnitude minus the absolute magnitude of a star. It equals `5 log10(d) - 5`, with d in [parsec](https://en.wikipedia.org/wiki/Parsec). At 10 parsec it is 0. At 100 parsec it is 5. The model has no dust, so it ignores extinction.

**How it fits:** The reverse step is [distance_from_modulus](#distance_from_modulus). Use it with [absolute_magnitude](#absolute_magnitude). To correct for dust or air, use [extra_atmospheric_magnitude](#extra_atmospheric_magnitude).

**Inputs:**
- `distance_pc`: distance in parsec (1 parsec is about 3.26 light years). Finite and above 0.

**Result:** The distance modulus, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `distance_pc` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It returns 5 times the base-10 logarithm of the distance, minus 5.
**Sources:** method in `docs/methods/magnitude.md#distance_modulus`; derived; no source text was read.

### distance_from_modulus

**In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

**More detail:** This is the reverse of [distance_modulus](#distance_modulus). The result is `10^((mu + 5) / 5)` parsec. A modulus of 5 gives 100 parsec. A modulus of 0 gives 10 parsec. A very large modulus can make the result too large for the number type. See [distance modulus](https://en.wikipedia.org/wiki/Distance_modulus).

**How it fits:** Use [distance_modulus](#distance_modulus) to go the other way. Find the modulus as the apparent magnitude minus the absolute magnitude. Compare with [absolute_magnitude](#absolute_magnitude).

**Inputs:**
- `modulus`: apparent magnitude minus absolute magnitude, in magnitudes. Finite.

**Result:** The distance, in parsec.

**It fails when:** Fails with `InvalidInput` when `modulus` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It returns 10 raised to the power of (modulus plus 5) divided by 5.
**Sources:** method in `docs/methods/magnitude.md#distance_from_modulus`; derived; no source text was read.

### absolute_magnitude

**In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

**More detail:** The [absolute magnitude](https://en.wikipedia.org/wiki/Absolute_magnitude) is the magnitude that the star would have at 10 parsec. The code subtracts the distance modulus from the apparent magnitude: `m - (5 log10(d) - 5)`. A star of apparent magnitude 12 at 100 parsec has an absolute magnitude of 7. Use a magnitude that is already corrected for extinction.

**How it fits:** Correct a ground measurement first with [extra_atmospheric_magnitude](#extra_atmospheric_magnitude). The step uses [distance_modulus](#distance_modulus). To go the other way, from an absolute magnitude to what you see, use `apparent_magnitude` in the module `ricemath_astro_obs::magnitude`.

**Inputs:**
- `magnitude`: apparent magnitude, in magnitudes. Finite.
- `distance_pc`: distance in parsec. Finite and above 0.

**Result:** The absolute magnitude, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts the distance modulus from the apparent magnitude.
**Sources:** method in `docs/methods/magnitude.md#absolute_magnitude`; derived; no source text was read.

### apparent_magnitude

**In plain words:** Tells you how bright a star looks from Earth, when you know its true brightness and its distance.

**Inputs:**
- `absolute`: the absolute magnitude. Finite.
- `distance_pc`: the distance in parsecs. Finite and above 0.

**Result:** The apparent magnitude, with no extinction from the air.

**It fails when:** Fails with `InvalidInput` when `absolute` is not finite, or when `distance_pc` is not finite or is not above 0. Fails with `NoValue` when the result overflows.

**Method:** It returns `absolute` plus 5 times the base 10 log of `distance_pc`, minus 5.

**More detail:** At 10 parsecs the apparent magnitude equals the absolute magnitude. Farther stars look fainter, so the number is larger.

**How it fits:** It is the inverse of `absolute_magnitude` at the same distance. `distance_modulus` gives the added term alone.
**Sources:** method in `docs/methods/magnitude.md#apparent_magnitude`; derived; no source text was read.

### magnitude_per_pixel

**In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

**More detail:** [Surface brightness](https://en.wikipedia.org/wiki/Surface_brightness) is a magnitude for each square arcsecond. A pixel covers some area of sky, so it collects more light than one square arcsecond when the area is above 1. The code returns `mu - 2.5 log10(area)`. For 21 magnitudes per square arcsecond and a pixel of 4 square arcseconds the result is about 19.5. Use any unit of solid angle, but use the same unit in both inputs.

**How it fits:** Use the result as the magnitude of the sky in one pixel. Pass it to [count_rate](#count_rate) to find the sky count in one pixel. For the pixel area, take the pixel angle from [angular_size](#angular_size) and square it in arcseconds.

**Inputs:**
- `surface_brightness`: magnitudes for each square arcsecond. Finite.
- `pixel_area`: area of one pixel, in square arcseconds. Finite and above 0.

**Result:** The magnitude of one pixel, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts 2.5 times the base-10 logarithm of the pixel area.
**Sources:** method in `docs/methods/magnitude.md#magnitude_per_pixel`; derived; no source text was read.

### surface_brightness

**In plain words:** Tells you how bright a patch of sky or a faint extended object is for each square arcsecond, from the magnitude in one pixel.

**Inputs:**
- `magnitude`: the magnitude of the light in one pixel. Finite.
- `pixel_area`: the area of one pixel, in square arcseconds. Finite and above 0.

**Result:** The magnitude for each square arcsecond.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite, or when `pixel_area` is not finite or is not above 0. Fails with `NoValue` when the result overflows.

**Method:** It returns `magnitude` plus 2.5 times the base 10 log of `pixel_area`.

**More detail:** A pixel of 1 square arcsecond leaves the magnitude unchanged. A larger pixel gives a larger number.

**How it fits:** It is the inverse of `magnitude_per_pixel`.
**Sources:** method in `docs/methods/magnitude.md#surface_brightness`; derived; no source text was read.

### magnitude_error_from_snr

**In plain words:** Tells you how much error a magnitude has, from the signal-to-noise ratio of the measurement. Use it for a bright source.

**Inputs:**
- `snr`: the signal-to-noise ratio. Finite and above 0.

**Result:** The size of the error in magnitudes.

**It fails when:** Fails with `InvalidInput` when `snr` is not finite or is not above 0. Fails with `NoValue` when the result overflows.

**Method:** It returns 2.5 times the base 10 log of e, divided by `snr`.

**More detail:** This is a first-order rule for a high ratio. It leaves out the uneven error at a low ratio, so do not trust it below a ratio of about 5.

**How it fits:** Use `signal_to_noise` or `signal_to_noise_ccd` to get the ratio. `magnitude_from_flux_ratio` is the exact relation between flux and magnitude.
**Sources:** method in `docs/methods/magnitude.md#magnitude_error_from_snr`; derived; no source text was read.

### count_rate

**In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

**More detail:** The [zero point](https://en.wikipedia.org/wiki/Zero_point_(photometry)) of a camera is the magnitude that gives 1 count in one time unit. A source that is brighter by dm magnitudes gives `10^(0.4 dm)` times as many counts. The code returns `10^(-0.4 (m - zp))`. A source of magnitude 20 with a zero point of 25 gives 100 counts for each time unit. Very faint sources can underflow to 0.

**How it fits:** Pass the count rate as `source_rate` to [signal_to_noise](#signal_to_noise) or [exposure_time](#exposure_time). Get a sky magnitude for one pixel from [magnitude_per_pixel](#magnitude_per_pixel).

**Inputs:**
- `magnitude`: of the source, in magnitudes. Finite.
- `zero_point`: the magnitude that gives 1 count in one time unit. Finite.

**Result:** The count rate, in counts for each time unit of the zero point.

**It fails when:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of 0.4 times (zero point minus magnitude).
**Sources:** method in `docs/methods/magnitude.md#count_rate`; derived; no source text was read.

## Telescope scale and optics

These functions link the length of your telescope to the angles in the picture.

### plate_scale

**In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

**More detail:** The [plate scale](https://en.wikipedia.org/wiki/Plate_scale) tells you how much sky one unit of length on the sensor covers. Near the axis it is `1 / f`, with f the [focal length](https://en.wikipedia.org/wiki/Focal_length). A focal length of 1000 mm gives 0.001 radian for each millimetre, which is about 206 arcseconds for each millimetre. A longer telescope gives a smaller number and a more magnified picture.

**How it fits:** For a pixel or a whole sensor, use [angular_size](#angular_size) (exact for a length centred on the axis). Pass the result with the pixel area to [magnitude_per_pixel](#magnitude_per_pixel). The reverse is [size_from_angle](#size_from_angle).

**Inputs:**
- `focal_length`: length of the telescope focus. Finite and above 0. The result uses the same unit.

**Result:** Radians for each unit of length.

**It fails when:** Fails with `InvalidInput` when `focal_length` is not finite or is 0 or below.

**Method:** It returns 1 divided by the focal length.
**Sources:** method in `docs/methods/platescale.md#plate_scale`; derived; no source text was read.

### angular_size

**In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

**More detail:** A length on the sensor, centred on the axis, covers an angle of `2 atan(size / (2 f))`, with f the [focal length](https://en.wikipedia.org/wiki/Focal_length). For small sizes this is close to the size times the [plate scale](https://en.wikipedia.org/wiki/Plate_scale). The size may be 0. The angle is in radians.

**How it fits:** The reverse step is [size_from_angle](#size_from_angle). For a first estimate, use [plate_scale](#plate_scale). For a point off the axis, use [focal_plane_angle](#focal_plane_angle).

**Inputs:**
- `size`: length of the pixel or sensor, centred on the axis. Finite and at least 0.
- `focal_length`: in the same unit as `size`. Finite and above 0.

**Result:** The angle, in radians.

**It fails when:** Fails with `InvalidInput` when `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below.

**Method:** It returns 2 times the arctangent of the size divided by twice the focal length.
**Sources:** method in `docs/methods/platescale.md#angular_size`; derived; no source text was read.

### size_from_angle

**In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

**More detail:** This is the reverse of [angular_size](#angular_size). A patch of sky of angle a, centred on the axis, spans `2 f tan(a / 2)` on the sensor, with f the [focal length](https://en.wikipedia.org/wiki/Focal_length). The angle must be at least 0 and below pi radians. The result has the length unit of the focal length.

**How it fits:** Use [angular_size](#angular_size) to go the other way. For one point, not a centred patch, use [focal_plane_offset](#focal_plane_offset).

**Inputs:**
- `angle`: in radians, at least 0 and less than pi.
- `focal_length`: above 0. The result uses its unit.

**Result:** The length on the sensor, in the unit of `focal_length`.

**It fails when:** Fails with `InvalidInput` when `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below.

**Method:** It returns 2 times the focal length times the tangent of half the angle.
**Sources:** method in `docs/methods/platescale.md#size_from_angle`; derived; no source text was read.

### focal_plane_angle

**In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

**More detail:** A flat sensor is a [gnomonic](https://en.wikipedia.org/wiki/Gnomonic_projection) map of the sky: a point at distance `offset` from the centre looks in the direction `atan(offset / f)` from the axis. The code uses `atan2`, so the sign follows the offset. The angle is in radians.

**How it fits:** The reverse step is [focal_plane_offset](#focal_plane_offset). For the full size of a centred patch, use [angular_size](#angular_size).

**Inputs:**
- `offset`: signed distance from the centre of the sensor. Any finite number.
- `focal_length`: in the same unit. Finite and above 0.

**Result:** The angle from the axis, in radians.

**It fails when:** Fails with `InvalidInput` when `offset` is not finite, or `focal_length` is not finite or is 0 or below.

**Method:** It returns the arctangent of the offset divided by the focal length.
**Sources:** method in `docs/methods/platescale.md#focal_plane_angle`; derived; no source text was read.

### focal_plane_offset

**In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

**More detail:** This is the reverse of [focal_plane_angle](#focal_plane_angle). A point at angle a from the axis lands at `f tan(a)` from the centre of a flat sensor (a [gnomonic projection](https://en.wikipedia.org/wiki/Gnomonic_projection)). The offset grows without limit as the angle nears pi/2, so the function accepts only angles inside minus pi/2 and pi/2. The sign of the angle gives the sign of the offset.

**How it fits:** Use [focal_plane_angle](#focal_plane_angle) to go the other way. For a patch centred on the axis, use [size_from_angle](#size_from_angle).

**Inputs:**
- `angle`: in radians, between minus pi/2 and pi/2, not including the ends.
- `focal_length`: above 0. The result uses its unit.

**Result:** The signed distance from the centre, in the unit of `focal_length`.

**It fails when:** Fails with `InvalidInput` when `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below.

**Method:** It returns the focal length times the tangent of the angle.
**Sources:** method in `docs/methods/platescale.md#focal_plane_offset`; derived; no source text was read.

### diffraction_limit

**In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

**More detail:** Light is a wave, so a telescope cannot focus a star to a point. It makes an [Airy pattern](https://en.wikipedia.org/wiki/Airy_disk): a bright disc inside dark rings. The result is the angular radius of the first dark ring, which sets the [angular resolution](https://en.wikipedia.org/wiki/Angular_resolution) of a perfect telescope. For a small ratio of wavelength to aperture it is about `1.22 wavelength / aperture`. The code uses the first zero of the Airy pattern, 1.21967, and then `asin`. If `1.21967 wavelength / aperture` is above 1, no angle exists and the error is `NoValue`.

**How it fits:** Compare the result with the blur of the air from [seeing_fwhm_fried](#seeing_fwhm_fried). For a simple rule of thumb for double stars, use [dawes_limit](#dawes_limit). Compare it with the pixel angle from [angular_size](#angular_size).

**Inputs:**
- `wavelength`: of the light. Finite and above 0.
- `aperture`: diameter of the telescope opening, in the same unit as the wavelength. Finite and above 0.

**Result:** The radius of the first dark ring of the blur of a point, in radians.

**It fails when:** Fails with `InvalidInput` when `wavelength` or `aperture` is not finite or is 0 or below.

**Method:** It returns 1.22 times the wavelength divided by the aperture.
**Sources:** method in `docs/methods/platescale.md#diffraction_limit`; derived; no source text was read.

## Refraction

[Refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction) bends light in the air. A star looks higher in the sky than it is.

### refraction_from_apparent

**In plain words:** Tells you how much the air lifts a star, when you know where you see it.

**More detail:** The air bends the light of a star, so you see the star higher than it is. Treat the air as flat layers. [Snell's law](https://en.wikipedia.org/wiki/Snell's_law) at the ground gives `n sin(z_apparent) = sin(z_true)`, and the refraction is `z_true - z_apparent`. For small bends it is close to `(n - 1) tan z`: with n = 1.000293 and z = 0.5 radian the result is about 1.6e-4 radian. If `n sin z` is above 1, no ray exists and the error is `NoValue`. See [atmospheric refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction).

**How it fits:** Use it when you know where you see the star. If you know where the star truly is, use [refraction_from_true](#refraction_from_true). For two colours, use [differential_refraction](#differential_refraction).

**Inputs:**
- `apparent_zenith`: seen zenith distance, in radians, from 0 to pi/2.
- `index`: refractive index of the air at the ground. No unit. At least 1 (air is about 1.0003).

**Result:** The size of the bend, in radians.

**It fails when:** Fails with `InvalidInput` when `apparent_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite.

**Method:** It follows a ray through a flat layer of air with Snell's law.
**Sources:** method in `docs/methods/refraction.md#refraction_from_apparent`; derived; no source text was read.

### refraction_from_true

**In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

**More detail:** Here you know the true zenith distance. [Snell's law](https://en.wikipedia.org/wiki/Snell's_law) gives `sin(z_apparent) = sin(z_true) / n`, and the refraction is `z_true - z_apparent`. The result is never below 0. For n = 1.000293 and z = 0.5 radian it is close to `(n - 1) tan z`, about 1.6e-4 radian. The code writes the formula so that `n - 1` does not lose digits. See [atmospheric refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction).

**How it fits:** Use it when you know where the star truly is. If you know where you see it, use [refraction_from_apparent](#refraction_from_apparent). For two colours, use [differential_refraction](#differential_refraction).

**Inputs:**
- `true_zenith`: true zenith distance, in radians, from 0 to pi/2.
- `index`: refractive index of the air at the ground. At least 1.

**Result:** The size of the bend, in radians.

**It fails when:** Fails with `InvalidInput` when `true_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite.

**Method:** It follows a ray through a flat layer of air with Snell's law.
**Sources:** method in `docs/methods/refraction.md#refraction_from_true`; derived; no source text was read.

### differential_refraction

**In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

**More detail:** The index of air is a little different for each colour, so each colour is bent by a different amount. Near the horizon this makes a star look like a short rainbow. See [atmospheric refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction). The function returns `z_apparent(index_1) - z_apparent(index_2)` at one true zenith distance. It is 0 at the zenith, positive when `index_2` is larger than `index_1`, and it changes sign when you swap the colours. For small values it is close to `(index_2 - index_1) tan z`.

**How it fits:** The smear lies along the line to the zenith, so combine it with [parallactic_angle](#parallactic_angle). For one colour, use [refraction_from_true](#refraction_from_true).

**Inputs:**
- `true_zenith`: in radians, from 0 to pi/2.
- `index_1`: refractive index for the first colour. At least 1.
- `index_2`: refractive index for the second colour. At least 1.

**Result:** The difference between the two bends, in radians. It changes sign when you swap the colours.

**It fails when:** Fails with `InvalidInput` when `true_zenith` is outside its range, or an index is below 1 or not finite.

**Method:** It subtracts the two refraction values.
**Sources:** method in `docs/methods/refraction.md#differential_refraction`; derived; no source text was read.

### refraction_tan_series

**In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

**More detail:** Many tables of [atmospheric refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction) use a short series in `tan z`. This function evaluates `a tan z + b tan^3 z` with the coefficients that you give. For z = pi/4 the tangent is 1 and the result is `a + b`. The code has no built-in coefficients, so the accuracy depends only on your values. The apparent zenith distance must be below pi/2.

**How it fits:** For a result from the refractive index, use [refraction_from_apparent](#refraction_from_apparent). For two colours, use [differential_refraction](#differential_refraction).

**Inputs:**
- `apparent_zenith`: in radians, at least 0 and less than pi/2.
- `a`: first coefficient, in radians. Finite.
- `b`: second coefficient, in radians. Finite.

**Result:** The size of the bend, in radians.

**It fails when:** Fails with `InvalidInput` when `apparent_zenith` is outside its range, or `a` or `b` is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It returns a times the tangent of the zenith angle plus b times its cube.
**Sources:** method in `docs/methods/refraction.md#refraction_tan_series`; definition; no source text was read.

### refraction_shell_from_apparent

**In plain words:** Tells you how much the air bends the light, when the air is a round shell of equal density, from the angle that you see.

**Inputs:**
- `apparent_zenith`: the angle you see, in radians, from 0 to pi/2.
- `index`: the refractive index of the air. At least 1, and finite.
- `radius_ratio`: the radius of the planet divided by the height of the air shell. Above 0, and finite.

**Result:** The bend, in radians: the true zenith angle minus the apparent one.

**It fails when:** Fails with `InvalidInput` when an input is outside its range, checked in argument order. Fails with `NoValue` when no ray can reach you at that angle, or when the result is not finite.

**Method:** It finds the sine of the angle where the ray enters the shell top, and returns the arcsine of the index times that sine, minus the arcsine of that sine.

**More detail:** At the zenith, or with an index of 1, the bend is 0. The round shell gives a smaller bend than the flat sheet of `refraction_from_apparent`.

**How it fits:** `refraction_shell_from_true` starts from the true angle instead.
**Sources:** method in `docs/methods/refraction.md#refraction_shell_from_apparent`; derived; no source text was read.

### refraction_shell_from_true

**In plain words:** Tells you how much the air bends the light, when the air is a round shell of equal density, from the true angle of the object.

**Inputs:**
- `true_zenith`: the true angle, in radians, from 0 to pi/2.
- `index`: the refractive index of the air. At least 1, and finite.
- `radius_ratio`: the radius of the planet divided by the height of the air shell. Above 0, and finite.

**Result:** The bend, in radians: the true zenith angle minus the apparent one.

**It fails when:** Fails with `InvalidInput` when an input is outside its range, checked in argument order. Fails with `NoValue` when the final bend is not finite.

**Method:** It halves a search range, at most 200 times, until the true angle minus the bend matches the apparent angle of `refraction_shell_from_apparent`.

**More detail:** A try that has no ray counts as too large, so the search stays valid near the horizon.

**How it fits:** It is the inverse of `refraction_shell_from_apparent`. `refraction_from_true` is the flat sheet form.
**Sources:** method in `docs/methods/refraction.md#refraction_shell_from_true`; algorithm; no source text was read; still in the gap list: the bisection assumes that z + R(z) rises with z; no proof or source was read.

## Signal and noise

[Signal](https://en.wikipedia.org/wiki/Signal-to-noise_ratio) is the light of your target. Noise is the random change in your count. A higher ratio of the two gives a cleaner picture.

### signal_to_noise

**In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

**More detail:** The [signal-to-noise ratio](https://en.wikipedia.org/wiki/Signal-to-noise_ratio) compares the counts of the source with the random spread of all counts. The model is for a [CCD](https://en.wikipedia.org/wiki/Charge-coupled_device): [Poisson](https://en.wikipedia.org/wiki/Poisson_distribution) (shot) noise of the source, the sky and the dark current, and Gaussian read noise. With S the source rate, B the sky rate, D the dark rate, R the read noise, n the pixels and t the exposure, the ratio is `S t / sqrt(S t + n ((B + D) t + R^2))`. The model leaves out digitization noise and the noise of the sky estimate. Four electrons with no other noise give a ratio of exactly 2.

**How it fits:** Get the source rate from [count_rate](#count_rate). To find the exposure for a wanted ratio, use [exposure_time](#exposure_time). To find the faintest source, use [limiting_source_rate](#limiting_source_rate).

**Inputs:**
- `source_rate`: electrons for each time unit from the whole source. Finite and at least 0.
- `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
- `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
- `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
- `pixels`: number of pixels in the aperture. A part of a pixel is allowed. Finite and above 0.
- `exposure`: time, in the time unit of the rates. Finite and above 0.

**Result:** The signal-to-noise ratio. It has no unit.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when all noise and the source are 0, or the result is not finite.

**Method:** It divides the source count by the square root of the total variance of the counts.
**Sources:** method in `docs/methods/snr.md#signal_to_noise`; derived; no source text was read.

### exposure_time

**In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

**More detail:** Set the [signal-to-noise](https://en.wikipedia.org/wiki/Signal-to-noise_ratio) equation equal to the ratio that you want. It becomes a [quadratic equation](https://en.wikipedia.org/wiki/Quadratic_equation) in the time t. The code solves it with sums of positive terms, so no digits cancel. A source of 4 electrons for each time unit with no other noise reaches a ratio of 2 in exactly 1 time unit. The source rate must be above 0.

**How it fits:** This inverts [signal_to_noise](#signal_to_noise) for t. To solve for the source rate instead, use [limiting_source_rate](#limiting_source_rate). Get the source rate from [count_rate](#count_rate).

**Inputs:**
- `snr`: wanted ratio. Finite and above 0.
- `source_rate`: electrons for each time unit. Finite and above 0.
- `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
- `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
- `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
- `pixels`: number of pixels in the aperture. A part of a pixel is allowed. Finite and above 0.

**Result:** The exposure time, in the time unit of the rates.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It solves the signal-to-noise equation, which is a quadratic, for the time.
**Sources:** method in `docs/methods/snr.md#exposure_time`; derived; no source text was read.

### limiting_source_rate

**In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

**More detail:** Fix the exposure and the ratio. The signal-to-noise equation is then a [quadratic equation](https://en.wikipedia.org/wiki/Quadratic_equation) in the source rate S. The code solves it as `S = snr (snr + hypot(snr, 2 sqrt(N))) / (2 t)`, with `N = n ((B + D) t + R^2)` the noise from sky, dark and read-out. With no other noise, a ratio of 2 in 1 time unit needs 4 electrons for each time unit. Convert the result to a magnitude with the zero point of your camera.

**How it fits:** This inverts [signal_to_noise](#signal_to_noise) for the source rate. To solve for the time instead, use [exposure_time](#exposure_time). To turn the rate into a magnitude, use the zero point of your camera: [count_rate](#count_rate) does the opposite step.

**Inputs:**
- `snr`: wanted ratio. Finite and above 0.
- `exposure`: time, in the time unit of the rates. Finite and above 0.
- `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
- `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
- `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
- `pixels`: number of pixels in the aperture. A part of a pixel is allowed. Finite and above 0.

**Result:** The source rate, in electrons for each time unit from the whole source.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It solves the signal-to-noise equation, which is a quadratic, for the source rate.
**Sources:** method in `docs/methods/snr.md#limiting_source_rate`; derived; no source text was read.

### signal_to_noise_ccd

**In plain words:** Tells you how clean a measurement is on a camera, when the sky level is itself measured with noise and the count is rounded to whole numbers.

**Inputs:**
- `source_rate`: electrons for each time unit from the whole source. Finite and at least 0.
- `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
- `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
- `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
- `digitization_noise`: electrons (rms) for each pixel from rounding to whole counts. Finite and at least 0.
- `pixels`: number of pixels in the aperture. Above 0.
- `sky_pixels`: number of pixels used to measure the sky level. Above 0.
- `exposure`: time, in the time unit of the rates. Above 0.

**Result:** The signal-to-noise ratio. It has no unit.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range, checked in argument order. Fails with `NoValue` when the variance is zero or when the result is not finite.

**Method:** It calls `signal_to_noise` with the effective pixel count n times (1 plus n over `sky_pixels`) and the read noise and digitization noise combined as the square root of the sum of squares.

**More detail:** With many sky pixels the sky term fades and the result matches `signal_to_noise`.

**How it fits:** `exposure_time_ccd` and `limiting_source_rate_ccd` solve this equation for the time and for the rate.
**Sources:** method in `docs/methods/snr.md#signal_to_noise_ccd`; derived; no source text was read.

### exposure_time_ccd

**In plain words:** Tells you how long to expose a camera to reach a wanted ratio, when the sky level is measured with noise and the count is rounded.

**Inputs:**
- `snr`: wanted ratio. Above 0.
- `source_rate`: electrons for each time unit from the whole source. Above 0.
- `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
- `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
- `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
- `digitization_noise`: electrons (rms) for each pixel from rounding to whole counts. Finite and at least 0.
- `pixels`: number of pixels in the aperture. Above 0.
- `sky_pixels`: number of pixels used to measure the sky level. Above 0.

**Result:** The exposure time, in the time unit of the rates.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range, checked in argument order. Fails with `NoValue` when the effective noise is not finite or when the result is not finite.

**Method:** It calls `exposure_time` with the effective pixel count n times (1 plus n over `sky_pixels`) and the combined read and digitization noise.

**More detail:** The sky pixel count raises the time a little when it is small.

**How it fits:** It is the inverse of `signal_to_noise_ccd` for the time.
**Sources:** method in `docs/methods/snr.md#exposure_time_ccd`; derived; no source text was read.

### limiting_source_rate_ccd

**In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed time, when the sky level is measured with noise and the count is rounded.

**Inputs:**
- `snr`: wanted ratio. Above 0.
- `exposure`: time, in the time unit of the rates. Above 0.
- `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
- `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
- `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
- `digitization_noise`: electrons (rms) for each pixel from rounding to whole counts. Finite and at least 0.
- `pixels`: number of pixels in the aperture. Above 0.
- `sky_pixels`: number of pixels used to measure the sky level. Above 0.

**Result:** The source rate, in electrons for each time unit from the whole source.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range, checked in argument order. Fails with `NoValue` when the effective noise is not finite or when the result is not finite.

**Method:** It calls `limiting_source_rate` with the effective pixel count n times (1 plus n over `sky_pixels`) and the combined read and digitization noise.

**More detail:** With no sky, dark or read noise, a ratio of 2 in 1 time unit needs a rate of 4.

**How it fits:** It is the inverse of `signal_to_noise_ccd` for the rate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
**Sources:** method in `docs/methods/snr.md#limiting_source_rate_ccd`; derived; no source text was read.

## Seeing and the Dawes limit

### dawes_limit

**In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

**More detail:** The [Dawes limit](https://en.wikipedia.org/wiki/Dawes'_limit) is a rule that comes from observers, not from theory. It says that a telescope of aperture D millimetres just splits two equal stars that are `116 / D` arcseconds apart. For a 100 mm aperture that is 1.16 arcseconds, which is 5.62383870087e-6 radian. The code converts arcseconds to radians. The limit does not include the blur of the air.

**How it fits:** Compare it with [diffraction_limit](#diffraction_limit), which comes from wave theory, and with [seeing_fwhm_fried](#seeing_fwhm_fried), which gives the blur of the air.

**Inputs:**
- `aperture`: diameter of the telescope opening, in millimetres. Finite and above 0.

**Result:** The Dawes limit, the smallest angle between two stars that can just be told apart, in radians. It is 116 divided by the aperture in millimetres, in arcseconds.

**It fails when:** Fails with `InvalidInput` when `aperture` is not finite or is 0 or below.

**Method:** It divides 116 by the aperture in millimetres to give the angle in arcseconds, then converts the angle to radians.
**Sources:** method in `docs/methods/seeing.md#dawes_limit`; published; no source text was read; still in the gap list: Dawes (1867) was not read; the coefficient 116 is empirical and is not traced to a source that was read.

### seeing_fwhm_fried

**In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

**More detail:** [Seeing](https://en.wikipedia.org/wiki/Astronomical_seeing) is the blur that moving air gives to a star. The [Fried parameter](https://en.wikipedia.org/wiki/Fried_parameter) r0 is the width of a patch of air over which the light wave stays nearly flat. The [full width at half maximum](https://en.wikipedia.org/wiki/Full_width_at_half_maximum) of a long exposure is `0.98 wavelength / r0`. Use the same length unit for the wavelength and for r0. The result is in radians.

**How it fits:** Compare the result with [diffraction_limit](#diffraction_limit). To move a measured width to another wavelength, use [seeing_fwhm_power](#seeing_fwhm_power).

**Inputs:**
- `wavelength`: of the light. Finite and above 0. Same length unit as `r0`.
- `r0`: the Fried coherence length of the air at the wavelength. Finite and above 0.

**Result:** The full width at half maximum of the star image, in radians. It is 0.98 times `wavelength` divided by `r0`.

**It fails when:** Fails with `InvalidInput` when `wavelength` or `r0` is not finite or is 0 or below.

**Method:** It multiplies the wavelength by 0.98 and divides by the Fried length r0.
**Sources:** method in `docs/methods/seeing.md#seeing_fwhm_fried`; published; Fried (1966, none); still in the gap list: Fried (1966) was not read; the factor 0.98 is not traced to a source that was read.

### seeing_fwhm_power

**In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

**More detail:** Seeing depends on the wavelength. The width scales as the wavelength to the power minus one fifth, so the star looks a little sharper at longer wavelengths. The code returns `fwhm_ref (wavelength / reference_wavelength)^(-1/5)`. The module says that this form and [seeing_fwhm_fried](#seeing_fwhm_fried) are two published forms, and they differ for a wavelength far from the one at which the seeing is known. See [astronomical seeing](https://en.wikipedia.org/wiki/Astronomical_seeing).

**How it fits:** Use [seeing_fwhm_fried](#seeing_fwhm_fried) when you know r0 instead of a width. Compare the result with [diffraction_limit](#diffraction_limit).

**Inputs:**
- `fwhm_ref`: star width measured at the reference wavelength, in radians. Finite and above 0.
- `wavelength`: the wavelength you want. Finite and above 0. Same unit as `reference_wavelength`.
- `reference_wavelength`: the wavelength of the measurement. Finite and above 0.

**Result:** The star width at `wavelength`, in radians. It scales as the wavelength to the power minus one fifth.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is 0 or below.

**Method:** It multiplies the reference width by the wavelength ratio raised to the power minus one fifth.
**Sources:** method in `docs/methods/seeing.md#seeing_fwhm_power`; textbook; no source text was read; still in the gap list: the exponent -1/5 needs r0 proportional to lambda^(6/5) from turbulence theory; no source was read.

### ozone_column_from_dobson

**In plain words:** Changes an ozone column in Dobson units into molecules for each square centimetre. This function is in the Rust crate module `ricemath_astro_obs::ozone`.

**More detail:** One [Dobson unit](https://en.wikipedia.org/wiki/Dobson_unit) is the thickness of a layer of pure [ozone](https://en.wikipedia.org/wiki/Ozone) of 0.01 mm at 273.15 K and 101325 Pa. The number of molecules in that layer is `101325e22 / (1380649 * 27315)` for each square centimetre, which is about 2.6868e16. The code builds the factor from exact integers. The result is the column density, a count of molecules above one square centimetre.

**How it fits:** Pass the result, with a cross section, to [ozone_optical_depth](#ozone_optical_depth). If you have a table of cross sections, use [ozone_optical_depth_from_table](#ozone_optical_depth_from_table).

**Inputs:**
- `dobson`: the ozone column, in Dobson units. Finite and 0 or above.

**Result:** The column, in molecules per square centimetre. One Dobson unit is about 2.6868e16 molecules per square centimetre.

**It fails when:** Fails with `InvalidInput` when `dobson` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies by 101325e22 divided by (1380649 times 27315), the number of molecules in a layer of gas 0.01 mm thick at 273.15 K and 101325 Pa.
**Sources:** method in `docs/methods/ozone.md#ozone_column_from_dobson`; definition; no source text was read.

### ozone_optical_depth

**In plain words:** Gives the optical depth of ozone for one wavelength, when you give the cross section of the molecule and the column. The crate has no cross-section data: you give it.

**More detail:** The [optical depth](https://en.wikipedia.org/wiki/Optical_depth) of an absorber is the cross section times the column: `tau = sigma N`. This holds when the [cross section](https://en.wikipedia.org/wiki/Cross_section_(physics)) sigma does not change with height. The library holds no cross-section data, so you give sigma in square centimetres for each molecule. The column is first changed from Dobson units. A column of 0 gives 0.

**How it fits:** Use [ozone_column_from_dobson](#ozone_column_from_dobson) for the unit step. Pass the optical depth to [ozone_extinction_magnitude](#ozone_extinction_magnitude) or [transmission](#transmission). To read sigma from a table at one wavelength, use [ozone_optical_depth_from_table](#ozone_optical_depth_from_table).

**Inputs:**
- `cross_section`: cross section of one ozone molecule, in square centimetres. Finite and 0 or above.
- `dobson`: the ozone column, in Dobson units. Finite and 0 or above.

**Result:** The optical depth, with no unit. A column of 0 gives 0.

**It fails when:** Fails with `InvalidInput` when `cross_section` or `dobson` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies the cross section by the column in molecules per square centimetre.
**Sources:** method in `docs/methods/ozone.md#ozone_optical_depth`; definition; no source text was read.

### ozone_cross_section_interpolated

**In plain words:** Reads the cross section of ozone at a wavelength from your table, with a straight line between two table points.

**More detail:** Cross sections are usually printed as a table with one value for each wavelength. This function finds the table interval that holds your wavelength. It then mixes the two values in proportion to the distance, by [linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation): `s0 + (s1 - s0)(x - x0) / (x1 - x0)`. It does not extrapolate, so a wavelength outside the table is an error. At a table point the result is the table value.

**How it fits:** Pass the result to [ozone_optical_depth](#ozone_optical_depth). [ozone_optical_depth_from_table](#ozone_optical_depth_from_table) does both steps in one call.

**Inputs:**
- `wavelengths`: the table wavelengths, in one unit of your choice. At least 2 values, finite, each above the one before.
- `cross_sections`: the cross sections of the table, in square centimetres. Same length as `wavelengths`. Finite and 0 or above.
- `wavelength`: the wavelength you want, in the unit of the table. Finite, from the first to the last table wavelength.

**Result:** The cross section at `wavelength`, in square centimetres. At a table point it is the table value.

**It fails when:** Fails with `InvalidInput` when a table rule is broken or `wavelength` is outside the table. Fails with `NoValue` when the result is not finite.

**Method:** It takes the table interval that holds the wavelength and mixes its two cross sections in proportion to the distance.
**Sources:** method in `docs/methods/ozone.md#ozone_cross_section_interpolated`; definition; no source text was read.

### ozone_optical_depth_from_table

**In plain words:** Gives the optical depth of ozone at a wavelength, when you give a table of cross sections and the column.

**More detail:** This function joins two steps. It reads the cross section at your wavelength by [linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation) and then multiplies it by the column in molecules for each square centimetre. The table needs at least 2 wavelengths, each above the one before. The result is the [optical depth](https://en.wikipedia.org/wiki/Optical_depth) of ozone at that wavelength.

**How it fits:** It is the same as [ozone_cross_section_interpolated](#ozone_cross_section_interpolated) followed by [ozone_optical_depth](#ozone_optical_depth). Pass the result to [ozone_extinction_magnitude](#ozone_extinction_magnitude) to get magnitudes.

**Inputs:**
- `wavelengths`: the table wavelengths, as in `ozone_cross_section_interpolated`.
- `cross_sections`: the table cross sections, in square centimetres.
- `wavelength`: the wavelength you want, in the unit of the table.
- `dobson`: the ozone column, in Dobson units. Finite and 0 or above.

**Result:** The optical depth, with no unit.

**It fails when:** Fails with `InvalidInput` for the reasons of `ozone_cross_section_interpolated`, or when `dobson` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It reads the cross section from the table, then multiplies it by the column.
**Sources:** method in `docs/methods/ozone.md#ozone_optical_depth_from_table`; definition; no source text was read.

### ozone_extinction_magnitude

**In plain words:** Gives the dimming in magnitudes that an optical depth causes at an airmass.

**More detail:** The light of a star through an airmass X is dimmed by `exp(-tau X)`. In magnitudes this is `2.5 log10(e) tau X`, about 1.0857 tau X. An optical depth of 0 gives 0. The airmass must be at least 1. See [extinction](https://en.wikipedia.org/wiki/Extinction_(astronomy)).

**How it fits:** Get tau from [ozone_optical_depth](#ozone_optical_depth) or [ozone_optical_depth_from_table](#ozone_optical_depth_from_table). For the whole extinction of the air, add this to the other losses with [extinction_from_optical_depth](#extinction_from_optical_depth).

**Inputs:**
- `optical_depth`: the optical depth, with no unit. Finite and 0 or above.
- `airmass`: the airmass of the observation. Finite and 1 or above.

**Result:** The extinction, in magnitudes. An optical depth of 0 gives 0.

**It fails when:** Fails with `InvalidInput` when `optical_depth` is not finite or is below 0, or `airmass` is not finite or is below 1. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies 2.5 times the base-10 logarithm of e by the optical depth and the airmass.
**Sources:** method in `docs/methods/ozone.md#ozone_extinction_magnitude`; derived; no source text was read.

## Numbers with an uncertainty

This part is for readers who want a result with a standard deviation. The plain functions above do not change. Each function in scope has a `_u` form, a `_u_f32` form and a `_propagate` form. The array functions `langley_fit`, `ozone_cross_section_interpolated` and `ozone_optical_depth_from_table` take plain numbers only. `magnitude_total_u` accepts measured source magnitudes and caller workspace. The guide [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

### ab_magnitude_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [ab_magnitude](#ab_magnitude). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `ab_magnitude`.

### ab_magnitude_u

**In plain words:** Gives the result of [ab_magnitude](#ab_magnitude) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [ab_magnitude](#ab_magnitude). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `ab_magnitude`.

### ab_magnitude_u_f32

**In plain words:** The `f32` form of [ab_magnitude_u](#ab_magnitude_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `ab_magnitude`.

### airmass_exponential_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [airmass_exponential](#airmass_exponential). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `airmass_exponential`.

### airmass_exponential_u

**In plain words:** Gives the result of [airmass_exponential](#airmass_exponential) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [airmass_exponential](#airmass_exponential). Corner at zenith 0, where the result is 1: the step is 0, so you get the result with a `near_limit` warning and the larger standard deviation. No output is unavailable.
**Sources:** same method and sources as `airmass_exponential`.

### airmass_exponential_u_f32

**In plain words:** The `f32` form of [airmass_exponential_u](#airmass_exponential_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `airmass_exponential`.

### airmass_plane_parallel_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [airmass_plane_parallel](#airmass_plane_parallel). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `airmass_plane_parallel`.

### airmass_plane_parallel_u

**In plain words:** Gives the result of [airmass_plane_parallel](#airmass_plane_parallel) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [airmass_plane_parallel](#airmass_plane_parallel). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `airmass_plane_parallel`.

### airmass_plane_parallel_u_f32

**In plain words:** The `f32` form of [airmass_plane_parallel_u](#airmass_plane_parallel_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `airmass_plane_parallel`.

### airmass_spherical_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [airmass_spherical](#airmass_spherical). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `airmass_spherical`.

### airmass_spherical_u

**In plain words:** Gives the result of [airmass_spherical](#airmass_spherical) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [airmass_spherical](#airmass_spherical). Corner at a zenith of pi/2: the step is 0, so you get the result with a `near_limit` warning and the larger standard deviation. No output is unavailable.
**Sources:** same method and sources as `airmass_spherical`.

### airmass_spherical_u_f32

**In plain words:** The `f32` form of [airmass_spherical_u](#airmass_spherical_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `airmass_spherical`.

### angstrom_exponent_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [angstrom_exponent](#angstrom_exponent). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `angstrom_exponent`.

### angstrom_exponent_u

**In plain words:** Gives the result of [angstrom_exponent](#angstrom_exponent) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [angstrom_exponent](#angstrom_exponent). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `angstrom_exponent`.

### angstrom_exponent_u_f32

**In plain words:** The `f32` form of [angstrom_exponent_u](#angstrom_exponent_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `angstrom_exponent`.

### extinction_from_optical_depth_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [extinction_from_optical_depth](#extinction_from_optical_depth). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `extinction_from_optical_depth`.

### extinction_from_optical_depth_u

**In plain words:** Gives the result of [extinction_from_optical_depth](#extinction_from_optical_depth) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [extinction_from_optical_depth](#extinction_from_optical_depth). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `extinction_from_optical_depth`.

### extinction_from_optical_depth_u_f32

**In plain words:** The `f32` form of [extinction_from_optical_depth_u](#extinction_from_optical_depth_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `extinction_from_optical_depth`.

### extra_atmospheric_magnitude_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [extra_atmospheric_magnitude](#extra_atmospheric_magnitude). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `extra_atmospheric_magnitude`.

### extra_atmospheric_magnitude_u

**In plain words:** Gives the result of [extra_atmospheric_magnitude](#extra_atmospheric_magnitude) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [extra_atmospheric_magnitude](#extra_atmospheric_magnitude). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `extra_atmospheric_magnitude`.

### extra_atmospheric_magnitude_u_f32

**In plain words:** The `f32` form of [extra_atmospheric_magnitude_u](#extra_atmospheric_magnitude_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `extra_atmospheric_magnitude`.

### flux_density_from_ab_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [flux_density_from_ab](#flux_density_from_ab). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `flux_density_from_ab`.

### flux_density_from_ab_u

**In plain words:** Gives the result of [flux_density_from_ab](#flux_density_from_ab) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [flux_density_from_ab](#flux_density_from_ab). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `flux_density_from_ab`.

### flux_density_from_ab_u_f32

**In plain words:** The `f32` form of [flux_density_from_ab_u](#flux_density_from_ab_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `flux_density_from_ab`.

### flux_density_from_st_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [flux_density_from_st](#flux_density_from_st). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `flux_density_from_st`.

### flux_density_from_st_u

**In plain words:** Gives the result of [flux_density_from_st](#flux_density_from_st) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [flux_density_from_st](#flux_density_from_st). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `flux_density_from_st`.

### flux_density_from_st_u_f32

**In plain words:** The `f32` form of [flux_density_from_st_u](#flux_density_from_st_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `flux_density_from_st`.

### observed_magnitude_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [observed_magnitude](#observed_magnitude). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `observed_magnitude`.

### observed_magnitude_u

**In plain words:** Gives the result of [observed_magnitude](#observed_magnitude) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [observed_magnitude](#observed_magnitude). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `observed_magnitude`.

### observed_magnitude_u_f32

**In plain words:** The `f32` form of [observed_magnitude_u](#observed_magnitude_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `observed_magnitude`.

### optical_depth_from_extinction_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [optical_depth_from_extinction](#optical_depth_from_extinction). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `optical_depth_from_extinction`.

### optical_depth_from_extinction_u

**In plain words:** Gives the result of [optical_depth_from_extinction](#optical_depth_from_extinction) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [optical_depth_from_extinction](#optical_depth_from_extinction). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `optical_depth_from_extinction`.

### optical_depth_from_extinction_u_f32

**In plain words:** The `f32` form of [optical_depth_from_extinction_u](#optical_depth_from_extinction_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `optical_depth_from_extinction`.

### optical_depth_power_law_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [optical_depth_power_law](#optical_depth_power_law). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `optical_depth_power_law`.

### optical_depth_power_law_u

**In plain words:** Gives the result of [optical_depth_power_law](#optical_depth_power_law) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [optical_depth_power_law](#optical_depth_power_law). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `optical_depth_power_law`.

### optical_depth_power_law_u_f32

**In plain words:** The `f32` form of [optical_depth_power_law_u](#optical_depth_power_law_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `optical_depth_power_law`.

### rayleigh_optical_depth_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [rayleigh_optical_depth](#rayleigh_optical_depth). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `rayleigh_optical_depth`.

### rayleigh_optical_depth_u

**In plain words:** Gives the result of [rayleigh_optical_depth](#rayleigh_optical_depth) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [rayleigh_optical_depth](#rayleigh_optical_depth). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `rayleigh_optical_depth`.

### rayleigh_optical_depth_u_f32

**In plain words:** The `f32` form of [rayleigh_optical_depth_u](#rayleigh_optical_depth_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `rayleigh_optical_depth`.

### st_magnitude_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [st_magnitude](#st_magnitude). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `st_magnitude`.

### st_magnitude_u

**In plain words:** Gives the result of [st_magnitude](#st_magnitude) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [st_magnitude](#st_magnitude). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `st_magnitude`.

### st_magnitude_u_f32

**In plain words:** The `f32` form of [st_magnitude_u](#st_magnitude_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `st_magnitude`.

### transmission_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [transmission](#transmission). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `transmission`.

### transmission_u

**In plain words:** Gives the result of [transmission](#transmission) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [transmission](#transmission). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `transmission`.

### transmission_u_f32

**In plain words:** The `f32` form of [transmission_u](#transmission_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `transmission`.

### flux_nu_from_lambda_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [flux_nu_from_lambda](#flux_nu_from_lambda). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `flux_nu_from_lambda`.

### flux_nu_from_lambda_u

**In plain words:** Gives the result of [flux_nu_from_lambda](#flux_nu_from_lambda) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [flux_nu_from_lambda](#flux_nu_from_lambda). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `flux_nu_from_lambda`.

### flux_nu_from_lambda_u_f32

**In plain words:** The `f32` form of [flux_nu_from_lambda_u](#flux_nu_from_lambda_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `flux_nu_from_lambda`.

### flux_lambda_from_nu_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [flux_lambda_from_nu](#flux_lambda_from_nu). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `flux_lambda_from_nu`.

### flux_lambda_from_nu_u

**In plain words:** Gives the result of [flux_lambda_from_nu](#flux_lambda_from_nu) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [flux_lambda_from_nu](#flux_lambda_from_nu). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `flux_lambda_from_nu`.

### flux_lambda_from_nu_u_f32

**In plain words:** The `f32` form of [flux_lambda_from_nu_u](#flux_lambda_from_nu_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `flux_lambda_from_nu`.

### zenith_distance_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [zenith_distance](#zenith_distance). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `zenith_distance`.

### zenith_distance_u

**In plain words:** Gives the result of [zenith_distance](#zenith_distance) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [zenith_distance](#zenith_distance). Corner where the half-angle value is clamped to 1 (a rounding guard): the step is at most 3e-8 rad, so you get the result with a `near_limit` warning. It has no jump. No output is unavailable.
**Sources:** same method and sources as `zenith_distance`.

### zenith_distance_u_f32

**In plain words:** The `f32` form of [zenith_distance_u](#zenith_distance_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `zenith_distance`.

### parallactic_angle_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [parallactic_angle](#parallactic_angle). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `parallactic_angle`.

### parallactic_angle_u

**In plain words:** Gives the result of [parallactic_angle](#parallactic_angle) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [parallactic_angle](#parallactic_angle). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `parallactic_angle`.

### parallactic_angle_u_f32

**In plain words:** The `f32` form of [parallactic_angle_u](#parallactic_angle_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `parallactic_angle`.

### hour_angle_at_zenith_distance_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [hour_angle_at_zenith_distance](#hour_angle_at_zenith_distance). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `hour_angle_at_zenith_distance`.

### hour_angle_at_zenith_distance_u

**In plain words:** Gives the result of [hour_angle_at_zenith_distance](#hour_angle_at_zenith_distance) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [hour_angle_at_zenith_distance](#hour_angle_at_zenith_distance). The edge of the range of the haversine is a limit of the inputs, not a corner: it gives a `near_limit` warning and, outside it, an error. It has no jump. No output is unavailable.
**Sources:** same method and sources as `hour_angle_at_zenith_distance`.

### hour_angle_at_zenith_distance_u_f32

**In plain words:** The `f32` form of [hour_angle_at_zenith_distance_u](#hour_angle_at_zenith_distance_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `hour_angle_at_zenith_distance`.

### zenith_distance_rate_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [zenith_distance_rate](#zenith_distance_rate). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `zenith_distance_rate`.

### zenith_distance_rate_u

**In plain words:** Gives the result of [zenith_distance_rate](#zenith_distance_rate) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [zenith_distance_rate](#zenith_distance_rate). Corner where the half-angle value is clamped to 1 (a rounding guard): the step is at most 3e-8 rad, so you get the result with a `near_limit` warning. At the zenith the plain call gives an error, and so does this call. It has no jump. No output is unavailable.
**Sources:** same method and sources as `zenith_distance_rate`.

### zenith_distance_rate_u_f32

**In plain words:** The `f32` form of [zenith_distance_rate_u](#zenith_distance_rate_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `zenith_distance_rate`.

### parallactic_angle_rate_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [parallactic_angle_rate](#parallactic_angle_rate). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `parallactic_angle_rate`.

### parallactic_angle_rate_u

**In plain words:** Gives the result of [parallactic_angle_rate](#parallactic_angle_rate) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [parallactic_angle_rate](#parallactic_angle_rate). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `parallactic_angle_rate`.

### parallactic_angle_rate_u_f32

**In plain words:** The `f32` form of [parallactic_angle_rate_u](#parallactic_angle_rate_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `parallactic_angle_rate`.

### magnitude_from_flux_ratio_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [magnitude_from_flux_ratio](#magnitude_from_flux_ratio). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `magnitude_from_flux_ratio`.

### magnitude_from_flux_ratio_u

**In plain words:** Gives the result of [magnitude_from_flux_ratio](#magnitude_from_flux_ratio) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [magnitude_from_flux_ratio](#magnitude_from_flux_ratio). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `magnitude_from_flux_ratio`.

### magnitude_from_flux_ratio_u_f32

**In plain words:** The `f32` form of [magnitude_from_flux_ratio_u](#magnitude_from_flux_ratio_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `magnitude_from_flux_ratio`.

### flux_ratio_from_magnitude_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [flux_ratio_from_magnitude](#flux_ratio_from_magnitude). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `flux_ratio_from_magnitude`.

### flux_ratio_from_magnitude_u

**In plain words:** Gives the result of [flux_ratio_from_magnitude](#flux_ratio_from_magnitude) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [flux_ratio_from_magnitude](#flux_ratio_from_magnitude). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `flux_ratio_from_magnitude`.

### flux_ratio_from_magnitude_u_f32

**In plain words:** The `f32` form of [flux_ratio_from_magnitude_u](#flux_ratio_from_magnitude_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `flux_ratio_from_magnitude`.

### magnitude_sum_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [magnitude_sum](#magnitude_sum). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `magnitude_sum`.

### magnitude_sum_u

**In plain words:** Gives the result of [magnitude_sum](#magnitude_sum) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [magnitude_sum](#magnitude_sum). Corner where both magnitudes are equal: the two sides have the same slope and the step is 0, so you get the result with a `near_limit` warning. It has no jump. No output is unavailable.
**Sources:** same method and sources as `magnitude_sum`.

### magnitude_total_u

**In plain words:** Gives the combined magnitude of independent measured sources and its standard deviation. The source's fraction of the total flux is its weight in the propagated error.

**Inputs:** A slice of `Measured<f64>` source magnitudes and an equally long mutable `f64` workspace.

**Result:** The plain total magnitude, bit for bit, and its standard deviation in magnitudes.

**It fails when:** The source list is empty, a nominal magnitude is not finite, or the workspace length differs.

**Precision:** Analytic flux weights and `libm::hypot` in `f64`; no allocation.
**Sources:** same method and sources as `magnitude_total`.

### magnitude_sum_u_f32

**In plain words:** The `f32` form of [magnitude_sum_u](#magnitude_sum_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `magnitude_sum`.

### distance_modulus_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [distance_modulus](#distance_modulus). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `distance_modulus`.

### distance_modulus_u

**In plain words:** Gives the result of [distance_modulus](#distance_modulus) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [distance_modulus](#distance_modulus). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `distance_modulus`.

### distance_modulus_u_f32

**In plain words:** The `f32` form of [distance_modulus_u](#distance_modulus_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `distance_modulus`.

### distance_from_modulus_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [distance_from_modulus](#distance_from_modulus). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `distance_from_modulus`.

### distance_from_modulus_u

**In plain words:** Gives the result of [distance_from_modulus](#distance_from_modulus) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [distance_from_modulus](#distance_from_modulus). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `distance_from_modulus`.

### distance_from_modulus_u_f32

**In plain words:** The `f32` form of [distance_from_modulus_u](#distance_from_modulus_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `distance_from_modulus`.

### absolute_magnitude_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [absolute_magnitude](#absolute_magnitude). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `absolute_magnitude`.

### absolute_magnitude_u

**In plain words:** Gives the result of [absolute_magnitude](#absolute_magnitude) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [absolute_magnitude](#absolute_magnitude). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `absolute_magnitude`.

### absolute_magnitude_u_f32

**In plain words:** The `f32` form of [absolute_magnitude_u](#absolute_magnitude_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `absolute_magnitude`.

### magnitude_per_pixel_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [magnitude_per_pixel](#magnitude_per_pixel). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `magnitude_per_pixel`.

### magnitude_per_pixel_u

**In plain words:** Gives the result of [magnitude_per_pixel](#magnitude_per_pixel) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [magnitude_per_pixel](#magnitude_per_pixel). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `magnitude_per_pixel`.

### magnitude_per_pixel_u_f32

**In plain words:** The `f32` form of [magnitude_per_pixel_u](#magnitude_per_pixel_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `magnitude_per_pixel`.

### count_rate_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [count_rate](#count_rate). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `count_rate`.

### count_rate_u

**In plain words:** Gives the result of [count_rate](#count_rate) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [count_rate](#count_rate). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `count_rate`.

### count_rate_u_f32

**In plain words:** The `f32` form of [count_rate_u](#count_rate_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `count_rate`.

### surface_brightness_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [surface_brightness](#surface_brightness). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `surface_brightness`.

### surface_brightness_u

**In plain words:** Gives the result of [surface_brightness](#surface_brightness) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [surface_brightness](#surface_brightness). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `surface_brightness`.

### surface_brightness_u_f32

**In plain words:** The `f32` form of [surface_brightness_u](#surface_brightness_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `surface_brightness`.

### apparent_magnitude_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [apparent_magnitude](#apparent_magnitude). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `apparent_magnitude`.

### apparent_magnitude_u

**In plain words:** Gives the result of [apparent_magnitude](#apparent_magnitude) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [apparent_magnitude](#apparent_magnitude). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `apparent_magnitude`.

### apparent_magnitude_u_f32

**In plain words:** The `f32` form of [apparent_magnitude_u](#apparent_magnitude_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `apparent_magnitude`.

### magnitude_error_from_snr_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [magnitude_error_from_snr](#magnitude_error_from_snr). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `magnitude_error_from_snr`.

### magnitude_error_from_snr_u

**In plain words:** Gives the result of [magnitude_error_from_snr](#magnitude_error_from_snr) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [magnitude_error_from_snr](#magnitude_error_from_snr). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `magnitude_error_from_snr`.

### magnitude_error_from_snr_u_f32

**In plain words:** The `f32` form of [magnitude_error_from_snr_u](#magnitude_error_from_snr_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `magnitude_error_from_snr`.

### ozone_column_from_dobson_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [ozone_column_from_dobson](#ozone_column_from_dobson). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `ozone_column_from_dobson`.

### ozone_column_from_dobson_u

**In plain words:** Gives the result of [ozone_column_from_dobson](#ozone_column_from_dobson) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [ozone_column_from_dobson](#ozone_column_from_dobson). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `ozone_column_from_dobson`.

### ozone_column_from_dobson_u_f32

**In plain words:** The `f32` form of [ozone_column_from_dobson_u](#ozone_column_from_dobson_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `ozone_column_from_dobson`.

### ozone_optical_depth_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [ozone_optical_depth](#ozone_optical_depth). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `ozone_optical_depth`.

### ozone_optical_depth_u

**In plain words:** Gives the result of [ozone_optical_depth](#ozone_optical_depth) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [ozone_optical_depth](#ozone_optical_depth). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `ozone_optical_depth`.

### ozone_optical_depth_u_f32

**In plain words:** The `f32` form of [ozone_optical_depth_u](#ozone_optical_depth_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `ozone_optical_depth`.

### ozone_extinction_magnitude_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [ozone_extinction_magnitude](#ozone_extinction_magnitude). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `ozone_extinction_magnitude`.

### ozone_extinction_magnitude_u

**In plain words:** Gives the result of [ozone_extinction_magnitude](#ozone_extinction_magnitude) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [ozone_extinction_magnitude](#ozone_extinction_magnitude). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `ozone_extinction_magnitude`.

### ozone_extinction_magnitude_u_f32

**In plain words:** The `f32` form of [ozone_extinction_magnitude_u](#ozone_extinction_magnitude_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `ozone_extinction_magnitude`.

### plate_scale_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [plate_scale](#plate_scale). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `plate_scale`.

### plate_scale_u

**In plain words:** Gives the result of [plate_scale](#plate_scale) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [plate_scale](#plate_scale). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `plate_scale`.

### plate_scale_u_f32

**In plain words:** The `f32` form of [plate_scale_u](#plate_scale_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `plate_scale`.

### angular_size_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [angular_size](#angular_size). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `angular_size`.

### angular_size_u

**In plain words:** Gives the result of [angular_size](#angular_size) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [angular_size](#angular_size). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `angular_size`.

### angular_size_u_f32

**In plain words:** The `f32` form of [angular_size_u](#angular_size_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `angular_size`.

### size_from_angle_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [size_from_angle](#size_from_angle). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `size_from_angle`.

### size_from_angle_u

**In plain words:** Gives the result of [size_from_angle](#size_from_angle) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [size_from_angle](#size_from_angle). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `size_from_angle`.

### size_from_angle_u_f32

**In plain words:** The `f32` form of [size_from_angle_u](#size_from_angle_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `size_from_angle`.

### focal_plane_angle_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [focal_plane_angle](#focal_plane_angle). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `focal_plane_angle`.

### focal_plane_angle_u

**In plain words:** Gives the result of [focal_plane_angle](#focal_plane_angle) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [focal_plane_angle](#focal_plane_angle). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `focal_plane_angle`.

### focal_plane_angle_u_f32

**In plain words:** The `f32` form of [focal_plane_angle_u](#focal_plane_angle_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `focal_plane_angle`.

### focal_plane_offset_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [focal_plane_offset](#focal_plane_offset). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `focal_plane_offset`.

### focal_plane_offset_u

**In plain words:** Gives the result of [focal_plane_offset](#focal_plane_offset) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [focal_plane_offset](#focal_plane_offset). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `focal_plane_offset`.

### focal_plane_offset_u_f32

**In plain words:** The `f32` form of [focal_plane_offset_u](#focal_plane_offset_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `focal_plane_offset`.

### diffraction_limit_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [diffraction_limit](#diffraction_limit). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `diffraction_limit`.

### diffraction_limit_u

**In plain words:** Gives the result of [diffraction_limit](#diffraction_limit) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [diffraction_limit](#diffraction_limit). The place where 1.22 times the wavelength over the aperture reaches 1 is a limit: it gives a `near_limit` warning and, beyond it, an error as the plain call does. It has no jump. No output is unavailable.
**Sources:** same method and sources as `diffraction_limit`.

### diffraction_limit_u_f32

**In plain words:** The `f32` form of [diffraction_limit_u](#diffraction_limit_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `diffraction_limit`.

### refraction_from_apparent_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [refraction_from_apparent](#refraction_from_apparent). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `refraction_from_apparent`.

### refraction_from_apparent_u

**In plain words:** Gives the result of [refraction_from_apparent](#refraction_from_apparent) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [refraction_from_apparent](#refraction_from_apparent). Index 1 and zenith 0 are limits of the inputs: they give a `near_limit` warning and, outside them, an error. It has no jump. No output is unavailable.
**Sources:** same method and sources as `refraction_from_apparent`.

### refraction_from_apparent_u_f32

**In plain words:** The `f32` form of [refraction_from_apparent_u](#refraction_from_apparent_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `refraction_from_apparent`.

### refraction_from_true_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [refraction_from_true](#refraction_from_true). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `refraction_from_true`.

### refraction_from_true_u

**In plain words:** Gives the result of [refraction_from_true](#refraction_from_true) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [refraction_from_true](#refraction_from_true). Corner where the root formula changes (index 2): the step is 0, so you get the result with a `near_limit` warning and the larger standard deviation. It has no jump. No output is unavailable.
**Sources:** same method and sources as `refraction_from_true`.

### refraction_from_true_u_f32

**In plain words:** The `f32` form of [refraction_from_true_u](#refraction_from_true_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `refraction_from_true`.

### differential_refraction_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [differential_refraction](#differential_refraction). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `differential_refraction`.

### differential_refraction_u

**In plain words:** Gives the result of [differential_refraction](#differential_refraction) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range.

**Limits and corners:** The limits that give a `near_limit` warning are the ones in *It fails when* of [differential_refraction](#differential_refraction). This function has no corner and no jump: one formula holds over the whole range. No output is unavailable.
**Sources:** same method and sources as `differential_refraction`.

### differential_refraction_u_f32

**In plain words:** The `f32` form of [differential_refraction_u](#differential_refraction_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `differential_refraction`.

### refraction_tan_series_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [refraction_tan_series](#refraction_tan_series). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `refraction_tan_series`.

### refraction_tan_series_u

**In plain words:** Gives the result of [refraction_tan_series](#refraction_tan_series) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range. This function has no jump: one formula holds over the whole range. Near an apparent zenith distance of pi/2 the tangent grows without limit; the warning names `apparent_zenith`.
**Sources:** same method and sources as `refraction_tan_series`.

### refraction_tan_series_u_f32

**In plain words:** The `f32` form of [refraction_tan_series_u](#refraction_tan_series_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `refraction_tan_series`.

### refraction_shell_from_apparent_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [refraction_shell_from_apparent](#refraction_shell_from_apparent). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `refraction_shell_from_apparent`.

### refraction_shell_from_apparent_u

**In plain words:** Gives the result of [refraction_shell_from_apparent](#refraction_shell_from_apparent) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range. This function has no jump: one formula holds over the whole range. Near the grazing edge, where the outgoing sine at the top of the shell reaches 1, it gives the result with the warning; at the edge itself the slope is infinite and the output is unavailable when an input has a standard deviation above 0.
**Sources:** same method and sources as `refraction_shell_from_apparent`.

### refraction_shell_from_apparent_u_f32

**In plain words:** The `f32` form of [refraction_shell_from_apparent_u](#refraction_shell_from_apparent_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `refraction_shell_from_apparent`.

### refraction_shell_from_true_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [refraction_shell_from_true](#refraction_shell_from_true). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `refraction_shell_from_true`.

### refraction_shell_from_true_u

**In plain words:** Gives the result of [refraction_shell_from_true](#refraction_shell_from_true) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range. This function has no jump: one formula holds over the whole range. Near the grazing edge, where the outgoing sine at the top of the shell reaches 1, it gives the result with the warning. The slope comes from the implicit derivative of the equation that the root search solves.
**Sources:** same method and sources as `refraction_shell_from_true`.

### refraction_shell_from_true_u_f32

**In plain words:** The `f32` form of [refraction_shell_from_true_u](#refraction_shell_from_true_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `refraction_shell_from_true`.

### dawes_limit_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [dawes_limit](#dawes_limit). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `dawes_limit`.

### dawes_limit_u

**In plain words:** Gives the result of [dawes_limit](#dawes_limit) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range. This function has no jump: one formula holds over the whole range.
**Sources:** same method and sources as `dawes_limit`.

### dawes_limit_u_f32

**In plain words:** The `f32` form of [dawes_limit_u](#dawes_limit_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `dawes_limit`.

### seeing_fwhm_fried_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [seeing_fwhm_fried](#seeing_fwhm_fried). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `seeing_fwhm_fried`.

### seeing_fwhm_fried_u

**In plain words:** Gives the result of [seeing_fwhm_fried](#seeing_fwhm_fried) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range. This function has no jump: one formula holds over the whole range.
**Sources:** same method and sources as `seeing_fwhm_fried`.

### seeing_fwhm_fried_u_f32

**In plain words:** The `f32` form of [seeing_fwhm_fried_u](#seeing_fwhm_fried_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `seeing_fwhm_fried`.

### seeing_fwhm_power_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [seeing_fwhm_power](#seeing_fwhm_power). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `seeing_fwhm_power`.

### seeing_fwhm_power_u

**In plain words:** Gives the result of [seeing_fwhm_power](#seeing_fwhm_power) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range. This function has no jump: one formula holds over the whole range.
**Sources:** same method and sources as `seeing_fwhm_power`.

### seeing_fwhm_power_u_f32

**In plain words:** The `f32` form of [seeing_fwhm_power_u](#seeing_fwhm_power_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `seeing_fwhm_power`.

### signal_to_noise_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [signal_to_noise](#signal_to_noise). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `signal_to_noise`.

### signal_to_noise_u

**In plain words:** Gives the result of [signal_to_noise](#signal_to_noise) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range. This function has no jump: one formula holds over the whole range.
**Sources:** same method and sources as `signal_to_noise`.

### signal_to_noise_u_f32

**In plain words:** The `f32` form of [signal_to_noise_u](#signal_to_noise_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `signal_to_noise`.

### exposure_time_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [exposure_time](#exposure_time). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `exposure_time`.

### exposure_time_u

**In plain words:** Gives the result of [exposure_time](#exposure_time) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range. This function has no jump: one formula holds over the whole range.
**Sources:** same method and sources as `exposure_time`.

### exposure_time_u_f32

**In plain words:** The `f32` form of [exposure_time_u](#exposure_time_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `exposure_time`.

### limiting_source_rate_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [limiting_source_rate](#limiting_source_rate). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `limiting_source_rate`.

### limiting_source_rate_u

**In plain words:** Gives the result of [limiting_source_rate](#limiting_source_rate) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range. This function has no jump: one formula holds over the whole range.
**Sources:** same method and sources as `limiting_source_rate`.

### limiting_source_rate_u_f32

**In plain words:** The `f32` form of [limiting_source_rate_u](#limiting_source_rate_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `limiting_source_rate`.

### signal_to_noise_ccd_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [signal_to_noise_ccd](#signal_to_noise_ccd). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `signal_to_noise_ccd`.

### signal_to_noise_ccd_u

**In plain words:** Gives the result of [signal_to_noise_ccd](#signal_to_noise_ccd) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range. This function has no jump: one formula holds over the whole range.
**Sources:** same method and sources as `signal_to_noise_ccd`.

### signal_to_noise_ccd_u_f32

**In plain words:** The `f32` form of [signal_to_noise_ccd_u](#signal_to_noise_ccd_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `signal_to_noise_ccd`.

### exposure_time_ccd_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [exposure_time_ccd](#exposure_time_ccd). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `exposure_time_ccd`.

### exposure_time_ccd_u

**In plain words:** Gives the result of [exposure_time_ccd](#exposure_time_ccd) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range. This function has no jump: one formula holds over the whole range.
**Sources:** same method and sources as `exposure_time_ccd`.

### exposure_time_ccd_u_f32

**In plain words:** The `f32` form of [exposure_time_ccd_u](#exposure_time_ccd_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `exposure_time_ccd`.

### limiting_source_rate_ccd_propagate

**In plain words:** Takes arrays of values and standard deviations and an optional correlation matrix for [limiting_source_rate_ccd](#limiting_source_rate_ccd). It gives the result, its standard deviation and the full gradient.
**Sources:** same method and sources as `limiting_source_rate_ccd`.

### limiting_source_rate_ccd_u

**In plain words:** Gives the result of [limiting_source_rate_ccd](#limiting_source_rate_ccd) and its standard deviation, from inputs that each carry a standard deviation. It gives a warning when an input is within 2 standard deviations of its limit, and an error when an input is out of range. This function has no jump: one formula holds over the whole range.
**Sources:** same method and sources as `limiting_source_rate_ccd`.

### limiting_source_rate_ccd_u_f32

**In plain words:** The `f32` form of [limiting_source_rate_ccd_u](#limiting_source_rate_ccd_u). It calculates in `f64` and rounds once at the end.
**Sources:** same method and sources as `limiting_source_rate_ccd`.

## Dust between the stars

The module `dust` is for interstellar dust. The module `extinction` is for the air of the Earth. The wavelength is in micron and `r_v` is always an argument above 0 (pass `CCM89.r_v` for 3.1).

### dust_extinction_ratio

**In plain words:** Gives A(lambda) / A(V) for a curve (`CCM89`, `CCM89_ODONNELL94` or `CALZETTI00` or `SMC_BAR_G03`, valid 3.3 <= x < 8.4 per micron) at a wavelength in micron. A wavelength outside the range of the curve is an error. Example: `dust_extinction_ratio(&CCM89.into(), 1.0 / 1.82, 3.1)` gives 1.
**Sources:** method in `docs/methods/dust.md#dust_extinction_ratio`; published; no source text was read; still in the gap list: curve coefficients and forms (CCM-type, Calzetti-type, UV-type): no source text was read.

### dust_extinction_coefficient

**In plain words:** Gives k(lambda) = A(lambda) / E(B-V), that is `r_v` times [dust_extinction_ratio](#dust_extinction_ratio). Example: `dust_extinction_coefficient(&CCM89.into(), 0.55, 3.1)` gives about 3.1.
**Sources:** method in `docs/methods/dust.md#dust_extinction_coefficient`; definition; no source text was read.

### dust_extinction_magnitude

**In plain words:** Gives the extinction in magnitudes, k(lambda) E(B-V), for any finite colour excess. Example: `dust_extinction_magnitude(&CCM89.into(), 0.55, 3.1, 0.1)`.
**Sources:** method in `docs/methods/dust.md#dust_extinction_magnitude`; definition; no source text was read.

### flux_corrected_for_extinction

**In plain words:** Multiplies a flux by 10^(0.4 A), the flux before the dust. Any flux unit. Example: `flux_corrected_for_extinction(1.0, 2.5)` gives 10.
**Sources:** method in `docs/methods/dust.md#flux_corrected_for_extinction`; derived; no source text was read.

### colour_excess_from_line_ratio

**In plain words:** Gives E(B-V) from an observed and an intrinsic line ratio (for the Balmer decrement H-alpha over H-beta) and the k values of the two lines. Equal k values are an error. Example: `colour_excess_from_line_ratio(2.86, 2.86, 2.5, 3.6)` gives 0.
**Sources:** method in `docs/methods/dust.md#colour_excess_from_line_ratio`; derived; no source text was read.

### stellar_colour_excess

**In plain words:** Gives the stellar colour excess as the nebular colour excess times a factor; `STELLAR_TO_NEBULAR_CALZETTI00` is 0.44. Example: `stellar_colour_excess(1.0, STELLAR_TO_NEBULAR_CALZETTI00)` gives 0.44.
**Sources:** method in `docs/methods/dust.md#stellar_colour_excess`; definition; no source text was read.

### air_refractivity

**In plain words:** Gives n - 1 of air (not n) at a vacuum wavelength in angstrom (at least 2000) for a named set: `AIR_CIDDOR_1996`, `AIR_PECK_REEDER`, `AIR_EDLEN_1953` or `AIR_IUGG_1999`. 1 plus the result is the `index` of `refraction_from_true`. The sets do not all describe the same air: convert back with the set that converted. Example: `air_refractivity(&AIR_CIDDOR_1996, 5000.0)` gives about 2.79e-4.
**Sources:** method in `docs/methods/spectrum.md#air_refractivity`; published; no source text was read; still in the gap list: the coefficients of the air index sets are not traced to a source that was read.

### air_wavelength_from_vacuum

**In plain words:** Gives the air wavelength (angstrom) of a vacuum wavelength: vacuum / n. Sets that give n from the air wavelength are solved by iteration. Example: `air_wavelength_from_vacuum(&AIR_IUGG_1999, 5000.0)` gives about 4998.6.
**Sources:** method in `docs/methods/spectrum.md#air_wavelength_from_vacuum`; published; no source text was read; still in the gap list: the coefficients of the air index sets are not traced to a source that was read.

### vacuum_wavelength_from_air

**In plain words:** Gives the vacuum wavelength (angstrom) of an air wavelength: air * n. Use the set that made the air wavelength. Example: `vacuum_wavelength_from_air(&AIR_EDLEN_1953, 6562.8)` gives about 6564.6.
**Sources:** method in `docs/methods/spectrum.md#vacuum_wavelength_from_air`; published; no source text was read; still in the gap list: the coefficients of the air index sets are not traced to a source that was read.

### velocity_from_redshift

**In plain words:** Gives the velocity in km/s of a redshift z (above -1) for `VelocityConvention::Radio`, `Optical` or `Relativistic`; a positive velocity is a receding source. Example: `velocity_from_redshift(VelocityConvention::Radio, 1.0)` gives 149896.229.
**Sources:** method in `docs/methods/spectrum.md#velocity_from_redshift`; derived; no source text was read.

### redshift_from_velocity

**In plain words:** The inverse of [velocity_from_redshift](#velocity_from_redshift). To change a velocity from one convention to another, take the redshift with the first and the velocity with the second. Example: `redshift_from_velocity(VelocityConvention::Optical, 29979.2458)` gives 0.1.
**Sources:** method in `docs/methods/spectrum.md#redshift_from_velocity`; derived; no source text was read.

### velocity_from_wavelength

**In plain words:** Gives the velocity in km/s of a vacuum wavelength against a rest wavelength (same unit) for a convention. Example: `velocity_from_wavelength(VelocityConvention::Optical, 6600.0, 6562.8)` gives about 1699 km/s.
**Sources:** method in `docs/methods/spectrum.md#velocity_from_wavelength`; derived; no source text was read.

### line_width_km_s

**In plain words:** Gives the width of a line in km/s: C times width / wavelength. First order, for a width much smaller than the wavelength. Example: `line_width_km_s(1.0, 5000.0)` gives 59.958 km/s.
**Sources:** method in `docs/methods/spectrum.md#line_width_km_s`; definition; no source text was read.

### line_width_intrinsic

**In plain words:** Removes the instrument width in quadrature from the observed width (same unit and kind). An instrument width above the observed one is an error. Example: `line_width_intrinsic(5.0, 3.0)` gives 4.
**Sources:** method in `docs/methods/spectrum.md#line_width_intrinsic`; derived; no source text was read.

### k_correction_power_law

**In plain words:** Gives K = -2.5 (1 + alpha) log10(1 + z) in magnitudes for a power law L_nu proportional to nu^alpha, in the sense m = M + DM + K. For f_lambda proportional to lambda^beta, alpha = -2 - beta. Example: `k_correction_power_law(1.0, 0.0)` gives -0.7526.
**Sources:** method in `docs/methods/spectrum.md#k_correction_power_law`; derived; no source text was read.

### log10_nu_l_nu

**In plain words:** Gives log10 of nu L_nu in erg/s from the observed flux density in jansky, the observed wavelength in angstrom and the luminosity distance in parsec. The redshift cancels, so it is no argument. Example: `log10_nu_l_nu(1.0, 5000.0, 1.0e6)` adds 1 when the flux density grows by 10.
**Sources:** method in `docs/methods/spectrum.md#log10_nu_l_nu`; derived; no source text was read.

## Dust and spectra in the other languages

The functions of the sections [Dust between the stars](#dust-between-the-stars) are in C, C#, Java, Python, Perl, MATLAB, Octave and R. They work in double precision only. There is no `float` form and no `_f32` name. A language that takes a record or a name in Rust takes a whole number instead:

- **Curve:** 0 for CCM 1989, 1 for CCM with O'Donnell 1994, 2 for Calzetti 2000 and 3 for the SMC bar of Gordon 2003.
- **Air set:** 0 for Ciddor 1996, 1 for Peck and Reeder, 2 for Edlen 1953 and 3 for IUGG 1999.
- **Convention:** 0 for radio, 1 for optical and 2 for relativistic.

A number that names nothing is an `InvalidInput` error with the field `curve`, `set` or `convention` (`air_set` in Python, Perl, and R). The plain call comes first: for example, `dust_extinction_ratio(0, 0.55, 3.1)` is the CCM 1989 ratio at 0.55 micron for R_V 3.1. The Python, Perl, MATLAB and Octave pages show a checked example for each function. The Fortran page, the COBOL page and the Excel XLL page list these functions (a whole number picks the curve, the set or the convention, and there is no single-precision form).

## Functions that use the settings

Perl calls the 18 scalar `_with` forms below under their plain names with a last
argument `{ settings => $settings }`; see the [Perl README](../../perl/README.md#settings).
For `dust_extinction_magnitude_with_u`, `dust_extinction_magnitude_with_propagate`,
`stellar_colour_excess_with_u` and `stellar_colour_excess_with_propagate`, pass the
colour excess as `{ value => $value, std_dev => $sd }` with that settings option.
The Perl result includes the value, standard deviation and one-entry gradient.
`Math::RiceMath::AstroObs::Settings->align` and `->key_count` expose the native
settings alignment and number of keys.

The module `settings` holds the record `Settings`; see [the settings page](settings.md). Each function here is the plain function of the same name without `_with`, with the curve, set, convention or number taken from the record. With `Settings::DEFAULT` it gives the same bits as the plain function. The functions are in the modules of the plain functions; they are not re-exported at the crate root.

### dust_extinction_ratio_with

**In plain words:** Gives A(lambda) / A(V) with the curve and `R_V` of the settings. Example: `dust_extinction_ratio_with(&Settings::DEFAULT, 0.55)`.
**Sources:** same method and sources as `dust_extinction_ratio`.

### dust_extinction_coefficient_with

**In plain words:** Gives k(lambda) = A(lambda) / E(B-V) with the curve and `R_V` of the settings. Example: `dust_extinction_coefficient_with(&Settings::DEFAULT, 0.55)`.
**Sources:** same method and sources as `dust_extinction_coefficient`.

### dust_extinction_magnitude_with

**In plain words:** Gives the extinction in magnitudes with the curve and `R_V` of the settings. Example: `dust_extinction_magnitude_with(&Settings::DEFAULT, 0.55, 0.1)`.
**Sources:** same method and sources as `dust_extinction_magnitude`.

### dust_extinction_magnitude_with_u

**In plain words:** The same, for a colour excess that has a standard deviation. The standard deviation of `R_V` comes from the settings and adds in quadrature (first-order rule). The wavelength is exact.
**Sources:** same method and sources as `dust_extinction_magnitude`.

### dust_extinction_magnitude_with_propagate

**In plain words:** The low-level form of `dust_extinction_magnitude_with_u`: arrays of value and standard deviation, an optional correlation matrix, and the gradient. Example: `dust_extinction_magnitude_with_propagate(&Settings::DEFAULT, 0.55, [0.1], [0.01], None)`.
**Sources:** same method and sources as `dust_extinction_magnitude`.

### stellar_colour_excess_with

**In plain words:** Gives the stellar colour excess with the factor of the settings (0.44 by default). Example: `stellar_colour_excess_with(&Settings::DEFAULT, 1.0)` gives 0.44.
**Sources:** same method and sources as `stellar_colour_excess`.

### stellar_colour_excess_with_u

**In plain words:** The same, for a nebular colour excess that has a standard deviation. The standard deviation of the factor (0.03 by default) comes from the settings.
**Sources:** same method and sources as `stellar_colour_excess`.

### stellar_colour_excess_with_propagate

**In plain words:** The low-level form of `stellar_colour_excess_with_u`: arrays of value and standard deviation, an optional correlation matrix, and the gradient. Example: `stellar_colour_excess_with_propagate(&Settings::DEFAULT, [1.0], [0.0], None)`.
**Sources:** same method and sources as `stellar_colour_excess`.

### air_refractivity_with

**In plain words:** Gives n - 1 of air at a vacuum wavelength in angstrom with the air index set of the settings. Example: `air_refractivity_with(&Settings::DEFAULT, 5000.0)`.
**Sources:** same method and sources as `air_refractivity`.

### air_wavelength_from_vacuum_with

**In plain words:** Gives the air wavelength of a vacuum wavelength with the air index set of the settings. Example: `air_wavelength_from_vacuum_with(&Settings::DEFAULT, 5000.0)`.
**Sources:** same method and sources as `air_wavelength_from_vacuum`.

### vacuum_wavelength_from_air_with

**In plain words:** Gives the vacuum wavelength of an air wavelength with the air index set of the settings. Example: `vacuum_wavelength_from_air_with(&Settings::DEFAULT, 5000.0)`.
**Sources:** same method and sources as `vacuum_wavelength_from_air`.

### velocity_from_redshift_with

**In plain words:** Gives the velocity in km/s of a redshift with the velocity convention of the settings (optical by default). Example: `velocity_from_redshift_with(&Settings::DEFAULT, 0.1)`.
**Sources:** same method and sources as `velocity_from_redshift`.

### redshift_from_velocity_with

**In plain words:** The inverse of [velocity_from_redshift_with](#velocity_from_redshift_with). Example: `redshift_from_velocity_with(&Settings::DEFAULT, 0.0)` gives 0.
**Sources:** same method and sources as `redshift_from_velocity`.

### velocity_from_wavelength_with

**In plain words:** Gives the velocity in km/s of a wavelength against a rest wavelength with the convention of the settings. Example: `velocity_from_wavelength_with(&Settings::DEFAULT, 5000.0, 5000.0)` gives 0.
**Sources:** same method and sources as `velocity_from_wavelength`.

### ab_magnitude_with

**In plain words:** Gives the AB magnitude of a flux density in jansky with the AB zero point of the settings (48.60 for erg/s/cm^2/Hz by default). Example: `ab_magnitude_with(&Settings::DEFAULT, 3631.0)` is near 0.
**Sources:** same method and sources as `ab_magnitude`.

### flux_density_from_ab_with

**In plain words:** The inverse of [ab_magnitude_with](#ab_magnitude_with): the flux density in jansky of an AB magnitude. Example: `flux_density_from_ab_with(&Settings::DEFAULT, 8.9)` is near 1.
**Sources:** same method and sources as `flux_density_from_ab`.

### st_magnitude_with

**In plain words:** Gives the ST magnitude of a flux density per wavelength with the ST zero point of the settings (21.10 by default). Example: `st_magnitude_with(&Settings::DEFAULT, 3.63e-9)` is near 0.
**Sources:** same method and sources as `st_magnitude`.

### flux_density_from_st_with

**In plain words:** The inverse of [st_magnitude_with](#st_magnitude_with). Example: `flux_density_from_st_with(&Settings::DEFAULT, 0.0)`.
**Sources:** same method and sources as `flux_density_from_st`.

### dawes_limit_with

**In plain words:** Gives the Dawes limit in radians of an aperture in millimetres with the coefficient of the settings (116 arcsecond times millimetre by default). Example: `dawes_limit_with(&Settings::DEFAULT, 100.0)`.
**Sources:** same method and sources as `dawes_limit`.

### seeing_fwhm_fried_with

**In plain words:** Gives the Fried seeing FWHM in radians with the factor of the settings (0.98 by default). Example: `seeing_fwhm_fried_with(&Settings::DEFAULT, 5.0e-7, 0.1)`.
**Sources:** same method and sources as `seeing_fwhm_fried`.

### seeing_fwhm_power_with

**In plain words:** Scales a seeing FWHM to another wavelength with the exponent of the settings (-1/5 by default). Example: `seeing_fwhm_power_with(&Settings::DEFAULT, 1.0, 1.0, 1.0)` gives 1.
**Sources:** same method and sources as `seeing_fwhm_power`.

### rayleigh_optical_depth_with

**In plain words:** Gives the Rayleigh optical depth at a wavelength and pressure with the wavelength exponent of the settings (4 by default). Example: `rayleigh_optical_depth_with(&Settings::DEFAULT, 0.1, 0.5, 1.0, 900.0, 900.0)` gives 1.6.
**Sources:** same method and sources as `rayleigh_optical_depth`.

## Batch calls

A batch call fills a result slice for a table of rows. The plain function is the definition of each element.

### airmass_plane_parallel_batch

**In plain words:** Gives the flat-sheet airmass for a slice of zenith distances.

**More detail:** Each element of `out` has the same bits as the plain call `airmass_plane_parallel` gives for the same row. An invalid row gets NaN, and the call returns the index of the first such row with the error of the plain call. The slices must have the same length, or the call returns an error.

**How it fits:** Use it to fill a whole table at once instead of calling [airmass_plane_parallel](#airmass_plane_parallel) in a loop.

**Inputs:**
- `zenith`: zenith distances in radians.
- `out`: result slice of the same length.

**Result:** `Ok(None)` when every row is valid, else `Ok(Some((index, error)))` for the first invalid row.
**Sources:** same method and sources as `airmass_plane_parallel`.

### observed_magnitude_batch

**In plain words:** Gives the observed magnitude for each row of three slices.

**More detail:** Each element of `out` has the same bits as the plain call `observed_magnitude` gives for the same row. An invalid row gets NaN, and the call returns the index of the first such row with the error of the plain call. The slices must have the same length, or the call returns an error.

**How it fits:** Use it to fill a whole table at once instead of calling [observed_magnitude](#observed_magnitude) in a loop.

**Inputs:**
- The slices of the inputs of `observed_magnitude`, then `out`.

**Result:** `Ok(None)` when every row is valid, else `Ok(Some((index, error)))` for the first invalid row.
**Sources:** same method and sources as `observed_magnitude`.

### signal_to_noise_batch

**In plain words:** Gives the signal to noise for each row of six slices.

**More detail:** Each element of `out` has the same bits as the plain call `signal_to_noise` gives for the same row. An invalid row gets NaN, and the call returns the index of the first such row with the error of the plain call. The slices must have the same length, or the call returns an error.

**How it fits:** Use it to fill a whole table at once instead of calling [signal_to_noise](#signal_to_noise) in a loop.

**Inputs:**
- The slices of the inputs of `signal_to_noise`, then `out`.

**Result:** `Ok(None)` when every row is valid, else `Ok(Some((index, error)))` for the first invalid row.
**Sources:** same method and sources as `signal_to_noise`.

## Exact numbers

An exact number of a formula (a fraction such as 1/3 or 743/336, a number that a standard defines, pi or ln 10) is never written as rounded decimal text in the source of the newer functions: a fraction is two integers and one division, so the result is rounded one time only. A number that a paper measured or fitted is written as the paper prints it and carries its citation. In the config text a number can be a fraction `p/q`; see the page on settings.

## Fortran calls with settings

The [Fortran settings API](../../fortran/README.md#settings-and-calls-with-settings) provides
`settings_default`, `settings_size`, `settings_align`, `settings_key_count`, `settings_info`,
`settings_get`, `settings_set`, `settings_get_named`, `settings_set_named`, `settings_apply_yaml`,
`settings_apply_env_text`, `settings_apply_env_var`, `settings_write_yaml`, `settings_fingerprint`
and `settings_validate` over a caller-owned `astroobs_settings` value.

The numerical calls are `ab_magnitude_with`, `flux_density_from_ab_with`, `st_magnitude_with`,
`flux_density_from_st_with`, `air_refractivity_with`, `air_wavelength_from_vacuum_with`,
`vacuum_wavelength_from_air_with`, `velocity_from_redshift_with`, `redshift_from_velocity_with`,
`velocity_from_wavelength_with`, `dust_extinction_ratio_with`, `dust_extinction_coefficient_with`,
`dust_extinction_magnitude_with`, `stellar_colour_excess_with`, `rayleigh_optical_depth_with`,
`dawes_limit_with`, `seeing_fwhm_fried_with` and `seeing_fwhm_power_with`. They take settings first.
The two colour-excess calls also have measured generics and explicit
`dust_extinction_magnitude_with_u`, `dust_extinction_magnitude_with_propagate`,
`stellar_colour_excess_with_u` and `stellar_colour_excess_with_propagate` names.
