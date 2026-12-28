# ricemath-astro-obs for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

This library calculates airmass, refraction, brightness, camera exposure and observing geometry.
A Visual Basic (VB.NET) program calls it through the C# assembly `RiceMath.AstroObs`. Angles are radians.
Both `Double` and `Single` are supported.
It needs .NET 10 or later. It is for VB.NET only. VBA in Office is not covered; for Excel, read the [Excel page](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md).

## Install

There is no separate Visual Basic package. Build the source and use the C# project:

1. Build the C library: `cargo build --release -p ricemath-astro-obs-capi`.
2. Add a project reference to `csharp/src/RiceMath.AstroObs.csproj` in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/csharp/src/RiceMath.AstroObs.csproj" />
</ItemGroup>
```

3. Set the environment variable `RICEMATH_ASTRO_OBS_LIB` to the full path of the C library that step 1 built. It is in `target/release/`.

## Example

Save this as `Program.vb` in a project that has the reference:

```vb
Imports RiceMath.AstroObs

Module Program
    Sub Main()
        Console.WriteLine("Airmass: " & AstroObsLib.AirmassPlaneParallel(0.0))
        Try
            AstroObsLib.AirmassPlaneParallel(-1.0)
        Catch ex As AstroObsException
            Console.WriteLine(ex.Kind.ToString() & ": " & ex.Field)
        End Try
    End Sub
End Module
```

Run it with the path of your C library:

```sh
RICEMATH_ASTRO_OBS_LIB=/absolute/path/libricemath_astro_obs_capi.so dotnet run
```

The output is:

```text
Airmass: 1
InvalidInput: zenith
```

## Errors

A call that the C library rejects throws `AstroObsException`. Read these properties:

- `Kind`: the error kind, as the enum `AstroObsErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `Unavailable` or `InvalidLength`.
- `Field`: the name of the input that failed, and `Reason`: the cause in plain words.
- `Argument`: the zero-based position of the argument in the C signature, or -1 when none.

The process goes on after an exception, and the next call works.

## Numbers with an uncertainty

Give one `Measured` (a value and its standard deviation, in the unit of the value) for each input, in the order of the plain function. The function has the same name and returns a `MeasuredResult`. `Measured.Exact(x)` is an input with a standard deviation of 0.

```vb
Dim result As MeasuredResult = AstroObsLib.AirmassSpherical(New Measured(1.2, 0.01), Measured.Exact(758.0))
Console.WriteLine(result.Value & " +/- " & result.StdDev)
```

- `Value`, `StdDev`, `Gradient` (the partial derivatives in the order of the inputs) and `Warnings` are properties of the result.
- A warning `near_limit` means that the value plus or minus 2 standard deviations leaves the range of an input. You get the full result and a warning that names the input.
- A `Measured` with a standard deviation that is negative, infinite or NaN throws `AstroObsException` of kind `InvalidInput` with the field `std_dev`.
- The `Single` functions have no measured form.

## Function table

Each function is a shared function of the class `AstroObsLib`. Each `Double` function also has a `Single` function with the same name.
An array input is a `Double()` or `Single()`.

