# ricemath-astro-obs for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

This library calculates airmass, refraction, brightness, camera exposure and observing geometry.
It calls the C library. Angles are radians. Both `double` and `float` are supported.
It needs Java 22 or later and has no third-party Java dependency.

The C library's generated `_ratio`, `_i64` and additional `_f32` forms are deferred:
the forms of this language come with its own task. Existing Java `double` and `float`
overloads remain available; the generated C forms are listed in
[the C number forms index](../docs/c-number-forms.tsv).

## Install

Use a JDK 22 or later.

Until the package is on Maven Central, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-astro-obs-capi`.
2. Compile the classes: `javac --release 22 -d classes $(find java/src/main/java -name '*.java')`.
3. Make the jar: `jar --create --file ricemath-astro-obs.jar -C classes .`.
4. Put the jar on your class path. Start the JVM with `-Dricemath.astro-obs.lib=/absolute/path/to/library`, where the path is the C library that step 1 built in `target/release/`.

When the package is on Maven Central, this command installs it. The jar holds the C library for each platform, so you install no C library.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-astro-obs</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle (Kotlin or Groovy, `implementation`):

```groovy
implementation("com.ricemath:ricemath-astro-obs:0.1.2")
```

Start the JVM with `--enable-native-access=ALL-UNNAMED`.

Platforms in the jar: Linux x86_64, Linux aarch64, macOS x86_64 (Intel), macOS aarch64 (Apple silicon)
and Windows x86_64. Each library is at `native/<os>-<arch>/<file>` in the jar, with os `linux`, `macos`
or `windows` and arch `x86_64` or `aarch64`.

To put the C library in the jar, copy it to `native/<os>-<arch>/` before the `jar --create` step.

The loader tries these locations in order:

1. The file set by `-Dricemath.astro-obs.lib=/absolute/path/to/library`.
2. The file set by `RICEMATH_ASTRO_OBS_LIB`.
3. The library in the jar at `/native/<os>-<arch>/<file>`. The loader writes it to a private temporary
   folder of the process, loads it, and removes it when the JVM ends.
4. `java.library.path`, then the operating system library path.

The filename is `libricemath_astro_obs_capi.so` on Linux,
`libricemath_astro_obs_capi.dylib` on macOS, or `ricemath_astro_obs_capi.dll` on Windows.
A platform that the jar does not hold gives an `UnsatisfiedLinkError` that names the platform
and the property `ricemath.astro-obs.lib`; the property `ricemath.astro-obs.platform` sets the platform name.

## Example

Save this as `Example.java`:

```java
import com.ricemath.astroobs.AstroObs;
import com.ricemath.astroobs.AstroObsException;

public final class Example {
    private Example() {}

    public static void main(String[] args) {
        System.out.println("Airmass: " + AstroObs.airmassPlaneParallel(0.0));
        try {
            AstroObs.airmassPlaneParallel(-1.0);
        } catch (AstroObsException error) {
            System.out.println(error.kind() + ": " + error.field());
        }
    }
}
```

Compile and run on Linux, with the path to your C library:

```sh
javac --release 22 -cp ricemath-astro-obs.jar Example.java
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.astro-obs.lib=/absolute/path/libricemath_astro_obs_capi.so \
  -cp ricemath-astro-obs.jar:. Example
```

On Windows use `;` between class path entries. The output is:

```text
Airmass: 1.0
INVALID_INPUT: zenith
```

## Errors and memory

Catch `AstroObsException` to read `kind()`, `field()` and `reason()`.
`argument()` is the zero-based position in the C signature, or -1 when absent.
`set()` tells which number fields are valid: bit 1 for `expected()`, bit 2 for `found()`,
bit 4 for `index()`, bit 8 for `expectedValue()` and bit 16 for `foundValue()`.
The count and index fields preserve unsigned C bits in Java `long` values;
use `Long.toUnsignedString` if you need their unsigned text.
The error kind is an enum: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`,
or `UNKNOWN_ERROR`. `OK` is used only by the decoding helper.
Calculation methods return values or throw; they do not return numeric status codes.
Null Java arrays raise `NullPointerException`.

Every call uses a confined arena and copies array inputs. The arena closes before
returning. Calls from different threads have separate outputs and error details.
Do not modify an input array while a call is copying it.
The loaded library remains available for the life of the JVM.

## Function forms

All calculation methods below are static methods of `AstroObs`.
Each `double` signature also has a `float` overload with the same name and inputs.
Slices take `double[]` or `float[]`. `langleyFit` returns a `LineFit` or `LineFitF32`
record with `slope()` and `intercept()` accessors.
All C header functions are callable; there are no omitted functions.
The current header declares no callbacks, so no callback interface is needed.

`version()` returns the C library version string.
`errorKind(int code)` returns the error kind enum for an existing C status.
`errorKindName(int code)` returns the C error name string.
These expose `rm_astroobs_version`, `rm_astroobs_error_kind` and
`rm_astroobs_error_kind_name` for C interoperability.

## Words to know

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

### airmassPlaneParallel

`double airmassPlaneParallel(double zenith)`

**In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. At least 0 and less than pi/2 (about 1.5708).

