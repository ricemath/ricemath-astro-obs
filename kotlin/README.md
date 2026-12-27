# ricemath-astro-obs for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

This package calls the C library from Kotlin. It calculates airmass, refraction, brightness,
camera exposure and observing geometry. Angles are radians. Each call has a `Double` form and a
`Float` form. It is a thin layer over the [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md)
package: it does no calculation of its own, and it calls the C library only through the Java classes.
You can use named arguments, for example `airmassSpherical(zenith = 0.5, radiusRatio = 0.001)`.

## Install

Use a JDK 22 or later and a Kotlin compiler (`kotlinc`). The package is for the desktop and server
JVM with Java 22 or later. It does not run on Android.

Build it from the source folder:

1. Build the C library: `cargo build --release -p ricemath-astro-obs-capi`.
2. Compile the Java classes: `javac --release 22 -d classes $(find java/src/main/java -name '*.java')`.
3. Compile the Kotlin files: `kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/main/kotlin/com/ricemath/astroobs/kotlin/*.kt`.
4. Put the `classes` folder on the class path, with `kotlin-stdlib.jar` from your Kotlin compiler.
5. Start the JVM with `--enable-native-access=ALL-UNNAMED` and with
   `-Dricemath.astro-obs.lib=/absolute/path/to/libricemath_astro_obs_capi.so`, where the path is the
   C library that step 1 built in `target/release/`.

## Example

Save this as `Example.kt`:

```kotlin
import com.ricemath.astroobs.kotlin.AstroObsException
import com.ricemath.astroobs.kotlin.Measured
import com.ricemath.astroobs.kotlin.airmassPlaneParallel

fun main() {
    println("Airmass: " + airmassPlaneParallel(zenith = 0.0))
    val plain = airmassPlaneParallel(0.5)
    val measured = airmassPlaneParallel(Measured(0.5, 0.01))
    println("Plain:    $plain")
    println("Measured: ${measured.value()}")
    println("Std dev:  ${measured.stdDev() > 0.0}")
    try {
        airmassPlaneParallel(-1.0)
    } catch (error: AstroObsException) {
        println("${error.kind()}: ${error.field()}")
    }
}
```

Compile and run it on Linux, with the folder `classes` from the install steps:

```sh
kotlinc -jvm-target 22 -cp classes Example.kt -d example
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.astro-obs.lib=/absolute/path/libricemath_astro_obs_capi.so \
  -cp classes:example:/path/to/kotlin-stdlib.jar ExampleKt
```

On Windows use `;` between class path entries. The output is:

```text
Airmass: 1.0
Plain:    1.139493927324549
Measured: 1.139493927324549
Std dev:  true
INVALID_INPUT: zenith
```

## Errors

A call that gets a bad input throws `AstroObsException`. Read `kind()` for the kind of error
(`INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`), `field()` for the name of
the input, and `reason()` for the text. `argument()` is the zero-based position of the input in the C
signature, or -1 when there is none. Kotlin has no checked exceptions: a call that can fail does not
show it in its type, so catch `AstroObsException` where you want to handle it.

## Results with a standard deviation

A call that takes `Measured(value, stdDev)` inputs gives a `MeasuredResult`. The standard deviation
must be finite and not negative. Read `value()` and `stdDev()` for the result and its standard
deviation in the unit of the result. `warnings()` is the list of notes. A note has a `kind`, for
example `near_limit`, and the name of the input that caused it. When the result has no value,
`isAvailable()` is false, `unavailableReason()` tells why, and `value()` throws an
`AstroObsException`. A `...Propagate` call takes arrays of values and standard deviations, and an
optional correlation matrix.

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Settings

`Settings()` holds the options of the library, for example the curve of a dust model. Read a value
with `value(key)`, set one with `setNumber(key, number)` or `setName(key, name)`, and pass the
settings as the last argument of a call that takes them.

## Functions

The table has one line for each function. The `float` form and the uncertain form share the line of
the function. Angles are in radians. A function of the C library that this package does not have is
in `kotlin/not-in-this-package.tsv` with the reason.

