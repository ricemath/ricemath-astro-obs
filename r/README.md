# ricemathastroobs

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

This library does the sums that an observer of the night sky needs. It answers questions like these: how much of a star's light does the air take away? How long must the camera expose to get a clean picture? How big is one pixel on the sky? Amateur astronomers, students, and people who write software for telescopes use it. For example, you plan to take a picture of a faint galaxy low in the sky. You give the library the angle of the galaxy and the numbers of your camera. It tells you how much light the air takes away and how long you must expose. You can then plan the night before you go outside. Each function takes plain numbers and gives back one number or an error.

`ricemathastroobs` is the R package of this library. It gives you each function as a plain R function. You need no knowledge of Rust or C.

## Install

You need R 4.0 or later, a C compiler, and Rust (cargo). The package uses the C library of this project, so first build that library, then install the package. Run these commands in a shell, one after the other, from an empty folder:

```sh
git clone https://github.com/ricemath/ricemath-astro-obs.git
cd ricemath-astro-obs
cargo build --release -p ricemath-astro-obs-capi
RICEMATH_ASTRO_OBS_LIBDIR="$PWD/target/release" R CMD INSTALL r
```

The package is now installed. The library file is linked into the package, so you can delete or move the source folder after the install.

Then load it in your program:

```r
library(ricemathastroobs)
```

## Quick start

This program gets a result. It calculates the airmass and then the observed magnitude:

```r
library(ricemathastroobs)

zenith <- 1.2         # zenith distance in radians
radius_ratio <- 758   # planet radius / atmosphere height
airmass <- airmass_spherical(zenith, radius_ratio)
observed <- observed_magnitude(12.0, 0.2, airmass)  # 0.2 magnitudes per airmass
cat(sprintf("airmass: %.6f\n", airmass))
cat(sprintf("observed magnitude: %.6f\n", observed))
```

Output:

```text
airmass: 2.747780
observed magnitude: 12.549556
```

The numbers show how to call the functions. They are not data for a real night.

## How to read an error

A function that gets an input it refuses stops with an R error of class `ricemath_error`. Your program goes on if you catch it. The message names the input and the reason. The error also holds `status`, `field` and `reason`.

```r
library(ricemathastroobs)

result <- tryCatch(
  airmass_plane_parallel(2.0),  # 2.0 radians is below the horizon
  ricemath_error = function(e) e
)
cat("message:", conditionMessage(result), "\n")
```

Output:

```text
message: zenith: must be finite, at least 0 and less than pi/2
```

`InvalidInput` means an input is outside its allowed range. `NoValue` means the inputs are valid, but no finite result exists.

## Functions

All angles are in radians. Each function takes numbers and gives back a number. Add `single = TRUE` to calculate in single precision.

**Words to know**

- **Zenith:** The point in the sky straight above you.
- **Zenith distance:** The angle between an object and the zenith.
- **Airmass:** The amount of air that light crosses, compared with the amount straight overhead.
- **Magnitude:** A number for the brightness of a star. A lower number means a brighter star.
- **Extinction:** The loss of light in the air.
- **Optical depth:** A number for how opaque the air is.
- **Refraction:** The bend of light in the air.
- **Flux density:** The power of light for each unit of area and each unit of colour.
- **Jansky:** A unit of flux density. 1 jansky is 1e-23 erg per second per square centimetre per hertz.
- **AB and ST magnitude:** Two systems that tie a magnitude to a flux density.
- **Hour angle:** How far an object is west of the north-south line in the sky.
- **Declination:** How far an object is north of the sky equator.
- **Latitude:** How far the observer is north of the Earth equator.
- **Parallactic angle:** The tilt of the up direction of the sky at an object.
- **Plate scale:** The angle of sky for each unit of length on the sensor.
- **Focal length:** The distance from the lens or mirror to the sensor.
- **Signal-to-noise ratio:** The size of the signal divided by the size of the random noise.
- **Read noise:** The random error that the camera adds when it reads a pixel.
- **Dark rate:** The count that the camera makes with no light, from its own heat.
- **Parsec:** A unit of distance. 1 parsec is about 3.26 light years.
- **Radian:** A unit of angle. 1 radian is about 57.3 degrees.
- **InvalidInput:** An error. An input is outside its allowed range.
- **NoValue:** An error. The inputs are valid, but no finite result exists.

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

### airmass_young_irvine

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