**Result:** The airmass. It has no unit. It is 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not a finite number, is below 0, or is pi/2 or more. Fails with `NoValue` when the result is too large for the number type.

**Method:** It returns 1 divided by the cosine of the zenith angle.

### airmassSpherical

`double airmassSpherical(double zenith, double radiusRatio)`

**In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including pi/2.
- `radius_ratio`: planet radius divided by the height of the air shell. It has no unit. It must be above 0 and at most the largest number of the type divided by 4. Use one length unit for both lengths.

**Result:** The airmass. It has no unit.

**It fails when:** Fails with `InvalidInput` when `zenith` or `radius_ratio` is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It finds the length of a straight line through a round shell of air and divides it by the shell height.

### airmassExponential

`double airmassExponential(double zenith, double radiusRatio)`

**In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including pi/2.
- `radius_ratio`: planet radius divided by the scale height (the height over which the air density falls by a factor of e). It has no unit. It must be above 0 and at most the largest number of the type divided by 4.

**Result:** The airmass. It has no unit. It is exactly 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` or `radius_ratio` is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It adds up the air density along the ray with a numerical integral.

### airmassYoungIrvine

`double airmassYoungIrvine(double zenith)`

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

**Inputs:**
- `zenith`: angle from straight overhead, in radians (true angle). From 0 to 80 degrees.

**Result:** The airmass. It has no unit. It is about 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It evaluates a published fit of the airmass for the zenith angle.

### airmassHardie

`double airmassHardie(double zenith)`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

**Inputs:**
- `zenith`: angle from straight overhead, in radians (apparent angle). From 0 to 85 degrees.

**Result:** The airmass. It has no unit. It is about 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It evaluates a published fit of the airmass for the zenith angle.

### airmassRozenberg

`double airmassRozenberg(double zenith)`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians (apparent angle). From 0 to 90 degrees.

**Result:** The airmass. It has no unit. It is about 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It evaluates a published fit of the airmass for the zenith angle.

### airmassKastenYoung

`double airmassKastenYoung(double zenith)`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians (apparent angle). From 0 to 90 degrees.

**Result:** The airmass. It has no unit. It is about 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It evaluates a published fit of the airmass for the zenith angle.

### airmassYoung

`double airmassYoung(double zenith)`

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians (true angle). From 0 to 90 degrees.

**Result:** The airmass. It has no unit. It is about 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It evaluates a published fit of the airmass for the zenith angle.

### airmassPickering

`double airmassPickering(double zenith)`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians (apparent angle). From 0 to 90 degrees.

**Result:** The airmass. It has no unit. It is about 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It evaluates a published fit of the airmass for the zenith angle.

## Extinction

Extinction is the loss of starlight in the air. It makes stars look fainter than they are.

### observedMagnitude

`double observedMagnitude(double magnitude, double coefficient, double airmass)`

**In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

**Inputs:**
- `magnitude`: brightness above the air, in magnitudes. Any finite number.
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
- `airmass`: no unit. Finite and at least 0.

**Result:** The magnitude seen from the ground, in magnitudes.

**It fails when:** Fails with `InvalidInput` when an input is not finite, or `airmass` is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It adds the coefficient times the airmass to the magnitude.

### extraAtmosphericMagnitude

`double extraAtmosphericMagnitude(double magnitude, double coefficient, double airmass)`

**In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

**Inputs:**
- `magnitude`: measured brightness, in magnitudes. Any finite number.
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
- `airmass`: no unit. Finite and at least 0.

**Result:** The magnitude above the air, in magnitudes.

**It fails when:** Fails with `InvalidInput` when an input is not finite, or `airmass` is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts the coefficient times the airmass from the magnitude.

### transmission

`double transmission(double opticalDepth, double airmass)`

`double transmission(double opticalDepth, double airmass)`

**In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

**Inputs:**
- `optical_depth`: how opaque the air is. No unit. Finite and at least 0.
- `airmass`: no unit. Finite and at least 0.

**Result:** A number from 0 to 1. It has no unit.

**It fails when:** Fails with `InvalidInput` when `optical_depth` or `airmass` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It returns e raised to minus the optical depth times the airmass.

### extinctionFromOpticalDepth

`double extinctionFromOpticalDepth(double opticalDepth)`

**In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

**Inputs:**
- `optical_depth`: how opaque the air is. No unit. Any finite number, also below 0.

**Result:** The extinction coefficient, in magnitudes for each unit of airmass.

**It fails when:** Fails with `InvalidInput` when `optical_depth` is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies the optical depth by 2.5 times the base-10 logarithm of e.

### opticalDepthFromExtinction

`double opticalDepthFromExtinction(double coefficient)`

**In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

**Inputs:**
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.

**Result:** The optical depth. It has no unit.

**It fails when:** Fails with `InvalidInput` when `coefficient` is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies the coefficient by 0.4 times the natural logarithm of 10.

### langleyFit

`LineFit langleyFit(double[] airmass, double[] magnitude)`

**In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

**Inputs:**
- `airmass`: a list of airmass values. No unit. Finite. At least 2 values. They must not all be equal.
- `magnitude`: a list of measured magnitudes, one for each airmass value. Finite. It must have the same length as `airmass`.

**Result:** A `LineFit` with a `slope` (the extinction, in magnitudes for each unit of airmass) and an `intercept` (the magnitude above the air).

**It fails when:** Fails with `InvalidInput` when the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. Fails with `NoValue` when all airmass values are equal or the result is not finite.

**Method:** It fits a straight line to the points with least squares.

## Flux density and magnitude systems

Flux density is the power of light that reaches you for each unit of area and each unit of colour. These functions change it into a magnitude and back.

### abMagnitude

`double abMagnitude(double fluxDensity)`

**In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

**Inputs:**
- `flux_density`: flux density per unit of frequency, in jansky. Finite and above 0.

**Result:** The AB magnitude, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.

### fluxDensityFromAb

`double fluxDensityFromAb(double magnitude)`

**In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

**Inputs:**
- `magnitude`: AB magnitude. Any finite number.

**Result:** The flux density per unit of frequency, in jansky.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of 0.4 times (8.90 minus the magnitude).

### stMagnitude

`double stMagnitude(double fluxDensity)`

**In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

**Inputs:**
- `flux_density`: flux density per unit of wavelength, in erg per second per square centimetre per angstrom. Finite and above 0.

**Result:** The ST magnitude, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.

### fluxDensityFromSt

`double fluxDensityFromSt(double magnitude)`

**In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

**Inputs:**
- `magnitude`: ST magnitude. Any finite number.

**Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).

### fluxNuFromLambda

`double fluxNuFromLambda(double fluxDensity, double wavelength)`

**In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

**Inputs:**
- `flux_density`: per unit of wavelength, in erg per second per square centimetre per angstrom. Any finite number, also below 0.
- `wavelength`: in angstrom. Finite and above 0.

**Result:** The flux density per unit of frequency, in jansky.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies by the wavelength squared and a fixed unit factor.

### fluxLambdaFromNu

`double fluxLambdaFromNu(double fluxDensity, double wavelength)`

**In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

**Inputs:**
- `flux_density`: per unit of frequency, in jansky. Any finite number, also below 0.
- `wavelength`: in angstrom. Finite and above 0.

**Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It divides by the wavelength squared and a fixed unit factor.

## Position of an object in the sky

These functions use the place of an object in the sky and the place of the observer on Earth. All angles are in radians.

### zenithDistance

`double zenithDistance(double hourAngle, double declination, double latitude)`

**In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

**Inputs:**
- `hour_angle`: how far the object is west of the north-south line in the sky, in radians. Finite. West is positive.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The zenith distance, in radians, from 0 to pi.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.

### parallacticAngle

`double parallacticAngle(double hourAngle, double declination, double latitude)`

**In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

**Inputs:**
- `hour_angle`: how far the object is west of the north-south line in the sky, in radians. Finite. West is positive.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The parallactic angle, in radians, from minus pi to pi.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the object is at the zenith, where the angle has no value, or when the result is not finite.

**Method:** It takes the arctangent of two parts of the direction of the zenith.

### hourAngleAtZenithDistance

`double hourAngleAtZenithDistance(double zenith, double declination, double latitude)`

**In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

**Inputs:**
- `zenith`: wanted zenith distance, in radians. From 0 to pi.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the object never reaches that zenith distance at this latitude.

**Method:** It solves the spherical law of cosines for the hour angle.

## Magnitudes and brightness

A magnitude is a number for brightness. A star that is 5 magnitudes lower is 100 times brighter.

### magnitudeFromFluxRatio

`double magnitudeFromFluxRatio(double ratio)`

**In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

**Inputs:**
- `ratio`: flux of the first source divided by flux of the second. No unit. Finite and above 0.

**Result:** The magnitude of the first source minus the magnitude of the second, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `ratio` is not finite or is 0 or below.

**Method:** It returns minus 2.5 times the base-10 logarithm of the ratio.

### fluxRatioFromMagnitude

`double fluxRatioFromMagnitude(double magnitudeDifference)`

**In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

**Inputs:**
- `magnitude_difference`: magnitude of the first source minus magnitude of the second, in magnitudes. Any finite number.

**Result:** The flux of the first source divided by the flux of the second. No unit.

**It fails when:** Fails with `InvalidInput` when `magnitude_difference` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of minus 0.4 times the difference.

### magnitudeSum

`double magnitudeSum(double magnitude1, double magnitude2)`

**In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

**Inputs:**
- `magnitude_1`: in magnitudes. Finite.
- `magnitude_2`: in magnitudes, in the same system. Finite.

**Result:** The magnitude of both sources together, in magnitudes.

**It fails when:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It adds the two fluxes and changes the sum back into a magnitude.

### distanceModulus

`double distanceModulus(double distancePc)`

**In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

**Inputs:**
- `distance_pc`: distance in parsec (1 parsec is about 3.26 light years). Finite and above 0.

**Result:** The distance modulus, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `distance_pc` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It returns 5 times the base-10 logarithm of the distance, minus 5.

### distanceFromModulus

`double distanceFromModulus(double modulus)`

**In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

**Inputs:**
- `modulus`: apparent magnitude minus absolute magnitude, in magnitudes. Finite.

**Result:** The distance, in parsec.

**It fails when:** Fails with `InvalidInput` when `modulus` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It returns 10 raised to the power of (modulus plus 5) divided by 5.

### absoluteMagnitude

`double absoluteMagnitude(double magnitude, double distancePc)`

**In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

**Inputs:**
- `magnitude`: apparent magnitude, in magnitudes. Finite.
- `distance_pc`: distance in parsec. Finite and above 0.

**Result:** The absolute magnitude, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts the distance modulus from the apparent magnitude.

### magnitudePerPixel

`double magnitudePerPixel(double surfaceBrightness, double pixelArea)`

**In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

**Inputs:**
- `surface_brightness`: magnitudes for each square arcsecond. Finite.
- `pixel_area`: area of one pixel, in square arcseconds. Finite and above 0.

**Result:** The magnitude of one pixel, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It adds 2.5 times the base-10 logarithm of the pixel area.

### countRate

`double countRate(double magnitude, double zeroPoint)`

**In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

**Inputs:**
- `magnitude`: of the source, in magnitudes. Finite.
- `zero_point`: the magnitude that gives 1 count in one time unit. Finite.

**Result:** The count rate, in counts for each time unit of the zero point.

**It fails when:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of 0.4 times (zero point minus magnitude).

## Telescope scale and optics

These functions link the length of your telescope to the angles in the picture.

### plateScale

`double plateScale(double focalLength)`

**In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

**Inputs:**
- `focal_length`: length of the telescope focus. Finite and above 0. The result uses the same unit.

**Result:** Radians for each unit of length.

**It fails when:** Fails with `InvalidInput` when `focal_length` is not finite or is 0 or below.

**Method:** It returns 1 divided by the focal length.

### angularSize

`double angularSize(double size, double focalLength)`

**In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

**Inputs:**
- `size`: length of the pixel or sensor, centred on the axis. Finite and at least 0.
- `focal_length`: in the same unit as `size`. Finite and above 0.

**Result:** The angle, in radians.

**It fails when:** Fails with `InvalidInput` when `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below.

