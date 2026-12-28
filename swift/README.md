# ricemath-astro-obs for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

<!-- package: in preparation -->
The Swift package is in preparation. A Swift program on Linux can call the C library of this project now.
Use [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) now.

<!-- BEGIN GENERATED FUNCTION TABLE -->
| Function | Forms | Inputs | Result |
| --- | --- | --- | --- |
| `airmassPlaneParallel` | double, float, uncertain, uncertain float, propagate | `zenith`: angle from straight overhead, in radians | The airmass |
| `airmassSpherical` | double, float, uncertain, uncertain float, propagate | `zenith`: angle from straight overhead, in radians; `radiusRatio`: planet radius divided by the height of the air shell | The airmass |
| `airmassExponential` | double, float, uncertain, uncertain float, propagate | `zenith`: angle from straight overhead, in radians; `radiusRatio`: planet radius divided by the scale height (the height over which the air density falls by a factor of e) | The airmass |
| `airmassYoungIrvine` | double, float | `zenith`: angle from straight overhead, in radians (true angle) | The airmass |
| `airmassHardie` | double, float | `zenith`: angle from straight overhead, in radians (apparent angle) | The airmass |
| `airmassRozenberg` | double, float | `zenith`: angle from straight overhead, in radians (apparent angle) | The airmass |
| `airmassKastenYoung` | double, float | `zenith`: angle from straight overhead, in radians (apparent angle) | The airmass |
| `airmassYoung` | double, float | `zenith`: angle from straight overhead, in radians (true angle) | The airmass |
| `airmassPickering` | double, float | `zenith`: angle from straight overhead, in radians (apparent angle) | The airmass |
| `refractionFromApparent` | double, float, uncertain, uncertain float, propagate | `apparentZenith`: seen zenith distance, in radians, from 0 to pi/2; `index`: refractive index of the air at the ground | The size of the bend, in radians |
| `refractionFromTrue` | double, float, uncertain, uncertain float, propagate | `trueZenith`: true zenith distance, in radians, from 0 to pi/2; `index`: refractive index of the air at the ground | The size of the bend, in radians |
| `differentialRefraction` | double, float, uncertain, uncertain float, propagate | `trueZenith`: in radians, from 0 to pi/2; `index1`: refractive index for the first colour; `index2`: refractive index for the second colour | The difference between the two bends, in radians |
| `refractionTanSeries` | double, float, uncertain, uncertain float, propagate | `apparentZenith`: in radians, at least 0 and less than pi/2; `a`: first coefficient, in radians; `b`: second coefficient, in radians | The size of the bend, in radians |
| `zenithDistance` | double, float, uncertain, uncertain float, propagate | `hourAngle`: how far the object is west of the north-south line in the sky, in radians; `declination`: the angle of the object north of the sky equator, in radians; `latitude`: the angle of the observer north of the Earth equator, in radians | The zenith distance, in radians, from 0 to pi |
| `parallacticAngle` | double, float, uncertain, uncertain float, propagate | `hourAngle`: how far the object is west of the north-south line in the sky, in radians; `declination`: the angle of the object north of the sky equator, in radians; `latitude`: the angle of the observer north of the Earth equator, in radians | The parallactic angle, in radians, from minus pi to pi |
| `hourAngleAtZenithDistance` | double, float, uncertain, uncertain float, propagate | `zenith`: wanted zenith distance, in radians; `declination`: the angle of the object north of the sky equator, in radians; `latitude`: the angle of the observer north of the Earth equator, in radians | The hour angle, in radians, from 0 to pi |
| `observedMagnitude` | double, float, uncertain, uncertain float, propagate | `magnitude`: brightness above the air, in magnitudes; `coefficient`: extinction in magnitudes for each unit of airmass; `airmass`: no unit | The magnitude seen from the ground, in magnitudes |
| `extraAtmosphericMagnitude` | double, float, uncertain, uncertain float, propagate | `magnitude`: measured brightness, in magnitudes; `coefficient`: extinction in magnitudes for each unit of airmass; `airmass`: no unit | The magnitude above the air, in magnitudes |
| `transmission` | double, float, uncertain, uncertain float, propagate | `opticalDepth`: how opaque the air is; `airmass`: no unit | A number from 0 to 1 |
| `extinctionFromOpticalDepth` | double, float, uncertain, uncertain float, propagate | `opticalDepth`: how opaque the air is | The extinction coefficient, in magnitudes for each unit of airmass |
| `opticalDepthFromExtinction` | double, float, uncertain, uncertain float, propagate | `coefficient`: extinction in magnitudes for each unit of airmass | The optical depth |
| `magnitudeFromFluxRatio` | double, float, uncertain, uncertain float, propagate | `ratio`: flux of the first source divided by flux of the second | The magnitude of the first source minus the magnitude of the second, in magnitudes |
| `fluxRatioFromMagnitude` | double, float, uncertain, uncertain float, propagate | `magnitudeDifference`: magnitude of the first source minus magnitude of the second, in magnitudes | The flux of the first source divided by the flux of the second |
| `magnitudeSum` | double, float, uncertain, uncertain float, propagate | `magnitude1`: in magnitudes; `magnitude2`: in magnitudes, in the same system | The magnitude of both sources together, in magnitudes |
| `distanceModulus` | double, float, uncertain, uncertain float, propagate | `distancePc`: distance in parsec (1 parsec is about 3.26 light years) | The distance modulus, in magnitudes |
| `distanceFromModulus` | double, float, uncertain, uncertain float, propagate | `modulus`: apparent magnitude minus absolute magnitude, in magnitudes | The distance, in parsec |
| `absoluteMagnitude` | double, float, uncertain, uncertain float, propagate | `magnitude`: apparent magnitude, in magnitudes; `distancePc`: distance in parsec | The absolute magnitude, in magnitudes |
| `magnitudePerPixel` | double, float, uncertain, uncertain float, propagate | `surfaceBrightness`: magnitudes for each square arcsecond; `pixelArea`: area of one pixel, in square arcseconds | The magnitude of one pixel, in magnitudes |
| `countRate` | double, float, uncertain, uncertain float, propagate | `magnitude`: of the source, in magnitudes; `zeroPoint`: the magnitude that gives 1 count in one time unit | The count rate, in counts for each time unit of the zero point |
| `abMagnitude` | double, float, uncertain, uncertain float, propagate, with settings | `fluxDensity`: flux density per unit of frequency, in jansky | The AB magnitude, in magnitudes |
| `fluxDensityFromAb` | double, float, uncertain, uncertain float, propagate, with settings | `magnitude`: AB magnitude | The flux density per unit of frequency, in jansky |
| `stMagnitude` | double, float, uncertain, uncertain float, propagate, with settings | `fluxDensity`: flux density per unit of wavelength, in erg per second per square centimetre per angstrom | The ST magnitude, in magnitudes |
| `fluxDensityFromSt` | double, float, uncertain, uncertain float, propagate, with settings | `magnitude`: ST magnitude | The flux density per unit of wavelength, in erg per second per square centimetre per angstrom |
| `fluxNuFromLambda` | double, float, uncertain, uncertain float, propagate | `fluxDensity`: per unit of wavelength, in erg per second per square centimetre per angstrom; `wavelength`: in angstrom | The flux density per unit of frequency, in jansky |
| `fluxLambdaFromNu` | double, float, uncertain, uncertain float, propagate | `fluxDensity`: per unit of frequency, in jansky; `wavelength`: in angstrom | The flux density per unit of wavelength, in erg per second per square centimetre per angstrom |
| `plateScale` | double, float, uncertain, uncertain float, propagate | `focalLength`: length of the telescope focus | Radians for each unit of length |
| `angularSize` | double, float, uncertain, uncertain float, propagate | `size`: length of the pixel or sensor, centred on the axis; `focalLength`: in the same unit as `size` | The angle, in radians |
| `sizeFromAngle` | double, float, uncertain, uncertain float, propagate | `angle`: in radians, at least 0 and less than pi; `focalLength`: above 0 | The length on the sensor, in the unit of `focalLength` |
| `focalPlaneAngle` | double, float, uncertain, uncertain float, propagate | `offset`: signed distance from the centre of the sensor; `focalLength`: in the same unit | The angle from the axis, in radians |
| `focalPlaneOffset` | double, float, uncertain, uncertain float, propagate | `angle`: in radians, between minus pi/2 and pi/2, not including the ends; `focalLength`: above 0 | The signed distance from the centre, in the unit of `focalLength` |
| `diffractionLimit` | double, float, uncertain, uncertain float, propagate | `wavelength`: of the light; `aperture`: diameter of the telescope opening, in the same unit as the wavelength | The radius of the first dark ring of the blur of a point, in radians |
| `dawesLimit` | double, float, uncertain, uncertain float, propagate, with settings | `aperture`: diameter of the telescope opening, in millimetres | The Dawes limit, the smallest angle between two stars that can just be told apart, in radians |
| `seeingFwhmFried` | double, float, uncertain, uncertain float, propagate, with settings | `wavelength`: of the light; `r0`: the Fried coherence length of the air at the wavelength | The full width at half maximum of the star image, in radians |
| `seeingFwhmPower` | double, float, uncertain, uncertain float, propagate, with settings | `fwhmRef`: star width measured at the reference wavelength, in radians; `wavelength`: the wavelength you want; `referenceWavelength`: the wavelength of the measurement | The star width at `wavelength`, in radians |
| `signalToNoise` | double, float, uncertain, uncertain float, propagate | `sourceRate`: electrons for each time unit from the whole source; `skyRate`: electrons for each pixel for each time unit from the sky; `darkRate`: electrons for each pixel for each time unit from the camera heat; `readNoise`: electrons (rms) for each pixel from the camera read-out; `pixels`: number of pixels in the aperture; `exposure`: time, in the time unit of the rates | The signal-to-noise ratio |
| `exposureTime` | double, float, uncertain, uncertain float, propagate | `snr`: wanted ratio; `sourceRate`: electrons for each time unit; `skyRate`: electrons for each pixel for each time unit from the sky; `darkRate`: electrons for each pixel for each time unit from the camera heat; `readNoise`: electrons (rms) for each pixel from the camera read-out; `pixels`: number of pixels in the aperture | The exposure time, in the time unit of the rates |
| `limitingSourceRate` | double, float, uncertain, uncertain float, propagate | `snr`: wanted ratio; `exposure`: time, in the time unit of the rates; `skyRate`: electrons for each pixel for each time unit from the sky; `darkRate`: electrons for each pixel for each time unit from the camera heat; `readNoise`: electrons (rms) for each pixel from the camera read-out; `pixels`: number of pixels in the aperture | The source rate, in electrons for each time unit from the whole source |
| `langleyFit` | double, float | `airmass`: a list of airmass values; `magnitude`: a list of measured magnitudes, one for each airmass value | A `LineFit` with a `slope` (the extinction, in magnitudes for each unit of airmass) and an `intercept` (the magnitude above the air) |
| `opticalDepthPowerLaw` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `angstromExponent` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `rayleighOpticalDepth` | double, float, uncertain, uncertain float, propagate, with settings | see the Java page | - |
| `zenithDistanceRate` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `parallacticAngleRate` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `surfaceBrightness` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `apparentMagnitude` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `magnitudeErrorFromSnr` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `refractionShellFromApparent` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `refractionShellFromTrue` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `signalToNoiseCcd` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `exposureTimeCcd` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `limitingSourceRateCcd` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `ozoneOpticalDepthFromTable` | double, float | see the Java page | - |
| `ozoneCrossSectionInterpolated` | double, float | see the Java page | - |
| `ozoneColumnFromDobson` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `ozoneOpticalDepth` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `ozoneExtinctionMagnitude` | double, float, uncertain, uncertain float, propagate | see the Java page | - |
| `magnitudeTotal` | double, float | see the Java page | - |
| `dustExtinctionRatio` | double, with settings | see the Java page | - |
| `dustExtinctionCoefficient` | double, with settings | see the Java page | - |
| `dustExtinctionMagnitude` | double, uncertain, with settings, propagate | see the Java page | - |
| `fluxCorrectedForExtinction` | double | see the Java page | - |
| `colourExcessFromLineRatio` | double | see the Java page | - |
| `stellarColourExcess` | double, uncertain, with settings, propagate | see the Java page | - |
| `airRefractivity` | double, with settings | see the Java page | - |
| `airWavelengthFromVacuum` | double, with settings | see the Java page | - |
| `vacuumWavelengthFromAir` | double, with settings | see the Java page | - |
| `velocityFromRedshift` | double, with settings | see the Java page | - |
| `redshiftFromVelocity` | double, with settings | see the Java page | - |
| `velocityFromWavelength` | double, with settings | see the Java page | - |
| `lineWidthKmS` | double | see the Java page | - |
| `lineWidthIntrinsic` | double | see the Java page | - |
| `kCorrectionPowerLaw` | double | see the Java page | - |
| `log10NuLNu` | double | see the Java page | - |