| Function | Call in Visual Basic |
| --- | --- |
| `AirmassPlaneParallel` | `Function AirmassPlaneParallel(zenith As Double) As Double` |
| `AirmassSpherical` | `Function AirmassSpherical(zenith As Double, radiusRatio As Double) As Double` |
| `AirmassExponential` | `Function AirmassExponential(zenith As Double, radiusRatio As Double) As Double` |
| `AirmassYoungIrvine` | `Function AirmassYoungIrvine(zenith As Double) As Double` |
| `AirmassHardie` | `Function AirmassHardie(zenith As Double) As Double` |
| `AirmassRozenberg` | `Function AirmassRozenberg(zenith As Double) As Double` |
| `AirmassKastenYoung` | `Function AirmassKastenYoung(zenith As Double) As Double` |
| `AirmassYoung` | `Function AirmassYoung(zenith As Double) As Double` |
| `AirmassPickering` | `Function AirmassPickering(zenith As Double) As Double` |
| `ObservedMagnitude` | `Function ObservedMagnitude(magnitude As Double, coefficient As Double, airmass As Double) As Double` |
| `ExtraAtmosphericMagnitude` | `Function ExtraAtmosphericMagnitude(magnitude As Double, coefficient As Double, airmass As Double) As Double` |
| `Transmission` | `Function Transmission(opticalDepth As Double, airmass As Double) As Double` |
| `ExtinctionFromOpticalDepth` | `Function ExtinctionFromOpticalDepth(opticalDepth As Double) As Double` |
| `OpticalDepthFromExtinction` | `Function OpticalDepthFromExtinction(coefficient As Double) As Double` |
| `LangleyFit` | `Function LangleyFit(airmass As Double(), magnitude As Double()) As LineFit` |
| `AbMagnitude` | `Function AbMagnitude(fluxDensity As Double) As Double` |
| `FluxDensityFromAb` | `Function FluxDensityFromAb(magnitude As Double) As Double` |
| `StMagnitude` | `Function StMagnitude(fluxDensity As Double) As Double` |
| `FluxDensityFromSt` | `Function FluxDensityFromSt(magnitude As Double) As Double` |
| `FluxNuFromLambda` | `Function FluxNuFromLambda(fluxDensity As Double, wavelength As Double) As Double` |
| `FluxLambdaFromNu` | `Function FluxLambdaFromNu(fluxDensity As Double, wavelength As Double) As Double` |
| `ZenithDistance` | `Function ZenithDistance(hourAngle As Double, declination As Double, latitude As Double) As Double` |
| `ParallacticAngle` | `Function ParallacticAngle(hourAngle As Double, declination As Double, latitude As Double) As Double` |
| `HourAngleAtZenithDistance` | `Function HourAngleAtZenithDistance(zenith As Double, declination As Double, latitude As Double) As Double` |
| `MagnitudeFromFluxRatio` | `Function MagnitudeFromFluxRatio(ratio As Double) As Double` |
| `FluxRatioFromMagnitude` | `Function FluxRatioFromMagnitude(magnitudeDifference As Double) As Double` |
| `MagnitudeSum` | `Function MagnitudeSum(magnitude1 As Double, magnitude2 As Double) As Double` |
| `DistanceModulus` | `Function DistanceModulus(distancePc As Double) As Double` |
| `DistanceFromModulus` | `Function DistanceFromModulus(modulus As Double) As Double` |
| `AbsoluteMagnitude` | `Function AbsoluteMagnitude(magnitude As Double, distancePc As Double) As Double` |
| `MagnitudePerPixel` | `Function MagnitudePerPixel(SurfaceBrightness As Double, pixelArea As Double) As Double` |
| `CountRate` | `Function CountRate(magnitude As Double, zeroPoint As Double) As Double` |
| `PlateScale` | `Function PlateScale(focalLength As Double) As Double` |
| `AngularSize` | `Function AngularSize(size As Double, focalLength As Double) As Double` |
| `SizeFromAngle` | `Function SizeFromAngle(angle As Double, focalLength As Double) As Double` |
| `FocalPlaneAngle` | `Function FocalPlaneAngle(offset As Double, focalLength As Double) As Double` |
| `FocalPlaneOffset` | `Function FocalPlaneOffset(angle As Double, focalLength As Double) As Double` |
| `DiffractionLimit` | `Function DiffractionLimit(wavelength As Double, aperture As Double) As Double` |
| `RefractionFromApparent` | `Function RefractionFromApparent(apparentZenith As Double, index As Double) As Double` |
| `RefractionFromTrue` | `Function RefractionFromTrue(trueZenith As Double, index As Double) As Double` |
| `DifferentialRefraction` | `Function DifferentialRefraction(trueZenith As Double, index1 As Double, index2 As Double) As Double` |
| `RefractionTanSeries` | `Function RefractionTanSeries(apparentZenith As Double, a As Double, b As Double) As Double` |
| `SignalToNoise` | `Function SignalToNoise(sourceRate As Double, skyRate As Double, darkRate As Double, readNoise As Double, pixels As Double, exposure As Double) As Double` |
| `ExposureTime` | `Function ExposureTime(snr As Double, sourceRate As Double, skyRate As Double, darkRate As Double, readNoise As Double, pixels As Double) As Double` |
| `LimitingSourceRate` | `Function LimitingSourceRate(snr As Double, exposure As Double, skyRate As Double, darkRate As Double, readNoise As Double, pixels As Double) As Double` |
| `DawesLimit` | `Function DawesLimit(aperture As Double) As Double` |
| `SeeingFwhmFried` | `Function SeeingFwhmFried(wavelength As Double, r0 As Double) As Double` |
| `SeeingFwhmPower` | `Function SeeingFwhmPower(fwhmRef As Double, wavelength As Double, referenceWavelength As Double) As Double` |
| `OpticalDepthPowerLaw` | `Function OpticalDepthPowerLaw(tauRef As Double, wavelength As Double, wavelengthRef As Double, exponent As Double) As Double` |
| `AngstromExponent` | `Function AngstromExponent(tau1 As Double, wavelength1 As Double, tau2 As Double, wavelength2 As Double) As Double` |
| `RayleighOpticalDepth` | `Function RayleighOpticalDepth(tauRef As Double, wavelength As Double, wavelengthRef As Double, pressure As Double, pressureRef As Double) As Double` |
| `ZenithDistanceRate` | `Function ZenithDistanceRate(hourAngle As Double, declination As Double, latitude As Double) As Double` |
| `ParallacticAngleRate` | `Function ParallacticAngleRate(hourAngle As Double, declination As Double, latitude As Double) As Double` |
| `MagnitudeTotal` | `Function MagnitudeTotal(magnitudes As Double()) As Double` |
| `SurfaceBrightness` | `Function SurfaceBrightness(magnitude As Double, pixelArea As Double) As Double` |
| `ApparentMagnitude` | `Function ApparentMagnitude(absolute As Double, distancePc As Double) As Double` |
| `MagnitudeErrorFromSnr` | `Function MagnitudeErrorFromSnr(snr As Double) As Double` |
| `RefractionShellFromApparent` | `Function RefractionShellFromApparent(apparentZenith As Double, index As Double, radiusRatio As Double) As Double` |
| `RefractionShellFromTrue` | `Function RefractionShellFromTrue(trueZenith As Double, index As Double, radiusRatio As Double) As Double` |
| `SignalToNoiseCcd` | `Function SignalToNoiseCcd(sourceRate As Double, skyRate As Double, darkRate As Double, readNoise As Double, digitizationNoise As Double, pixels As Double, skyPixels As Double, exposure As Double) As Double` |
| `ExposureTimeCcd` | `Function ExposureTimeCcd(snr As Double, sourceRate As Double, skyRate As Double, darkRate As Double, readNoise As Double, digitizationNoise As Double, pixels As Double, skyPixels As Double) As Double` |
| `LimitingSourceRateCcd` | `Function LimitingSourceRateCcd(snr As Double, exposure As Double, skyRate As Double, darkRate As Double, readNoise As Double, digitizationNoise As Double, pixels As Double, skyPixels As Double) As Double` |
| `OzoneColumnFromDobson` | `Function OzoneColumnFromDobson(dobson As Double) As Double` |
| `OzoneOpticalDepth` | `Function OzoneOpticalDepth(crossSection As Double, dobson As Double) As Double` |
| `OzoneCrossSectionInterpolated` | `Function OzoneCrossSectionInterpolated(wavelengths As Double(), crossSections As Double(), wavelength As Double) As Double` |
| `OzoneOpticalDepthFromTable` | `Function OzoneOpticalDepthFromTable(wavelengths As Double(), crossSections As Double(), wavelength As Double, dobson As Double) As Double` |
| `OzoneExtinctionMagnitude` | `Function OzoneExtinctionMagnitude(opticalDepth As Double, airmass As Double) As Double` |
| `DustExtinctionRatio` | `Function DustExtinctionRatio(curve As Integer, wavelengthUm As Double, rV As Double) As Double` |
| `DustExtinctionCoefficient` | `Function DustExtinctionCoefficient(curve As Integer, wavelengthUm As Double, rV As Double) As Double` |
| `DustExtinctionMagnitude` | `Function DustExtinctionMagnitude(curve As Integer, wavelengthUm As Double, rV As Double, colourExcess As Double) As Double` |
| `FluxCorrectedForExtinction` | `Function FluxCorrectedForExtinction(flux As Double, extinctionMagnitude As Double) As Double` |
| `ColourExcessFromLineRatio` | `Function ColourExcessFromLineRatio(observedRatio As Double, intrinsicRatio As Double, kNumerator As Double, kDenominator As Double) As Double` |
| `StellarColourExcess` | `Function StellarColourExcess(nebularColourExcess As Double, stellarToNebular As Double) As Double` |
| `AirRefractivity` | `Function AirRefractivity([set] As Integer, vacuumWavelength As Double) As Double` |
| `AirWavelengthFromVacuum` | `Function AirWavelengthFromVacuum([set] As Integer, vacuumWavelength As Double) As Double` |
| `VacuumWavelengthFromAir` | `Function VacuumWavelengthFromAir([set] As Integer, airWavelength As Double) As Double` |
| `VelocityFromRedshift` | `Function VelocityFromRedshift(convention As Integer, redshift As Double) As Double` |
| `RedshiftFromVelocity` | `Function RedshiftFromVelocity(convention As Integer, velocityKmS As Double) As Double` |
| `VelocityFromWavelength` | `Function VelocityFromWavelength(convention As Integer, wavelength As Double, restWavelength As Double) As Double` |
| `LineWidthKmS` | `Function LineWidthKmS(width As Double, wavelength As Double) As Double` |
| `LineWidthIntrinsic` | `Function LineWidthIntrinsic(observedWidth As Double, instrumentalWidth As Double) As Double` |
| `KCorrectionPowerLaw` | `Function KCorrectionPowerLaw(redshift As Double, spectralIndex As Double) As Double` |
| `Log10NuLNu` | `Function Log10NuLNu(fluxDensityJy As Double, wavelength As Double, luminosityDistancePc As Double) As Double` |