**Method:** It returns 2 times the arctangent of the size divided by twice the focal length.

### sizeFromAngle

`double sizeFromAngle(double angle, double focalLength)`

**In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

**Inputs:**
- `angle`: in radians, at least 0 and less than pi.
- `focal_length`: above 0. The result uses its unit.

**Result:** The length on the sensor, in the unit of `focal_length`.

**It fails when:** Fails with `InvalidInput` when `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below.

**Method:** It returns 2 times the focal length times the tangent of half the angle.

### focalPlaneAngle

`double focalPlaneAngle(double offset, double focalLength)`

**In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

**Inputs:**
- `offset`: signed distance from the centre of the sensor. Any finite number.
- `focal_length`: in the same unit. Finite and above 0.

**Result:** The angle from the axis, in radians.

**It fails when:** Fails with `InvalidInput` when `offset` is not finite, or `focal_length` is not finite or is 0 or below.

**Method:** It returns the arctangent of the offset divided by the focal length.

### focalPlaneOffset

`double focalPlaneOffset(double angle, double focalLength)`

**In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

**Inputs:**
- `angle`: in radians, between minus pi/2 and pi/2, not including the ends.
- `focal_length`: above 0. The result uses its unit.

**Result:** The signed distance from the centre, in the unit of `focal_length`.

**It fails when:** Fails with `InvalidInput` when `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below.

