# ricemath-astro-obs for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

<!-- BEGIN GENERATED FUNCTION TABLE -->
| Function | Forms | Inputs | Result |
| --- | --- | --- | --- |
| `airmassPlaneParallel` | double, float, uncertain | `zenith`: angle from straight overhead, in radians | The airmass |
| `airmassSpherical` | double, float, uncertain | `zenith`: angle from straight overhead, in radians; `radius_ratio`: planet radius divided by the height of the air shell | The airmass |
| `airmassExponential` | double, float, uncertain | `zenith`: angle from straight overhead, in radians; `radius_ratio`: planet radius divided by the scale height (the height over which the air density falls by a factor of e) | The airmass |
| `airmassYoungIrvine` | double, float | `zenith`: angle from straight overhead, in radians (true angle) | The airmass |
| `airmassHardie` | double, float | `zenith`: angle from straight overhead, in radians (apparent angle) | The airmass |
| `airmassRozenberg` | double, float | `zenith`: angle from straight overhead, in radians (apparent angle) | The airmass |
| `airmassKastenYoung` | double, float | `zenith`: angle from straight overhead, in radians (apparent angle) | The airmass |
| `airmassYoung` | double, float | `zenith`: angle from straight overhead, in radians (true angle) | The airmass |
| `airmassPickering` | double, float | `zenith`: angle from straight overhead, in radians (apparent angle) | The airmass |
| `refractionFromApparent` | double, float, uncertain | `apparent_zenith`: seen zenith distance, in radians, from 0 to pi/2; `index`: refractive index of the air at the ground | The size of the bend, in radians |
| `refractionFromTrue` | double, float, uncertain | `true_zenith`: true zenith distance, in radians, from 0 to pi/2; `index`: refractive index of the air at the ground | The size of the bend, in radians |
| `differentialRefraction` | double, float, uncertain | `true_zenith`: in radians, from 0 to pi/2; `index_1`: refractive index for the first colour; `index_2`: refractive index for the second colour | The difference between the two bends, in radians |
| `refractionTanSeries` | double, float, uncertain | `apparent_zenith`: in radians, at least 0 and less than pi/2; `a`: first coefficient, in radians; `b`: second coefficient, in radians | The size of the bend, in radians |
| `zenithDistance` | double, float, uncertain | `hour_angle`: how far the object is west of the north-south line in the sky, in radians; `declination`: the angle of the object north of the sky equator, in radians; `latitude`: the angle of the observer north of the Earth equator, in radians | The zenith distance, in radians, from 0 to pi |
| `parallacticAngle` | double, float, uncertain | `hour_angle`: how far the object is west of the north-south line in the sky, in radians; `declination`: the angle of the object north of the sky equator, in radians; `latitude`: the angle of the observer north of the Earth equator, in radians | The parallactic angle, in radians, from minus pi to pi |
| `hourAngleAtZenithDistance` | double, float, uncertain | `zenith`: wanted zenith distance, in radians; `declination`: the angle of the object north of the sky equator, in radians; `latitude`: the angle of the observer north of the Earth equator, in radians | The hour angle, in radians, from 0 to pi |
| `observedMagnitude` | double, float, uncertain | `magnitude`: brightness above the air, in magnitudes; `coefficient`: extinction in magnitudes for each unit of airmass; `airmass`: no unit | The magnitude seen from the ground, in magnitudes |
| `extraAtmosphericMagnitude` | double, float, uncertain | `magnitude`: measured brightness, in magnitudes; `coefficient`: extinction in magnitudes for each unit of airmass; `airmass`: no unit | The magnitude above the air, in magnitudes |
| `transmission` | double, float, uncertain | `optical_depth`: how opaque the air is; `airmass`: no unit | A number from 0 to 1 |
| `extinctionFromOpticalDepth` | double, float, uncertain | `optical_depth`: how opaque the air is | The extinction coefficient, in magnitudes for each unit of airmass |
| `opticalDepthFromExtinction` | double, float, uncertain | `coefficient`: extinction in magnitudes for each unit of airmass | The optical depth |
| `magnitudeFromFluxRatio` | double, float, uncertain | `ratio`: flux of the first source divided by flux of the second | The magnitude of the first source minus the magnitude of the second, in magnitudes |
| `fluxRatioFromMagnitude` | double, float, uncertain | `magnitude_difference`: magnitude of the first source minus magnitude of the second, in magnitudes | The flux of the first source divided by the flux of the second |
| `magnitudeSum` | double, float, uncertain | `magnitude_1`: in magnitudes; `magnitude_2`: in magnitudes, in the same system | The magnitude of both sources together, in magnitudes |
| `distanceModulus` | double, float, uncertain | `distance_pc`: distance in parsec (1 parsec is about 3.26 light years) | The distance modulus, in magnitudes |
| `distanceFromModulus` | double, float, uncertain | `modulus`: apparent magnitude minus absolute magnitude, in magnitudes | The distance, in parsec |
| `absoluteMagnitude` | double, float, uncertain | `magnitude`: apparent magnitude, in magnitudes; `distance_pc`: distance in parsec | The absolute magnitude, in magnitudes |
| `magnitudePerPixel` | double, float, uncertain | `surface_brightness`: magnitudes for each square arcsecond; `pixel_area`: area of one pixel, in square arcseconds | The magnitude of one pixel, in magnitudes |
| `countRate` | double, float, uncertain | `magnitude`: of the source, in magnitudes; `zero_point`: the magnitude that gives 1 count in one time unit | The count rate, in counts for each time unit of the zero point |
| `abMagnitude` | double, float, uncertain, with settings | `flux_density`: flux density per unit of frequency, in jansky | The AB magnitude, in magnitudes |
| `fluxDensityFromAb` | double, float, uncertain, with settings | `magnitude`: AB magnitude | The flux density per unit of frequency, in jansky |
| `stMagnitude` | double, float, uncertain, with settings | `flux_density`: flux density per unit of wavelength, in erg per second per square centimetre per angstrom | The ST magnitude, in magnitudes |
| `fluxDensityFromSt` | double, float, uncertain, with settings | `magnitude`: ST magnitude | The flux density per unit of wavelength, in erg per second per square centimetre per angstrom |
| `fluxNuFromLambda` | double, float, uncertain | `flux_density`: per unit of wavelength, in erg per second per square centimetre per angstrom; `wavelength`: in angstrom | The flux density per unit of frequency, in jansky |
| `fluxLambdaFromNu` | double, float, uncertain | `flux_density`: per unit of frequency, in jansky; `wavelength`: in angstrom | The flux density per unit of wavelength, in erg per second per square centimetre per angstrom |
| `plateScale` | double, float, uncertain | `focal_length`: length of the telescope focus | Radians for each unit of length |
| `angularSize` | double, float, uncertain | `size`: length of the pixel or sensor, centred on the axis; `focal_length`: in the same unit as `size` | The angle, in radians |
| `sizeFromAngle` | double, float, uncertain | `angle`: in radians, at least 0 and less than pi; `focal_length`: above 0 | The length on the sensor, in the unit of `focal_length` |
| `focalPlaneAngle` | double, float, uncertain | `offset`: signed distance from the centre of the sensor; `focal_length`: in the same unit | The angle from the axis, in radians |
| `focalPlaneOffset` | double, float, uncertain | `angle`: in radians, between minus pi/2 and pi/2, not including the ends; `focal_length`: above 0 | The signed distance from the centre, in the unit of `focal_length` |
| `diffractionLimit` | double, float, uncertain | `wavelength`: of the light; `aperture`: diameter of the telescope opening, in the same unit as the wavelength | The radius of the first dark ring of the blur of a point, in radians |
| `dawesLimit` | double, float, uncertain, with settings | `aperture`: diameter of the telescope opening, in millimetres | The Dawes limit, the smallest angle between two stars that can just be told apart, in radians |
| `seeingFwhmFried` | double, float, uncertain, with settings | `wavelength`: of the light; `r0`: the Fried coherence length of the air at the wavelength | The full width at half maximum of the star image, in radians |
| `seeingFwhmPower` | double, float, uncertain, with settings | `fwhm_ref`: star width measured at the reference wavelength, in radians; `wavelength`: the wavelength you want; `reference_wavelength`: the wavelength of the measurement | The star width at `wavelength`, in radians |
| `signalToNoise` | double, float, uncertain | `source_rate`: electrons for each time unit from the whole source; `sky_rate`: electrons for each pixel for each time unit from the sky; `dark_rate`: electrons for each pixel for each time unit from the camera heat; `read_noise`: electrons (rms) for each pixel from the camera read-out; `pixels`: number of pixels in the aperture; `exposure`: time, in the time unit of the rates | The signal-to-noise ratio |
| `exposureTime` | double, float, uncertain | `snr`: wanted ratio; `source_rate`: electrons for each time unit; `sky_rate`: electrons for each pixel for each time unit from the sky; `dark_rate`: electrons for each pixel for each time unit from the camera heat; `read_noise`: electrons (rms) for each pixel from the camera read-out; `pixels`: number of pixels in the aperture | The exposure time, in the time unit of the rates |
| `limitingSourceRate` | double, float, uncertain | `snr`: wanted ratio; `exposure`: time, in the time unit of the rates; `sky_rate`: electrons for each pixel for each time unit from the sky; `dark_rate`: electrons for each pixel for each time unit from the camera heat; `read_noise`: electrons (rms) for each pixel from the camera read-out; `pixels`: number of pixels in the aperture | The source rate, in electrons for each time unit from the whole source |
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
| `errorKindName` | double | see the Java page of the same name | - |
| `ozoneColumnFromDobson` | float, uncertain | none | - |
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
<!-- END GENERATED FUNCTION TABLE -->
The Kotlin package is in preparation. A Kotlin program on a desktop or a server with Java 22 or later can call the Java classes of this library now. It does not run on Android.
Use [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) now.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
