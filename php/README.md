# ricemath-astro-obs for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

This library calculates airmass, refraction, brightness, camera exposure and observing geometry.
It calls the C library with the FFI extension of PHP. Angles are radians.
It needs PHP 8.2 or later with `ext-ffi` and has no other package.

## Install

The package is not on a package index. Do these steps:

1. Copy the `php/` folder of this repository into your project.
2. Build the C library with cargo: `cargo build --release -p ricemath-astro-obs-capi`.
   This makes `target/release/libricemath_astro_obs_capi.so` (`.dylib` on macOS).
3. Tell Composer about the folder. In your `composer.json` add a path repository that points to the
   copied `php/` folder, and require the package `ricemath/astro-obs`.
4. Tell the package where the C library is. It looks in this order: the variable
   `RICEMATH_ASTRO_OBS_LIB`, the folder `php/lib/`, then the search path of the system.
   When it finds no library, the error text names each place that it tried.

The FFI extension must be on. On the command line, run `php -d ffi.enable=1 your-script.php`.
In a web server, the setting `ffi.enable` has the default `preload`: FFI works only in a preload
script. Set `ffi.enable=1` in `php.ini` when you trust all code of the server, or use a preload
script that loads the package. A web server can load the C library once at start and share it.

## Example

Save this as `example.php`:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\AstroObs\AstroObs;
use RiceMath\AstroObs\AstroObsException;
use RiceMath\AstroObs\Measured;