**Method:** It returns the focal length times the tangent of the angle.

### diffractionLimit

`double diffractionLimit(double wavelength, double aperture)`

**In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

**Inputs:**
- `wavelength`: of the light. Finite and above 0.
- `aperture`: diameter of the telescope opening, in the same unit as the wavelength. Finite and above 0.

**Result:** The radius of the first dark ring of the blur of a point, in radians.

**It fails when:** Fails with `InvalidInput` when `wavelength` or `aperture` is not finite or is 0 or below.

**Method:** It returns 1.22 times the wavelength divided by the aperture.

## Refraction

Refraction bends light in the air. A star looks higher in the sky than it is.

### refractionFromApparent

`double refractionFromApparent(double apparentZenith, double index)`

**In plain words:** Tells you how much the air lifts a star, when you know where you see it.

**Inputs:**
- `apparent_zenith`: seen zenith distance, in radians, from 0 to pi/2.
- `index`: refractive index of the air at the ground. No unit. At least 1 (air is about 1.0003).

**Result:** The size of the bend, in radians.

**It fails when:** Fails with `InvalidInput` when `apparent_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite.

**Method:** It follows a ray through a flat layer of air with Snell's law.

### refractionFromTrue

`double refractionFromTrue(double trueZenith, double index)`

**In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

**Inputs:**
- `true_zenith`: true zenith distance, in radians, from 0 to pi/2.
- `index`: refractive index of the air at the ground. At least 1.

**Result:** The size of the bend, in radians.

**It fails when:** Fails with `InvalidInput` when `true_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite.

**Method:** It follows a ray through a flat layer of air with Snell's law.

### differentialRefraction

`double differentialRefraction(double trueZenith, double index1, double index2)`

**In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