## Functions

### AirmassPlaneParallel

`Function AirmassPlaneParallel(zenith As Double) As Double`

**In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

### AirmassSpherical

`Function AirmassSpherical(zenith As Double, radiusRatio As Double) As Double`

**In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

### AirmassExponential

`Function AirmassExponential(zenith As Double, radiusRatio As Double) As Double`

**In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

### AirmassYoungIrvine

`Function AirmassYoungIrvine(zenith As Double) As Double`

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

### AirmassHardie

`Function AirmassHardie(zenith As Double) As Double`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

### AirmassRozenberg

`Function AirmassRozenberg(zenith As Double) As Double`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

### AirmassKastenYoung

`Function AirmassKastenYoung(zenith As Double) As Double`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

### AirmassYoung

`Function AirmassYoung(zenith As Double) As Double`

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

### AirmassPickering

`Function AirmassPickering(zenith As Double) As Double`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

### ObservedMagnitude

`Function ObservedMagnitude(magnitude As Double, coefficient As Double, airmass As Double) As Double`

**In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

### ExtraAtmosphericMagnitude

`Function ExtraAtmosphericMagnitude(magnitude As Double, coefficient As Double, airmass As Double) As Double`

**In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

### Transmission

`Function Transmission(opticalDepth As Double, airmass As Double) As Double`