echo 'Airmass: ', AstroObs::airmassPlaneParallel(0.0), "\n";
try {
    AstroObs::airmassPlaneParallel(-1.0);
} catch (AstroObsException $error) {
    echo $error->kind->name, ': ', $error->field, "\n";
}
$result = AstroObs::airmassPlaneParallelU(new Measured(0.5, 0.01));
echo 'Measured: ', $result->value, "\n";
echo 'Std dev is positive: ', $result->stdDev > 0.0 ? 'yes' : 'no', "\n";
echo 'Note: ', $result->noteText, "\n";
```

Run it with the path to your C library:

```sh
RICEMATH_ASTRO_OBS_LIB=/absolute/path/libricemath_astro_obs_capi.so php -d ffi.enable=1 example.php
```

The output is:

```text
Airmass: 1
InvalidInput: zenith
Measured: 1.1394939273245
Std dev is positive: yes
Note: no report
```

## Errors

A call that the library refuses throws an `AstroObsException`. Read these properties:
`kind` (the enum `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`),
`field` (the name of the input), `reason` (the text), `argument` (the zero-based position of the
argument in the C call, or -1) and `statusCode`. The properties `set`, `expected`, `found`,
`index`, `expectedValue` and `foundValue` hold the other fields of the C error detail.
The bits of `set` say which of these are valid: 1 for `expected`, 2 for `found`, 4 for `index`,
8 for `expectedValue` and 16 for `foundValue`.
`InvalidInput` means that an input is outside its allowed range. `NoValue` means that the inputs are
valid, but no finite result exists. Calls return values or throw; they return no status code.

## A result with a standard deviation

A method with the ending `U` takes `Measured` inputs (a value and its standard deviation, in the
unit of the value) and returns a `MeasuredResult`. The ending `UF32` does the same in `float`.
`MeasuredResult` has `value`, `stdDev`, `note` and `noteText`. A call can succeed and still give a
note. `note` is 0 when there is no report. Otherwise `noteText` is `near_limit` (the result is close
to a limit of the formula) or `unavailable` (the library cannot give a standard deviation).
Read the note after each call. A method with the ending `Propagate` takes the arrays `values`,
`stdDevs` and a row-major `corr` matrix (or `null` for independent inputs), and returns a
`PropagateResult` with `value`, `stdDev`, `note` and `gradient`.
See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Settings

`Settings::create()` makes the settings with the default values. Methods that end in `With` take
the settings as the first argument. `settingsGet`, `settingsSet`, `settingsApplyYaml` and the other
`settings` methods change and read them.

## Function forms

All calculation methods are static methods of `AstroObs`. The ending `F32` is the `float` form.
Arrays are PHP lists. The methods `version`, `errorKind` and `errorKindName` give the library
version and the error names. All C functions have a method; none is left out.

## Functions

Each line lists the methods of one function. The `float` form (`F32`), the uncertain forms (`U`,
`UF32`, `Propagate`) and the settings form (`With`) share the line of the function.

<!-- BEGIN GENERATED FUNCTIONS -->
| Methods | Inputs | Result |
| --- | --- | --- |
| `airmassPlaneParallel`, `airmassPlaneParallelF32`, `airmassPlaneParallelU`, `airmassPlaneParallelPropagate` | `zenith` (angle from straight overhead, in radians) | dimensionless |
| `airmassSpherical`, `airmassSphericalF32`, `airmassSphericalU`, `airmassSphericalPropagate` | `zenith` (angle from straight overhead, in radians); `radius_ratio` (planet radius divided by the height of the air shell) | dimensionless |
| `airmassExponential`, `airmassExponentialF32`, `airmassExponentialU`, `airmassExponentialPropagate` | `zenith` (angle from straight overhead, in radians); `radius_ratio` (planet radius divided by the scale height (the height over which the air density falls by a factor of e)) | dimensionless |
| `airmassYoungIrvine`, `airmassYoungIrvineF32` | `zenith` (angle from straight overhead, in radians) | dimensionless |
| `airmassHardie`, `airmassHardieF32` | `zenith` (angle from straight overhead, in radians) | dimensionless |
| `airmassRozenberg`, `airmassRozenbergF32` | `zenith` (angle from straight overhead, in radians) | dimensionless |
| `airmassKastenYoung`, `airmassKastenYoungF32` | `zenith` (angle from straight overhead, in radians) | dimensionless |
| `airmassYoung`, `airmassYoungF32` | `zenith` (angle from straight overhead, in radians) | dimensionless |
| `airmassPickering`, `airmassPickeringF32` | `zenith` (angle from straight overhead, in radians) | dimensionless |
| `refractionFromApparent`, `refractionFromApparentF32`, `refractionFromApparentU`, `refractionFromApparentPropagate` | `apparent_zenith` (seen zenith distance, in radians, from 0 to pi/2); `index` (refractive index of the air at the ground) | radians |
| `refractionFromTrue`, `refractionFromTrueF32`, `refractionFromTrueU`, `refractionFromTruePropagate` | `true_zenith` (true zenith distance, in radians, from 0 to pi/2); `index` (refractive index of the air at the ground) | radians |
| `differentialRefraction`, `differentialRefractionF32`, `differentialRefractionU`, `differentialRefractionPropagate` | `true_zenith` (in radians, from 0 to pi/2); `index_1` (refractive index for the first colour); `index_2` (refractive index for the second colour) | radians |
| `refractionTanSeries`, `refractionTanSeriesF32`, `refractionTanSeriesU`, `refractionTanSeriesPropagate` | `apparent_zenith` (in radians, at least 0 and less than pi/2); `a` (first coefficient, in radians); `b` (second coefficient, in radians) | radians |
| `zenithDistance`, `zenithDistanceF32`, `zenithDistanceU`, `zenithDistancePropagate` | `hour_angle` (how far the object is west of the north-south line in the sky, in radians); `declination` (the angle of the object north of the sky equator, in radians); `latitude` (the angle of the observer north of the Earth equator, in radians) | radians |
| `parallacticAngle`, `parallacticAngleF32`, `parallacticAngleU`, `parallacticAnglePropagate` | `hour_angle` (how far the object is west of the north-south line in the sky, in radians); `declination` (the angle of the object north of the sky equator, in radians); `latitude` (the angle of the observer north of the Earth equator, in radians) | radians |
| `hourAngleAtZenithDistance`, `hourAngleAtZenithDistanceF32`, `hourAngleAtZenithDistanceU`, `hourAngleAtZenithDistancePropagate` | `zenith` (wanted zenith distance, in radians); `declination` (the angle of the object north of the sky equator, in radians); `latitude` (the angle of the observer north of the Earth equator, in radians) | radians |
| `observedMagnitude`, `observedMagnitudeF32`, `observedMagnitudeU`, `observedMagnitudePropagate` | `magnitude` (brightness above the air, in magnitudes); `coefficient` (extinction in magnitudes for each unit of airmass); `airmass` (no unit) | magnitudes |
| `extraAtmosphericMagnitude`, `extraAtmosphericMagnitudeF32`, `extraAtmosphericMagnitudeU`, `extraAtmosphericMagnitudePropagate` | `magnitude` (measured brightness, in magnitudes); `coefficient` (extinction in magnitudes for each unit of airmass); `airmass` (no unit) | magnitudes |
| `transmission`, `transmissionF32`, `transmissionU`, `transmissionPropagate` | `optical_depth` (how opaque the air is); `airmass` (no unit) | dimensionless |
| `extinctionFromOpticalDepth`, `extinctionFromOpticalDepthF32`, `extinctionFromOpticalDepthU`, `extinctionFromOpticalDepthPropagate` | `optical_depth` (how opaque the air is) | magnitudes per airmass |
| `opticalDepthFromExtinction`, `opticalDepthFromExtinctionF32`, `opticalDepthFromExtinctionU`, `opticalDepthFromExtinctionPropagate` | `coefficient` (extinction in magnitudes for each unit of airmass) | dimensionless |
| `magnitudeFromFluxRatio`, `magnitudeFromFluxRatioF32`, `magnitudeFromFluxRatioU`, `magnitudeFromFluxRatioPropagate` | `ratio` (flux of the first source divided by flux of the second) | magnitudes |
| `fluxRatioFromMagnitude`, `fluxRatioFromMagnitudeF32`, `fluxRatioFromMagnitudeU`, `fluxRatioFromMagnitudePropagate` | `magnitude_difference` (magnitude of the first source minus magnitude of the second, in magnitudes) | dimensionless |
| `magnitudeSum`, `magnitudeSumF32`, `magnitudeSumU`, `magnitudeSumPropagate` | `magnitude_1` (in magnitudes); `magnitude_2` (in magnitudes, in the same system) | magnitudes |
| `distanceModulus`, `distanceModulusF32`, `distanceModulusU`, `distanceModulusPropagate` | `distance_pc` (distance in parsec (1 parsec is about 3.26 light years)) | magnitudes |
| `distanceFromModulus`, `distanceFromModulusF32`, `distanceFromModulusU`, `distanceFromModulusPropagate` | `modulus` (apparent magnitude minus absolute magnitude, in magnitudes) | parsecs |
| `absoluteMagnitude`, `absoluteMagnitudeF32`, `absoluteMagnitudeU`, `absoluteMagnitudePropagate` | `magnitude` (apparent magnitude, in magnitudes); `distance_pc` (distance in parsec) | magnitudes |
| `magnitudePerPixel`, `magnitudePerPixelF32`, `magnitudePerPixelU`, `magnitudePerPixelPropagate` | `surface_brightness` (magnitudes for each square arcsecond); `pixel_area` (area of one pixel, in square arcseconds) | magnitudes (brightness and pixel area use the same solid-angle unit) |
| `countRate`, `countRateF32`, `countRateU`, `countRatePropagate` | `magnitude` (of the source, in magnitudes); `zero_point` (the magnitude that gives 1 count in one time unit) | counts per time unit of the zero point |
| `abMagnitude`, `abMagnitudeF32`, `abMagnitudeWith`, `abMagnitudeU`, `abMagnitudePropagate` | `flux_density` (flux density per unit of frequency, in jansky) | magnitudes (flux density in Jy) |
| `fluxDensityFromAb`, `fluxDensityFromAbF32`, `fluxDensityFromAbWith`, `fluxDensityFromAbU`, `fluxDensityFromAbPropagate` | `magnitude` (AB magnitude) | Jy |
| `stMagnitude`, `stMagnitudeF32`, `stMagnitudeWith`, `stMagnitudeU`, `stMagnitudePropagate` | `flux_density` (flux density per unit of wavelength, in erg per second per square centimetre per angstrom) | magnitudes (flux density in erg s^-1 cm^-2 A^-1) |
| `fluxDensityFromSt`, `fluxDensityFromStF32`, `fluxDensityFromStWith`, `fluxDensityFromStU`, `fluxDensityFromStPropagate` | `magnitude` (ST magnitude) | erg s^-1 cm^-2 A^-1 |
| `fluxNuFromLambda`, `fluxNuFromLambdaF32`, `fluxNuFromLambdaU`, `fluxNuFromLambdaPropagate` | `flux_density` (per unit of wavelength, in erg per second per square centimetre per angstrom); `wavelength` (in angstrom) | Jy (input in erg s^-1 cm^-2 A^-1, wavelength in angstrom) |
| `fluxLambdaFromNu`, `fluxLambdaFromNuF32`, `fluxLambdaFromNuU`, `fluxLambdaFromNuPropagate` | `flux_density` (per unit of frequency, in jansky); `wavelength` (in angstrom) | erg s^-1 cm^-2 A^-1 (input in Jy, wavelength in angstrom) |
| `plateScale`, `plateScaleF32`, `plateScaleU`, `plateScalePropagate` | `focal_length` (length of the telescope focus) | radians per length unit |
| `angularSize`, `angularSizeF32`, `angularSizeU`, `angularSizePropagate` | `size` (length of the pixel or sensor, centred on the axis); `focal_length` (in the same unit as `size`) | radians (size and focal length in the same unit) |
| `sizeFromAngle`, `sizeFromAngleF32`, `sizeFromAngleU`, `sizeFromAnglePropagate` | `angle` (in radians, at least 0 and less than pi); `focal_length` (above 0) | the focal length unit (angle in radians) |
| `focalPlaneAngle`, `focalPlaneAngleF32`, `focalPlaneAngleU`, `focalPlaneAnglePropagate` | `offset` (signed distance from the centre of the sensor); `focal_length` (in the same unit) | radians (offset and focal length in the same unit) |
| `focalPlaneOffset`, `focalPlaneOffsetF32`, `focalPlaneOffsetU`, `focalPlaneOffsetPropagate` | `angle` (in radians, between minus pi/2 and pi/2, not including the ends); `focal_length` (above 0) | the focal length unit (angle in radians) |
| `diffractionLimit`, `diffractionLimitF32`, `diffractionLimitU`, `diffractionLimitPropagate` | `wavelength` (of the light); `aperture` (diameter of the telescope opening, in the same unit as the wavelength) | radians (wavelength and aperture in the same unit) |
| `dawesLimit`, `dawesLimitF32`, `dawesLimitWith`, `dawesLimitU`, `dawesLimitPropagate` | `aperture` (diameter of the telescope opening, in millimetres) | radians (aperture in millimetres) |
| `seeingFwhmFried`, `seeingFwhmFriedF32`, `seeingFwhmFriedWith`, `seeingFwhmFriedU`, `seeingFwhmFriedPropagate` | `wavelength` (of the light); `r0` (the Fried coherence length of the air at the wavelength) | radians (wavelength and r0 in the same length unit) |
| `seeingFwhmPower`, `seeingFwhmPowerF32`, `seeingFwhmPowerWith`, `seeingFwhmPowerU`, `seeingFwhmPowerPropagate` | `fwhm_ref` (star width measured at the reference wavelength, in radians); `wavelength` (the wavelength you want); `reference_wavelength` (the wavelength of the measurement) | radians (reference FWHM in radians; the two wavelengths in the same length unit) |
| `signalToNoise`, `signalToNoiseF32`, `signalToNoiseU`, `signalToNoisePropagate` | `source_rate` (electrons for each time unit from the whole source); `sky_rate` (electrons for each pixel for each time unit from the sky); `dark_rate` (electrons for each pixel for each time unit from the camera heat); `read_noise` (electrons (rms) for each pixel from the camera read-out); `pixels` (number of pixels in the aperture); `exposure` (time, in the time unit of the rates) | dimensionless (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel, exposure in that time unit) |
| `exposureTime`, `exposureTimeF32`, `exposureTimeU`, `exposureTimePropagate` | `snr` (wanted ratio); `source_rate` (electrons for each time unit); `sky_rate` (electrons for each pixel for each time unit from the sky); `dark_rate` (electrons for each pixel for each time unit from the camera heat); `read_noise` (electrons (rms) for each pixel from the camera read-out); `pixels` (number of pixels in the aperture) | the rate time unit (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel) |
| `limitingSourceRate`, `limitingSourceRateF32`, `limitingSourceRateU`, `limitingSourceRatePropagate` | `snr` (wanted ratio); `exposure` (time, in the time unit of the rates); `sky_rate` (electrons for each pixel for each time unit from the sky); `dark_rate` (electrons for each pixel for each time unit from the camera heat); `read_noise` (electrons (rms) for each pixel from the camera read-out); `pixels` (number of pixels in the aperture) | electrons per exposure time unit (sky and dark rates per pixel, noise in electrons per pixel) |
| `langleyFit`, `langleyFitF32` | `airmass` (a list of airmass values); `magnitude` (a list of measured magnitudes, one for each airmass value) | magnitudes per airmass and magnitudes |
| `opticalDepthPowerLaw`, `opticalDepthPowerLawF32`, `opticalDepthPowerLawU`, `opticalDepthPowerLawPropagate` | `tau_ref` (optical depth at the reference color); `wavelength` (the color you want, in any length unit); `wavelength_ref` (the reference color, in the same unit); `exponent` (the Angstrom exponent) | dimensionless |
| `angstromExponent`, `angstromExponentF32`, `angstromExponentU`, `angstromExponentPropagate` | `tau_1` (optical depth at the first color); `wavelength_1` (the first color, in any length unit); `tau_2` (optical depth at the second color); `wavelength_2` (the second color, in the same unit) | dimensionless |
| `rayleighOpticalDepth`, `rayleighOpticalDepthF32`, `rayleighOpticalDepthWith`, `rayleighOpticalDepthU`, `rayleighOpticalDepthPropagate` | `tau_ref` (optical depth at the reference color and pressure); `wavelength` (the color you want, in any length unit); `wavelength_ref` (the reference color, in the same unit); `pressure` (the air pressure at your site, in any pressure unit); `pressure_ref` (the reference pressure, in the same unit) | dimensionless |
| `zenithDistanceRate`, `zenithDistanceRateF32`, `zenithDistanceRateU`, `zenithDistanceRatePropagate` | `hour_angle` (in radians); `declination` (in radians, from -pi/2 to pi/2); `latitude` (in radians, from -pi/2 to pi/2) | radians per radian of hour angle |
| `parallacticAngleRate`, `parallacticAngleRateF32`, `parallacticAngleRateU`, `parallacticAngleRatePropagate` | `hour_angle` (in radians); `declination` (in radians, from -pi/2 to pi/2); `latitude` (in radians, from -pi/2 to pi/2) | radians per radian of hour angle |
| `surfaceBrightness`, `surfaceBrightnessF32`, `surfaceBrightnessU`, `surfaceBrightnessPropagate` | `magnitude` (the magnitude of the light in one pixel); `pixel_area` (the area of one pixel, in square arcseconds) | magnitudes |
| `apparentMagnitude`, `apparentMagnitudeF32`, `apparentMagnitudeU`, `apparentMagnitudePropagate` | `absolute` (the absolute magnitude); `distance_pc` (the distance in parsecs) | magnitudes |
| `magnitudeErrorFromSnr`, `magnitudeErrorFromSnrF32`, `magnitudeErrorFromSnrU`, `magnitudeErrorFromSnrPropagate` | `snr` (the signal-to-noise ratio) | magnitudes |
| `refractionShellFromApparent`, `refractionShellFromApparentF32`, `refractionShellFromApparentU`, `refractionShellFromApparentPropagate` | `apparent_zenith` (the angle you see, in radians, from 0 to pi/2); `index` (the refractive index of the air); `radius_ratio` (the radius of the planet divided by the height of the air shell) | radians |
| `refractionShellFromTrue`, `refractionShellFromTrueF32`, `refractionShellFromTrueU`, `refractionShellFromTruePropagate` | `true_zenith` (the true angle, in radians, from 0 to pi/2); `index` (the refractive index of the air); `radius_ratio` (the radius of the planet divided by the height of the air shell) | radians |
| `signalToNoiseCcd`, `signalToNoiseCcdF32`, `signalToNoiseCcdU`, `signalToNoiseCcdPropagate` | `source_rate` (electrons for each time unit from the whole source); `sky_rate` (electrons for each pixel for each time unit from the sky); `dark_rate` (electrons for each pixel for each time unit from the camera heat); `read_noise` (electrons (rms) for each pixel from the camera read-out); `digitization_noise` (electrons (rms) for each pixel from rounding to whole counts); `pixels` (number of pixels in the aperture); `sky_pixels` (number of pixels used to measure the sky level); `exposure` (time, in the time unit of the rates) | dimensionless |
| `exposureTimeCcd`, `exposureTimeCcdF32`, `exposureTimeCcdU`, `exposureTimeCcdPropagate` | `snr` (wanted ratio); `source_rate` (electrons for each time unit from the whole source); `sky_rate` (electrons for each pixel for each time unit from the sky); `dark_rate` (electrons for each pixel for each time unit from the camera heat); `read_noise` (electrons (rms) for each pixel from the camera read-out); `digitization_noise` (electrons (rms) for each pixel from rounding to whole counts); `pixels` (number of pixels in the aperture); `sky_pixels` (number of pixels used to measure the sky level) | the rate time unit |
| `limitingSourceRateCcd`, `limitingSourceRateCcdF32`, `limitingSourceRateCcdU`, `limitingSourceRateCcdPropagate` | `snr` (wanted ratio); `exposure` (time, in the time unit of the rates); `sky_rate` (electrons for each pixel for each time unit from the sky); `dark_rate` (electrons for each pixel for each time unit from the camera heat); `read_noise` (electrons (rms) for each pixel from the camera read-out); `digitization_noise` (electrons (rms) for each pixel from rounding to whole counts); `pixels` (number of pixels in the aperture); `sky_pixels` (number of pixels used to measure the sky level) | electrons per time unit |
| `ozoneOpticalDepthFromTable`, `ozoneOpticalDepthFromTableF32` | `wavelengths` (the table wavelengths, as in `ozone_cross_section_interpolated`); `cross_sections` (the table cross sections, in square centimetres); `wavelength` (the wavelength you want, in the unit of the table); `dobson` (the ozone column, in Dobson units) | dimensionless (cross sections in cm^2 per molecule, ozone column in Dobson units) |
| `ozoneCrossSectionInterpolated`, `ozoneCrossSectionInterpolatedF32` | `wavelengths` (the table wavelengths, in one unit of your choice); `cross_sections` (the cross sections of the table, in square centimetres); `wavelength` (the wavelength you want, in the unit of the table) | cm^2 per molecule (wavelengths in any one unit, the same as the query) |
| `ozoneColumnFromDobson`, `ozoneColumnFromDobsonF32`, `ozoneColumnFromDobsonU`, `ozoneColumnFromDobsonPropagate` | `dobson` (the ozone column, in Dobson units) | molecules per cm^2 (column in Dobson units) |
| `ozoneOpticalDepth`, `ozoneOpticalDepthF32`, `ozoneOpticalDepthU`, `ozoneOpticalDepthPropagate` | `cross_section` (cross section of one ozone molecule, in square centimetres); `dobson` (the ozone column, in Dobson units) | dimensionless (cross section in cm^2 per molecule, column in Dobson units) |
| `ozoneExtinctionMagnitude`, `ozoneExtinctionMagnitudeF32`, `ozoneExtinctionMagnitudeU`, `ozoneExtinctionMagnitudePropagate` | `optical_depth` (the optical depth, with no unit); `airmass` (the airmass of the observation) | magnitudes |
| `magnitudeTotal`, `magnitudeTotalF32` | `magnitudes` (a list of magnitudes) | Combined magnitude in magnitudes |
| `dustExtinctionRatio`, `dustExtinctionRatioWith` | `curve`; `wavelength_um`; `r_v` | dimensionless (wavelength in micrometre) |
| `dustExtinctionCoefficient`, `dustExtinctionCoefficientWith` | `curve`; `wavelength_um`; `r_v` | dimensionless (wavelength in micrometre) |
| `dustExtinctionMagnitude`, `dustExtinctionMagnitudeWith` | `curve`; `wavelength_um`; `r_v`; `colour_excess` | magnitudes (wavelength in micrometre) |
| `fluxCorrectedForExtinction` | `flux`; `extinction_magnitude` | the unit of the flux |
| `colourExcessFromLineRatio` | `observed_ratio`; `intrinsic_ratio`; `k_numerator`; `k_denominator` | magnitudes |
| `stellarColourExcess`, `stellarColourExcessWith` | `nebular_colour_excess`; `stellar_to_nebular` | magnitudes |
| `airRefractivity`, `airRefractivityWith` | `set`; `vacuum_wavelength` | dimensionless (vacuum wavelength in angstrom) |
| `airWavelengthFromVacuum`, `airWavelengthFromVacuumWith` | `set`; `vacuum_wavelength` | angstrom |
| `vacuumWavelengthFromAir`, `vacuumWavelengthFromAirWith` | `set`; `air_wavelength` | angstrom |
| `velocityFromRedshift`, `velocityFromRedshiftWith` | `convention`; `redshift` | km/s |
| `redshiftFromVelocity`, `redshiftFromVelocityWith` | `convention`; `velocity_km_s` | dimensionless |
| `velocityFromWavelength`, `velocityFromWavelengthWith` | `convention`; `wavelength`; `rest_wavelength` | km/s (wavelengths in angstrom) |
| `lineWidthKmS` | `width`; `wavelength` | km/s (width and wavelength in one unit) |
| `lineWidthIntrinsic` | `observed_width`; `instrumental_width` | the unit of the widths |
| `kCorrectionPowerLaw` | `redshift`; `spectral_index` | magnitudes |
| `log10NuLNu` | `flux_density_jy`; `wavelength`; `luminosity_distance_pc` | the log10 of nu L_nu in erg/s (flux density in Jy, wavelength in angstrom, distance in parsec) |
| `errorKind` | `code` | see the C header |
| `errorKindName` | `code` | see the C header |
| `version` | none | see the C header |
| `settingsSize` | none | Generated by python3 -I tools/gen_capi.py. Do not edit by hand |
| `settingsAlign` | none | see the C header |
| `settingsKeyCount` | none | see the C header |
| `settingsDefault` | none | see the C header |
| `settingsGet` | `key` | see the C header |
| `settingsSet` | `key`; `value` | see the C header |
| `settingsSetNamed` | `key`; `name` | see the C header |
| `settingsGetNamed` | `key` | see the C header |
| `settingsApplyYaml` | `text` | Applies `.yml` config text (section `astroobs`) |
| `settingsApplyEnvText` | `text` | Applies `.env` config text (`RICEMATH_ASTROOBS_*` lines) |
| `settingsApplyEnvVar` | `name`; `value` | see the C header |
| `settingsWriteYaml` | none | see the C header |
| `settingsFingerprint` | none | see the C header |
| `settingsValidate` | none | see the C header |
| `settingsInfo` | `index` | see the C header |
| `noteText` | `note` | Static text of the kind of a note: "no report", "near_limit", "unavailable" or "unknown" |
| `airmassPlaneParallelF32U` | `zenith` | see the C header |
| `airmassSphericalF32U` | `zenith`; `radius_ratio` | see the C header |
| `airmassExponentialF32U` | `zenith`; `radius_ratio` | see the C header |
| `observedMagnitudeF32U` | `magnitude`; `coefficient`; `airmass` | see the C header |
| `extraAtmosphericMagnitudeF32U` | `magnitude`; `coefficient`; `airmass` | see the C header |
| `transmissionF32U` | `optical_depth`; `airmass` | see the C header |
| `extinctionFromOpticalDepthF32U` | `optical_depth` | see the C header |
| `opticalDepthFromExtinctionF32U` | `coefficient` | see the C header |
| `opticalDepthPowerLawF32U` | `tau_ref`; `wavelength`; `wavelength_ref`; `exponent` | see the C header |
| `angstromExponentF32U` | `tau_1`; `wavelength_1`; `tau_2`; `wavelength_2` | see the C header |
| `rayleighOpticalDepthF32U` | `tau_ref`; `wavelength`; `wavelength_ref`; `pressure`; `pressure_ref` | see the C header |
| `abMagnitudeF32U` | `flux_density` | see the C header |
| `fluxDensityFromAbF32U` | `magnitude` | see the C header |
| `stMagnitudeF32U` | `flux_density` | see the C header |
| `fluxDensityFromStF32U` | `magnitude` | see the C header |
| `fluxNuFromLambdaF32U` | `flux_density`; `wavelength` | see the C header |
| `fluxLambdaFromNuF32U` | `flux_density`; `wavelength` | see the C header |
| `zenithDistanceF32U` | `hour_angle`; `declination`; `latitude` | see the C header |
| `parallacticAngleF32U` | `hour_angle`; `declination`; `latitude` | see the C header |
| `hourAngleAtZenithDistanceF32U` | `zenith`; `declination`; `latitude` | see the C header |
| `zenithDistanceRateF32U` | `hour_angle`; `declination`; `latitude` | see the C header |
| `parallacticAngleRateF32U` | `hour_angle`; `declination`; `latitude` | see the C header |
| `magnitudeFromFluxRatioF32U` | `ratio` | see the C header |
| `fluxRatioFromMagnitudeF32U` | `magnitude_difference` | see the C header |
| `magnitudeSumF32U` | `magnitude_1`; `magnitude_2` | see the C header |
| `distanceModulusF32U` | `distance_pc` | see the C header |
| `distanceFromModulusF32U` | `modulus` | see the C header |
| `absoluteMagnitudeF32U` | `magnitude`; `distance_pc` | see the C header |
| `magnitudePerPixelF32U` | `surface_brightness`; `pixel_area` | see the C header |
| `countRateF32U` | `magnitude`; `zero_point` | see the C header |
| `surfaceBrightnessF32U` | `magnitude`; `pixel_area` | see the C header |
| `apparentMagnitudeF32U` | `absolute`; `distance_pc` | see the C header |
| `magnitudeErrorFromSnrF32U` | `snr` | see the C header |
| `ozoneColumnFromDobsonF32U` | `dobson` | see the C header |
| `ozoneOpticalDepthF32U` | `cross_section`; `dobson` | see the C header |
| `ozoneExtinctionMagnitudeF32U` | `optical_depth`; `airmass` | see the C header |
| `plateScaleF32U` | `focal_length` | see the C header |
| `angularSizeF32U` | `size`; `focal_length` | see the C header |
| `sizeFromAngleF32U` | `angle`; `focal_length` | see the C header |
| `focalPlaneAngleF32U` | `offset`; `focal_length` | see the C header |
| `focalPlaneOffsetF32U` | `angle`; `focal_length` | see the C header |
| `diffractionLimitF32U` | `wavelength`; `aperture` | see the C header |
| `refractionFromApparentF32U` | `apparent_zenith`; `index` | see the C header |
| `refractionFromTrueF32U` | `true_zenith`; `index` | see the C header |
| `differentialRefractionF32U` | `true_zenith`; `index_1`; `index_2` | see the C header |
| `refractionTanSeriesF32U` | `apparent_zenith`; `a`; `b` | see the C header |
| `refractionShellFromApparentF32U` | `apparent_zenith`; `index`; `radius_ratio` | see the C header |
| `refractionShellFromTrueF32U` | `true_zenith`; `index`; `radius_ratio` | see the C header |
| `dawesLimitF32U` | `aperture` | see the C header |
| `seeingFwhmFriedF32U` | `wavelength`; `r0` | see the C header |
| `seeingFwhmPowerF32U` | `fwhm_ref`; `wavelength`; `reference_wavelength` | see the C header |
| `signalToNoiseF32U` | `source_rate`; `sky_rate`; `dark_rate`; `read_noise`; `pixels`; `exposure` | see the C header |
| `exposureTimeF32U` | `snr`; `source_rate`; `sky_rate`; `dark_rate`; `read_noise`; `pixels` | see the C header |
| `limitingSourceRateF32U` | `snr`; `exposure`; `sky_rate`; `dark_rate`; `read_noise`; `pixels` | see the C header |
| `signalToNoiseCcdF32U` | `source_rate`; `sky_rate`; `dark_rate`; `read_noise`; `digitization_noise`; `pixels`; `sky_pixels`; `exposure` | see the C header |
| `exposureTimeCcdF32U` | `snr`; `source_rate`; `sky_rate`; `dark_rate`; `read_noise`; `digitization_noise`; `pixels`; `sky_pixels` | see the C header |
| `limitingSourceRateCcdF32U` | `snr`; `exposure`; `sky_rate`; `dark_rate`; `read_noise`; `digitization_noise`; `pixels`; `sky_pixels` | see the C header |
| `dustExtinctionMagnitudeWithU`, `dustExtinctionMagnitudeWithPropagate` | `wavelength_um`; `colour_excess` | see the C header |
| `stellarColourExcessWithU`, `stellarColourExcessWithPropagate` | `nebular_colour_excess` | see the C header |

## Function details

### airmassHardie

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

### airmassKastenYoung

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

### airmassPickering

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

### airmassPlaneParallel

**In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

### airmassRozenberg

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

### airmassSpherical

**In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

### airmassYoung

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

### airmassYoungIrvine

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

### airmassExponential

**In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

### extinctionFromOpticalDepth

**In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

### extraAtmosphericMagnitude

**In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

### langleyFit

**In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

### observedMagnitude

**In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

### opticalDepthFromExtinction

**In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

### transmission

**In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

### abMagnitude

**In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

### fluxDensityFromAb

**In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

### fluxDensityFromSt

**In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

### fluxLambdaFromNu

**In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

### fluxNuFromLambda

**In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

### stMagnitude

**In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

### hourAngleAtZenithDistance

**In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

### parallacticAngle

**In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

### zenithDistance

**In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

### absoluteMagnitude

**In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

### countRate

**In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

### distanceFromModulus

**In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

### distanceModulus

**In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

### fluxRatioFromMagnitude

**In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

### magnitudeFromFluxRatio

**In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

### magnitudePerPixel

**In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

### magnitudeSum

**In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

### angularSize

**In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

### diffractionLimit

**In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

### focalPlaneAngle

**In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

### focalPlaneOffset

**In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

### plateScale

**In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

### sizeFromAngle

**In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

### differentialRefraction

**In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

### refractionFromApparent

**In plain words:** Tells you how much the air lifts a star, when you know where you see it.

### refractionFromTrue

**In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

### refractionTanSeries

**In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

### dawesLimit

**In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

### seeingFwhmFried

**In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

### seeingFwhmPower

**In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

### exposureTime

**In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

### limitingSourceRate

**In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

### signalToNoise

**In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

<!-- END GENERATED FUNCTIONS -->

## Release notes

The PHP package gives the C observing functions in `double` and `float`, array inputs, results with
a standard deviation, settings, and detailed exceptions, through the FFI extension of PHP.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