**Inputs:**
- `true_zenith`: in radians, from 0 to pi/2.
- `index_1`: refractive index for the first colour. At least 1.
- `index_2`: refractive index for the second colour. At least 1.

**Result:** The difference between the two bends, in radians. It changes sign when you swap the colours.

**It fails when:** Fails with `InvalidInput` when `true_zenith` is outside its range, or an index is below 1 or not finite.

**Method:** It subtracts the two refraction values.

### refractionTanSeries

`double refractionTanSeries(double apparentZenith, double a, double b)`

**In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

**Inputs:**
- `apparent_zenith`: in radians, at least 0 and less than pi/2.
- `a`: first coefficient, in radians. Finite.
- `b`: second coefficient, in radians. Finite.

**Result:** The size of the bend, in radians.

**It fails when:** Fails with `InvalidInput` when `apparent_zenith` is outside its range, or `a` or `b` is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It returns a times the tangent of the zenith angle plus b times its cube.

## Signal and noise

Signal is the light of your target. Noise is the random change in your count. A higher ratio of the two gives a cleaner picture.

### signalToNoise

`double signalToNoise(double sourceRate, double skyRate, double darkRate, double readNoise, double pixels, double exposure)`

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

### exposureTime

`double exposureTime(double snr, double sourceRate, double skyRate, double darkRate, double readNoise, double pixels)`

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

### limitingSourceRate

`double limitingSourceRate(double snr, double exposure, double skyRate, double darkRate, double readNoise, double pixels)`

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


## Seeing and the Dawes limit

### dawesLimit

`double dawesLimit(double aperture)`

**In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

**Inputs:**
- `aperture`: diameter of the telescope opening, in millimetres. Finite and above 0.

**Result:** The Dawes limit, the smallest angle between two stars that can just be told apart, in radians. It is 116 divided by the aperture in millimetres, in arcseconds.

**It fails when:** Fails with `InvalidInput` when `aperture` is not finite or is 0 or below.

### seeingFwhmFried

`double seeingFwhmFried(double wavelength, double r0)`

**In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

**Inputs:**
- `wavelength`: of the light. Finite and above 0. Same length unit as `r0`.
- `r0`: the Fried coherence length of the air at the wavelength. Finite and above 0.

**Result:** The full width at half maximum of the star image, in radians. It is 0.98 times `wavelength` divided by `r0`.

**It fails when:** Fails with `InvalidInput` when `wavelength` or `r0` is not finite or is 0 or below.

### seeingFwhmPower

`double seeingFwhmPower(double fwhmRef, double wavelength, double referenceWavelength)`

**In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

**Inputs:**
- `fwhm_ref`: star width measured at the reference wavelength, in radians. Finite and above 0.
- `wavelength`: the wavelength you want. Finite and above 0. Same unit as `reference_wavelength`.
- `reference_wavelength`: the wavelength of the measurement. Finite and above 0.

**Result:** The star width at `wavelength`, in radians. It scales as the wavelength to the power minus one fifth.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is 0 or below.

## Further observing calculations

All numeric inputs below must be finite.

### opticalDepthPowerLaw

`double opticalDepthPowerLaw(double tauRef, double wavelength, double wavelengthRef, double exponent)`

**In plain words:** Scales an optical depth to another wavelength with a chosen exponent.

**Inputs and result:** `tauRef`: dimensionless reference optical depth, at least zero. `wavelength` and `wavelengthRef`: positive wavelengths in one unit. `exponent`: finite dimensionless power. Result: dimensionless optical depth.

### angstromExponent

`double angstromExponent(double tau1, double wavelength1, double tau2, double wavelength2)`

**In plain words:** Finds the wavelength exponent from two measured optical depths.

**Inputs and result:** `tau1` and `tau2`: positive dimensionless optical depths. `wavelength1` and `wavelength2`: positive wavelengths in one unit. Result: dimensionless exponent. Equal wavelengths have no result.

### rayleighOpticalDepth

`double rayleighOpticalDepth(double tauRef, double wavelength, double wavelengthRef, double pressure, double pressureRef)`

**In plain words:** Scales molecular scattering with wavelength and air pressure.

**Inputs and result:** `tauRef`: dimensionless reference depth, at least zero. `wavelength` and `wavelengthRef`: positive wavelengths in one unit. `pressure`: pressure, at least zero. `pressureRef`: positive reference pressure in the same unit. Result: dimensionless optical depth.

### zenithDistanceRate

`double zenithDistanceRate(double hourAngle, double declination, double latitude)`

**In plain words:** Finds how fast zenith distance changes as hour angle increases.

**Inputs and result:** `hourAngle`: finite westward hour angle in radians. `declination` and `latitude`: radians from -pi/2 to pi/2. Result: radians per radian of hour angle. Multiply by the hour angle rate for a rate per unit time. There is no result at the zenith or nadir.

### parallacticAngleRate

`double parallacticAngleRate(double hourAngle, double declination, double latitude)`

**In plain words:** Finds the field rotation rate as hour angle increases.

**Inputs and result:** `hourAngle`: finite westward hour angle in radians. `declination` and `latitude`: radians from -pi/2 to pi/2. Result: radians per radian of hour angle. Multiply by the hour angle rate for a rate per unit time. There is no result when the angle has no direction.