## Function details

### airmassPlaneParallel

**In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

### airmassSpherical

**In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

### airmassExponential

**In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

### airmassYoungIrvine

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

### airmassHardie

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

### airmassRozenberg

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

### airmassKastenYoung

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

### airmassYoung

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

### airmassPickering

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

### observedMagnitude

**In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

### extraAtmosphericMagnitude

**In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

### transmission

**In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

### extinctionFromOpticalDepth

**In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

### opticalDepthFromExtinction

**In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

### langleyFit

**In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

### abMagnitude

**In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

### fluxDensityFromAb

**In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

### stMagnitude

**In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

### fluxDensityFromSt

**In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

### fluxNuFromLambda

**In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

### fluxLambdaFromNu

**In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

### zenithDistance

**In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

### parallacticAngle

**In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

### hourAngleAtZenithDistance

**In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

### magnitudeFromFluxRatio

**In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

### fluxRatioFromMagnitude

**In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

### magnitudeSum

**In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

### distanceModulus

**In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

### distanceFromModulus

**In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

### absoluteMagnitude

**In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

### magnitudePerPixel

**In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

### countRate

**In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

### plateScale

**In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

### angularSize

**In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

### sizeFromAngle

**In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

### focalPlaneAngle

**In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

### focalPlaneOffset