**In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

### ExtinctionFromOpticalDepth

`Function ExtinctionFromOpticalDepth(opticalDepth As Double) As Double`

**In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

### OpticalDepthFromExtinction

`Function OpticalDepthFromExtinction(coefficient As Double) As Double`

**In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

### LangleyFit

`Function LangleyFit(airmass As Double(), magnitude As Double()) As LineFit`

**In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

### AbMagnitude

`Function AbMagnitude(fluxDensity As Double) As Double`

**In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

### FluxDensityFromAb

`Function FluxDensityFromAb(magnitude As Double) As Double`

**In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

### StMagnitude

`Function StMagnitude(fluxDensity As Double) As Double`

**In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

### FluxDensityFromSt

`Function FluxDensityFromSt(magnitude As Double) As Double`

**In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

### FluxNuFromLambda

`Function FluxNuFromLambda(fluxDensity As Double, wavelength As Double) As Double`

**In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

### FluxLambdaFromNu

`Function FluxLambdaFromNu(fluxDensity As Double, wavelength As Double) As Double`

**In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

### ZenithDistance

`Function ZenithDistance(hourAngle As Double, declination As Double, latitude As Double) As Double`

**In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

### ParallacticAngle

`Function ParallacticAngle(hourAngle As Double, declination As Double, latitude As Double) As Double`