### magnitudeTotal

`double magnitudeTotal(double[] magnitudes)`

**In plain words:** Combines the light of a list of sources into one magnitude.

**Inputs and result:** `magnitudes`: a nonempty array of finite magnitudes. Result: combined magnitude in the same system.

### surfaceBrightness

`double surfaceBrightness(double magnitude, double pixelArea)`

**In plain words:** Converts a pixel magnitude to brightness per unit area on the sky.

**Inputs and result:** `magnitude`: finite pixel magnitude. `pixelArea`: positive area in your chosen solid-angle unit, such as square arcseconds. Result: magnitudes per that area unit.

### apparentMagnitude

`double apparentMagnitude(double absolute, double distancePc)`

**In plain words:** Finds how bright a source looks at a given distance, without extinction.

**Inputs and result:** `absolute`: finite absolute magnitude. `distancePc`: positive distance in parsecs. Result: apparent magnitude.

### magnitudeErrorFromSnr

`double magnitudeErrorFromSnr(double snr)`

**In plain words:** Estimates the magnitude uncertainty from a signal-to-noise ratio.

**Inputs and result:** `snr`: positive dimensionless signal-to-noise ratio. Result: uncertainty in magnitudes. This first-order estimate is for high ratios; low-ratio errors can be asymmetric.

### refractionShellFromApparent

`double refractionShellFromApparent(double apparentZenith, double index, double radiusRatio)`

**In plain words:** Finds atmospheric bending through a spherical shell from the apparent position.

**Inputs and result:** `apparentZenith`: angle in radians from 0 to pi/2. `index`: refractive index, at least 1. `radiusRatio`: planet radius divided by shell height, positive and no larger than one quarter of the floating type maximum. Result: true minus apparent zenith distance in radians. Some inputs give no outgoing ray.

### refractionShellFromTrue

`double refractionShellFromTrue(double trueZenith, double index, double radiusRatio)`

**In plain words:** Finds atmospheric bending through a spherical shell from the true position.

**Inputs and result:** `trueZenith`: angle in radians from 0 to pi/2. `index`: refractive index, at least 1. `radiusRatio`: planet radius divided by shell height, positive and no larger than one quarter of the floating type maximum. Result: true minus apparent zenith distance in radians.

### signalToNoiseCcd

`double signalToNoiseCcd(double sourceRate, double skyRate, double darkRate, double readNoise, double digitizationNoise, double pixels, double skyPixels, double exposure)`

**In plain words:** Predicts camera signal quality including digitization and sky-estimate noise.

**Inputs and result:** `sourceRate`: electrons per time unit, at least zero. `skyRate` and `darkRate`: electrons per pixel per time unit, at least zero. `readNoise` and `digitizationNoise`: electrons rms per pixel, at least zero. `pixels`: positive source aperture pixel count. `skyPixels`: positive sky-estimate pixel count. `exposure`: positive time in the rate time unit. Result: dimensionless signal-to-noise ratio.

### exposureTimeCcd

`double exposureTimeCcd(double snr, double sourceRate, double skyRate, double darkRate, double readNoise, double digitizationNoise, double pixels, double skyPixels)`

**In plain words:** Finds an exposure for a chosen signal quality including digitization and sky-estimate noise.

**Inputs and result:** `snr`: positive dimensionless target ratio. `sourceRate`: positive electrons per time unit. `skyRate` and `darkRate`: electrons per pixel per time unit, at least zero. `readNoise` and `digitizationNoise`: electrons rms per pixel, at least zero. `pixels` and `skyPixels`: positive source and sky-estimate pixel counts. Result: exposure in the rate time unit.

### limitingSourceRateCcd

`double limitingSourceRateCcd(double snr, double exposure, double skyRate, double darkRate, double readNoise, double digitizationNoise, double pixels, double skyPixels)`

**In plain words:** Finds the faintest source rate that reaches a chosen camera signal quality.

**Inputs and result:** `snr`: positive dimensionless target ratio. `exposure`: positive time in the rate time unit. `skyRate` and `darkRate`: electrons per pixel per time unit, at least zero. `readNoise` and `digitizationNoise`: electrons rms per pixel, at least zero. `pixels` and `skyPixels`: positive source and sky-estimate pixel counts. Result: electrons per time unit.

### ozoneColumnFromDobson

`double ozoneColumnFromDobson(double dobson)`

**In plain words:** Changes an ozone column from Dobson units to molecules per square centimetre.

**Inputs and result:** `dobson`: column in Dobson units. Finite, at least 0. Result: molecules per cm^2. There is also a `float` form of each method.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside the range above. Fails with kind `NoValue` when the result is not finite. A null array is an error too.

**Example:** `ozoneColumnFromDobson(1.0)` gives about `2.6867801e16`.

### ozoneOpticalDepth

`double ozoneOpticalDepth(double crossSection, double dobson)`

**In plain words:** Gives the optical depth of ozone for one cross section and one column.

**Inputs and result:** `crossSection`: cm^2 per molecule, finite, at least 0. `dobson`: column in Dobson units, finite, at least 0. Result: dimensionless. There is also a `float` form of each method.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside the range above. Fails with kind `NoValue` when the result is not finite. A null array is an error too.

