# ricemath-astro-obs

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library does the sums that a person who watches the night sky needs. It tells you how much light the air takes from a star. It tells you how long a camera must look at a faint object. It tells you how much sky one pixel covers. Each function takes plain numbers and gives back one number or an error.

**What you can do with it:**
- Find how much air a star's light crosses with [`airmass_plane_parallel`](#airmass_plane_parallel) or [`airmass_spherical`](#airmass_spherical).
- Find how faint a star looks from the ground with [`observed_magnitude`](#observed_magnitude).
- Measure how much light your site loses with [`langley_fit`](#langley_fit).
- Find how much sky one pixel covers with [`plate_scale`](#plate_scale).
- Find how long to expose for a clean picture with [`exposure_time`](#exposure_time).
- Find how far a star seems to move because the air bends its light with [`refraction_from_true`](#refraction_from_true).

**Who uses it:**
- An amateur astronomer plans a night. The galaxy is low in the sky, so the air hides much of its light. The astronomer needs the airmass and the exposure time.
- A student of astronomy reduces a night of measures. The student needs to remove the loss of light in the air and to compare stars on one scale.
- A person who writes software for a telescope turns angles on the sky into positions on the sensor. The person needs the plate scale and the focal plane functions.
- An optics engineer checks if a telescope can split a close pair of stars. The engineer needs the Dawes limit and the diffraction limit.

**Main topics:**
- [Airmass](https://en.wikipedia.org/wiki/Air_mass_(astronomy)): how much air light crosses on its way to you.
- [Extinction](https://en.wikipedia.org/wiki/Extinction_(astronomy)): how much light the air takes away.
- [Magnitude systems and flux density](https://en.wikipedia.org/wiki/Apparent_magnitude): how to write brightness as a number and convert it to power.
- [Position in the sky](https://en.wikipedia.org/wiki/Horizontal_coordinate_system): how high an object is and how its view tilts.
- [Telescope scale and optics](https://en.wikipedia.org/wiki/Plate_scale): how sky angles become lengths on the sensor.
- [Refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction): how the air bends light and moves the star.
- [Signal and noise](https://en.wikipedia.org/wiki/Signal-to-noise_ratio): how long to expose for a clean picture.
- [Seeing and the Dawes limit](https://en.wikipedia.org/wiki/Astronomical_seeing): how sharp a star can look and how close two stars can be.
- [Ozone](https://en.wikipedia.org/wiki/Ozone): how the ozone layer takes light of some colours.

**A short worked example:** A star has a magnitude of 10 above the air. It stands 60 degrees from the <abbr title="The point in the sky straight above you.">zenith</abbr>. That angle is pi/3 radians. The function `airmass_plane_parallel` gives an airmass of about 2, because 1 divided by the cosine of 60 degrees is 2. The extinction at your site is 0.2 magnitudes for each unit of airmass. The function `observed_magnitude` adds 0.2 times 2 to 10. The star looks like magnitude 10.4 from the ground. It is 0.4 magnitudes fainter, so a camera needs more exposure.

## Words to know

- **[Zenith](https://en.wikipedia.org/wiki/Zenith):** The point in the sky straight above you.
- **Zenith distance:** The angle between an object and the [zenith](https://en.wikipedia.org/wiki/Zenith).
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
- **[Dawes limit](https://en.wikipedia.org/wiki/Dawes%27_limit):** The smallest angle between two stars that a telescope can just tell apart.
- **[Seeing](https://en.wikipedia.org/wiki/Astronomical_seeing):** The blur that moving air adds to a star image.
- **[Dobson unit](https://en.wikipedia.org/wiki/Dobson_unit):** A unit for the amount of ozone in a column of air.
- **InvalidInput:** An error. An input is outside its allowed range.
- **NoValue:** An error. The inputs are valid, but no finite result exists.

## How the parts fit together

- **Groups:** The page has groups for airmass, extinction, flux and magnitude systems, position in the sky, magnitudes and brightness, telescope scale and optics, refraction, signal and noise, and seeing with ozone.
- **Usual order:** Find the angle of the object from the zenith first. Turn it into an airmass. Use the airmass with an extinction coefficient to correct a magnitude. Then plan the exposure with the signal and noise functions.
- **Position feeds airmass:** [`zenith_distance`](#zenith_distance) gives a zenith angle in radians. [`airmass_plane_parallel`](#airmass_plane_parallel), [`airmass_spherical`](#airmass_spherical) and [`airmass_exponential`](#airmass_exponential) take that angle.
- **Airmass feeds extinction:** The airmass goes into [`observed_magnitude`](#observed_magnitude), [`extra_atmospheric_magnitude`](#extra_atmospheric_magnitude) and [`transmission`](#transmission).
- **Extinction forms:** [`extinction_from_optical_depth`](#extinction_from_optical_depth) and [`optical_depth_from_extinction`](#optical_depth_from_extinction) convert one into the other. [`langley_fit`](#langley_fit) measures the coefficient from many readings.
- **Ozone:** [`ozone_column_from_dobson`](#ozone_column_from_dobson) gives a column for [`ozone_optical_depth`](#ozone_optical_depth). [`ozone_extinction_magnitude`](#ozone_extinction_magnitude) turns the optical depth into magnitudes.
- **Alternatives for airmass:** Use the plane-parallel form away from the horizon. Use the spherical or exponential form near the horizon.
- **Alternatives for refraction:** [`refraction_from_apparent`](#refraction_from_apparent) starts from the seen angle. [`refraction_from_true`](#refraction_from_true) starts from the true angle. [`refraction_tan_series`](#refraction_tan_series) is a short series form.
- **Alternatives for seeing:** [`seeing_fwhm_fried`](#seeing_fwhm_fried) and [`seeing_fwhm_power`](#seeing_fwhm_power) give the star width in two ways.
- **Flux and magnitude:** The AB and ST functions convert between magnitudes and flux density. [`flux_nu_from_lambda`](#flux_nu_from_lambda) and [`flux_lambda_from_nu`](#flux_lambda_from_nu) switch between the two flux forms.
- **Optics:** [`plate_scale`](#plate_scale) feeds [`angular_size`](#angular_size) and [`size_from_angle`](#size_from_angle). Both take lengths and angles in radians.
- **Signal and noise:** [`signal_to_noise`](#signal_to_noise) and [`exposure_time`](#exposure_time) answer the same question from two sides. [`count_rate`](#count_rate) and [`magnitude_per_pixel`](#magnitude_per_pixel) can supply the rates.

## Airmass

Airmass tells you how much air the light of a star crosses, compared with the air above you.

### airmass_plane_parallel

**In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. At least 0 and less than pi/2 (about 1.5708).

**Result:** The airmass. It has no unit. It is 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not a finite number, is below 0, or is pi/2 or more. Fails with `NoValue` when the result is too large for the number type.

**Method:** It returns 1 divided by the cosine of the zenith angle.

### airmass_spherical

**In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including pi/2.
- `radius_ratio`: planet radius divided by the height of the air shell. It has no unit. It must be above 0 and at most the largest number of the type divided by 4. Use one length unit for both lengths.

**Result:** The airmass. It has no unit.

**It fails when:** Fails with `InvalidInput` when `zenith` or `radius_ratio` is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It finds the length of a straight line through a round shell of air and divides it by the shell height.

### airmass_exponential

**In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including pi/2.
- `radius_ratio`: planet radius divided by the scale height (the height over which the air density falls by a factor of e). It has no unit. It must be above 0 and at most the largest number of the type divided by 4.

**Result:** The airmass. It has no unit. It is exactly 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` or `radius_ratio` is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It adds up the air density along the ray with a numerical integral.

## Extinction

Extinction is the loss of starlight in the air. It makes stars look fainter than they are.

### observed_magnitude

**In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

**Inputs:**
- `magnitude`: brightness above the air, in magnitudes. Any finite number.
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
- `airmass`: no unit. Finite and at least 0.

**Result:** The magnitude seen from the ground, in magnitudes.

**It fails when:** Fails with `InvalidInput` when an input is not finite, or `airmass` is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It adds the coefficient times the airmass to the magnitude.

### extra_atmospheric_magnitude

**In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

**Inputs:**
- `magnitude`: measured brightness, in magnitudes. Any finite number.
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
- `airmass`: no unit. Finite and at least 0.

**Result:** The magnitude above the air, in magnitudes.

**It fails when:** Fails with `InvalidInput` when an input is not finite, or `airmass` is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts the coefficient times the airmass from the magnitude.

### transmission

**In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

**Inputs:**
- `optical_depth`: how opaque the air is. No unit. Finite and at least 0.
- `airmass`: no unit. Finite and at least 0.

**Result:** A number from 0 to 1. It has no unit.

**It fails when:** Fails with `InvalidInput` when `optical_depth` or `airmass` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It returns e raised to minus the optical depth times the airmass.

### extinction_from_optical_depth

**In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

**Inputs:**
- `optical_depth`: how opaque the air is. No unit. Any finite number, also below 0.

**Result:** The extinction coefficient, in magnitudes for each unit of airmass.

**It fails when:** Fails with `InvalidInput` when `optical_depth` is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies the optical depth by 2.5 times the base-10 logarithm of e.

### optical_depth_from_extinction

**In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

**Inputs:**
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.

**Result:** The optical depth. It has no unit.

**It fails when:** Fails with `InvalidInput` when `coefficient` is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies the coefficient by 0.4 times the natural logarithm of 10.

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

### langley_fit

**In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

**Inputs:**
- `airmass`: a list of airmass values. No unit. Finite. At least 2 values. They must not all be equal.
- `magnitude`: a list of measured magnitudes, one for each airmass value. Finite. It must have the same length as `airmass`.

**Result:** A `LineFit` with a `slope` (the extinction, in magnitudes for each unit of airmass) and an `intercept` (the magnitude above the air).

**It fails when:** Fails with `InvalidInput` when the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. Fails with `NoValue` when all airmass values are equal or the result is not finite.

**Method:** It fits a straight line to the points with least squares.

## Flux density and magnitude systems

Flux density is the power of light that reaches you for each unit of area and each unit of colour. These functions change it into a magnitude and back.

### ab_magnitude

**In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

**Inputs:**
- `flux_density`: flux density per unit of frequency, in jansky. Finite and above 0.

**Result:** The AB magnitude, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.

### flux_density_from_ab

**In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

**Inputs:**
- `magnitude`: AB magnitude. Any finite number.

**Result:** The flux density per unit of frequency, in jansky.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of 0.4 times (8.90 minus the magnitude).

### st_magnitude

**In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

**Inputs:**
- `flux_density`: flux density per unit of wavelength, in erg per second per square centimetre per angstrom. Finite and above 0.

**Result:** The ST magnitude, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.

### flux_density_from_st

**In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

**Inputs:**
- `magnitude`: ST magnitude. Any finite number.

**Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).

### flux_nu_from_lambda

**In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

**Inputs:**
- `flux_density`: per unit of wavelength, in erg per second per square centimetre per angstrom. Any finite number, also below 0.
- `wavelength`: in angstrom. Finite and above 0.

**Result:** The flux density per unit of frequency, in jansky.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies by the wavelength squared and a fixed unit factor.

### flux_lambda_from_nu

**In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

**Inputs:**
- `flux_density`: per unit of frequency, in jansky. Any finite number, also below 0.
- `wavelength`: in angstrom. Finite and above 0.

**Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It divides by the wavelength squared and a fixed unit factor.

## Position of an object in the sky

These functions use the place of an object in the sky and the place of the observer on Earth. All angles are in radians.

### zenith_distance

**In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

**Inputs:**
- `hour_angle`: how far the object is west of the north-south line in the sky, in radians. Finite. West is positive.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The zenith distance, in radians, from 0 to pi.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.

### parallactic_angle

**In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

**Inputs:**
- `hour_angle`: how far the object is west of the north-south line in the sky, in radians. Finite. West is positive.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The parallactic angle, in radians, from minus pi to pi.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the object is at the zenith, where the angle has no value, or when the result is not finite.

**Method:** It takes the arctangent of two parts of the direction of the zenith.

### hour_angle_at_zenith_distance

**In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

**Inputs:**
- `zenith`: wanted zenith distance, in radians. From 0 to pi.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the object never reaches that zenith distance at this latitude.

**Method:** It solves the spherical law of cosines for the hour angle.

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

## Magnitudes and brightness

A magnitude is a number for brightness. A star that is 5 magnitudes lower is 100 times brighter.

### magnitude_from_flux_ratio

**In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

**Inputs:**
- `ratio`: flux of the first source divided by flux of the second. No unit. Finite and above 0.

**Result:** The magnitude of the first source minus the magnitude of the second, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `ratio` is not finite or is 0 or below.

**Method:** It returns minus 2.5 times the base-10 logarithm of the ratio.

### flux_ratio_from_magnitude

**In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

**Inputs:**
- `magnitude_difference`: magnitude of the first source minus magnitude of the second, in magnitudes. Any finite number.

**Result:** The flux of the first source divided by the flux of the second. No unit.

**It fails when:** Fails with `InvalidInput` when `magnitude_difference` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of minus 0.4 times the difference.

### magnitude_sum

**In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

**Inputs:**
- `magnitude_1`: in magnitudes. Finite.
- `magnitude_2`: in magnitudes, in the same system. Finite.

**Result:** The magnitude of both sources together, in magnitudes.

**It fails when:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It adds the two fluxes and changes the sum back into a magnitude.

### magnitude_total

**In plain words:** Tells you the magnitude of several sources that you cannot tell apart, when they share one magnitude system.

**Inputs:**
- `magnitudes`: a list of magnitudes. It must not be empty. Each one is finite.

**Result:** The magnitude of the sum of all the light.

**It fails when:** Fails with `InvalidInput` when the list is empty or when a magnitude is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It adds the fluxes of the sources, each relative to the first source, with a log step that avoids overflow, and turns the sum back into a magnitude.

**More detail:** The total is brighter than the brightest source, so it is a smaller number. Four equal sources give a result 1.5 magnitudes brighter than one.

**How it fits:** It is the many-source form of `magnitude_sum`, which takes two.

### distance_modulus

**In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

**Inputs:**
- `distance_pc`: distance in parsec (1 parsec is about 3.26 light years). Finite and above 0.

**Result:** The distance modulus, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `distance_pc` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It returns 5 times the base-10 logarithm of the distance, minus 5.

### distance_from_modulus

**In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

**Inputs:**
- `modulus`: apparent magnitude minus absolute magnitude, in magnitudes. Finite.

**Result:** The distance, in parsec.

**It fails when:** Fails with `InvalidInput` when `modulus` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It returns 10 raised to the power of (modulus plus 5) divided by 5.

### absolute_magnitude

**In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

**Inputs:**
- `magnitude`: apparent magnitude, in magnitudes. Finite.
- `distance_pc`: distance in parsec. Finite and above 0.

**Result:** The absolute magnitude, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts the distance modulus from the apparent magnitude.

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

### magnitude_per_pixel

**In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

**Inputs:**
- `surface_brightness`: magnitudes for each square arcsecond. Finite.
- `pixel_area`: area of one pixel, in square arcseconds. Finite and above 0.

**Result:** The magnitude of one pixel, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It adds 2.5 times the base-10 logarithm of the pixel area.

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

### magnitude_error_from_snr

**In plain words:** Tells you how much error a magnitude has, from the signal-to-noise ratio of the measurement. Use it for a bright source.

**Inputs:**
- `snr`: the signal-to-noise ratio. Finite and above 0.

**Result:** The size of the error in magnitudes.

**It fails when:** Fails with `InvalidInput` when `snr` is not finite or is not above 0. Fails with `NoValue` when the result overflows.

**Method:** It returns 2.5 times the base 10 log of e, divided by `snr`.

**More detail:** This is a first-order rule for a high ratio. It leaves out the uneven error at a low ratio, so do not trust it below a ratio of about 5.

**How it fits:** Use `signal_to_noise` or `signal_to_noise_ccd` to get the ratio. `magnitude_from_flux_ratio` is the exact relation between flux and magnitude.

### count_rate

**In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

**Inputs:**
- `magnitude`: of the source, in magnitudes. Finite.
- `zero_point`: the magnitude that gives 1 count in one time unit. Finite.

**Result:** The count rate, in counts for each time unit of the zero point.

**It fails when:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of 0.4 times (zero point minus magnitude).

## Telescope scale and optics

These functions link the length of your telescope to the angles in the picture.

### plate_scale

**In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

**Inputs:**
- `focal_length`: length of the telescope focus. Finite and above 0. The result uses the same unit.

**Result:** Radians for each unit of length.

**It fails when:** Fails with `InvalidInput` when `focal_length` is not finite or is 0 or below.

**Method:** It returns 1 divided by the focal length.

### angular_size

**In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

**Inputs:**
- `size`: length of the pixel or sensor, centred on the axis. Finite and at least 0.
- `focal_length`: in the same unit as `size`. Finite and above 0.

**Result:** The angle, in radians.

**It fails when:** Fails with `InvalidInput` when `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below.

**Method:** It returns 2 times the arctangent of the size divided by twice the focal length.

### size_from_angle

**In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

**Inputs:**
- `angle`: in radians, at least 0 and less than pi.
- `focal_length`: above 0. The result uses its unit.

**Result:** The length on the sensor, in the unit of `focal_length`.

**It fails when:** Fails with `InvalidInput` when `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below.

**Method:** It returns 2 times the focal length times the tangent of half the angle.

### focal_plane_angle

**In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

**Inputs:**
- `offset`: signed distance from the centre of the sensor. Any finite number.
- `focal_length`: in the same unit. Finite and above 0.

**Result:** The angle from the axis, in radians.

**It fails when:** Fails with `InvalidInput` when `offset` is not finite, or `focal_length` is not finite or is 0 or below.

**Method:** It returns the arctangent of the offset divided by the focal length.

### focal_plane_offset

**In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

**Inputs:**
- `angle`: in radians, between minus pi/2 and pi/2, not including the ends.
- `focal_length`: above 0. The result uses its unit.

**Result:** The signed distance from the centre, in the unit of `focal_length`.

**It fails when:** Fails with `InvalidInput` when `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below.

**Method:** It returns the focal length times the tangent of the angle.

### diffraction_limit

**In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

**Inputs:**
- `wavelength`: of the light. Finite and above 0.
- `aperture`: diameter of the telescope opening, in the same unit as the wavelength. Finite and above 0.

**Result:** The radius of the first dark ring of the blur of a point, in radians.

**It fails when:** Fails with `InvalidInput` when `wavelength` or `aperture` is not finite or is 0 or below.

**Method:** It returns 1.22 times the wavelength divided by the aperture.

## Refraction

Refraction bends light in the air. A star looks higher in the sky than it is.

### refraction_from_apparent

**In plain words:** Tells you how much the air lifts a star, when you know where you see it.

**Inputs:**
- `apparent_zenith`: seen zenith distance, in radians, from 0 to pi/2.
- `index`: refractive index of the air at the ground. No unit. At least 1 (air is about 1.0003).

**Result:** The size of the bend, in radians.

**It fails when:** Fails with `InvalidInput` when `apparent_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite.

**Method:** It follows a ray through a flat layer of air with Snell's law.

### refraction_from_true

**In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

**Inputs:**
- `true_zenith`: true zenith distance, in radians, from 0 to pi/2.
- `index`: refractive index of the air at the ground. At least 1.

**Result:** The size of the bend, in radians.

**It fails when:** Fails with `InvalidInput` when `true_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite.

**Method:** It follows a ray through a flat layer of air with Snell's law.

### differential_refraction

**In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

**Inputs:**
- `true_zenith`: in radians, from 0 to pi/2.
- `index_1`: refractive index for the first colour. At least 1.
- `index_2`: refractive index for the second colour. At least 1.

**Result:** The difference between the two bends, in radians. It changes sign when you swap the colours.

**It fails when:** Fails with `InvalidInput` when `true_zenith` is outside its range, or an index is below 1 or not finite.

**Method:** It subtracts the two refraction values.

### refraction_tan_series

**In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

**Inputs:**
- `apparent_zenith`: in radians, at least 0 and less than pi/2.
- `a`: first coefficient, in radians. Finite.
- `b`: second coefficient, in radians. Finite.

**Result:** The size of the bend, in radians.

**It fails when:** Fails with `InvalidInput` when `apparent_zenith` is outside its range, or `a` or `b` is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It returns a times the tangent of the zenith angle plus b times its cube.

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

## Signal and noise

Signal is the light of your target. Noise is the random change in your count. A higher ratio of the two gives a cleaner picture.

### signal_to_noise

**In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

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

### exposure_time

**In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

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

### limiting_source_rate

**In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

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

## Seeing and the Dawes limit

### dawes_limit

**In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

**Inputs:**
- `aperture`: diameter of the telescope opening, in millimetres. Finite and above 0.

**Result:** The Dawes limit, the smallest angle between two stars that can just be told apart, in radians. It is 116 divided by the aperture in millimetres, in arcseconds.

**It fails when:** Fails with `InvalidInput` when `aperture` is not finite or is 0 or below.

### seeing_fwhm_fried

**In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

**Inputs:**
- `wavelength`: of the light. Finite and above 0. Same length unit as `r0`.
- `r0`: the Fried coherence length of the air at the wavelength. Finite and above 0.

**Result:** The full width at half maximum of the star image, in radians. It is 0.98 times `wavelength` divided by `r0`.

**It fails when:** Fails with `InvalidInput` when `wavelength` or `r0` is not finite or is 0 or below.

### seeing_fwhm_power

**In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

**Inputs:**
- `fwhm_ref`: star width measured at the reference wavelength, in radians. Finite and above 0.
- `wavelength`: the wavelength you want. Finite and above 0. Same unit as `reference_wavelength`.
- `reference_wavelength`: the wavelength of the measurement. Finite and above 0.

**Result:** The star width at `wavelength`, in radians. It scales as the wavelength to the power minus one fifth.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is 0 or below.

### ozone_column_from_dobson

**In plain words:** Changes an ozone column in Dobson units into molecules for each square centimetre. This function is in the Rust crate module `ricemath_astro_obs::ozone`.

**Inputs:**
- `dobson`: the ozone column, in Dobson units. Finite and 0 or above.

**Result:** The column, in molecules per square centimetre. One Dobson unit is about 2.6868e16 molecules per square centimetre.

**It fails when:** Fails with `InvalidInput` when `dobson` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies by 101325e22 divided by (1380649 times 27315), the number of molecules in a layer of gas 0.01 mm thick at 273.15 K and 101325 Pa.

### ozone_optical_depth

**In plain words:** Gives the optical depth of ozone for one wavelength, when you give the cross section of the molecule and the column. The crate has no cross-section data: you give it.

**Inputs:**
- `cross_section`: cross section of one ozone molecule, in square centimetres. Finite and 0 or above.
- `dobson`: the ozone column, in Dobson units. Finite and 0 or above.

**Result:** The optical depth, with no unit. A column of 0 gives 0.

**It fails when:** Fails with `InvalidInput` when `cross_section` or `dobson` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies the cross section by the column in molecules per square centimetre.

### ozone_cross_section_interpolated

**In plain words:** Reads the cross section of ozone at a wavelength from your table, with a straight line between two table points.

**Inputs:**
- `wavelengths`: the table wavelengths, in one unit of your choice. At least 2 values, finite, each above the one before.
- `cross_sections`: the cross sections of the table, in square centimetres. Same length as `wavelengths`. Finite and 0 or above.
- `wavelength`: the wavelength you want, in the unit of the table. Finite, from the first to the last table wavelength.

**Result:** The cross section at `wavelength`, in square centimetres. At a table point it is the table value.

**It fails when:** Fails with `InvalidInput` when a table rule is broken or `wavelength` is outside the table. Fails with `NoValue` when the result is not finite.

**Method:** It takes the table interval that holds the wavelength and mixes its two cross sections in proportion to the distance.

### ozone_optical_depth_from_table

**In plain words:** Gives the optical depth of ozone at a wavelength, when you give a table of cross sections and the column.

**Inputs:**
- `wavelengths`: the table wavelengths, as in `ozone_cross_section_interpolated`.
- `cross_sections`: the table cross sections, in square centimetres.
- `wavelength`: the wavelength you want, in the unit of the table.
- `dobson`: the ozone column, in Dobson units. Finite and 0 or above.

**Result:** The optical depth, with no unit.

**It fails when:** Fails with `InvalidInput` for the reasons of `ozone_cross_section_interpolated`, or when `dobson` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It reads the cross section from the table, then multiplies it by the column.

### ozone_extinction_magnitude

**In plain words:** Gives the dimming in magnitudes that an optical depth causes at an airmass.

**Inputs:**
- `optical_depth`: the optical depth, with no unit. Finite and 0 or above.
- `airmass`: the airmass of the observation. Finite and 1 or above.

**Result:** The extinction, in magnitudes. An optical depth of 0 gives 0.

**It fails when:** Fails with `InvalidInput` when `optical_depth` is not finite or is below 0, or `airmass` is not finite or is below 1. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies 2.5 times the base-10 logarithm of e by the optical depth and the airmass.