**In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

### HourAngleAtZenithDistance

`Function HourAngleAtZenithDistance(zenith As Double, declination As Double, latitude As Double) As Double`

**In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

### MagnitudeFromFluxRatio

`Function MagnitudeFromFluxRatio(ratio As Double) As Double`

**In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

### FluxRatioFromMagnitude

`Function FluxRatioFromMagnitude(magnitudeDifference As Double) As Double`

**In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

### MagnitudeSum

`Function MagnitudeSum(magnitude1 As Double, magnitude2 As Double) As Double`

**In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

### DistanceModulus

`Function DistanceModulus(distancePc As Double) As Double`

**In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

### DistanceFromModulus

`Function DistanceFromModulus(modulus As Double) As Double`

**In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

### AbsoluteMagnitude

`Function AbsoluteMagnitude(magnitude As Double, distancePc As Double) As Double`

**In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

### MagnitudePerPixel

`Function MagnitudePerPixel(SurfaceBrightness As Double, pixelArea As Double) As Double`

**In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

### CountRate

`Function CountRate(magnitude As Double, zeroPoint As Double) As Double`

**In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

### PlateScale

`Function PlateScale(focalLength As Double) As Double`

**In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

### AngularSize

`Function AngularSize(size As Double, focalLength As Double) As Double`

**In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

### SizeFromAngle

`Function SizeFromAngle(angle As Double, focalLength As Double) As Double`

**In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

### FocalPlaneAngle

`Function FocalPlaneAngle(offset As Double, focalLength As Double) As Double`

**In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

### FocalPlaneOffset

`Function FocalPlaneOffset(angle As Double, focalLength As Double) As Double`

**In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

### DiffractionLimit

`Function DiffractionLimit(wavelength As Double, aperture As Double) As Double`

**In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

### RefractionFromApparent

`Function RefractionFromApparent(apparentZenith As Double, index As Double) As Double`

**In plain words:** Tells you how much the air lifts a star, when you know where you see it.

### RefractionFromTrue

`Function RefractionFromTrue(trueZenith As Double, index As Double) As Double`

**In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

### DifferentialRefraction

`Function DifferentialRefraction(trueZenith As Double, index1 As Double, index2 As Double) As Double`

**In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

### RefractionTanSeries

`Function RefractionTanSeries(apparentZenith As Double, a As Double, b As Double) As Double`

**In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

### SignalToNoise

`Function SignalToNoise(sourceRate As Double, skyRate As Double, darkRate As Double, readNoise As Double, pixels As Double, exposure As Double) As Double`

**In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

### ExposureTime

`Function ExposureTime(snr As Double, sourceRate As Double, skyRate As Double, darkRate As Double, readNoise As Double, pixels As Double) As Double`

**In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

### LimitingSourceRate

`Function LimitingSourceRate(snr As Double, exposure As Double, skyRate As Double, darkRate As Double, readNoise As Double, pixels As Double) As Double`

**In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

### DawesLimit

`Function DawesLimit(aperture As Double) As Double`

**In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

### SeeingFwhmFried

`Function SeeingFwhmFried(wavelength As Double, r0 As Double) As Double`

**In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

### SeeingFwhmPower

`Function SeeingFwhmPower(fwhmRef As Double, wavelength As Double, referenceWavelength As Double) As Double`

**In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

### OpticalDepthPowerLaw

`Function OpticalDepthPowerLaw(tauRef As Double, wavelength As Double, wavelengthRef As Double, exponent As Double) As Double`