**Example:** `ozoneOpticalDepth(3.0e-21, 300.0)` gives about `0.02418`.

### ozoneCrossSectionInterpolated

`double ozoneCrossSectionInterpolated(double[] wavelengths, double[] crossSections, double wavelength)`

**In plain words:** Reads a cross section from your table by linear interpolation. It does not extrapolate.

**Inputs and result:** `wavelengths`: at least 2 finite, strictly increasing values in one unit. `crossSections`: cm^2 per molecule, same length, finite, at least 0. `wavelength`: in the unit of the table, from the first to the last value. Result: cm^2 per molecule. There is also a `float` form of each method.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside the range above. Fails with kind `NoValue` when the result is not finite. A null array is an error too.

**Example:** `ozoneCrossSectionInterpolated(new double[]{500, 600}, new double[]{2e-21, 4e-21}, 550)` gives about `3e-21`.

### ozoneOpticalDepthFromTable

`double ozoneOpticalDepthFromTable(double[] wavelengths, double[] crossSections, double wavelength, double dobson)`

**In plain words:** Gives the ozone optical depth at a wavelength from your cross-section table.

**Inputs and result:** The table and `wavelength` as for `ozoneCrossSectionInterpolated`. `dobson`: column in Dobson units, finite, at least 0. Result: dimensionless. There is also a `float` form of each method.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside the range above. Fails with kind `NoValue` when the result is not finite. A null array is an error too.

**Example:** `ozoneOpticalDepthFromTable(new double[]{500, 600}, new double[]{2e-21, 4e-21}, 550, 300)` gives about `0.02418`.

### ozoneExtinctionMagnitude

`double ozoneExtinctionMagnitude(double opticalDepth, double airmass)`

**In plain words:** Gives the ozone extinction in magnitudes for an optical depth and an airmass.

**Inputs and result:** `opticalDepth`: dimensionless, finite, at least 0. `airmass`: finite, at least 1. Result: magnitudes. There is also a `float` form of each method.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside the range above. Fails with kind `NoValue` when the result is not finite. A null array is an error too.

**Example:** `ozoneExtinctionMagnitude(0.1, 2.0)` gives about `0.2171472409516259`.

### dustExtinctionRatio

`double dustExtinctionRatio(int curve, double wavelengthUm, double rV)`

**In plain words:** Calls the Rust function `dust_extinction_ratio` of the dust and spectrum conventions.

**Inputs and result:** `curve`: a whole number that picks the curve, the air set or the velocity convention (see `docs/c-api.md`). The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_dust_extinction_ratio`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### dustExtinctionCoefficient

`double dustExtinctionCoefficient(int curve, double wavelengthUm, double rV)`

**In plain words:** Calls the Rust function `dust_extinction_coefficient` of the dust and spectrum conventions.

**Inputs and result:** `curve`: a whole number that picks the curve, the air set or the velocity convention (see `docs/c-api.md`). The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_dust_extinction_coefficient`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### dustExtinctionMagnitude

`double dustExtinctionMagnitude(int curve, double wavelengthUm, double rV, double colourExcess)`

**In plain words:** Calls the Rust function `dust_extinction_magnitude` of the dust and spectrum conventions.

**Inputs and result:** `curve`: a whole number that picks the curve, the air set or the velocity convention (see `docs/c-api.md`). The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_dust_extinction_magnitude`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### fluxCorrectedForExtinction

`double fluxCorrectedForExtinction(double flux, double extinctionMagnitude)`

**In plain words:** Calls the Rust function `flux_corrected_for_extinction` of the dust and spectrum conventions.

**Inputs and result:** The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_flux_corrected_for_extinction`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### colourExcessFromLineRatio

`double colourExcessFromLineRatio(double observedRatio, double intrinsicRatio, double kNumerator, double kDenominator)`

**In plain words:** Calls the Rust function `colour_excess_from_line_ratio` of the dust and spectrum conventions.

**Inputs and result:** The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_colour_excess_from_line_ratio`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### stellarColourExcess

`double stellarColourExcess(double nebularColourExcess, double stellarToNebular)`

**In plain words:** Calls the Rust function `stellar_colour_excess` of the dust and spectrum conventions.

**Inputs and result:** The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_stellar_colour_excess`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### airRefractivity

`double airRefractivity(int set, double vacuumWavelength)`

**In plain words:** Calls the Rust function `air_refractivity` of the dust and spectrum conventions.

**Inputs and result:** `set`: a whole number that picks the curve, the air set or the velocity convention (see `docs/c-api.md`). The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_air_refractivity`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### airWavelengthFromVacuum

`double airWavelengthFromVacuum(int set, double vacuumWavelength)`

**In plain words:** Calls the Rust function `air_wavelength_from_vacuum` of the dust and spectrum conventions.

**Inputs and result:** `set`: a whole number that picks the curve, the air set or the velocity convention (see `docs/c-api.md`). The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_air_wavelength_from_vacuum`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### vacuumWavelengthFromAir

`double vacuumWavelengthFromAir(int set, double airWavelength)`

**In plain words:** Calls the Rust function `vacuum_wavelength_from_air` of the dust and spectrum conventions.