**In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

### diffractionLimit

**In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

### refractionFromApparent

**In plain words:** Tells you how much the air lifts a star, when you know where you see it.

### refractionFromTrue

**In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

### differentialRefraction

**In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

### refractionTanSeries

**In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

### signalToNoise

**In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

### exposureTime

**In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

### limitingSourceRate

**In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

### dawesLimit

**In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

### seeingFwhmFried

**In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

### seeingFwhmPower

**In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

### opticalDepthPowerLaw

**In plain words:** Scales an optical depth to another wavelength with a chosen exponent.

### angstromExponent

**In plain words:** Finds the wavelength exponent from two measured optical depths.

### rayleighOpticalDepth

**In plain words:** Scales molecular scattering with wavelength and air pressure.

### zenithDistanceRate

**In plain words:** Finds how fast zenith distance changes as hour angle increases.

### parallacticAngleRate

**In plain words:** Finds the field rotation rate as hour angle increases.

### magnitudeTotal

**In plain words:** Combines the light of a list of sources into one magnitude.

### surfaceBrightness

**In plain words:** Converts a pixel magnitude to brightness per unit area on the sky.

### apparentMagnitude

**In plain words:** Finds how bright a source looks at a given distance, without extinction.

### magnitudeErrorFromSnr

**In plain words:** Estimates the magnitude uncertainty from a signal-to-noise ratio.