**In plain words:** Scales an optical depth to another wavelength with a chosen exponent.

### AngstromExponent

`Function AngstromExponent(tau1 As Double, wavelength1 As Double, tau2 As Double, wavelength2 As Double) As Double`

**In plain words:** Finds the wavelength exponent from two measured optical depths.

### RayleighOpticalDepth

`Function RayleighOpticalDepth(tauRef As Double, wavelength As Double, wavelengthRef As Double, pressure As Double, pressureRef As Double) As Double`

**In plain words:** Scales molecular scattering with wavelength and air pressure.

### ZenithDistanceRate

`Function ZenithDistanceRate(hourAngle As Double, declination As Double, latitude As Double) As Double`

**In plain words:** Finds how fast zenith distance changes as hour angle increases.

### ParallacticAngleRate

`Function ParallacticAngleRate(hourAngle As Double, declination As Double, latitude As Double) As Double`

**In plain words:** Finds the field rotation rate as hour angle increases.

### MagnitudeTotal

`Function MagnitudeTotal(magnitudes As Double()) As Double`

**In plain words:** Combines the light of a list of sources into one magnitude.

### SurfaceBrightness

`Function SurfaceBrightness(magnitude As Double, pixelArea As Double) As Double`

**In plain words:** Converts a pixel magnitude to brightness per unit area on the sky.

### ApparentMagnitude

`Function ApparentMagnitude(absolute As Double, distancePc As Double) As Double`

**In plain words:** Finds how bright a source looks at a given distance, without extinction.

### MagnitudeErrorFromSnr

`Function MagnitudeErrorFromSnr(snr As Double) As Double`

**In plain words:** Estimates the magnitude uncertainty from a signal-to-noise ratio.

### RefractionShellFromApparent

`Function RefractionShellFromApparent(apparentZenith As Double, index As Double, radiusRatio As Double) As Double`

**In plain words:** Finds atmospheric bending through a spherical shell from the apparent position.

### RefractionShellFromTrue

`Function RefractionShellFromTrue(trueZenith As Double, index As Double, radiusRatio As Double) As Double`

**In plain words:** Finds atmospheric bending through a spherical shell from the true position.

### SignalToNoiseCcd

`Function SignalToNoiseCcd(sourceRate As Double, skyRate As Double, darkRate As Double, readNoise As Double, digitizationNoise As Double, pixels As Double, skyPixels As Double, exposure As Double) As Double`

**In plain words:** Predicts camera signal quality including digitization and sky-estimate noise.

### ExposureTimeCcd

`Function ExposureTimeCcd(snr As Double, sourceRate As Double, skyRate As Double, darkRate As Double, readNoise As Double, digitizationNoise As Double, pixels As Double, skyPixels As Double) As Double`

**In plain words:** Finds an exposure for a chosen signal quality including digitization and sky-estimate noise.

### LimitingSourceRateCcd

`Function LimitingSourceRateCcd(snr As Double, exposure As Double, skyRate As Double, darkRate As Double, readNoise As Double, digitizationNoise As Double, pixels As Double, skyPixels As Double) As Double`

**In plain words:** Finds the faintest source rate that reaches a chosen camera signal quality.

### OzoneColumnFromDobson

`Function OzoneColumnFromDobson(dobson As Double) As Double`

**In plain words:** Changes an ozone column from Dobson units to molecules per square centimetre.

### OzoneOpticalDepth

`Function OzoneOpticalDepth(crossSection As Double, dobson As Double) As Double`

**In plain words:** Gives the optical depth of ozone for one cross section and one column.

### OzoneCrossSectionInterpolated

`Function OzoneCrossSectionInterpolated(wavelengths As Double(), crossSections As Double(), wavelength As Double) As Double`

**In plain words:** Reads a cross section from your table by linear interpolation. It does not extrapolate.

### OzoneOpticalDepthFromTable

`Function OzoneOpticalDepthFromTable(wavelengths As Double(), crossSections As Double(), wavelength As Double, dobson As Double) As Double`

**In plain words:** Gives the ozone optical depth at a wavelength from your cross-section table.