**Inputs and result:** `set`: a whole number that picks the curve, the air set or the velocity convention (see `docs/c-api.md`). The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_vacuum_wavelength_from_air`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### velocityFromRedshift

`double velocityFromRedshift(int convention, double redshift)`

**In plain words:** Calls the Rust function `velocity_from_redshift` of the dust and spectrum conventions.

**Inputs and result:** `convention`: a whole number that picks the curve, the air set or the velocity convention (see `docs/c-api.md`). The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_velocity_from_redshift`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### redshiftFromVelocity

`double redshiftFromVelocity(int convention, double velocityKmS)`

**In plain words:** Calls the Rust function `redshift_from_velocity` of the dust and spectrum conventions.

**Inputs and result:** `convention`: a whole number that picks the curve, the air set or the velocity convention (see `docs/c-api.md`). The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_redshift_from_velocity`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### velocityFromWavelength

`double velocityFromWavelength(int convention, double wavelength, double restWavelength)`

**In plain words:** Calls the Rust function `velocity_from_wavelength` of the dust and spectrum conventions.

**Inputs and result:** `convention`: a whole number that picks the curve, the air set or the velocity convention (see `docs/c-api.md`). The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_velocity_from_wavelength`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### lineWidthKmS

`double lineWidthKmS(double width, double wavelength)`

**In plain words:** Calls the Rust function `line_width_km_s` of the dust and spectrum conventions.

**Inputs and result:** The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_line_width_km_s`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### lineWidthIntrinsic

`double lineWidthIntrinsic(double observedWidth, double instrumentalWidth)`

**In plain words:** Calls the Rust function `line_width_intrinsic` of the dust and spectrum conventions.

**Inputs and result:** The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_line_width_intrinsic`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### kCorrectionPowerLaw

`double kCorrectionPowerLaw(double redshift, double spectralIndex)`

**In plain words:** Calls the Rust function `k_correction_power_law` of the dust and spectrum conventions.

**Inputs and result:** The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_k_correction_power_law`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

### log10NuLNu

`double log10NuLNu(double fluxDensityJy, double wavelength, double luminosityDistancePc)`

**In plain words:** Calls the Rust function `log10_nu_l_nu` of the dust and spectrum conventions.

**Inputs and result:** The other inputs are `double` numbers; units are in the C header comment of `rm_astroobs_log10_nu_l_nu`. Result: a `double`. There is no `float` form.

**It fails when:** Fails with `AstroObsException` of kind `InvalidInput`, with the name of the bad argument, when an input is outside its range or a selector is unknown. Fails with kind `NoValue` when the result is not finite.

## Uncertainty of a result

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md): when to use it, warnings, and unavailable outputs.

Each in-scope method also has a form that takes `Measured` inputs, a value with its standard
deviation, and returns a `MeasuredResult` with the value, its standard deviation, the gradient and
any warnings. Plain calls do not change: the `double` and `float` methods keep their signatures,
result bits and errors, and they need no new argument and no new dependency.

Save this as `Compare.java`:

```java
import com.ricemath.astroobs.AstroObs;
import com.ricemath.astroobs.Measured;
import com.ricemath.astroobs.MeasuredResult;

public final class Compare {
    private Compare() {}

    public static void main(String[] args) {
        double plain = AstroObs.airmassPlaneParallel(0.5);
        MeasuredResult measured = AstroObs.airmassPlaneParallel(new Measured(0.5, 0.01));
        System.out.println("Plain:    " + plain);
        System.out.println("Measured: " + measured.value());
        System.out.println("Std dev:  " + (measured.stdDev() > 0.0));
    }
}
```

The plain call gives a number. The measured call gives the same value and adds a standard deviation.
Compile and run it as in the first example. The output is:

```text
Plain:    1.139493927324549
Measured: 1.139493927324549
Std dev:  true
```

## Settings

The class `Settings` holds the settings: `new Settings()`, `Settings.fromFile(path)`, `Settings.fromEnvironment(map)`, `Settings.fromProcess()`, `get`, `set`, `setNamed`, `applyYaml`, `applyEnvText`, `applyEnvVar`, `yaml()` (the written text), `fingerprint()`, `validate()`, `describe()` and `copy()`.

Each function that has a settings form in the library has an overload with the settings as the last argument, for example `AstroObs.dawesLimit(100.0, settings)`. The overload takes only the numbers of the settings form: the selector (curve, air set, convention) comes from the settings.

The layers, from the first to the last: the defaults, the file that the variable `RICEMATH_CONFIG` names, the variables `RICEMATH_ASTROOBS_*`, the calls of your program, and the settings argument of a call. The package does not look for a file in any folder. The C library reads the config text (`.yml` or `.env`); the package only reads the file and the variables. A call without the settings argument gives the same bits as before. A refused text stops with the error type of the package; the error holds the key and the line. The error is an `AstroObsException`: `field()` is the key and `index()` is the line.

## Release notes

The Java binding provides the C observing functions in double and single precision,
array inputs, line-fit records and detailed exceptions through Java's Foreign Function and Memory API.

[Java source and examples](https://github.com/ricemath/ricemath-astro-obs/tree/main/java)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