### refractionShellFromApparent

**In plain words:** Finds atmospheric bending through a spherical shell from the apparent position.

### refractionShellFromTrue

**In plain words:** Finds atmospheric bending through a spherical shell from the true position.

### signalToNoiseCcd

**In plain words:** Predicts camera signal quality including digitization and sky-estimate noise.

### exposureTimeCcd

**In plain words:** Finds an exposure for a chosen signal quality including digitization and sky-estimate noise.

### limitingSourceRateCcd

**In plain words:** Finds the faintest source rate that reaches a chosen camera signal quality.

### ozoneColumnFromDobson

**In plain words:** Changes an ozone column from Dobson units to molecules per square centimetre.

### ozoneOpticalDepth

**In plain words:** Gives the optical depth of ozone for one cross section and one column.

### ozoneCrossSectionInterpolated

**In plain words:** Reads a cross section from your table by linear interpolation. It does not extrapolate.

### ozoneOpticalDepthFromTable

**In plain words:** Gives the ozone optical depth at a wavelength from your cross-section table.

### ozoneExtinctionMagnitude

**In plain words:** Gives the ozone extinction in magnitudes for an optical depth and an airmass.

### dustExtinctionRatio

**In plain words:** Calls the Rust function `dust_extinction_ratio` of the dust and spectrum conventions.

### dustExtinctionCoefficient

**In plain words:** Calls the Rust function `dust_extinction_coefficient` of the dust and spectrum conventions.

### dustExtinctionMagnitude

**In plain words:** Calls the Rust function `dust_extinction_magnitude` of the dust and spectrum conventions.

### fluxCorrectedForExtinction

**In plain words:** Calls the Rust function `flux_corrected_for_extinction` of the dust and spectrum conventions.

### colourExcessFromLineRatio

**In plain words:** Calls the Rust function `colour_excess_from_line_ratio` of the dust and spectrum conventions.

### stellarColourExcess

**In plain words:** Calls the Rust function `stellar_colour_excess` of the dust and spectrum conventions.

### airRefractivity

**In plain words:** Calls the Rust function `air_refractivity` of the dust and spectrum conventions.

### airWavelengthFromVacuum

**In plain words:** Calls the Rust function `air_wavelength_from_vacuum` of the dust and spectrum conventions.

### vacuumWavelengthFromAir

**In plain words:** Calls the Rust function `vacuum_wavelength_from_air` of the dust and spectrum conventions.

### velocityFromRedshift

**In plain words:** Calls the Rust function `velocity_from_redshift` of the dust and spectrum conventions.

### redshiftFromVelocity

**In plain words:** Calls the Rust function `redshift_from_velocity` of the dust and spectrum conventions.

### velocityFromWavelength

**In plain words:** Calls the Rust function `velocity_from_wavelength` of the dust and spectrum conventions.

### lineWidthKmS

**In plain words:** Calls the Rust function `line_width_km_s` of the dust and spectrum conventions.

### lineWidthIntrinsic

**In plain words:** Calls the Rust function `line_width_intrinsic` of the dust and spectrum conventions.

### kCorrectionPowerLaw

**In plain words:** Calls the Rust function `k_correction_power_law` of the dust and spectrum conventions.

### log10NuLNu

**In plain words:** Calls the Rust function `log10_nu_l_nu` of the dust and spectrum conventions.
<!-- END GENERATED FUNCTION TABLE -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