### OzoneExtinctionMagnitude

`Function OzoneExtinctionMagnitude(opticalDepth As Double, airmass As Double) As Double`

**In plain words:** Gives the ozone extinction in magnitudes for an optical depth and an airmass.

### DustExtinctionRatio

`Function DustExtinctionRatio(curve As Integer, wavelengthUm As Double, rV As Double) As Double`

**In plain words:** Calls the Rust function `dust_extinction_ratio` of the dust and spectrum conventions.

### DustExtinctionCoefficient

`Function DustExtinctionCoefficient(curve As Integer, wavelengthUm As Double, rV As Double) As Double`

**In plain words:** Calls the Rust function `dust_extinction_coefficient` of the dust and spectrum conventions.

### DustExtinctionMagnitude

`Function DustExtinctionMagnitude(curve As Integer, wavelengthUm As Double, rV As Double, colourExcess As Double) As Double`

**In plain words:** Calls the Rust function `dust_extinction_magnitude` of the dust and spectrum conventions.

### FluxCorrectedForExtinction

`Function FluxCorrectedForExtinction(flux As Double, extinctionMagnitude As Double) As Double`

**In plain words:** Calls the Rust function `flux_corrected_for_extinction` of the dust and spectrum conventions.

### ColourExcessFromLineRatio

`Function ColourExcessFromLineRatio(observedRatio As Double, intrinsicRatio As Double, kNumerator As Double, kDenominator As Double) As Double`

**In plain words:** Calls the Rust function `colour_excess_from_line_ratio` of the dust and spectrum conventions.

### StellarColourExcess

`Function StellarColourExcess(nebularColourExcess As Double, stellarToNebular As Double) As Double`

**In plain words:** Calls the Rust function `stellar_colour_excess` of the dust and spectrum conventions.

### AirRefractivity

`Function AirRefractivity([set] As Integer, vacuumWavelength As Double) As Double`

**In plain words:** Calls the Rust function `air_refractivity` of the dust and spectrum conventions.

### AirWavelengthFromVacuum

`Function AirWavelengthFromVacuum([set] As Integer, vacuumWavelength As Double) As Double`

**In plain words:** Calls the Rust function `air_wavelength_from_vacuum` of the dust and spectrum conventions.

### VacuumWavelengthFromAir

`Function VacuumWavelengthFromAir([set] As Integer, airWavelength As Double) As Double`

**In plain words:** Calls the Rust function `vacuum_wavelength_from_air` of the dust and spectrum conventions.

### VelocityFromRedshift

`Function VelocityFromRedshift(convention As Integer, redshift As Double) As Double`

**In plain words:** Calls the Rust function `velocity_from_redshift` of the dust and spectrum conventions.

### RedshiftFromVelocity

`Function RedshiftFromVelocity(convention As Integer, velocityKmS As Double) As Double`

**In plain words:** Calls the Rust function `redshift_from_velocity` of the dust and spectrum conventions.

### VelocityFromWavelength

`Function VelocityFromWavelength(convention As Integer, wavelength As Double, restWavelength As Double) As Double`

**In plain words:** Calls the Rust function `velocity_from_wavelength` of the dust and spectrum conventions.

### LineWidthKmS

`Function LineWidthKmS(width As Double, wavelength As Double) As Double`

**In plain words:** Calls the Rust function `line_width_km_s` of the dust and spectrum conventions.

### LineWidthIntrinsic

`Function LineWidthIntrinsic(observedWidth As Double, instrumentalWidth As Double) As Double`

**In plain words:** Calls the Rust function `line_width_intrinsic` of the dust and spectrum conventions.

### KCorrectionPowerLaw

`Function KCorrectionPowerLaw(redshift As Double, spectralIndex As Double) As Double`

**In plain words:** Calls the Rust function `k_correction_power_law` of the dust and spectrum conventions.

### Log10NuLNu

`Function Log10NuLNu(fluxDensityJy As Double, wavelength As Double, luminosityDistancePc As Double) As Double`

**In plain words:** Calls the Rust function `log10_nu_l_nu` of the dust and spectrum conventions.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