**Call:** `airmass_young_irvine(zenith, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.

**Inputs:**
- `zenith`: angle from straight overhead, in radians (true angle). From 0 to 80 degrees, including both.

**Result:** The airmass. It has no unit. It is about 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It evaluates a published fit of the airmass for the zenith angle.

### airmass_hardie

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

**Call:** `airmass_hardie(zenith, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.

**Inputs:**
- `zenith`: angle from straight overhead, in radians (apparent angle). From 0 to 85 degrees, including both.

**Result:** The airmass. It has no unit. It is about 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It evaluates a published fit of the airmass for the zenith angle.

### airmass_rozenberg

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

**Call:** `airmass_rozenberg(zenith, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.

**Inputs:**
- `zenith`: angle from straight overhead, in radians (apparent angle). From 0 to 90 degrees, including both.

**Result:** The airmass. It has no unit. It is about 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It evaluates a published fit of the airmass for the zenith angle.

### airmass_kasten_young

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

**Call:** `airmass_kasten_young(zenith, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.

**Inputs:**
- `zenith`: angle from straight overhead, in radians (apparent angle). From 0 to 90 degrees, including both.

**Result:** The airmass. It has no unit. It is about 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It evaluates a published fit of the airmass for the zenith angle.

### airmass_young

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

**Call:** `airmass_young(zenith, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.

**Inputs:**
- `zenith`: angle from straight overhead, in radians (true angle). From 0 to 90 degrees, including both.

**Result:** The airmass. It has no unit. It is about 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It evaluates a published fit of the airmass for the zenith angle.

### airmass_pickering

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

**Call:** `airmass_pickering(zenith, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.

**Inputs:**
- `zenith`: angle from straight overhead, in radians (apparent angle). From 0 to 90 degrees, including both.

**Result:** The airmass. It has no unit. It is about 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It evaluates a published fit of the airmass for the zenith angle.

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

- **In plain words:** Tells you how thick the haze is at one color of light, when you know how thick it is at another color. Use it for dust and smoke in the air.
- **Call:** `optical_depth_power_law(tau_ref, wavelength, wavelength_ref, exponent, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `tau_ref`: optical depth at the reference color. Finite and at least 0.
  - `wavelength`: the color you want, in any length unit. Finite and above 0.
  - `wavelength_ref`: the reference color, in the same unit. Finite and above 0.
  - `exponent`: the Angstrom exponent. It has no unit. Finite, and it may be negative.
- **Result:** The optical depth at `wavelength`. It has no unit.
- **It fails when:** Fails with `InvalidInput` when `tau_ref` is not finite or is below 0, when a wavelength is not finite or is not above 0, or when `exponent` is not finite. The inputs are checked in that order. Fails with `NoValue` when the result is not finite.

### angstrom_exponent

- **In plain words:** Tells you how fast the haze changes with color, from two optical depths measured at two colors.
- **Call:** `angstrom_exponent(tau_1, wavelength_1, tau_2, wavelength_2, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `tau_1`: optical depth at the first color. Finite and above 0.
  - `wavelength_1`: the first color, in any length unit. Finite and above 0.
  - `tau_2`: optical depth at the second color. Finite and above 0.
  - `wavelength_2`: the second color, in the same unit. Finite and above 0.
- **Result:** The Angstrom exponent. It has no unit and it may be negative.
- **It fails when:** Fails with `InvalidInput` when a depth or a wavelength is not finite or is not above 0. The inputs are checked in argument order. Fails with `NoValue` when the two wavelengths are equal, or when the result is not finite.

**Example:**

```r
library(ricemathastroobs)
cat(sprintf("exponent: %.6f\n", angstrom_exponent(0.3, 400, 0.1, 800)))
```

Output:

```text
exponent: 1.584963
```

### rayleigh_optical_depth

- **In plain words:** Tells you how much the air molecules themselves dim the light at one color, scaled from a known value for a given air pressure.
- **Call:** `rayleigh_optical_depth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref, single = FALSE, settings = NULL)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `tau_ref`: optical depth at the reference color and pressure. Finite and at least 0.
  - `wavelength`: the color you want, in any length unit. Finite and above 0.
  - `wavelength_ref`: the reference color, in the same unit. Finite and above 0.
  - `pressure`: the air pressure at your site, in any pressure unit. Finite and at least 0.
  - `pressure_ref`: the reference pressure, in the same unit. Finite and above 0.
- **Result:** The optical depth at `wavelength` and `pressure`. It has no unit.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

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

- **In plain words:** Tells you how fast the angle from straight overhead changes as the sky turns, for an object at a given place.
- **Call:** `zenith_distance_rate(hour_angle, declination, latitude, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `hour_angle`: in radians. Finite.
  - `declination`: in radians, from -pi/2 to pi/2.
  - `latitude`: in radians, from -pi/2 to pi/2.
- **Result:** The change of the zenith angle for each radian of hour angle. Multiply by the rate of the hour angle to get a change for each time unit. A positive value means the angle grows.
- **It fails when:** Fails with `InvalidInput` when an input is outside its range, checked in argument order. Fails with `NoValue` when the object is at the zenith, when the denominator vanishes at the nadir, or when the result is not finite.

### parallactic_angle_rate

- **In plain words:** Tells you how fast the picture turns on a telescope with an altitude and azimuth mount, as the sky moves.
- **Call:** `parallactic_angle_rate(hour_angle, declination, latitude, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `hour_angle`: in radians. Finite.
  - `declination`: in radians, from -pi/2 to pi/2.
  - `latitude`: in radians, from -pi/2 to pi/2.
- **Result:** The change of the parallactic angle for each radian of hour angle. Multiply by the rate of the hour angle to get the field turn for each time unit.
- **It fails when:** Fails with `InvalidInput` when an input is outside its range, checked in argument order. Fails with `NoValue` when both direction parts are zero, or when the result is not finite.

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

- **In plain words:** Tells you the magnitude of several sources that you cannot tell apart, when they share one magnitude system.
- **Call:** `magnitude_total(magnitudes, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `magnitudes`: a list of magnitudes. It must not be empty. Each one is finite.
- **Result:** The magnitude of the sum of all the light.
- **It fails when:** Fails with `InvalidInput` when the list is empty or when a magnitude is not finite. Fails with `NoValue` when the result is not finite.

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

- **In plain words:** Tells you how bright a star looks from Earth, when you know its true brightness and its distance.
- **Call:** `apparent_magnitude(absolute, distance_pc, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `absolute`: the absolute magnitude. Finite.
  - `distance_pc`: the distance in parsecs. Finite and above 0.
- **Result:** The apparent magnitude, with no extinction from the air.
- **It fails when:** Fails with `InvalidInput` when `absolute` is not finite, or when `distance_pc` is not finite or is not above 0. Fails with `NoValue` when the result overflows.

### magnitude_per_pixel

**In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

**Inputs:**
- `surface_brightness`: magnitudes for each square arcsecond. Finite.
- `pixel_area`: area of one pixel, in square arcseconds. Finite and above 0.

**Result:** The magnitude of one pixel, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It adds 2.5 times the base-10 logarithm of the pixel area.

### surface_brightness

- **In plain words:** Tells you how bright a patch of sky or a faint extended object is for each square arcsecond, from the magnitude in one pixel.
- **Call:** `surface_brightness(magnitude, pixel_area, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `magnitude`: the magnitude of the light in one pixel. Finite.
  - `pixel_area`: the area of one pixel, in square arcseconds. Finite and above 0.
- **Result:** The magnitude for each square arcsecond.
- **It fails when:** Fails with `InvalidInput` when `magnitude` is not finite, or when `pixel_area` is not finite or is not above 0. Fails with `NoValue` when the result overflows.

### magnitude_error_from_snr

- **In plain words:** Tells you how much error a magnitude has, from the signal-to-noise ratio of the measurement. Use it for a bright source.
- **Call:** `magnitude_error_from_snr(snr, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `snr`: the signal-to-noise ratio. Finite and above 0.
- **Result:** The size of the error in magnitudes.
- **It fails when:** Fails with `InvalidInput` when `snr` is not finite or is not above 0. Fails with `NoValue` when the result overflows.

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

- **In plain words:** Tells you how much the air bends the light, when the air is a round shell of equal density, from the angle that you see.
- **Call:** `refraction_shell_from_apparent(apparent_zenith, index, radius_ratio, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `apparent_zenith`: the angle you see, in radians, from 0 to pi/2.
  - `index`: the refractive index of the air. At least 1, and finite.
  - `radius_ratio`: the radius of the planet divided by the height of the air shell. Above 0, and finite.
- **Result:** The bend, in radians: the true zenith angle minus the apparent one.
- **It fails when:** Fails with `InvalidInput` when an input is outside its range, checked in argument order. Fails with `NoValue` when no ray can reach you at that angle, or when the result is not finite.

### refraction_shell_from_true

- **In plain words:** Tells you how much the air bends the light, when the air is a round shell of equal density, from the true angle of the object.
- **Call:** `refraction_shell_from_true(true_zenith, index, radius_ratio, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `true_zenith`: the true angle, in radians, from 0 to pi/2.
  - `index`: the refractive index of the air. At least 1, and finite.
  - `radius_ratio`: the radius of the planet divided by the height of the air shell. Above 0, and finite.
- **Result:** The bend, in radians: the true zenith angle minus the apparent one.
- **It fails when:** Fails with `InvalidInput` when an input is outside its range, checked in argument order. Fails with `NoValue` when the final bend is not finite.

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

- **In plain words:** Tells you how clean a measurement is on a camera, when the sky level is itself measured with noise and the count is rounded to whole numbers.
- **Call:** `signal_to_noise_ccd(source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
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
- **Call:** `exposure_time_ccd(snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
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
- **Call:** `limiting_source_rate_ccd(snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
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

## Same names with measured values

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md): when to use it, warnings, and unavailable outputs.

Each function that takes real numbers also takes a measured value in place of a number. Use the same name and the same order of arguments. A measured value is an S3 object. Your program defines the functions `nominal(x)` and `std_dev(x)` for it, and the operators `-`, `+` and `*` that work with plain numbers. This program uses a small class for one measured value. In your own program you can use the class of your uncertainty package.

```r
library(ricemathastroobs)

nominal <- function(x) x$nominal
std_dev <- function(x) x$std_dev
measured <- function(nominal, std_dev) structure(list(nominal = nominal, std_dev = std_dev), class = "uncertain")
Ops.uncertain <- function(e1, e2) {
  m <- if (inherits(e1, "uncertain")) e1 else e2
  k <- if (inherits(e1, "uncertain")) e2 else e1
  if (.Generic == "-") return(measured(m$nominal - k, m$std_dev))
  if (.Generic == "+") return(measured(m$nominal + k, m$std_dev))
  if (.Generic == "*") return(measured(m$nominal * k, abs(k) * m$std_dev))
  stop("unsupported operator")
}

plain <- airmass_spherical(1.2, 758)
result <- airmass_spherical(measured(1.2, 0.001), 758)
cat(sprintf("plain:    %.6f\n", plain))
cat(sprintf("measured: %.6f +/- %.6f\n", nominal(result), std_dev(result)))
```

Output:

```text
plain:    2.747780
measured: 2.747780 +/- 0.006998
```

Plain calls do not change. A call with plain numbers gives the same value with the same bits as before, and the package does not look at `nominal` or `std_dev` for it. The `nominal` of a measured result has the same bits as the plain call.

- If you use one measured value in two calls and subtract the results, the `std_dev` of the difference follows the shared input and not two independent values. For this, your class can give `covariance(x, y)`.
- An input that is not valid stops with an error of class `ricemath_error` that names the input, as a plain call does. A `std_dev` that is negative, infinite or not a number is also an error.
- An input within two standard deviations of a limit or of a corner gives the result and a warning that names the input.
- Where the result has a jump close to the input, a function with one result stops with a `NoValue` error and a reason.
- `langley_fit` takes vectors. It does not take measured values.


These 16 functions work in double precision only: they have no `single` argument. A first argument named `curve`, `air_set` or `convention` is a whole number: curve 0 CCM 1989, 1 CCM with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar of Gordon 2003; air set 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999; convention 0 radio, 1 optical, 2 relativistic. An unknown number stops the call with an error of class `ricemath_error` and the field name.

- `dust_extinction_ratio(curve, wavelength_um, r_v)`: Gives the ratio A(lambda)/A(V) of a dust curve at one wavelength. Result: The ratio of the extinction at the wavelength to the extinction in V.
- `dust_extinction_coefficient(curve, wavelength_um, r_v)`: Gives A(lambda)/E(B-V) of a dust curve at one wavelength. Result: Magnitudes of extinction for each magnitude of E(B-V).
- `dust_extinction_magnitude(curve, wavelength_um, r_v, colour_excess)`: Gives the extinction in magnitudes at one wavelength for a colour excess. Result: The extinction in magnitudes.
- `flux_corrected_for_extinction(flux, extinction_magnitude)`: Gives the flux that a source would have without dust extinction. Result: The corrected flux in the unit of the input.
- `colour_excess_from_line_ratio(observed_ratio, intrinsic_ratio, k_numerator, k_denominator)`: Gives E(B-V) from an observed line ratio, for example the Balmer decrement. Result: The colour excess E(B-V) in magnitudes.
- `stellar_colour_excess(nebular_colour_excess, stellar_to_nebular)`: Gives the stellar colour excess from the nebular one. Result: The stellar E(B-V) in magnitudes.
- `air_refractivity(air_set, vacuum_wavelength)`: Gives n - 1 of air for a vacuum wavelength. Result: The value n - 1, without unit.
- `air_wavelength_from_vacuum(air_set, vacuum_wavelength)`: Changes a vacuum wavelength into the wavelength in air. Result: The wavelength in air, in angstrom.
- `vacuum_wavelength_from_air(air_set, air_wavelength)`: Changes a wavelength in air into the vacuum wavelength. Result: The vacuum wavelength in angstrom.
- `velocity_from_redshift(convention, redshift)`: Gives a velocity from a redshift in one of three conventions. Result: The velocity in km/s.
- `redshift_from_velocity(convention, velocity_km_s)`: Gives a redshift from a velocity in one of three conventions. Result: The redshift, without unit.
- `velocity_from_wavelength(convention, wavelength, rest_wavelength)`: Gives a velocity from an observed and a rest wavelength. Result: The velocity in km/s.
- `line_width_km_s(width, wavelength)`: Changes a line width into km/s. Result: The width in km/s.
- `line_width_intrinsic(observed_width, instrumental_width)`: Removes the width of the instrument from an observed line width. Result: The intrinsic width in the unit of the inputs.
- `k_correction_power_law(redshift, spectral_index)`: Gives the K-correction of a power-law spectrum. Result: The K-correction in magnitudes.
- `log10_nu_l_nu(flux_density_jy, wavelength, luminosity_distance_pc)`: Gives log10 of nu L_nu in erg/s from a flux density. Result: The log10 of nu L_nu in erg/s.

Example:

```r
library(ricemathastroobs)
print(dust_extinction_ratio(0, 1 / 1.82, 3.1))
print(velocity_from_redshift(2, 0.1))
```

```text
[1] 1
[1] 28487.07
```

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

- **In plain words:** Changes an ozone column in Dobson units into molecules for each square centimetre. This function is in the Rust crate module `ricemath_astro_obs::ozone`.
- **Call:** `ozone_column_from_dobson(dobson, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `dobson`: the ozone column, in Dobson units. Finite and 0 or above.
- **Result:** The column, in molecules per square centimetre. One Dobson unit is about 2.6868e16 molecules per square centimetre.
- **It fails when:** Fails with `InvalidInput` when `dobson` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

### ozone_optical_depth

- **In plain words:** Gives the optical depth of ozone for one wavelength, when you give the cross section of the molecule and the column. The crate has no cross-section data: you give it.
- **Call:** `ozone_optical_depth(cross_section, dobson, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `cross_section`: cross section of one ozone molecule, in square centimetres. Finite and 0 or above.
  - `dobson`: the ozone column, in Dobson units. Finite and 0 or above.
- **Result:** The optical depth, with no unit. A column of 0 gives 0.
- **It fails when:** Fails with `InvalidInput` when `cross_section` or `dobson` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

### ozone_cross_section_interpolated

- **In plain words:** Reads the cross section of ozone at a wavelength from your table, with a straight line between two table points.
- **Call:** `ozone_cross_section_interpolated(wavelengths, cross_sections, wavelength, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `wavelengths`: the table wavelengths, in one unit of your choice. At least 2 values, finite, each above the one before.
  - `cross_sections`: the cross sections of the table, in square centimetres. Same length as `wavelengths`. Finite and 0 or above.
  - `wavelength`: the wavelength you want, in the unit of the table. Finite, from the first to the last table wavelength.
- **Result:** The cross section at `wavelength`, in square centimetres. At a table point it is the table value.
- **It fails when:** Fails with `InvalidInput` when a table rule is broken or `wavelength` is outside the table. Fails with `NoValue` when the result is not finite.

### ozone_optical_depth_from_table

- **In plain words:** Gives the optical depth of ozone at a wavelength, when you give a table of cross sections and the column.
- **Call:** `ozone_optical_depth_from_table(wavelengths, cross_sections, wavelength, dobson, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `wavelengths`: the table wavelengths, as in `ozone_cross_section_interpolated`.
  - `cross_sections`: the table cross sections, in square centimetres.
  - `wavelength`: the wavelength you want, in the unit of the table.
  - `dobson`: the ozone column, in Dobson units. Finite and 0 or above.
- **Result:** The optical depth, with no unit.
- **It fails when:** Fails with `InvalidInput` for the reasons of `ozone_cross_section_interpolated`, or when `dobson` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

### ozone_extinction_magnitude

- **In plain words:** Gives the dimming in magnitudes that an optical depth causes at an airmass.
- **Call:** `ozone_extinction_magnitude(optical_depth, airmass, single = FALSE)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `optical_depth`: the optical depth, with no unit. Finite and 0 or above.
  - `airmass`: the airmass of the observation. Finite and 1 or above.
- **Result:** The extinction, in magnitudes. An optical depth of 0 gives 0.
- **It fails when:** Fails with `InvalidInput` when `optical_depth` is not finite or is below 0, or `airmass` is not finite or is below 1. Fails with `NoValue` when the result is not finite.

### dust_extinction_ratio

- **In plain words:** Gives A(lambda) / A(V) for a curve (`CCM89`, `CCM89_ODONNELL94` or `CALZETTI00` or `SMC_BAR_G03`, valid 3.3 <= x < 8.4 per micron) at a wavelength in micron. A wavelength outside the range of the curve is an error. Example: `dust_extinction_ratio(&CCM89.into(), 1.0 / 1.82, 3.1)` gives 1.
- **Call:** `dust_extinction_ratio(curve, wavelength_um, r_v, settings = NULL)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `curve`: which dust curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). A number that names nothing is an error.
  - `wavelength_um`: wavelength in micron. Finite and above 0, inside the range of the curve.
  - `r_v`: the ratio of total to selective extinction. Finite and above 0 (3.1 is the usual value).
- **Result:** The ratio A(lambda) / A(V). It has no unit.
- **It fails when:** Fails with `InvalidInput` when `wavelength_um` or `r_v` is not finite or not above 0, when the wavelength is outside the range of the curve, or when `curve` names no curve.

### dust_extinction_coefficient

- **In plain words:** Gives k(lambda) = A(lambda) / E(B-V), that is `r_v` times [dust_extinction_ratio](#dust_extinction_ratio). Example: `dust_extinction_coefficient(&CCM89.into(), 0.55, 3.1)` gives about 3.1.
- **Call:** `dust_extinction_coefficient(curve, wavelength_um, r_v, settings = NULL)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `curve`: which dust curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). A number that names nothing is an error.
  - `wavelength_um`: wavelength in micron. Finite and above 0, inside the range of the curve.
  - `r_v`: the ratio of total to selective extinction. Finite and above 0.
- **Result:** The value k(lambda) = A(lambda) / E(B-V), in magnitudes for each magnitude of E(B-V). It is `r_v` times the ratio.
- **It fails when:** Fails with `InvalidInput` for the same inputs as `dust_extinction_ratio`.

### dust_extinction_magnitude

- **In plain words:** Gives the extinction in magnitudes, k(lambda) E(B-V), for any finite colour excess. Example: `dust_extinction_magnitude(&CCM89.into(), 0.55, 3.1, 0.1)`.
- **Call:** `dust_extinction_magnitude(curve, wavelength_um, r_v, colour_excess, settings = NULL)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `curve`: which dust curve: 0 CCM89, 1 CCM89 with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003). A number that names nothing is an error.
  - `wavelength_um`: wavelength in micron. Finite and above 0, inside the range of the curve.
  - `r_v`: the ratio of total to selective extinction. Finite and above 0.
  - `colour_excess`: the colour excess E(B-V), in magnitudes. Any finite number.
- **Result:** The extinction k(lambda) E(B-V), in magnitudes.
- **It fails when:** Fails with `InvalidInput` for the same inputs as `dust_extinction_ratio`, or when `colour_excess` is not finite.

### flux_corrected_for_extinction

- **In plain words:** Multiplies a flux by 10^(0.4 A), the flux before the dust. Any flux unit. Example: `flux_corrected_for_extinction(1.0, 2.5)` gives 10.
- **Call:** `flux_corrected_for_extinction(flux, extinction_magnitude)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `flux`: the flux that you measured, in any unit. Finite.
  - `extinction_magnitude`: the extinction A, in magnitudes. Finite.
- **Result:** The flux before the dust, in the unit of `flux`. It is the flux times 10 to the power 0.4 A.
- **It fails when:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is not finite.

### colour_excess_from_line_ratio

- **In plain words:** Gives E(B-V) from an observed and an intrinsic line ratio (for the Balmer decrement H-alpha over H-beta) and the k values of the two lines. Equal k values are an error. Example: `colour_excess_from_line_ratio(2.86, 2.86, 2.5, 3.6)` gives 0.
- **Call:** `colour_excess_from_line_ratio(observed_ratio, intrinsic_ratio, k_numerator, k_denominator)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `observed_ratio`: the ratio of the two lines that you measured. Finite and above 0.
  - `intrinsic_ratio`: the ratio of the two lines without dust. Finite and above 0.
  - `k_numerator`: the value k of the line in the numerator. Finite.
  - `k_denominator`: the value k of the line in the denominator. Finite and not equal to `k_numerator`.
- **Result:** The colour excess E(B-V), in magnitudes. A negative result is given as it is.
- **It fails when:** Fails with `InvalidInput` when a ratio is not above 0, when a k is not finite, or when the two k values are equal.

### stellar_colour_excess

- **In plain words:** Gives the stellar colour excess as the nebular colour excess times a factor; `STELLAR_TO_NEBULAR_CALZETTI00` is 0.44. Example: `stellar_colour_excess(1.0, STELLAR_TO_NEBULAR_CALZETTI00)` gives 0.44.
- **Call:** `stellar_colour_excess(nebular_colour_excess, stellar_to_nebular, settings = NULL)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `nebular_colour_excess`: the colour excess of the gas, in magnitudes. Finite.
  - `stellar_to_nebular`: the factor from the gas to the stars. Finite and above 0.
- **Result:** The colour excess of the stars, in magnitudes. It is `nebular_colour_excess` times `stellar_to_nebular`.
- **It fails when:** Fails with `InvalidInput` when `nebular_colour_excess` is not finite or `stellar_to_nebular` is not above 0.

### air_refractivity

- **In plain words:** Gives n - 1 of air (not n) at a vacuum wavelength in angstrom (at least 2000) for a named set: `AIR_CIDDOR_1996`, `AIR_PECK_REEDER`, `AIR_EDLEN_1953` or `AIR_IUGG_1999`. 1 plus the result is the `index` of `refraction_from_true`. The sets do not all describe the same air: convert back with the set that converted. Example: `air_refractivity(&AIR_CIDDOR_1996, 5000.0)` gives about 2.79e-4.
- **Call:** `air_refractivity(set, vacuum_wavelength, settings = NULL)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `set`: which air set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. A number that names nothing is an error.
  - `vacuum_wavelength`: the wavelength in angstrom. Finite and at least 2000.
- **Result:** The refractivity n - 1 of air. It has no unit. 1 plus the result is the index for `refraction_from_true`.
- **It fails when:** Fails with `InvalidInput` when the wavelength is not finite or is below 2000 angstrom. Fails with `NoValue` when n - 1 is not finite or is below 0.

### air_wavelength_from_vacuum

- **In plain words:** Gives the air wavelength (angstrom) of a vacuum wavelength: vacuum / n. Sets that give n from the air wavelength are solved by iteration. Example: `air_wavelength_from_vacuum(&AIR_IUGG_1999, 5000.0)` gives about 4998.6.
- **Call:** `air_wavelength_from_vacuum(set, vacuum_wavelength, settings = NULL)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `set`: which air set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. A number that names nothing is an error.
  - `vacuum_wavelength`: the wavelength in angstrom. Finite and at least 2000.
- **Result:** The wavelength in air, in angstrom.
- **It fails when:** Fails with `InvalidInput` when the wavelength is not finite or is below 2000 angstrom. Fails with `NoValue` when the result is not finite or the iteration does not end.

### vacuum_wavelength_from_air

- **In plain words:** Gives the vacuum wavelength (angstrom) of an air wavelength: air * n. Use the set that made the air wavelength. Example: `vacuum_wavelength_from_air(&AIR_EDLEN_1953, 6562.8)` gives about 6564.6.
- **Call:** `vacuum_wavelength_from_air(set, air_wavelength, settings = NULL)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `set`: which air set: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. A number that names nothing is an error.
  - `air_wavelength`: the wavelength in air, in angstrom. Finite and at least 2000.
- **Result:** The wavelength in vacuum, in angstrom.
- **It fails when:** Fails with `InvalidInput` when the wavelength is not finite or is below 2000 angstrom. Fails with `NoValue` when the result is not finite or the iteration does not end.

### velocity_from_redshift

- **In plain words:** Gives the velocity in km/s of a redshift z (above -1) for `VelocityConvention::Radio`, `Optical` or `Relativistic`; a positive velocity is a receding source. Example: `velocity_from_redshift(VelocityConvention::Radio, 1.0)` gives 149896.229.
- **Call:** `velocity_from_redshift(convention, redshift, settings = NULL)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `convention`: which velocity convention: 0 radio, 1 optical, 2 relativistic. A number that names nothing is an error.
  - `redshift`: the redshift z. Finite and above -1.
- **Result:** The velocity, in kilometres per second. A positive value means that the source moves away.
- **It fails when:** Fails with `InvalidInput` when `redshift` is not finite or is not above -1. Fails with `NoValue` when the result is too large.

### redshift_from_velocity

- **In plain words:** The inverse of [velocity_from_redshift](#velocity_from_redshift). To change a velocity from one convention to another, take the redshift with the first and the velocity with the second. Example: `redshift_from_velocity(VelocityConvention::Optical, 29979.2458)` gives 0.1.
- **Call:** `redshift_from_velocity(convention, velocity_km_s, settings = NULL)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `convention`: which velocity convention: 0 radio, 1 optical, 2 relativistic. A number that names nothing is an error.
  - `velocity_km_s`: the velocity, in kilometres per second. Finite and inside the range of the convention (below the speed of light).
- **Result:** The redshift z. It has no unit.
- **It fails when:** Fails with `InvalidInput` when the velocity is not finite or is outside the range of the convention. Fails with `NoValue` when the result is too large.

### velocity_from_wavelength

- **In plain words:** Gives the velocity in km/s of a vacuum wavelength against a rest wavelength (same unit) for a convention. Example: `velocity_from_wavelength(VelocityConvention::Optical, 6600.0, 6562.8)` gives about 1699 km/s.
- **Call:** `velocity_from_wavelength(convention, wavelength, rest_wavelength, settings = NULL)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `convention`: which velocity convention: 0 radio, 1 optical, 2 relativistic. A number that names nothing is an error.
  - `wavelength`: the observed wavelength, in vacuum. Finite and above 0.
  - `rest_wavelength`: the wavelength at rest, in the same unit. Finite and above 0.
- **Result:** The velocity, in kilometres per second.
- **It fails when:** Fails with `InvalidInput` when a wavelength is not finite or is not above 0. Fails with `NoValue` when the result is too large.

### line_width_km_s

- **In plain words:** Gives the width of a line in km/s: C times width / wavelength. First order, for a width much smaller than the wavelength. Example: `line_width_km_s(1.0, 5000.0)` gives 59.958 km/s.
- **Call:** `line_width_km_s(width, wavelength)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `width`: the width of the line. Finite and at least 0.
  - `wavelength`: the wavelength of the line, in the unit of `width`. Finite and above 0.
- **Result:** The width of the line, in kilometres per second.
- **It fails when:** Fails with `InvalidInput` when `width` is not finite or is below 0, or when `wavelength` is not finite or is not above 0. Fails with `NoValue` when the result is too large.

### line_width_intrinsic

- **In plain words:** Removes the instrument width in quadrature from the observed width (same unit and kind). An instrument width above the observed one is an error. Example: `line_width_intrinsic(5.0, 3.0)` gives 4.
- **Call:** `line_width_intrinsic(observed_width, instrumental_width)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `observed_width`: the width that you measured. Finite and above 0.
  - `instrumental_width`: the width of the instrument, of the same kind and in the same unit. Finite and at least 0.
- **Result:** The width of the line without the instrument, in the unit of the inputs.
- **It fails when:** Fails with `InvalidInput` when `observed_width` is not above 0 or `instrumental_width` is below 0 or not finite. Fails with `NoValue` when the instrument width is more than the observed width.

### k_correction_power_law

- **In plain words:** Gives K = -2.5 (1 + alpha) log10(1 + z) in magnitudes for a power law L_nu proportional to nu^alpha, in the sense m = M + DM + K. For f_lambda proportional to lambda^beta, alpha = -2 - beta. Example: `k_correction_power_law(1.0, 0.0)` gives -0.7526.
- **Call:** `k_correction_power_law(redshift, spectral_index)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `redshift`: the redshift z. Finite and above -1.
  - `spectral_index`: the index alpha of the power law. Finite.
- **Result:** The K-correction, in magnitudes.
- **It fails when:** Fails with `InvalidInput` when `redshift` is not finite or is not above -1, or when `spectral_index` is not finite. Fails with `NoValue` when the result is not finite.

### log10_nu_l_nu

- **In plain words:** Gives log10 of nu L_nu in erg/s from the observed flux density in jansky, the observed wavelength in angstrom and the luminosity distance in parsec. The redshift cancels, so it is no argument. Example: `log10_nu_l_nu(1.0, 5000.0, 1.0e6)` adds 1 when the flux density grows by 10.
- **Call:** `log10_nu_l_nu(flux_density_jy, wavelength, luminosity_distance_pc)`. With `single = TRUE` the call rounds the input to single precision and calculates in single precision.
- **Inputs:**
  - `flux_density_jy`: the flux density, in jansky. Finite and above 0.
  - `wavelength`: the observed wavelength, in angstrom. Finite and above 0.
  - `luminosity_distance_pc`: the luminosity distance, in parsec. Finite and above 0.
- **Result:** The logarithm to base 10 of nu times L_nu, with L_nu in erg per second.
- **It fails when:** Fails with `InvalidInput` when an input is not finite or is not above 0. Fails with `NoValue` when the result is not finite.

## Settings

The settings are an object from `settings_new()`. Use `settings_from_file(path)`, `settings_from_env()`, `settings_from_process()`, `settings_get(s, key)`, `settings_set(s, key, value)`, `settings_set_named(s, key, name)`, `settings_apply_yaml(s, text)`, `settings_apply_env_text(s, text)`, `settings_apply_env_var(s, name, value)`, `settings_yaml(s)` (the written text), `settings_fingerprint(s)`, `settings_validate(s)`, `settings_describe(s)` and `settings_copy(s)`.

Each function that has a settings form in the library takes the argument `settings = NULL`. With it, name the other arguments; the selector arguments (curve, air set, convention) are not read, because the settings hold them. For example `dawes_limit(100, settings = s)`.

The layers, from the first to the last: the defaults, the file that the variable `RICEMATH_CONFIG` names, the variables `RICEMATH_ASTROOBS_*`, the calls of your program, and the settings argument of a call. The package does not look for a file in any folder. The C library reads the config text (`.yml` or `.env`); the package only reads the file and the variables. A call without the settings argument gives the same bits as before. A refused text stops with the error type of the package; the error holds the key and the line. The error has the fields `key` and `line`.

Under another name: `ab_magnitude_with`, `air_refractivity_with`, `air_wavelength_from_vacuum_with`, `dawes_limit_with`, `dust_extinction_coefficient_with`, `dust_extinction_magnitude_with`, `dust_extinction_ratio_with`, `flux_density_from_ab_with`, `flux_density_from_st_with`, `rayleigh_optical_depth_with`, `redshift_from_velocity_with`, `seeing_fwhm_fried_with`, `seeing_fwhm_power_with`, `st_magnitude_with`, `stellar_colour_excess_with`, `vacuum_wavelength_from_air_with`, `velocity_from_redshift_with`, `velocity_from_wavelength_with`. Each one is the plain function with the argument `settings`, for example `ab_magnitude(flux_density, settings = s)`.

## Settings metadata and uncertainty records

`astroobs_version()` returns the linked C library version. `settings_align()` returns the
settings block alignment in bytes, and `settings_key_count()` returns the number of keys.
`settings_info(index)` takes a zero-based index and returns `kind`, `default_value`, `min`,
`max`, `key`, `default_name`, `unit`, `citation`, `locator` and `text`, copied from the C record.
An out-of-range index raises `ricemath_error`.

`dust_extinction_magnitude_with_u(settings, wavelength_um, value, std_dev)` and
`stellar_colour_excess_with_u(settings, value, std_dev)` take one colour excess and its
standard deviation. They return a list with `value`, `std_dev` and the integer `note`.
`dust_extinction_magnitude_with_propagate(settings, wavelength_um, value, std_dev, corr = NULL)`
and `stellar_colour_excess_with_propagate(settings, value, std_dev, corr = NULL)` also return
`grad`, the derivative with respect to the colour excess. Each numeric argument is a
length-one double; `corr` is `NULL` or a length-one double for the 1 by 1 correlation matrix.
The wavelength is exact. A bad input raises `ricemath_error`; inspect `note` even on success
(0 means no note; the C header describes other codes).

These records include the independent uncertainty of `R_V` or the stellar-to-nebular factor
from the settings. They use explicit records because the package cannot create a new
independent atom in a caller-owned uncertain S3 class. The plain scalar settings forms
keep their names, for example `dust_extinction_magnitude(wavelength_um = 0.55,
colour_excess = 0.1, settings = s)` and `stellar_colour_excess(nebular_colour_excess = 1,
settings = s)`; the same `settings = s` convention applies to all 18 scalar settings forms
listed in the function sections above.

## Release notes

The newest release is first. The list shows what a user of R can see.

- **0.1.1**: first release of the R package.
  - It has all the functions of the library.
  - A refused input gives an R error that you can catch.

## Source

The source folder is [r](https://github.com/ricemath/ricemath-astro-obs/tree/main/r).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-astro-obs/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