<!-- BEGIN GENERATED FUNCTION TABLE -->
| Function | Forms | Inputs | Result |
| --- | --- | --- | --- |
| `airmassPlaneParallel` | double, float, uncertain | `zenith`: angle from straight overhead, in radians | The airmass |
| `airmassSpherical` | double, float, uncertain | `zenith`: angle from straight overhead, in radians; `radiusRatio`: planet radius divided by the height of the air shell | The airmass |
| `airmassExponential` | double, float, uncertain | `zenith`: angle from straight overhead, in radians; `radiusRatio`: planet radius divided by the scale height (the height over which the air density falls by a factor of e) | The airmass |
| `airmassYoungIrvine` | double, float | `zenith`: angle from straight overhead, in radians (true angle) | The airmass |
| `airmassHardie` | double, float | `zenith`: angle from straight overhead, in radians (apparent angle) | The airmass |
| `airmassRozenberg` | double, float | `zenith`: angle from straight overhead, in radians (apparent angle) | The airmass |
| `airmassKastenYoung` | double, float | `zenith`: angle from straight overhead, in radians (apparent angle) | The airmass |
| `airmassYoung` | double, float | `zenith`: angle from straight overhead, in radians (true angle) | The airmass |
| `airmassPickering` | double, float | `zenith`: angle from straight overhead, in radians (apparent angle) | The airmass |
| `refractionFromApparent` | double, float, uncertain | `apparentZenith`: seen zenith distance, in radians, from 0 to pi/2; `index`: refractive index of the air at the ground | The size of the bend, in radians |
| `refractionFromTrue` | double, float, uncertain | `trueZenith`: true zenith distance, in radians, from 0 to pi/2; `index`: refractive index of the air at the ground | The size of the bend, in radians |
| `differentialRefraction` | double, float, uncertain | `trueZenith`: in radians, from 0 to pi/2; `index1`: refractive index for the first colour; `index2`: refractive index for the second colour | The difference between the two bends, in radians |
| `refractionTanSeries` | double, float, uncertain | `apparentZenith`: in radians, at least 0 and less than pi/2; `a`: first coefficient, in radians; `b`: second coefficient, in radians | The size of the bend, in radians |
| `zenithDistance` | double, float, uncertain | `hourAngle`: how far the object is west of the north-south line in the sky, in radians; `declination`: the angle of the object north of the sky equator, in radians; `latitude`: the angle of the observer north of the Earth equator, in radians | The zenith distance, in radians, from 0 to pi |
| `parallacticAngle` | double, float, uncertain | `hourAngle`: how far the object is west of the north-south line in the sky, in radians; `declination`: the angle of the object north of the sky equator, in radians; `latitude`: the angle of the observer north of the Earth equator, in radians | The parallactic angle, in radians, from minus pi to pi |
| `hourAngleAtZenithDistance` | double, float, uncertain | `zenith`: wanted zenith distance, in radians; `declination`: the angle of the object north of the sky equator, in radians; `latitude`: the angle of the observer north of the Earth equator, in radians | The hour angle, in radians, from 0 to pi |
| `observedMagnitude` | double, float, uncertain | `magnitude`: brightness above the air, in magnitudes; `coefficient`: extinction in magnitudes for each unit of airmass; `airmass`: no unit | The magnitude seen from the ground, in magnitudes |
| `extraAtmosphericMagnitude` | double, float, uncertain | `magnitude`: measured brightness, in magnitudes; `coefficient`: extinction in magnitudes for each unit of airmass; `airmass`: no unit | The magnitude above the air, in magnitudes |
| `transmission` | double, float, uncertain | `opticalDepth`: how opaque the air is; `airmass`: no unit | A number from 0 to 1 |
| `extinctionFromOpticalDepth` | double, float, uncertain | `opticalDepth`: how opaque the air is | The extinction coefficient, in magnitudes for each unit of airmass |
| `opticalDepthFromExtinction` | double, float, uncertain | `coefficient`: extinction in magnitudes for each unit of airmass | The optical depth |
| `magnitudeFromFluxRatio` | double, float, uncertain | `ratio`: flux of the first source divided by flux of the second | The magnitude of the first source minus the magnitude of the second, in magnitudes |
| `fluxRatioFromMagnitude` | double, float, uncertain | `magnitudeDifference`: magnitude of the first source minus magnitude of the second, in magnitudes | The flux of the first source divided by the flux of the second |
| `magnitudeSum` | double, float, uncertain | `magnitude1`: in magnitudes; `magnitude2`: in magnitudes, in the same system | The magnitude of both sources together, in magnitudes |
| `distanceModulus` | double, float, uncertain | `distancePc`: distance in parsec (1 parsec is about 3.26 light years) | The distance modulus, in magnitudes |
| `distanceFromModulus` | double, float, uncertain | `modulus`: apparent magnitude minus absolute magnitude, in magnitudes | The distance, in parsec |
| `absoluteMagnitude` | double, float, uncertain | `magnitude`: apparent magnitude, in magnitudes; `distancePc`: distance in parsec | The absolute magnitude, in magnitudes |
| `magnitudePerPixel` | double, float, uncertain | `surfaceBrightness`: magnitudes for each square arcsecond; `pixelArea`: area of one pixel, in square arcseconds | The magnitude of one pixel, in magnitudes |
| `countRate` | double, float, uncertain | `magnitude`: of the source, in magnitudes; `zeroPoint`: the magnitude that gives 1 count in one time unit | The count rate, in counts for each time unit of the zero point |
| `abMagnitude` | double, float, uncertain, with settings | `fluxDensity`: flux density per unit of frequency, in jansky | The AB magnitude, in magnitudes |
| `fluxDensityFromAb` | double, float, uncertain, with settings | `magnitude`: AB magnitude | The flux density per unit of frequency, in jansky |
| `stMagnitude` | double, float, uncertain, with settings | `fluxDensity`: flux density per unit of wavelength, in erg per second per square centimetre per angstrom | The ST magnitude, in magnitudes |
| `fluxDensityFromSt` | double, float, uncertain, with settings | `magnitude`: ST magnitude | The flux density per unit of wavelength, in erg per second per square centimetre per angstrom |
| `fluxNuFromLambda` | double, float, uncertain | `fluxDensity`: per unit of wavelength, in erg per second per square centimetre per angstrom; `wavelength`: in angstrom | The flux density per unit of frequency, in jansky |
| `fluxLambdaFromNu` | double, float, uncertain | `fluxDensity`: per unit of frequency, in jansky; `wavelength`: in angstrom | The flux density per unit of wavelength, in erg per second per square centimetre per angstrom |
| `plateScale` | double, float, uncertain | `focalLength`: length of the telescope focus | Radians for each unit of length |
| `angularSize` | double, float, uncertain | `size`: length of the pixel or sensor, centred on the axis; `focalLength`: in the same unit as `size` | The angle, in radians |
| `sizeFromAngle` | double, float, uncertain | `angle`: in radians, at least 0 and less than pi; `focalLength`: above 0 | The length on the sensor, in the unit of `focalLength` |
| `focalPlaneAngle` | double, float, uncertain | `offset`: signed distance from the centre of the sensor; `focalLength`: in the same unit | The angle from the axis, in radians |
| `focalPlaneOffset` | double, float, uncertain | `angle`: in radians, between minus pi/2 and pi/2, not including the ends; `focalLength`: above 0 | The signed distance from the centre, in the unit of `focalLength` |
| `diffractionLimit` | double, float, uncertain | `wavelength`: of the light; `aperture`: diameter of the telescope opening, in the same unit as the wavelength | The radius of the first dark ring of the blur of a point, in radians |
| `dawesLimit` | double, float, uncertain, with settings | `aperture`: diameter of the telescope opening, in millimetres | The Dawes limit, the smallest angle between two stars that can just be told apart, in radians |
| `seeingFwhmFried` | double, float, uncertain, with settings | `wavelength`: of the light; `r0`: the Fried coherence length of the air at the wavelength | The full width at half maximum of the star image, in radians |
| `seeingFwhmPower` | double, float, uncertain, with settings | `fwhmRef`: star width measured at the reference wavelength, in radians; `wavelength`: the wavelength you want; `referenceWavelength`: the wavelength of the measurement | The star width at `wavelength`, in radians |
| `signalToNoise` | double, float, uncertain | `sourceRate`: electrons for each time unit from the whole source; `skyRate`: electrons for each pixel for each time unit from the sky; `darkRate`: electrons for each pixel for each time unit from the camera heat; `readNoise`: electrons (rms) for each pixel from the camera read-out; `pixels`: number of pixels in the aperture; `exposure`: time, in the time unit of the rates | The signal-to-noise ratio |
| `exposureTime` | double, float, uncertain | `snr`: wanted ratio; `sourceRate`: electrons for each time unit; `skyRate`: electrons for each pixel for each time unit from the sky; `darkRate`: electrons for each pixel for each time unit from the camera heat; `readNoise`: electrons (rms) for each pixel from the camera read-out; `pixels`: number of pixels in the aperture | The exposure time, in the time unit of the rates |
| `limitingSourceRate` | double, float, uncertain | `snr`: wanted ratio; `exposure`: time, in the time unit of the rates; `skyRate`: electrons for each pixel for each time unit from the sky; `darkRate`: electrons for each pixel for each time unit from the camera heat; `readNoise`: electrons (rms) for each pixel from the camera read-out; `pixels`: number of pixels in the aperture | The source rate, in electrons for each time unit from the whole source |
| `langleyFit` | double, float | `airmass`: a list of airmass values; `magnitude`: a list of measured magnitudes, one for each airmass value | A `LineFit` with a `slope` (the extinction, in magnitudes for each unit of airmass) and an `intercept` (the magnitude above the air) |
| `opticalDepthPowerLaw` | double, float, uncertain | none | - |
| `angstromExponent` | double, float, uncertain | none | - |
| `rayleighOpticalDepth` | double, float, uncertain, with settings | none | - |
| `zenithDistanceRate` | double, float, uncertain | none | - |
| `parallacticAngleRate` | double, float, uncertain | none | - |
| `surfaceBrightness` | double, float, uncertain | none | - |
| `apparentMagnitude` | double, float, uncertain | none | - |
| `magnitudeErrorFromSnr` | double, float, uncertain | none | - |
| `refractionShellFromApparent` | double, float, uncertain | none | - |
| `refractionShellFromTrue` | double, float, uncertain | none | - |
| `signalToNoiseCcd` | double, float, uncertain | none | - |
| `exposureTimeCcd` | double, float, uncertain | none | - |
| `limitingSourceRateCcd` | double, float, uncertain | none | - |
| `magnitudeTotal` | double, float | none | - |
| `version` | double | see the Java page of the same name | - |
| `errorKind` | double | see the Java page of the same name | - |
| `errorKindName` | double | see the Java page of the same name | - |
| `ozoneColumnFromDobson` | double, float, uncertain | none | - |
| `ozoneOpticalDepth` | double, float, uncertain | none | - |
| `ozoneCrossSectionInterpolated` | double, float | none | - |
| `ozoneOpticalDepthFromTable` | double, float | none | - |
| `ozoneExtinctionMagnitude` | double, float, uncertain | none | - |
| `dustExtinctionRatio` | double, with settings | none | - |
| `dustExtinctionCoefficient` | double, with settings | none | - |
| `dustExtinctionMagnitude` | double, with settings | none | - |
| `fluxCorrectedForExtinction` | double | none | - |
| `colourExcessFromLineRatio` | double | none | - |
| `stellarColourExcess` | double, with settings | none | - |
| `airRefractivity` | double, with settings | none | - |
| `airWavelengthFromVacuum` | double, with settings | none | - |
| `vacuumWavelengthFromAir` | double, with settings | none | - |
| `velocityFromRedshift` | double, with settings | none | - |
| `redshiftFromVelocity` | double, with settings | none | - |
| `velocityFromWavelength` | double, with settings | none | - |
| `lineWidthKmS` | double | none | - |
| `lineWidthIntrinsic` | double | none | - |
| `kCorrectionPowerLaw` | double | none | - |
| `log10NuLNu` | double | none | - |
| `airmassPlaneParallelPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `airmassSphericalPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `airmassExponentialPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `observedMagnitudePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `extraAtmosphericMagnitudePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `transmissionPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `extinctionFromOpticalDepthPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `opticalDepthFromExtinctionPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `opticalDepthPowerLawPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `angstromExponentPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `rayleighOpticalDepthPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `abMagnitudePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `fluxDensityFromAbPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `stMagnitudePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `fluxDensityFromStPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `fluxNuFromLambdaPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `fluxLambdaFromNuPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `zenithDistancePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `parallacticAnglePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `hourAngleAtZenithDistancePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `zenithDistanceRatePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `parallacticAngleRatePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `magnitudeFromFluxRatioPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `fluxRatioFromMagnitudePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `magnitudeSumPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `distanceModulusPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `distanceFromModulusPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `absoluteMagnitudePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `magnitudePerPixelPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `countRatePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `surfaceBrightnessPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `apparentMagnitudePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `magnitudeErrorFromSnrPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `ozoneColumnFromDobsonPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `ozoneOpticalDepthPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `ozoneExtinctionMagnitudePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `plateScalePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `angularSizePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `sizeFromAnglePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `focalPlaneAnglePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `focalPlaneOffsetPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `diffractionLimitPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `refractionFromApparentPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `refractionFromTruePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `differentialRefractionPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `refractionTanSeriesPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `refractionShellFromApparentPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `refractionShellFromTruePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `dawesLimitPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `seeingFwhmFriedPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `seeingFwhmPowerPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `signalToNoisePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `exposureTimePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `limitingSourceRatePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `signalToNoiseCcdPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `exposureTimeCcdPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `limitingSourceRateCcdPropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `dustExtinctionMagnitudePropagate` | uncertain (arrays) | see the Java page of the same name | - |
| `stellarColourExcessPropagate` | uncertain (arrays) | see the Java page of the same name | - |

## Function details

### airmassPlaneParallel

`fun airmassPlaneParallel(zenith: Double): Double`

**In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

### airmassSpherical

`fun airmassSpherical(zenith: Double, radiusRatio: Double): Double`

**In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

### airmassExponential

`fun airmassExponential(zenith: Double, radiusRatio: Double): Double`

**In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

### airmassYoungIrvine

`fun airmassYoungIrvine(zenith: Double): Double`

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

### airmassHardie

`fun airmassHardie(zenith: Double): Double`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

### airmassRozenberg

`fun airmassRozenberg(zenith: Double): Double`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

### airmassKastenYoung

`fun airmassKastenYoung(zenith: Double): Double`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

### airmassYoung

`fun airmassYoung(zenith: Double): Double`

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

### airmassPickering

`fun airmassPickering(zenith: Double): Double`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

### observedMagnitude

`fun observedMagnitude(magnitude: Double, coefficient: Double, airmass: Double): Double`

**In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

### extraAtmosphericMagnitude

`fun extraAtmosphericMagnitude(magnitude: Double, coefficient: Double, airmass: Double): Double`

**In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

### transmission

`fun transmission(opticalDepth: Double, airmass: Double): Double`

**In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

### extinctionFromOpticalDepth

`fun extinctionFromOpticalDepth(opticalDepth: Double): Double`

**In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

### opticalDepthFromExtinction

`fun opticalDepthFromExtinction(coefficient: Double): Double`

**In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

### langleyFit

`fun langleyFit(airmass: DoubleArray, magnitude: DoubleArray): LineFit`

**In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

### abMagnitude

`fun abMagnitude(fluxDensity: Double): Double`

**In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

### fluxDensityFromAb

`fun fluxDensityFromAb(magnitude: Double): Double`

**In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

### stMagnitude

`fun stMagnitude(fluxDensity: Double): Double`

**In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

### fluxDensityFromSt

`fun fluxDensityFromSt(magnitude: Double): Double`

**In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

### fluxNuFromLambda

`fun fluxNuFromLambda(fluxDensity: Double, wavelength: Double): Double`

**In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

### fluxLambdaFromNu

`fun fluxLambdaFromNu(fluxDensity: Double, wavelength: Double): Double`

**In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

### zenithDistance

`fun zenithDistance(hourAngle: Double, declination: Double, latitude: Double): Double`

**In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

### parallacticAngle

`fun parallacticAngle(hourAngle: Double, declination: Double, latitude: Double): Double`

**In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

### hourAngleAtZenithDistance

`fun hourAngleAtZenithDistance(zenith: Double, declination: Double, latitude: Double): Double`

**In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

### magnitudeFromFluxRatio

`fun magnitudeFromFluxRatio(ratio: Double): Double`

**In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

### fluxRatioFromMagnitude

`fun fluxRatioFromMagnitude(magnitudeDifference: Double): Double`

**In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

### magnitudeSum

`fun magnitudeSum(magnitude1: Double, magnitude2: Double): Double`

**In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

### distanceModulus

`fun distanceModulus(distancePc: Double): Double`

**In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

### distanceFromModulus

`fun distanceFromModulus(modulus: Double): Double`

**In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

### absoluteMagnitude

`fun absoluteMagnitude(magnitude: Double, distancePc: Double): Double`

**In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

### magnitudePerPixel

`fun magnitudePerPixel(surfaceBrightness: Double, pixelArea: Double): Double`

**In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

### countRate

`fun countRate(magnitude: Double, zeroPoint: Double): Double`

**In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

### plateScale

`fun plateScale(focalLength: Double): Double`

**In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

### angularSize

`fun angularSize(size: Double, focalLength: Double): Double`

**In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

### sizeFromAngle

`fun sizeFromAngle(angle: Double, focalLength: Double): Double`

**In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

### focalPlaneAngle

`fun focalPlaneAngle(offset: Double, focalLength: Double): Double`

**In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

### focalPlaneOffset

`fun focalPlaneOffset(angle: Double, focalLength: Double): Double`

**In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

### diffractionLimit

`fun diffractionLimit(wavelength: Double, aperture: Double): Double`

**In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

### refractionFromApparent

`fun refractionFromApparent(apparentZenith: Double, index: Double): Double`

**In plain words:** Tells you how much the air lifts a star, when you know where you see it.

### refractionFromTrue

`fun refractionFromTrue(trueZenith: Double, index: Double): Double`

**In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

### differentialRefraction

`fun differentialRefraction(trueZenith: Double, index1: Double, index2: Double): Double`

**In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

### refractionTanSeries

`fun refractionTanSeries(apparentZenith: Double, a: Double, b: Double): Double`

**In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

### signalToNoise

`fun signalToNoise(sourceRate: Double, skyRate: Double, darkRate: Double, readNoise: Double, pixels: Double, exposure: Double): Double`

**In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

### exposureTime

`fun exposureTime(snr: Double, sourceRate: Double, skyRate: Double, darkRate: Double, readNoise: Double, pixels: Double): Double`

**In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

### limitingSourceRate

`fun limitingSourceRate(snr: Double, exposure: Double, skyRate: Double, darkRate: Double, readNoise: Double, pixels: Double): Double`

**In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

### dawesLimit

`fun dawesLimit(aperture: Double): Double`

**In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

### seeingFwhmFried

`fun seeingFwhmFried(wavelength: Double, r0: Double): Double`

**In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

### seeingFwhmPower

`fun seeingFwhmPower(fwhmRef: Double, wavelength: Double, referenceWavelength: Double): Double`

**In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

### opticalDepthPowerLaw

`fun opticalDepthPowerLaw(tauRef: Double, wavelength: Double, wavelengthRef: Double, exponent: Double): Double`

**In plain words:** Scales an optical depth to another wavelength with a chosen exponent.

### angstromExponent

`fun angstromExponent(tau1: Double, wavelength1: Double, tau2: Double, wavelength2: Double): Double`

**In plain words:** Finds the wavelength exponent from two measured optical depths.

### rayleighOpticalDepth

`fun rayleighOpticalDepth(tauRef: Double, wavelength: Double, wavelengthRef: Double, pressure: Double, pressureRef: Double): Double`

**In plain words:** Scales molecular scattering with wavelength and air pressure.

### zenithDistanceRate

`fun zenithDistanceRate(hourAngle: Double, declination: Double, latitude: Double): Double`

**In plain words:** Finds how fast zenith distance changes as hour angle increases.

### parallacticAngleRate

`fun parallacticAngleRate(hourAngle: Double, declination: Double, latitude: Double): Double`

**In plain words:** Finds the field rotation rate as hour angle increases.

### magnitudeTotal

`fun magnitudeTotal(magnitudes: DoubleArray): Double`

**In plain words:** Combines the light of a list of sources into one magnitude.

### surfaceBrightness

`fun surfaceBrightness(magnitude: Double, pixelArea: Double): Double`

**In plain words:** Converts a pixel magnitude to brightness per unit area on the sky.

### apparentMagnitude

`fun apparentMagnitude(absolute: Double, distancePc: Double): Double`

**In plain words:** Finds how bright a source looks at a given distance, without extinction.

### magnitudeErrorFromSnr

`fun magnitudeErrorFromSnr(snr: Double): Double`

**In plain words:** Estimates the magnitude uncertainty from a signal-to-noise ratio.

### refractionShellFromApparent

`fun refractionShellFromApparent(apparentZenith: Double, index: Double, radiusRatio: Double): Double`

**In plain words:** Finds atmospheric bending through a spherical shell from the apparent position.

### refractionShellFromTrue

`fun refractionShellFromTrue(trueZenith: Double, index: Double, radiusRatio: Double): Double`

**In plain words:** Finds atmospheric bending through a spherical shell from the true position.

### signalToNoiseCcd

`fun signalToNoiseCcd(sourceRate: Double, skyRate: Double, darkRate: Double, readNoise: Double, digitizationNoise: Double, pixels: Double, skyPixels: Double, exposure: Double): Double`

**In plain words:** Predicts camera signal quality including digitization and sky-estimate noise.

### exposureTimeCcd

`fun exposureTimeCcd(snr: Double, sourceRate: Double, skyRate: Double, darkRate: Double, readNoise: Double, digitizationNoise: Double, pixels: Double, skyPixels: Double): Double`

**In plain words:** Finds an exposure for a chosen signal quality including digitization and sky-estimate noise.

### limitingSourceRateCcd

`fun limitingSourceRateCcd(snr: Double, exposure: Double, skyRate: Double, darkRate: Double, readNoise: Double, digitizationNoise: Double, pixels: Double, skyPixels: Double): Double`

**In plain words:** Finds the faintest source rate that reaches a chosen camera signal quality.

### ozoneColumnFromDobson

`fun ozoneColumnFromDobson(dobson: Double): Double`

**In plain words:** Changes an ozone column from Dobson units to molecules per square centimetre.

### ozoneOpticalDepth

`fun ozoneOpticalDepth(crossSection: Double, dobson: Double): Double`

**In plain words:** Gives the optical depth of ozone for one cross section and one column.

### ozoneCrossSectionInterpolated

`fun ozoneCrossSectionInterpolated(wavelengths: DoubleArray, crossSections: DoubleArray, wavelength: Double): Double`

**In plain words:** Reads a cross section from your table by linear interpolation. It does not extrapolate.

### ozoneOpticalDepthFromTable

`fun ozoneOpticalDepthFromTable(wavelengths: DoubleArray, crossSections: DoubleArray, wavelength: Double, dobson: Double): Double`

**In plain words:** Gives the ozone optical depth at a wavelength from your cross-section table.

### ozoneExtinctionMagnitude

`fun ozoneExtinctionMagnitude(opticalDepth: Double, airmass: Double): Double`

**In plain words:** Gives the ozone extinction in magnitudes for an optical depth and an airmass.

### dustExtinctionRatio

`fun dustExtinctionRatio(curve: Int, wavelengthUm: Double, rV: Double): Double`

**In plain words:** Calls the Rust function `dust_extinction_ratio` of the dust and spectrum conventions.

### dustExtinctionCoefficient

`fun dustExtinctionCoefficient(curve: Int, wavelengthUm: Double, rV: Double): Double`

**In plain words:** Calls the Rust function `dust_extinction_coefficient` of the dust and spectrum conventions.

### dustExtinctionMagnitude

`fun dustExtinctionMagnitude(curve: Int, wavelengthUm: Double, rV: Double, colourExcess: Double): Double`

**In plain words:** Calls the Rust function `dust_extinction_magnitude` of the dust and spectrum conventions.

### fluxCorrectedForExtinction

`fun fluxCorrectedForExtinction(flux: Double, extinctionMagnitude: Double): Double`

**In plain words:** Calls the Rust function `flux_corrected_for_extinction` of the dust and spectrum conventions.

### colourExcessFromLineRatio

`fun colourExcessFromLineRatio(observedRatio: Double, intrinsicRatio: Double, kNumerator: Double, kDenominator: Double): Double`

**In plain words:** Calls the Rust function `colour_excess_from_line_ratio` of the dust and spectrum conventions.

### stellarColourExcess

`fun stellarColourExcess(nebularColourExcess: Double, stellarToNebular: Double): Double`

**In plain words:** Calls the Rust function `stellar_colour_excess` of the dust and spectrum conventions.

### airRefractivity

`fun airRefractivity(set: Int, vacuumWavelength: Double): Double`

**In plain words:** Calls the Rust function `air_refractivity` of the dust and spectrum conventions.

### airWavelengthFromVacuum

`fun airWavelengthFromVacuum(set: Int, vacuumWavelength: Double): Double`

**In plain words:** Calls the Rust function `air_wavelength_from_vacuum` of the dust and spectrum conventions.

### vacuumWavelengthFromAir

`fun vacuumWavelengthFromAir(set: Int, airWavelength: Double): Double`

**In plain words:** Calls the Rust function `vacuum_wavelength_from_air` of the dust and spectrum conventions.

### velocityFromRedshift

`fun velocityFromRedshift(convention: Int, redshift: Double): Double`

**In plain words:** Calls the Rust function `velocity_from_redshift` of the dust and spectrum conventions.

### redshiftFromVelocity

`fun redshiftFromVelocity(convention: Int, velocityKmS: Double): Double`

**In plain words:** Calls the Rust function `redshift_from_velocity` of the dust and spectrum conventions.

### velocityFromWavelength

`fun velocityFromWavelength(convention: Int, wavelength: Double, restWavelength: Double): Double`

**In plain words:** Calls the Rust function `velocity_from_wavelength` of the dust and spectrum conventions.

### lineWidthKmS

`fun lineWidthKmS(width: Double, wavelength: Double): Double`

**In plain words:** Calls the Rust function `line_width_km_s` of the dust and spectrum conventions.

### lineWidthIntrinsic

`fun lineWidthIntrinsic(observedWidth: Double, instrumentalWidth: Double): Double`

**In plain words:** Calls the Rust function `line_width_intrinsic` of the dust and spectrum conventions.

### kCorrectionPowerLaw

`fun kCorrectionPowerLaw(redshift: Double, spectralIndex: Double): Double`

**In plain words:** Calls the Rust function `k_correction_power_law` of the dust and spectrum conventions.

### log10NuLNu

`fun log10NuLNu(fluxDensityJy: Double, wavelength: Double, luminosityDistancePc: Double): Double`

**In plain words:** Calls the Rust function `log10_nu_l_nu` of the dust and spectrum conventions.
<!-- END GENERATED FUNCTION TABLE -->

## Release notes

This is the first version of the Kotlin package. Build it from the source folder as the Install section says.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
