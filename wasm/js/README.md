# @ricemath/astro-obs, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

This library does the sums that an observer of the night sky needs.
It answers questions like these: how much of a star's light does the air take away?
How long must the camera expose to get a clean picture?
How big is one pixel on the sky?
Amateur astronomers, students, and people who write software for telescopes use it.
For example, you plan to take a picture of a faint galaxy low in the sky.
You give the library the angle of the galaxy and the numbers of your camera.
It tells you how much light the air takes away and how long you must expose.
You can then plan the night before you go outside.
Each function takes plain numbers and gives back one number or an error.

The package has 83 functions, with types for TypeScript.
Every number comes from the packaged `astro-obs.wasm` file (WebAssembly, a compiled form of the Rust library).
The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/astro-obs
```

- Package: `@ricemath/astro-obs` on npm. The newest release is on npm; the install line above gets it.
- Node: use version 22 or later.
- Browsers: any browser that runs WebAssembly.
- Platforms: any system that runs Node 22 or a browser. The package has no native code.
- The package is an ES module only. It has TypeScript types in `astro-obs.d.ts`.

Import line:

```js
import { load, AstroObsError, STATUS } from "@ricemath/astro-obs";
```

## Quick start

Program 1 runs in Node. It gets two results:

```js
import { load } from "@ricemath/astro-obs";

const astro = await load();
console.log(astro.f64.airmassPlaneParallel(0.5)); // prints: 1.139493927324549
console.log(astro.f64.distanceModulus(100)); // prints: 5
```

Call `load()` with no argument in Node.
It reads `astro-obs.wasm` from the package.

Program 2 shows an error:

```js
import { load, AstroObsError } from "@ricemath/astro-obs";

const astro = await load();
try {
  astro.f64.airmassPlaneParallel(Number.NaN);
} catch (e) {
  if (e instanceof AstroObsError) console.log(e.code, e.input, e.reason); // prints: invalid_input zenith must be finite
}
```

In a browser, a bundler can move the `.wasm` file.
Load the file yourself and pass the bytes or a `WebAssembly.Module` to `load`:

```js
import { load } from "@ricemath/astro-obs";

const bytes = await (await fetch("/assets/astro-obs.wasm")).arrayBuffer();
const astro = await load(bytes);
// or: const astro = await load(await WebAssembly.compile(bytes));
console.log(astro.f64.plateScale(1000));
```

## Functions

### `ozoneColumnFromDobson`

- **Call:** `astro.f64.ozoneColumnFromDobson(dobson)`. Use `astro.f32.ozoneColumnFromDobson(...)` for single precision.
- **In plain words:** Changes an ozone column in Dobson units into molecules for each square centimetre. This function is in the Rust crate module `ricemath_astro_obs::ozone`.
- **Inputs:** Column in Dobson units, finite and nonnegative.
- **Result:** Molecules per square centimetre.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. Table calls do not extrapolate.
- **Example:**

```js
console.log(astro.f64.ozoneColumnFromDobson(1));
```

Printed result:

```text
26867801117984440
```

### `ozoneOpticalDepth`

- **Call:** `astro.f64.ozoneOpticalDepth(crossSection, dobson)`. Use `astro.f32.ozoneOpticalDepth(...)` for single precision.
- **In plain words:** Gives the optical depth of ozone for one wavelength, when you give the cross section of the molecule and the column. The crate has no cross-section data: you give it.
- **Inputs:** Cross section in cm² per molecule and column in Dobson units; both finite and nonnegative.
- **Result:** Dimensionless optical depth.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. Table calls do not extrapolate.
- **Example:**

```js
console.log(astro.f64.ozoneOpticalDepth(3e-21, 300));
```

Printed result:

```text
0.024181021006185997
```

### `ozoneExtinctionMagnitude`

- **Call:** `astro.f64.ozoneExtinctionMagnitude(opticalDepth, airmass)`. Use `astro.f32.ozoneExtinctionMagnitude(...)` for single precision.
- **In plain words:** Gives the dimming in magnitudes that an optical depth causes at an airmass.
- **Inputs:** Dimensionless optical depth and airmass, finite and nonnegative.
- **Result:** Extinction in magnitudes.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. Table calls do not extrapolate.
- **Example:**

```js
console.log(astro.f64.ozoneExtinctionMagnitude(0.1, 2));
```

Printed result:

```text
0.21714724095162594
```

### `ozoneCrossSectionInterpolated`

- **Call:** `astro.f64.ozoneCrossSectionInterpolated(wavelengths, crossSections, wavelength)`. Use `astro.f32.ozoneCrossSectionInterpolated(...)` for single precision.
- **In plain words:** Reads the cross section of ozone at a wavelength from your table, with a straight line between two table points.
- **Inputs:** Two arrays of equal length, at least two entries. Wavelengths are finite, positive and strictly increasing; cross sections are finite and nonnegative, in cm² per molecule. The finite query uses the same wavelength unit and lies inside the table.
- **Result:** Cross section in cm² per molecule.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. Table calls do not extrapolate.
- **Example:**

```js
console.log(astro.f64.ozoneCrossSectionInterpolated([500, 600], [2e-21, 4e-21], 550));
```

Printed result:

```text
2.9999999999999995e-21
```

### `ozoneOpticalDepthFromTable`

- **Call:** `astro.f64.ozoneOpticalDepthFromTable(wavelengths, crossSections, wavelength, dobson)`. Use `astro.f32.ozoneOpticalDepthFromTable(...)` for single precision.
- **In plain words:** Gives the optical depth of ozone at a wavelength, when you give a table of cross sections and the column.
- **Inputs:** The same table and query as ozoneCrossSectionInterpolated; dobson is finite, nonnegative and in Dobson units.
- **Result:** Dimensionless optical depth.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. Table calls do not extrapolate.
- **Example:**

```js
console.log(astro.f64.ozoneOpticalDepthFromTable([500, 600], [2e-21, 4e-21], 550, 300));
```

Printed result:

```text
0.024181021006185993
```


`load(source?)` returns a promise of an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
The objects `f64` and `f32` have the same members.
The `f32` calls round each argument to single precision (32-bit floating point) and give the result as a JavaScript number.
`f64.call(name, args)` calls a function by its snake_case name with a flat list of numbers.
Each section below shows the `f64` call.

| Function | Use |
|---|---|
| [`airmassPlaneParallel`](#airmassplaneparallel) | Tells you how much air a star's light crosses when you treat the air as a flat sheet. |
| [`airmassSpherical`](#airmassspherical) | Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. |
| [`airmassExponential`](#airmassexponential) | Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. |
| [`airmassYoungIrvine`](#airmassyoungirvine) | Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith. |
| [`airmassHardie`](#airmasshardie) | Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith. |
| [`airmassRozenberg`](#airmassrozenberg) | Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon. |
| [`airmassKastenYoung`](#airmasskastenyoung) | Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon. |
| [`airmassYoung`](#airmassyoung) | Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon. |
| [`airmassPickering`](#airmasspickering) | Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon. |
| [`refractionFromApparent`](#refractionfromapparent) | Tells you how much the air lifts a star, when you know where you see it. |
| [`refractionFromTrue`](#refractionfromtrue) | Tells you how much the air lifts a star, when you know where the star truly is. |
| [`differentialRefraction`](#differentialrefraction) | Tells you how far apart the air puts two colours of one star. |
| [`refractionTanSeries`](#refractiontanseries) | Gives the bend of the air from a short formula with your own two coefficients. |
| [`zenithDistance`](#zenithdistance) | Tells you how far an object is from straight overhead. |
| [`parallacticAngle`](#parallacticangle) | Tells you how the up direction of the sky tilts at an object. |
| [`hourAngleAtZenithDistance`](#hourangleatzenithdistance) | Tells you when an object reaches a zenith distance that you choose. |
| [`observedMagnitude`](#observedmagnitude) | Tells you how faint a star looks from the ground, when you know its brightness above the air. |
| [`extraAtmosphericMagnitude`](#extraatmosphericmagnitude) | Tells you how bright a star is above the air, when you measured it from the ground. |
| [`transmission`](#transmission) | Tells you what part of the light gets through the air. |
| [`extinctionFromOpticalDepth`](#extinctionfromopticaldepth) | Changes the opaqueness of the air into the extinction in magnitudes. |
| [`opticalDepthFromExtinction`](#opticaldepthfromextinction) | Changes the extinction in magnitudes into the opaqueness of the air. |
| [`magnitudeFromFluxRatio`](#magnitudefromfluxratio) | Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other. |
| [`fluxRatioFromMagnitude`](#fluxratiofrommagnitude) | Tells you how many times brighter one source is than another, when you know the difference in their magnitudes. |
| [`magnitudeSum`](#magnitudesum) | Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars. |
| [`distanceModulus`](#distancemodulus) | Tells you the difference between the apparent and the true brightness of a star, when you know its distance. |
| [`distanceFromModulus`](#distancefrommodulus) | Tells you how far away a star is, when you know its distance modulus. |
| [`absoluteMagnitude`](#absolutemagnitude) | Tells you how bright a star would look from 10 parsec away. |
| [`magnitudePerPixel`](#magnitudeperpixel) | Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond. |
| [`countRate`](#countrate) | Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera. |
| [`abMagnitude`](#abmagnitude) | Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. |
| [`fluxDensityFromAb`](#fluxdensityfromab) | Gives the flux density in jansky of a source, when you know its AB magnitude. |
| [`stMagnitude`](#stmagnitude) | Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. |
| [`fluxDensityFromSt`](#fluxdensityfromst) | Gives the flux density per angstrom of a source, when you know its ST magnitude. |
| [`fluxNuFromLambda`](#fluxnufromlambda) | Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. |
| [`fluxLambdaFromNu`](#fluxlambdafromnu) | Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. |
| [`plateScale`](#platescale) | Tells you how many radians of sky fit in one unit of length on the camera sensor. |
| [`angularSize`](#angularsize) | Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length. |
| [`sizeFromAngle`](#sizefromangle) | Tells you how long a patch of sky is on the sensor, when you know the angle. |
| [`focalPlaneAngle`](#focalplaneangle) | Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre. |
| [`focalPlaneOffset`](#focalplaneoffset) | Tells you where on the sensor a point of the sky lands, when you know its angle from the centre. |
| [`diffractionLimit`](#diffractionlimit) | Tells you the smallest detail that a telescope can show, set by the wave nature of light. |
| [`dawesLimit`](#daweslimit) | Tells you the smallest gap between two stars that a telescope can separate, from its aperture alone. |
| [`seeingFwhmFried`](#seeingfwhmfried) | Tells you how wide a star looks through the air, when you know the Fried length of the air at the observing wavelength. |
| [`seeingFwhmPower`](#seeingfwhmpower) | Moves a measured star width from one wavelength to another, using the rule that the air blurs bluer light more. |
| [`signalToNoise`](#signaltonoise) | Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time. |
| [`exposureTime`](#exposuretime) | Tells you how long to expose to reach the signal-to-noise ratio that you want. |
| [`limitingSourceRate`](#limitingsourcerate) | Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time. |
| [`langleyFit`](#langleyfit) | Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. |
| [`opticalDepthPowerLaw`](#opticaldepthpowerlaw) | Tells you how opaque the air is at one wavelength, when you know it at another wavelength and know how fast it changes with colour. |
| [`angstromExponent`](#angstromexponent) | Finds how fast the optical depth of the air changes with wavelength, from two depth values at two wavelengths. |
| [`rayleighOpticalDepth`](#rayleighopticaldepth) | Tells you how much the gas molecules of the air scatter light at one wavelength and one air pressure. |
| [`zenithDistanceRate`](#zenithdistancerate) | Tells you how fast the zenith distance of a star changes for a small change of the hour angle. |
| [`parallacticAngleRate`](#parallacticanglerate) | Tells you how fast the parallactic angle of a star changes for a small change of the hour angle. |
| [`magnitudeTotal`](#magnitudetotal) | Tells you the total magnitude of a list of sources that you cannot tell apart, for example the stars of a close group. |
| [`surfaceBrightness`](#surfacebrightness) | Turns the magnitude of the light in one pixel into magnitudes for each square arcsecond. |
| [`apparentMagnitude`](#apparentmagnitude) | Tells you how bright a star looks from a given distance, when you know how bright it is at 10 parsecs. |
| [`magnitudeErrorFromSnr`](#magnitudeerrorfromsnr) | Tells you the error of a magnitude from the signal-to-noise ratio of the measurement. |
| [`refractionShellFromApparent`](#refractionshellfromapparent) | Tells you how much the air bends the light of a star that you see at a given angle, when the air is a round shell around the planet. |
| [`refractionShellFromTrue`](#refractionshellfromtrue) | Tells you how much the air bends the light of a star that is at a given true angle, when the air is a round shell around the planet. |
| [`signalToNoiseCcd`](#signaltonoiseccd) | Tells you how clean a measurement will be with a CCD camera, with the noise of the sky estimate and of the digitiser added. |
| [`exposureTimeCcd`](#exposuretimeccd) | Tells you how long to expose with a CCD camera to reach a signal-to-noise ratio, with the noise of the sky estimate and of the digitiser added. |
| [`limitingSourceRateCcd`](#limitingsourcerateccd) | Tells you the faintest source rate that reaches a signal-to-noise ratio in a given time with a CCD camera. |

### `airmassPlaneParallel`

- **In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

- **Call:** `astro.f64.airmassPlaneParallel(zenith)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.airmassPlaneParallel(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `number` | radians | angle from straight overhead, in radians. | At least 0 and less than pi/2 (about 1.5708). |

- **Result:** `number`. The airmass. It has no unit. It is 1 straight overhead.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `zenith` is not a finite number, is below 0, or is pi/2 or more. Throws `AstroObsError` with code `no_value` when the result is too large for the number type. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.airmassPlaneParallel(0.5));
```

Printed result:

```text
1.139493927324549
```

- **Method:** It returns 1 divided by the cosine of the zenith angle.

### `airmassSpherical`

- **In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

- **Call:** `astro.f64.airmassSpherical(zenith, radiusRatio)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.airmassSpherical(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `number` | radians | angle from straight overhead, in radians. | From 0 to pi/2, including pi/2. |
| `radiusRatio` | `number` | none | planet radius divided by the height of the air shell. | It has no unit. It must be above 0 and at most the largest number of the type divided by 4. Use one length unit for both lengths. |

- **Result:** `number`. The airmass. It has no unit.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `zenith` or `radius_ratio` is outside its range. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.airmassSpherical(1.2, 800));
```

Printed result:

```text
2.748399681503996
```

- **Method:** It finds the length of a straight line through a round shell of air and divides it by the shell height.

### `airmassExponential`

- **In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

- **Call:** `astro.f64.airmassExponential(zenith, radiusRatio)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.airmassExponential(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `number` | radians | angle from straight overhead, in radians. | From 0 to pi/2, including pi/2. |
| `radiusRatio` | `number` | none | planet radius divided by the scale height (the height over which the air density falls by a factor of e). | It has no unit. It must be above 0 and at most the largest number of the type divided by 4. |

- **Result:** `number`. The airmass. It has no unit. It is exactly 1 straight overhead.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `zenith` or `radius_ratio` is outside its range. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.airmassExponential(1.2, 800));
```

Printed result:

```text
2.7375043807154085
```

- **Method:** It adds up the air density along the ray with a numerical integral.

### `airmassYoungIrvine`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

- **Call:** `astro.f64.airmassYoungIrvine(zenith)` (returns `number`). The same call on `astro.f32` rounds the argument and each step to single precision: `astro.f32.airmassYoungIrvine(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `number` | radians | true zenith angle, the angle from straight overhead. | From 0 to 80 degrees (in radians), including the limit. |

- **Result:** `number`. The airmass. It has no unit. It is about 1 straight overhead and 5.536504 at the top of the range.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `zenith` is not finite or is outside its range. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.airmassYoungIrvine(1.2));
```

Printed result:

```text
2.737793881828502
```

- **Method:** It uses the Young and Irvine fit of the secant of the true zenith angle.

### `airmassHardie`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

- **Call:** `astro.f64.airmassHardie(zenith)` (returns `number`). The same call on `astro.f32` rounds the argument and each step to single precision: `astro.f32.airmassHardie(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `number` | radians | apparent zenith angle, the angle from straight overhead. | From 0 to 85 degrees (in radians), including the limit. |

- **Result:** `number`. The airmass. It has no unit. It is about 1 straight overhead and 10.210604 at the top of the range.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `zenith` is not finite or is outside its range. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.airmassHardie(1.2));
```

Printed result:

```text
2.743199702546221
```

- **Method:** It uses the Hardie polynomial in the secant of the apparent zenith angle.

### `airmassRozenberg`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

- **Call:** `astro.f64.airmassRozenberg(zenith)` (returns `number`). The same call on `astro.f32` rounds the argument and each step to single precision: `astro.f32.airmassRozenberg(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `number` | radians | apparent zenith angle, the angle from straight overhead. | From 0 to pi/2, including pi/2. |

- **Result:** `number`. The airmass. It has no unit. It is about 1 straight overhead and 40 at the top of the range.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `zenith` is not finite or is outside its range. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.airmassRozenberg(1.2));
```

Printed result:

```text
2.7561714526746917
```

- **Method:** It uses the Rozenberg formula. It gives 40 at the horizon.

### `airmassKastenYoung`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

- **Call:** `astro.f64.airmassKastenYoung(zenith)` (returns `number`). The same call on `astro.f32` rounds the argument and each step to single precision: `astro.f32.airmassKastenYoung(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `number` | radians | apparent zenith angle, the angle from straight overhead. | From 0 to pi/2, including pi/2. |

- **Result:** `number`. The airmass. It has no unit. It is about 1 straight overhead and about 38 at the top of the range.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `zenith` is not finite or is outside its range. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.airmassKastenYoung(1.2));
```

Printed result:

```text
2.742636749503854
```

- **Method:** It uses the Kasten and Young formula. It gives about 38 at the horizon.

### `airmassYoung`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

- **Call:** `astro.f64.airmassYoung(zenith)` (returns `number`). The same call on `astro.f32` rounds the argument and each step to single precision: `astro.f32.airmassYoung(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `number` | radians | true zenith angle, the angle from straight overhead. | From 0 to pi/2, including pi/2. |

- **Result:** `number`. The airmass. It has no unit. It is about 1 straight overhead and about 31.7 at the top of the range.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `zenith` is not finite or is outside its range. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.airmassYoung(1.2));
```

Printed result:

```text
2.735791483818905
```

- **Method:** It uses the Young formula for the true zenith angle. It gives about 31.7 at the horizon.

### `airmassPickering`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

- **Call:** `astro.f64.airmassPickering(zenith)` (returns `number`). The same call on `astro.f32` rounds the argument and each step to single precision: `astro.f32.airmassPickering(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `number` | radians | apparent zenith angle, the angle from straight overhead. | From 0 to pi/2, including pi/2. |

- **Result:** `number`. The airmass. It has no unit. It is about 1 straight overhead and about 38.8 at the top of the range.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `zenith` is not finite or is outside its range. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.airmassPickering(1.2));
```

Printed result:

```text
2.739974710501833
```

- **Method:** It uses the Pickering formula. It gives about 38.8 at the horizon.

### `refractionFromApparent`

- **In plain words:** Tells you how much the air lifts a star, when you know where you see it.

- **Call:** `astro.f64.refractionFromApparent(apparentZenith, index)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.refractionFromApparent(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `apparentZenith` | `number` | radians | seen zenith distance, in radians, from 0 to pi/2. | any finite number |
| `index` | `number` | none | refractive index of the air at the ground. | No unit. At least 1 (air is about 1.0003). |

- **Result:** `number`. The size of the bend, in radians.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `apparent_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.refractionFromApparent(0.8, 1.0003));
```

Printed result:

```text
0.00030894070862642507
```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `refractionFromTrue`

- **In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

- **Call:** `astro.f64.refractionFromTrue(trueZenith, index)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.refractionFromTrue(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `trueZenith` | `number` | radians | true zenith distance, in radians, from 0 to pi/2. | any finite number |
| `index` | `number` | see meaning | refractive index of the air at the ground. | At least 1. |

- **Result:** `number`. The size of the bend, in radians.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `true_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.refractionFromTrue(0.8, 1.0003));
```

Printed result:

```text
0.0003087498564360818
```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `differentialRefraction`

- **In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

- **Call:** `astro.f64.differentialRefraction(trueZenith, index1, index2)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.differentialRefraction(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `trueZenith` | `number` | radians | in radians, from 0 to pi/2. | any finite number |
| `index1` | `number` | see meaning | refractive index for the first colour. | At least 1. |
| `index2` | `number` | see meaning | refractive index for the second colour. | At least 1. |

- **Result:** `number`. The difference between the two bends, in radians. It changes sign when you swap the colours.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `true_zenith` is outside its range, or an index is below 1 or not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.differentialRefraction(0.8, 1.0003, 1.0002));
```

Printed result:

```text
-0.00010288513906480438
```

- **Method:** It subtracts the two refraction values.

### `refractionTanSeries`

- **In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

- **Call:** `astro.f64.refractionTanSeries(apparentZenith, a, b)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.refractionTanSeries(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `apparentZenith` | `number` | radians | in radians, at least 0 and less than pi/2. | any finite number |
| `a` | `number` | radians | first coefficient, in radians. | Finite. |
| `b` | `number` | radians | second coefficient, in radians. | Finite. |

- **Result:** `number`. The size of the bend, in radians.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `apparent_zenith` is outside its range, or `a` or `b` is not finite. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.refractionTanSeries(0.8, 0.00029, -0.00000033));
```

Printed result:

```text
0.0002982349611216836
```

- **Method:** It returns a times the tangent of the zenith angle plus b times its cube.

### `zenithDistance`

- **In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

- **Call:** `astro.f64.zenithDistance(hourAngle, declination, latitude)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.zenithDistance(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hourAngle` | `number` | radians | how far the object is west of the north-south line in the sky, in radians. | Finite. West is positive. |
| `declination` | `number` | radians | the angle of the object north of the sky equator, in radians. | From minus pi/2 to pi/2. |
| `latitude` | `number` | radians | the angle of the observer north of the Earth equator, in radians. | From minus pi/2 to pi/2. |

- **Result:** `number`. The zenith distance, in radians, from 0 to pi.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an input is not finite or is outside its range. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.zenithDistance(0.3, 0.2, 0.7));
```

Printed result:

```text
0.5659063845204186
```

- **Method:** It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.

### `parallacticAngle`

- **In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

- **Call:** `astro.f64.parallacticAngle(hourAngle, declination, latitude)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.parallacticAngle(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hourAngle` | `number` | radians | how far the object is west of the north-south line in the sky, in radians. | Finite. West is positive. |
| `declination` | `number` | radians | the angle of the object north of the sky equator, in radians. | From minus pi/2 to pi/2. |
| `latitude` | `number` | radians | the angle of the observer north of the Earth equator, in radians. | From minus pi/2 to pi/2. |

- **Result:** `number`. The parallactic angle, in radians, from minus pi to pi.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an input is not finite or is outside its range. Throws `AstroObsError` with code `no_value` when the object is at the zenith, where the angle has no value, or when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.parallacticAngle(0.3, 0.2, 0.7));
```

Printed result:

```text
0.4351522349437578
```

- **Method:** It takes the arctangent of two parts of the direction of the zenith.

### `hourAngleAtZenithDistance`

- **In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

- **Call:** `astro.f64.hourAngleAtZenithDistance(zenith, declination, latitude)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.hourAngleAtZenithDistance(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `number` | radians | wanted zenith distance, in radians. | From 0 to pi. |
| `declination` | `number` | radians | the angle of the object north of the sky equator, in radians. | From minus pi/2 to pi/2. |
| `latitude` | `number` | radians | the angle of the observer north of the Earth equator, in radians. | From minus pi/2 to pi/2. |

- **Result:** `number`. The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an input is not finite or is outside its range. Throws `AstroObsError` with code `no_value` when the object never reaches that zenith distance at this latitude. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.hourAngleAtZenithDistance(0.5, 0.2, 0.7));
```

Printed result:

```text
8.42659245852102e-9
```

- **Method:** It solves the spherical law of cosines for the hour angle.

### `observedMagnitude`

- **In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

- **Call:** `astro.f64.observedMagnitude(magnitude, coefficient, airmass)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.observedMagnitude(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `number` | magnitudes | brightness above the air, in magnitudes. | Any finite number. |
| `coefficient` | `number` | magnitudes | extinction in magnitudes for each unit of airmass. | Any finite number. |
| `airmass` | `number` | none | no unit. | Finite and at least 0. |

- **Result:** `number`. The magnitude seen from the ground, in magnitudes.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an input is not finite, or `airmass` is below 0. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.observedMagnitude(12, 0.2, 1.5));
```

Printed result:

```text
12.3
```

- **Method:** It adds the coefficient times the airmass to the magnitude.

### `extraAtmosphericMagnitude`

- **In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

- **Call:** `astro.f64.extraAtmosphericMagnitude(magnitude, coefficient, airmass)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.extraAtmosphericMagnitude(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `number` | magnitudes | measured brightness, in magnitudes. | Any finite number. |
| `coefficient` | `number` | magnitudes | extinction in magnitudes for each unit of airmass. | Any finite number. |
| `airmass` | `number` | none | no unit. | Finite and at least 0. |

- **Result:** `number`. The magnitude above the air, in magnitudes.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an input is not finite, or `airmass` is below 0. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.extraAtmosphericMagnitude(12.3, 0.2, 1.5));
```

Printed result:

```text
12
```

- **Method:** It subtracts the coefficient times the airmass from the magnitude.

### `transmission`

- **In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

- **Call:** `astro.f64.transmission(opticalDepth, airmass)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.transmission(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `opticalDepth` | `number` | none | how opaque the air is. | No unit. Finite and at least 0. |
| `airmass` | `number` | none | no unit. | Finite and at least 0. |

- **Result:** `number`. A number from 0 to 1. It has no unit.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `optical_depth` or `airmass` is not finite or is below 0. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.transmission(0.2, 1.5));
```

Printed result:

```text
0.7408182206817178
```

- **Method:** It returns e raised to minus the optical depth times the airmass.

### `extinctionFromOpticalDepth`

- **In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

- **Call:** `astro.f64.extinctionFromOpticalDepth(opticalDepth)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.extinctionFromOpticalDepth(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `opticalDepth` | `number` | none | how opaque the air is. | No unit. Any finite number, also below 0. |

- **Result:** `number`. The extinction coefficient, in magnitudes for each unit of airmass.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `optical_depth` is not finite. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.extinctionFromOpticalDepth(0.2));
```

Printed result:

```text
0.21714724095162594
```

- **Method:** It multiplies the optical depth by 2.5 times the base-10 logarithm of e.

### `opticalDepthFromExtinction`

- **In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

- **Call:** `astro.f64.opticalDepthFromExtinction(coefficient)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.opticalDepthFromExtinction(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coefficient` | `number` | magnitudes | extinction in magnitudes for each unit of airmass. | Any finite number. |

- **Result:** `number`. The optical depth. It has no unit.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `coefficient` is not finite. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.opticalDepthFromExtinction(0.2));
```

Printed result:

```text
0.1842068074395237
```

- **Method:** It multiplies the coefficient by 0.4 times the natural logarithm of 10.

### `magnitudeFromFluxRatio`

- **In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

- **Call:** `astro.f64.magnitudeFromFluxRatio(ratio)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.magnitudeFromFluxRatio(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | `number` | none | flux of the first source divided by flux of the second. | No unit. Finite and above 0. |

- **Result:** `number`. The magnitude of the first source minus the magnitude of the second, in magnitudes.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `ratio` is not finite or is 0 or below. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.magnitudeFromFluxRatio(100));
```

Printed result:

```text
-5
```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the ratio.

### `fluxRatioFromMagnitude`

- **In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

- **Call:** `astro.f64.fluxRatioFromMagnitude(magnitudeDifference)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.fluxRatioFromMagnitude(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitudeDifference` | `number` | magnitudes | magnitude of the first source minus magnitude of the second, in magnitudes. | Any finite number. |

- **Result:** `number`. The flux of the first source divided by the flux of the second. No unit.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `magnitude_difference` is not finite. Throws `AstroObsError` with code `no_value` when the result is too large or not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.fluxRatioFromMagnitude(5));
```

Printed result:

```text
0.009999999999999995
```

- **Method:** It raises 10 to the power of minus 0.4 times the difference.

### `magnitudeSum`

- **In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

- **Call:** `astro.f64.magnitudeSum(magnitude1, magnitude2)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.magnitudeSum(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude1` | `number` | magnitudes | in magnitudes. | Finite. |
| `magnitude2` | `number` | magnitudes | in magnitudes, in the same system. | Finite. |

- **Result:** `number`. The magnitude of both sources together, in magnitudes.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an input is not finite. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.magnitudeSum(10, 10));
```

Printed result:

```text
9.247425010840047
```

- **Method:** It adds the two fluxes and changes the sum back into a magnitude.

### `distanceModulus`

- **In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

- **Call:** `astro.f64.distanceModulus(distancePc)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.distanceModulus(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distancePc` | `number` | see meaning | distance in parsec (1 parsec is about 3.26 light years). | Finite and above 0. |

- **Result:** `number`. The distance modulus, in magnitudes.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `distance_pc` is not finite or is 0 or below. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.distanceModulus(100));
```

Printed result:

```text
5
```

- **Method:** It returns 5 times the base-10 logarithm of the distance, minus 5.

### `distanceFromModulus`

- **In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

- **Call:** `astro.f64.distanceFromModulus(modulus)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.distanceFromModulus(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `modulus` | `number` | magnitudes | apparent magnitude minus absolute magnitude, in magnitudes. | Finite. |

- **Result:** `number`. The distance, in parsec.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `modulus` is not finite. Throws `AstroObsError` with code `no_value` when the result is too large or not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.distanceFromModulus(5));
```

Printed result:

```text
100.00000000000001
```

- **Method:** It returns 10 raised to the power of (modulus plus 5) divided by 5.

### `absoluteMagnitude`

- **In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

- **Call:** `astro.f64.absoluteMagnitude(magnitude, distancePc)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.absoluteMagnitude(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `number` | magnitudes | apparent magnitude, in magnitudes. | Finite. |
| `distancePc` | `number` | see meaning | distance in parsec. | Finite and above 0. |

- **Result:** `number`. The absolute magnitude, in magnitudes.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.absoluteMagnitude(10, 100));
```

Printed result:

```text
5
```

- **Method:** It subtracts the distance modulus from the apparent magnitude.

### `magnitudePerPixel`

- **In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

- **Call:** `astro.f64.magnitudePerPixel(surfaceBrightness, pixelArea)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.magnitudePerPixel(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surfaceBrightness` | `number` | see meaning | magnitudes for each square arcsecond. | Finite. |
| `pixelArea` | `number` | square arcseconds | area of one pixel, in square arcseconds. | Finite and above 0. |

- **Result:** `number`. The magnitude of one pixel, in magnitudes.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.magnitudePerPixel(22, 4));
```

Printed result:

```text
20.494850021680094
```

- **Method:** It adds 2.5 times the base-10 logarithm of the pixel area.

### `countRate`

- **In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

- **Call:** `astro.f64.countRate(magnitude, zeroPoint)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.countRate(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `number` | magnitudes | of the source, in magnitudes. | Finite. |
| `zeroPoint` | `number` | see meaning | the magnitude that gives 1 count in one time unit. | Finite. |

- **Result:** `number`. The count rate, in counts for each time unit of the zero point.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an input is not finite. Throws `AstroObsError` with code `no_value` when the result is too large or not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.countRate(15, 25));
```

Printed result:

```text
10000.00000000001
```

- **Method:** It raises 10 to the power of 0.4 times (zero point minus magnitude).

### `abMagnitude`

- **In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

- **Call:** `astro.f64.abMagnitude(fluxDensity)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.abMagnitude(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluxDensity` | `number` | see meaning | flux density per unit of frequency, in jansky. | Finite and above 0. |

- **Result:** `number`. The AB magnitude, in magnitudes.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `flux_density` is not finite or is 0 or below. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.abMagnitude(3631));
```

Printed result:

```text
-0.00006562228223039313
```

- **Method:** It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.

### `fluxDensityFromAb`

- **In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

- **Call:** `astro.f64.fluxDensityFromAb(magnitude)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.fluxDensityFromAb(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `number` | see meaning | AB magnitude. | Any finite number. |

- **Result:** `number`. The flux density per unit of frequency, in jansky.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `magnitude` is not finite. Throws `AstroObsError` with code `no_value` when the result is too large or not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.fluxDensityFromAb(0));
```

Printed result:

```text
3630.780547701019
```

- **Method:** It raises 10 to the power of 0.4 times (8.90 minus the magnitude).

### `stMagnitude`

- **In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

- **Call:** `astro.f64.stMagnitude(fluxDensity)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.stMagnitude(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluxDensity` | `number` | see meaning | flux density per unit of wavelength, in erg per second per square centimetre per angstrom. | Finite and above 0. |

- **Result:** `number`. The ST magnitude, in magnitudes.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `flux_density` is not finite or is 0 or below. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.stMagnitude(3.63e-9));
```

Printed result:

```text
0.00023343740971526472
```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.

### `fluxDensityFromSt`

- **In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

- **Call:** `astro.f64.fluxDensityFromSt(magnitude)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.fluxDensityFromSt(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `number` | see meaning | ST magnitude. | Any finite number. |

- **Result:** `number`. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `magnitude` is not finite. Throws `AstroObsError` with code `no_value` when the result is too large or not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.fluxDensityFromSt(0));
```

Printed result:

```text
3.6307805477010094e-9
```

- **Method:** It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).

### `fluxNuFromLambda`

- **In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

- **Call:** `astro.f64.fluxNuFromLambda(fluxDensity, wavelength)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.fluxNuFromLambda(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluxDensity` | `number` | see meaning | per unit of wavelength, in erg per second per square centimetre per angstrom. | Any finite number, also below 0. |
| `wavelength` | `number` | see meaning | in angstrom. | Finite and above 0. |

- **Result:** `number`. The flux density per unit of frequency, in jansky.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.fluxNuFromLambda(1, 500));
```

Printed result:

```text
8339102379.953801
```

- **Method:** It multiplies by the wavelength squared and a fixed unit factor.

### `fluxLambdaFromNu`

- **In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

- **Call:** `astro.f64.fluxLambdaFromNu(fluxDensity, wavelength)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.fluxLambdaFromNu(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluxDensity` | `number` | see meaning | per unit of frequency, in jansky. | Any finite number, also below 0. |
| `wavelength` | `number` | see meaning | in angstrom. | Finite and above 0. |

- **Result:** `number`. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.fluxLambdaFromNu(1, 500));
```

Printed result:

```text
1.199169832e-10
```

- **Method:** It divides by the wavelength squared and a fixed unit factor.

### `plateScale`

- **In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

- **Call:** `astro.f64.plateScale(focalLength)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.plateScale(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `number` | see meaning | length of the telescope focus. | Finite and above 0. The result uses the same unit. |

- **Result:** `number`. Radians for each unit of length.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `focal_length` is not finite or is 0 or below. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.plateScale(1000));
```

Printed result:

```text
0.001
```

- **Method:** It returns 1 divided by the focal length.

### `angularSize`

- **In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

- **Call:** `astro.f64.angularSize(size, focalLength)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.angularSize(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `size` | `number` | see meaning | length of the pixel or sensor, centred on the axis. | Finite and at least 0. |
| `focalLength` | `number` | see meaning | in the same unit as `size`. | Finite and above 0. |

- **Result:** `number`. The angle, in radians.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.angularSize(0.01, 1000));
```

Printed result:

```text
0.000009999999999916668
```

- **Method:** It returns 2 times the arctangent of the size divided by twice the focal length.

### `sizeFromAngle`

- **In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

- **Call:** `astro.f64.sizeFromAngle(angle, focalLength)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.sizeFromAngle(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `number` | radians | in radians, at least 0 and less than pi. | any finite number |
| `focalLength` | `number` | see meaning | above 0. | The result uses its unit. |

- **Result:** `number`. The length on the sensor, in the unit of `focal_length`.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.sizeFromAngle(0.001, 1000));
```

Printed result:

```text
1.0000000833333418
```

- **Method:** It returns 2 times the focal length times the tangent of half the angle.

### `focalPlaneAngle`

- **In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

- **Call:** `astro.f64.focalPlaneAngle(offset, focalLength)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.focalPlaneAngle(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `offset` | `number` | see meaning | signed distance from the centre of the sensor. | Any finite number. |
| `focalLength` | `number` | see meaning | in the same unit. | Finite and above 0. |

- **Result:** `number`. The angle from the axis, in radians.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `offset` is not finite, or `focal_length` is not finite or is 0 or below. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.focalPlaneAngle(1, 1000));
```

Printed result:

```text
0.0009999996666668668
```

- **Method:** It returns the arctangent of the offset divided by the focal length.

### `focalPlaneOffset`

- **In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

- **Call:** `astro.f64.focalPlaneOffset(angle, focalLength)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.focalPlaneOffset(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `number` | radians | in radians, between minus pi/2 and pi/2, not including the ends. | any finite number |
| `focalLength` | `number` | see meaning | above 0. | The result uses its unit. |

- **Result:** `number`. The signed distance from the centre, in the unit of `focal_length`.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.focalPlaneOffset(0.001, 1000));
```

Printed result:

```text
1.0000003333334668
```

- **Method:** It returns the focal length times the tangent of the angle.

### `diffractionLimit`

- **In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

- **Call:** `astro.f64.diffractionLimit(wavelength, aperture)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.diffractionLimit(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `wavelength` | `number` | see meaning | of the light. | Finite and above 0. |
| `aperture` | `number` | see meaning | diameter of the telescope opening, in the same unit as the wavelength. | Finite and above 0. |

- **Result:** `number`. The radius of the first dark ring of the blur of a point, in radians.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `wavelength` or `aperture` is not finite or is 0 or below. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.diffractionLimit(5.5e-7, 0.2));
```

Printed result:

```text
0.000003354092200989176
```

- **Method:** It returns 1.22 times the wavelength divided by the aperture.

### `dawesLimit`

- **In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

- **Call:** `astro.f64.dawesLimit(aperture)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.dawesLimit(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aperture` | `number` | millimetres | diameter of the telescope opening. | Finite and above 0. |

- **Result:** `number`. The smallest separable angle, in radians.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `aperture` is not finite or is 0 or below. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.dawesLimit(200));
```

Printed result:

```text
0.0000028119193504353087
```

- **Method:** It returns 116 divided by the aperture in millimetres, in arcseconds, converted to radians (Dawes, 1867).

### `seeingFwhmFried`

- **In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

- **Call:** `astro.f64.seeingFwhmFried(wavelength, r0)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.seeingFwhmFried(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `wavelength` | `number` | see meaning | of the light. | Finite and above 0. |
| `r0` | `number` | same as wavelength | Fried length of the air at the observing wavelength. | Finite and above 0. |

- **Result:** `number`. The long-exposure width of a star, in radians.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when `wavelength` or `r0` is not finite or is 0 or below. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.seeingFwhmFried(5.0e-7, 0.1));
```

Printed result:

```text
0.0000049
```

- **Method:** It returns 0.98 times the wavelength divided by r0 (Fried, 1966).

### `seeingFwhmPower`

- **In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

- **Call:** `astro.f64.seeingFwhmPower(fwhmRef, wavelength, referenceWavelength)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.seeingFwhmPower(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fwhmRef` | `number` | radians | star width measured at the reference wavelength. | Finite and above 0. |
| `wavelength` | `number` | see meaning | wavelength for the new width. | Finite and above 0. |
| `referenceWavelength` | `number` | same as wavelength | wavelength at which `fwhmRef` was measured. | Finite and above 0. |

- **Result:** `number`. The star width at `wavelength`, in radians.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an argument is not finite or is 0 or below. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.seeingFwhmPower(1.0e-5, 5.0e-7, 5.5e-7));
```

Printed result:

```text
0.000010192448764914567
```

- **Method:** It returns `fwhmRef` times the ratio of the wavelengths to the power -1/5 (Kolmogorov scaling).

### `signalToNoise`

- **In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

- **Call:** `astro.f64.signalToNoise(sourceRate, skyRate, darkRate, readNoise, pixels, exposure)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.signalToNoise(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sourceRate` | `number` | see meaning | electrons for each time unit from the whole source. | Finite and at least 0. |
| `skyRate` | `number` | see meaning | electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
| `darkRate` | `number` | see meaning | electrons for each pixel for each time unit from the camera heat. | Finite and at least 0. |
| `readNoise` | `number` | see meaning | electrons (rms) for each pixel from the camera read-out. | Finite and at least 0. |
| `pixels` | `number` | see meaning | number of pixels in the aperture. | A part of a pixel is allowed. Finite and above 0. |
| `exposure` | `number` | see meaning | time, in the time unit of the rates. | Finite and above 0. |

- **Result:** `number`. The signal-to-noise ratio. It has no unit.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an input is not finite or is outside its range. Throws `AstroObsError` with code `no_value` when all noise and the source are 0, or the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.signalToNoise(100, 5, 0.1, 5, 20, 60));
```

Printed result:

```text
53.409876399303776
```

- **Method:** It divides the source count by the square root of the total variance of the counts.

### `exposureTime`

- **In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

- **Call:** `astro.f64.exposureTime(snr, sourceRate, skyRate, darkRate, readNoise, pixels)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.exposureTime(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `number` | see meaning | wanted ratio. | Finite and above 0. |
| `sourceRate` | `number` | see meaning | electrons for each time unit. | Finite and above 0. |
| `skyRate` | `number` | see meaning | electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
| `darkRate` | `number` | see meaning | electrons for each pixel for each time unit from the camera heat. | Finite and at least 0. |
| `readNoise` | `number` | see meaning | electrons (rms) for each pixel from the camera read-out. | Finite and at least 0. |
| `pixels` | `number` | see meaning | number of pixels in the aperture. | A part of a pixel is allowed. Finite and above 0. |

- **Result:** `number`. The exposure time, in the time unit of the rates.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an input is not finite or is outside its range. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.exposureTime(10, 100, 5, 0.1, 5, 20));
```

Printed result:

```text
3.4635892076710806
```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the time.

### `limitingSourceRate`

- **In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

- **Call:** `astro.f64.limitingSourceRate(snr, exposure, skyRate, darkRate, readNoise, pixels)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.limitingSourceRate(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `number` | see meaning | wanted ratio. | Finite and above 0. |
| `exposure` | `number` | see meaning | time, in the time unit of the rates. | Finite and above 0. |
| `skyRate` | `number` | see meaning | electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
| `darkRate` | `number` | see meaning | electrons for each pixel for each time unit from the camera heat. | Finite and at least 0. |
| `readNoise` | `number` | see meaning | electrons (rms) for each pixel from the camera read-out. | Finite and at least 0. |
| `pixels` | `number` | see meaning | number of pixels in the aperture. | A part of a pixel is allowed. Finite and above 0. |

- **Result:** `number`. The source rate, in electrons for each time unit from the whole source.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an input is not finite or is outside its range. Throws `AstroObsError` with code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.limitingSourceRate(10, 60, 5, 0.1, 5, 20));
```

Printed result:

```text
14.419478236628503
```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the source rate.

### `langleyFit`

- **In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

- **Call:** `astro.f64.langleyFit(airmass, magnitude)` (returns `LineFit`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.langleyFit(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `airmass` | `number[]` | none | a list of airmass values. | No unit. Finite. At least 2 values. They must not all be equal. |
| `magnitude` | `number[]` | see meaning | a list of measured magnitudes, one for each airmass value. | Finite. It must have the same length as `airmass`. |

- **Result:** A frozen object `{ slope, intercept }` (type `LineFit`, both `number`). It has a `slope` (the extinction, in magnitudes for each unit of airmass) and an `intercept` (the magnitude above the air).
- **Errors:** Throws `AstroObsError` with code `invalid_input` when the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. Throws `AstroObsError` with code `no_value` when all airmass values are equal or the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
const fit = astro.f64.langleyFit([1, 2, 3], [10.1, 10.2, 10.3]);
console.log(fit.slope, fit.intercept);
```

Printed result:

```text
0.10000000000000053 9.999999999999998
```

- **Method:** It fits a straight line to the points with least squares.

### `opticalDepthPowerLaw`

- **In plain words:** Tells you how thick the haze is at one color of light, when you know how thick it is at another color. Use it for dust and smoke in the air.

- **Call:** `astro.f64.opticalDepthPowerLaw(tauRef, wavelength, wavelengthRef, exponent)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.opticalDepthPowerLaw(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tauRef` | `number` | none | Optical depth at the reference wavelength. | Finite and at least 0. No unit. |
| `wavelength` | `number` | see meaning | Wavelength to find the depth for. | One length unit for both wavelengths. Finite and above 0. |
| `wavelengthRef` | `number` | see meaning | Reference wavelength. | Same unit. Finite and above 0. |
| `exponent` | `number` | none | The Angstrom exponent (how fast the depth falls with wavelength). | No unit. Finite. Either sign. |

- **Result:** `number`. The optical depth at `wavelength`. No unit.
- **Errors:** Throws `AstroObsError` with code `invalid_input` for a bad argument, checked in argument order. Code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.opticalDepthPowerLaw(0.25, 0.7, 0.55, 1.3));
```

Printed result:

```text
0.18271914442156834
```

- **Method:** It multiplies the reference depth by the wavelength ratio raised to the power minus the exponent.

### `angstromExponent`

- **In plain words:** Tells you how fast the haze changes with color, from two optical depths measured at two colors.

- **Call:** `astro.f64.angstromExponent(tau1, wavelength1, tau2, wavelength2)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.angstromExponent(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau1` | `number` | none | Optical depth at the first wavelength. | Finite and above 0. No unit. |
| `wavelength1` | `number` | see meaning | First wavelength. | One length unit for both. Finite and above 0. |
| `tau2` | `number` | none | Optical depth at the second wavelength. | Finite and above 0. No unit. |
| `wavelength2` | `number` | see meaning | Second wavelength. | Same unit. Finite and above 0. |

- **Result:** `number`. The Angstrom exponent. No unit. It can be negative.
- **Errors:** Throws `AstroObsError` with code `invalid_input` for a depth or wavelength that is not finite or not above 0. Code `no_value` when the two wavelengths are equal or the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.angstromExponent(1, 1, 0.5, 2));
```

Printed result:

```text
1
```

- **Method:** It divides the logarithm of the depth ratio by the logarithm of the wavelength ratio.

### `rayleighOpticalDepth`

- **In plain words:** Tells you how much the air molecules themselves dim the light at one color, scaled from a known value for a given air pressure.

- **Call:** `astro.f64.rayleighOpticalDepth(tauRef, wavelength, wavelengthRef, pressure, pressureRef)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.rayleighOpticalDepth(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tauRef` | `number` | none | Optical depth at the reference wavelength and pressure. | Finite and at least 0. No unit. |
| `wavelength` | `number` | see meaning | Wavelength to find the depth for. | One length unit for both. Finite and above 0. |
| `wavelengthRef` | `number` | see meaning | Reference wavelength. | Same unit. Finite and above 0. |
| `pressure` | `number` | see meaning | Air pressure. | One pressure unit for both. Finite and at least 0. Zero gives zero depth. |
| `pressureRef` | `number` | see meaning | Reference pressure. | Same unit. Finite and above 0. |

- **Result:** `number`. The Rayleigh optical depth. No unit.
- **Errors:** Throws `AstroObsError` with code `invalid_input` for an argument outside its limits, checked in argument order. Code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.rayleighOpticalDepth(0.1, 0.5, 1, 900, 1000));
```

Printed result:

```text
1.4400000000000002
```

- **Method:** It scales the reference depth by the wavelength ratio to the power minus 4 and by the pressure ratio.

### `zenithDistanceRate`

- **In plain words:** Tells you how fast the angle from straight overhead changes as the sky turns, for an object at a given place.

- **Call:** `astro.f64.zenithDistanceRate(hourAngle, declination, latitude)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.zenithDistanceRate(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hourAngle` | `number` | radians | Hour angle, in radians. | Finite. |
| `declination` | `number` | radians | Declination of the star, in radians. | From -pi/2 to pi/2. |
| `latitude` | `number` | radians | Latitude of the observer, in radians. | From -pi/2 to pi/2. |

- **Result:** `number`. The change of the zenith distance for each radian of hour angle. No unit. Positive means the star goes away from the zenith.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an argument is outside its limits. Code `no_value` when the zenith distance is 0 or the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.zenithDistanceRate(0.3, 0.2, 0.7));
```

Printed result:

```text
0.4131455505029823
```

- **Method:** It is the derivative of the zenith distance formula with respect to the hour angle.

### `parallacticAngleRate`

- **In plain words:** Tells you how fast the picture turns on a telescope with an altitude and azimuth mount, as the sky moves.

- **Call:** `astro.f64.parallacticAngleRate(hourAngle, declination, latitude)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.parallacticAngleRate(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hourAngle` | `number` | radians | Hour angle, in radians. | Finite. |
| `declination` | `number` | radians | Declination of the star, in radians. | From -pi/2 to pi/2. |
| `latitude` | `number` | radians | Latitude of the observer, in radians. | From -pi/2 to pi/2. |

- **Result:** `number`. The change of the parallactic angle for each radian of hour angle. No unit.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when an argument is outside its limits. Code `no_value` when the star is at the zenith or the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.parallacticAngleRate(0.3, 0.2, 0.7));
```

Printed result:

```text
1.2004469610910222
```

- **Method:** It is the derivative of the parallactic angle formula with respect to the hour angle.

### `magnitudeTotal`

- **In plain words:** Tells you the magnitude of several sources that you cannot tell apart, when they share one magnitude system.

- **Call:** `astro.f64.magnitudeTotal(magnitudes)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.magnitudeTotal(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitudes` | `number[]` | see meaning | A list (`number[]`) of magnitudes, all in one magnitude system. | At least 1 value. Each value finite. |

- **Result:** `number`. The total magnitude. Smaller than the smallest input when the list has 2 or more values.
- **Errors:** Throws `AstroObsError` with code `invalid_input` (input `magnitudes`) for an empty list or a value that is not finite. Code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.magnitudeTotal([12, 12, 12, 12]));
```

Printed result:

```text
10.494850021680094
```

- **Method:** It adds the relative fluxes of the sources and converts the sum back to a magnitude.

### `surfaceBrightness`

- **In plain words:** Tells you how bright a patch of sky or a faint extended object is for each square arcsecond, from the magnitude in one pixel.

- **Call:** `astro.f64.surfaceBrightness(magnitude, pixelArea)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.surfaceBrightness(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `number` | see meaning | Magnitude of the light in one pixel. | Finite. |
| `pixelArea` | `number` | square arcseconds | Area of one pixel, in square arcseconds. | Finite and above 0. |

- **Result:** `number`. Surface brightness, in magnitudes for each square arcsecond.
- **Errors:** Throws `AstroObsError` with code `invalid_input` for a magnitude that is not finite, or a pixel area that is not finite or not above 0. Code `no_value` on overflow. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.surfaceBrightness(20, 4));
```

Printed result:

```text
21.505149978319906
```

- **Method:** It adds 2.5 times the base-10 logarithm of the pixel area to the magnitude.

### `apparentMagnitude`

- **In plain words:** Tells you how bright a star looks from Earth, when you know its true brightness and its distance.

- **Call:** `astro.f64.apparentMagnitude(absolute, distancePc)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.apparentMagnitude(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `absolute` | `number` | see meaning | Absolute magnitude (the magnitude at 10 parsecs). | Finite. |
| `distancePc` | `number` | parsecs | Distance, in parsecs. | Finite and above 0. |

- **Result:** `number`. The apparent magnitude. It is the inverse of `absoluteMagnitude`.
- **Errors:** Throws `AstroObsError` with code `invalid_input` for an absolute magnitude that is not finite, or a distance that is not finite or not above 0. Code `no_value` on overflow. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.apparentMagnitude(5, 100));
```

Printed result:

```text
10
```

- **Method:** It adds the distance modulus to the absolute magnitude.

### `magnitudeErrorFromSnr`

- **In plain words:** Tells you how much error a magnitude has, from the signal-to-noise ratio of the measurement. Use it for a bright source.

- **Call:** `astro.f64.magnitudeErrorFromSnr(snr)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.magnitudeErrorFromSnr(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `number` | none | Signal-to-noise ratio. | No unit. Finite and above 0. |

- **Result:** `number`. The error of the magnitude, in magnitudes.
- **Errors:** Throws `AstroObsError` with code `invalid_input` when snr is not finite or not above 0. Code `no_value` on overflow. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.magnitudeErrorFromSnr(100));
```

Printed result:

```text
0.010857362047581295
```

- **Method:** It uses the small-error relation: 2.5 divided by the natural logarithm of 10, divided by the ratio.

### `refractionShellFromApparent`

- **In plain words:** Tells you how much the air bends the light, when the air is a round shell of equal density, from the angle that you see.

- **Call:** `astro.f64.refractionShellFromApparent(apparentZenith, index, radiusRatio)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.refractionShellFromApparent(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `apparentZenith` | `number` | radians | Zenith distance that you see, in radians. | From 0 to pi/2. |
| `index` | `number` | none | Refractive index of the air at the ground. | No unit. At least 1. |
| `radiusRatio` | `number` | none | Planet radius divided by the height of the air shell. | No unit. Above 0 and at most the largest number divided by 4. |

- **Result:** `number`. The refraction, in radians. It is 0 at the zenith.
- **Errors:** Throws `AstroObsError` with code `invalid_input` for the first argument outside its limits. Code `no_value` when no ray reaches the ground at that angle or the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.refractionShellFromApparent(0.5, 1.0003, 800));
```

Printed result:

```text
0.00016363252585073105
```

- **Method:** It traces the ray through a round shell with Snell's law.

### `refractionShellFromTrue`

- **In plain words:** Tells you how much the air bends the light, when the air is a round shell of equal density, from the true angle of the object.

- **Call:** `astro.f64.refractionShellFromTrue(trueZenith, index, radiusRatio)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.refractionShellFromTrue(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `trueZenith` | `number` | radians | True zenith distance, in radians. | From 0 to pi/2. |
| `index` | `number` | none | Refractive index of the air at the ground. | No unit. At least 1. |
| `radiusRatio` | `number` | none | Planet radius divided by the height of the air shell. | No unit. Above 0 and at most the largest number divided by 4. |

- **Result:** `number`. The refraction, in radians. It is 0 at the zenith.
- **Errors:** Throws `AstroObsError` with code `invalid_input` for the first argument outside its limits. Code `no_value` when no ray reaches the ground at that angle or the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.refractionShellFromTrue(0.5, 1.0003, 800));
```

Printed result:

```text
0.0001635689579025934
```

- **Method:** It traces the ray through a round shell with Snell's law and solves for the apparent angle.

### `signalToNoiseCcd`

- **In plain words:** Tells you how clean a measurement is on a camera, when the sky level is itself measured with noise and the count is rounded to whole numbers.

- **Call:** `astro.f64.signalToNoiseCcd(sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, exposure)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.signalToNoiseCcd(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sourceRate` | `number` | see meaning | Electrons for each time unit from the whole source. | Finite and at least 0. |
| `skyRate` | `number` | see meaning | Electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
| `darkRate` | `number` | see meaning | Electrons for each pixel for each time unit from camera heat. | Finite and at least 0. |
| `readNoise` | `number` | electrons | Read-out noise, in electrons (rms) for each pixel. | Finite and at least 0. |
| `digitizationNoise` | `number` | electrons | Digitiser noise, in electrons (rms). | Finite and at least 0. |
| `pixels` | `number` | see meaning | Pixels in the aperture. | Finite and above 0. |
| `skyPixels` | `number` | see meaning | Pixels used to estimate the sky. | Finite and above 0. |
| `exposure` | `number` | see meaning | Time, in the time unit of the rates. | Finite and above 0. |

- **Result:** `number`. The signal-to-noise ratio. No unit.
- **Errors:** Throws `AstroObsError` with code `invalid_input` for the first argument that is not finite or is outside its limits. Code `no_value` for zero variance or a result that is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.signalToNoiseCcd(100, 5, 0.1, 5, 1, 20, 100, 60));
```

Printed result:

```text
50.76730825668095
```

- **Method:** It divides the source count by the square root of the total variance, with the CCD noise terms.

### `exposureTimeCcd`

- **In plain words:** Tells you how long to expose a camera to reach a wanted ratio, when the sky level is measured with noise and the count is rounded.

- **Call:** `astro.f64.exposureTimeCcd(snr, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.exposureTimeCcd(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `number` | none | Signal-to-noise ratio to reach. | No unit. Finite and above 0. |
| `sourceRate` | `number` | see meaning | Electrons for each time unit from the whole source. | Finite and above 0. |
| `skyRate` | `number` | see meaning | Electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
| `darkRate` | `number` | see meaning | Electrons for each pixel for each time unit from camera heat. | Finite and at least 0. |
| `readNoise` | `number` | electrons | Read-out noise, in electrons (rms) for each pixel. | Finite and at least 0. |
| `digitizationNoise` | `number` | electrons | Digitiser noise, in electrons (rms). | Finite and at least 0. |
| `pixels` | `number` | see meaning | Pixels in the aperture. | Finite and above 0. |
| `skyPixels` | `number` | see meaning | Pixels used to estimate the sky. | Finite and above 0. |

- **Result:** `number`. The exposure time, in the time unit of the rates.
- **Errors:** Throws `AstroObsError` with code `invalid_input` for the first argument that is not finite or is outside its limits. Code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.exposureTimeCcd(10, 100, 5, 0.1, 5, 1, 20, 100));
```

Printed result:

```text
3.8463269738639516
```

- **Method:** It solves the CCD signal-to-noise equation for the exposure time.

### `limitingSourceRateCcd`

- **In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed time, when the sky level is measured with noise and the count is rounded.

- **Call:** `astro.f64.limitingSourceRateCcd(snr, exposure, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels)` (returns `number`). The same call on `astro.f32` rounds each argument and each step to single precision: `astro.f32.limitingSourceRateCcd(...)`. It returns a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `number` | none | Signal-to-noise ratio to reach. | No unit. Finite and above 0. |
| `exposure` | `number` | see meaning | Time, in the time unit of the rates. | Finite and above 0. |
| `skyRate` | `number` | see meaning | Electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
| `darkRate` | `number` | see meaning | Electrons for each pixel for each time unit from camera heat. | Finite and at least 0. |
| `readNoise` | `number` | electrons | Read-out noise, in electrons (rms) for each pixel. | Finite and at least 0. |
| `digitizationNoise` | `number` | electrons | Digitiser noise, in electrons (rms). | Finite and at least 0. |
| `pixels` | `number` | see meaning | Pixels in the aperture. | Finite and above 0. |
| `skyPixels` | `number` | see meaning | Pixels used to estimate the sky. | Finite and above 0. |

- **Result:** `number`. The source rate, in electrons for each time unit.
- **Errors:** Throws `AstroObsError` with code `invalid_input` for the first argument that is not finite or is outside its limits. Code `no_value` when the result is not finite. The error is an `AstroObsError`. Correct the argument that `e.input` names.
- **Example:**

```js
console.log(astro.f64.limitingSourceRateCcd(10, 60, 5, 0.1, 5, 1, 20, 100));
```

Printed result:

```text
15.733929891115094
```

- **Method:** It solves the CCD signal-to-noise equation for the source rate.

### `dustExtinctionRatio`

- **Call:** `astro.f64.dustExtinctionRatio(curve, wavelengthUm, rV)`. Use `astro.f32.dustExtinctionRatio(...)` for single precision.
- **In plain words:** Gives A(lambda) / A(V) for a curve (`CCM89`, `CCM89_ODONNELL94` or `CALZETTI00` or `SMC_BAR_G03`, valid 3.3 <= x < 8.4 per micron) at a wavelength in micron. A wavelength outside the range of the curve is an error. Example: `dust_extinction_ratio(&CCM89.into(), 1.0 / 1.82, 3.1)` gives 1.
- **Inputs:** Curve number, wavelength in micron, and R_V; the wavelength and R_V are finite and above 0, and the wavelength is inside the range of the curve.
- **Result:** Dimensionless ratio.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.dustExtinctionRatio(0, 0.5, 3.1));
```

Printed result:

```text
1.1222468788993019
```

### `dustExtinctionCoefficient`

- **Call:** `astro.f64.dustExtinctionCoefficient(curve, wavelengthUm, rV)`. Use `astro.f32.dustExtinctionCoefficient(...)` for single precision.
- **In plain words:** Gives k(lambda) = A(lambda) / E(B-V), that is `r_v` times [dust_extinction_ratio](#dust_extinction_ratio). Example: `dust_extinction_coefficient(&CCM89.into(), 0.55, 3.1)` gives about 3.1.
- **Inputs:** Curve number, wavelength in micron, and R_V.
- **Result:** k, dimensionless.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.dustExtinctionCoefficient(0, 0.5, 3.1));
```

Printed result:

```text
3.478965324587836
```

### `dustExtinctionMagnitude`

- **Call:** `astro.f64.dustExtinctionMagnitude(curve, wavelengthUm, rV, colourExcess)`. Use `astro.f32.dustExtinctionMagnitude(...)` for single precision.
- **In plain words:** Gives the extinction in magnitudes, k(lambda) E(B-V), for any finite colour excess. Example: `dust_extinction_magnitude(&CCM89.into(), 0.55, 3.1, 0.1)`.
- **Inputs:** Curve number, wavelength in micron, R_V, and E(B-V) in magnitudes (finite).
- **Result:** Extinction in magnitudes.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.dustExtinctionMagnitude(0, 0.5, 3.1, 0.3));
```

Printed result:

```text
1.0436895973763507
```

### `fluxCorrectedForExtinction`

- **Call:** `astro.f64.fluxCorrectedForExtinction(flux, extinctionMagnitude)`. Use `astro.f32.fluxCorrectedForExtinction(...)` for single precision.
- **In plain words:** Multiplies a flux by 10^(0.4 A), the flux before the dust. Any flux unit. Example: `flux_corrected_for_extinction(1.0, 2.5)` gives 10.
- **Inputs:** Flux in any unit and extinction in magnitudes; both finite.
- **Result:** Corrected flux, in the unit of the flux.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.fluxCorrectedForExtinction(1, 0.5));
```

Printed result:

```text
1.5848931924611136
```

### `colourExcessFromLineRatio`

- **Call:** `astro.f64.colourExcessFromLineRatio(observedRatio, intrinsicRatio, kNumerator, kDenominator)`. Use `astro.f32.colourExcessFromLineRatio(...)` for single precision.
- **In plain words:** Gives E(B-V) from an observed and an intrinsic line ratio (for the Balmer decrement H-alpha over H-beta) and the k values of the two lines. Equal k values are an error. Example: `colour_excess_from_line_ratio(2.86, 2.86, 2.5, 3.6)` gives 0.
- **Inputs:** Both ratios are finite and above 0; the two k values are finite and differ.
- **Result:** E(B-V) in magnitudes.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.colourExcessFromLineRatio(3.5, 2.86, 3.33, 4.6));
```

Printed result:

```text
0.17264175437250523
```

### `stellarColourExcess`

- **Call:** `astro.f64.stellarColourExcess(nebularColourExcess, stellarToNebular)`. Use `astro.f32.stellarColourExcess(...)` for single precision.
- **In plain words:** Gives the stellar colour excess as the nebular colour excess times a factor; `STELLAR_TO_NEBULAR_CALZETTI00` is 0.44. Example: `stellar_colour_excess(1.0, STELLAR_TO_NEBULAR_CALZETTI00)` gives 0.44.
- **Inputs:** Nebular E(B-V) in magnitudes (finite) and the factor (finite and above 0).
- **Result:** Stellar E(B-V) in magnitudes.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.stellarColourExcess(1, 0.44));
```

Printed result:

```text
0.44
```

### `airRefractivity`

- **Call:** `astro.f64.airRefractivity(set, vacuumWavelength)`. Use `astro.f32.airRefractivity(...)` for single precision.
- **In plain words:** Gives n - 1 of air (not n) at a vacuum wavelength in angstrom (at least 2000) for a named set: `AIR_CIDDOR_1996`, `AIR_PECK_REEDER`, `AIR_EDLEN_1953` or `AIR_IUGG_1999`. 1 plus the result is the `index` of `refraction_from_true`. The sets do not all describe the same air: convert back with the set that converted. Example: `air_refractivity(&AIR_CIDDOR_1996, 5000.0)` gives about 2.79e-4.
- **Inputs:** Set number and vacuum wavelength in angstrom (finite, at least 2000).
- **Result:** Dimensionless n - 1.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.airRefractivity(0, 5000));
```

Printed result:

```text
0.0002789738106021295
```

### `airWavelengthFromVacuum`

- **Call:** `astro.f64.airWavelengthFromVacuum(set, vacuumWavelength)`. Use `astro.f32.airWavelengthFromVacuum(...)` for single precision.
- **In plain words:** Gives the air wavelength (angstrom) of a vacuum wavelength: vacuum / n. Sets that give n from the air wavelength are solved by iteration. Example: `air_wavelength_from_vacuum(&AIR_IUGG_1999, 5000.0)` gives about 4998.6.
- **Inputs:** Set number and vacuum wavelength in angstrom (at least 2000).
- **Result:** Air wavelength in angstrom.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.airWavelengthFromVacuum(0, 5000));
```

Printed result:

```text
4998.605519970397
```

### `vacuumWavelengthFromAir`

- **Call:** `astro.f64.vacuumWavelengthFromAir(set, airWavelength)`. Use `astro.f32.vacuumWavelengthFromAir(...)` for single precision.
- **In plain words:** Gives the vacuum wavelength (angstrom) of an air wavelength: air * n. Use the set that made the air wavelength. Example: `vacuum_wavelength_from_air(&AIR_EDLEN_1953, 6562.8)` gives about 6564.6.
- **Inputs:** Set number and air wavelength in angstrom (at least 2000).
- **Result:** Vacuum wavelength in angstrom.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.vacuumWavelengthFromAir(0, 5000));
```

Printed result:

```text
5001.394850678801
```

### `velocityFromRedshift`

- **Call:** `astro.f64.velocityFromRedshift(convention, redshift)`. Use `astro.f32.velocityFromRedshift(...)` for single precision.
- **In plain words:** Gives the velocity in km/s of a redshift z (above -1) for `VelocityConvention::Radio`, `Optical` or `Relativistic`; a positive velocity is a receding source. Example: `velocity_from_redshift(VelocityConvention::Radio, 1.0)` gives 149896.229.
- **Inputs:** Convention number and redshift (finite, above -1).
- **Result:** Velocity in km/s.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.velocityFromRedshift(1, 0.1));
```

Printed result:

```text
29979.2458
```

### `redshiftFromVelocity`

- **Call:** `astro.f64.redshiftFromVelocity(convention, velocityKmS)`. Use `astro.f32.redshiftFromVelocity(...)` for single precision.
- **In plain words:** The inverse of [velocity_from_redshift](#velocity_from_redshift). To change a velocity from one convention to another, take the redshift with the first and the velocity with the second. Example: `redshift_from_velocity(VelocityConvention::Optical, 29979.2458)` gives 0.1.
- **Inputs:** Convention number and velocity in km/s, inside the limit of the convention.
- **Result:** Dimensionless redshift.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.redshiftFromVelocity(1, 29979.2458));
```

Printed result:

```text
0.1
```

### `velocityFromWavelength`

- **Call:** `astro.f64.velocityFromWavelength(convention, wavelength, restWavelength)`. Use `astro.f32.velocityFromWavelength(...)` for single precision.
- **In plain words:** Gives the velocity in km/s of a vacuum wavelength against a rest wavelength (same unit) for a convention. Example: `velocity_from_wavelength(VelocityConvention::Optical, 6600.0, 6562.8)` gives about 1699 km/s.
- **Inputs:** Convention number, then wavelength and rest wavelength in the same unit (finite, above 0).
- **Result:** Velocity in km/s.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.velocityFromWavelength(1, 6570, 6562.8));
```

Printed result:

```text
328.90011848600375
```

### `lineWidthKmS`

- **Call:** `astro.f64.lineWidthKmS(width, wavelength)`. Use `astro.f32.lineWidthKmS(...)` for single precision.
- **In plain words:** Gives the width of a line in km/s: C times width / wavelength. First order, for a width much smaller than the wavelength. Example: `line_width_km_s(1.0, 5000.0)` gives 59.958 km/s.
- **Inputs:** Width (0 or above) and wavelength in the same unit.
- **Result:** Width in km/s.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.lineWidthKmS(2, 6563));
```

Printed result:

```text
91.35835989638885
```

### `lineWidthIntrinsic`

- **Call:** `astro.f64.lineWidthIntrinsic(observedWidth, instrumentalWidth)`. Use `astro.f32.lineWidthIntrinsic(...)` for single precision.
- **In plain words:** Removes the instrument width in quadrature from the observed width (same unit and kind). An instrument width above the observed one is an error. Example: `line_width_intrinsic(5.0, 3.0)` gives 4.
- **Inputs:** Observed width above 0 and instrumental width from 0 to the observed width, in the same unit.
- **Result:** Intrinsic width in the unit of the inputs.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.lineWidthIntrinsic(3, 1));
```

Printed result:

```text
2.8284271247461903
```

### `kCorrectionPowerLaw`

- **Call:** `astro.f64.kCorrectionPowerLaw(redshift, spectralIndex)`. Use `astro.f32.kCorrectionPowerLaw(...)` for single precision.
- **In plain words:** Gives K = -2.5 (1 + alpha) log10(1 + z) in magnitudes for a power law L_nu proportional to nu^alpha, in the sense m = M + DM + K. For f_lambda proportional to lambda^beta, alpha = -2 - beta. Example: `k_correction_power_law(1.0, 0.0)` gives -0.7526.
- **Inputs:** Redshift above -1 and a finite spectral index.
- **Result:** K correction in magnitudes.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.kCorrectionPowerLaw(0.5, 0));
```

Printed result:

```text
-0.44022814763920315
```

### `log10NuLNu`

- **Call:** `astro.f64.log10NuLNu(fluxDensityJy, wavelength, luminosityDistancePc)`. Use `astro.f32.log10NuLNu(...)` for single precision.
- **In plain words:** Gives log10 of nu L_nu in erg/s from the observed flux density in jansky, the observed wavelength in angstrom and the luminosity distance in parsec. The redshift cancels, so it is no argument. Example: `log10_nu_l_nu(1.0, 5000.0, 1.0e6)` adds 1 when the flux density grows by 10.
- **Inputs:** Flux density in Jy, wavelength in angstrom and luminosity distance in pc; all finite and above 0.
- **Result:** log10 of nu L_nu in erg/s.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite. A curve, set or convention number that is not listed gives `bad_call`.
- **Example:**

```js
console.log(astro.f64.log10NuLNu(1, 5500, 1e6));
```

Printed result:

```text
41.81436896790005
```

### `dustExtinctionRatioWith`

- **Call:** `astro.f64.dustExtinctionRatioWith(settings, wavelengthUm)`. Use `astro.f32.dustExtinctionRatioWith(...)` for single precision.
- **In plain words:** Gives A(lambda) / A(V) with the curve and `R_V` of the settings. Example: `dust_extinction_ratio_with(&Settings::DEFAULT, 0.55)`.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `wavelengthUm`: wavelength in micron. Finite and above 0, inside the range of the curve.
- **Result:** The ratio A(lambda) / A(V). It has no unit.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `dustExtinctionCoefficientWith`

- **Call:** `astro.f64.dustExtinctionCoefficientWith(settings, wavelengthUm)`. Use `astro.f32.dustExtinctionCoefficientWith(...)` for single precision.
- **In plain words:** Gives k(lambda) = A(lambda) / E(B-V) with the curve and `R_V` of the settings. Example: `dust_extinction_coefficient_with(&Settings::DEFAULT, 0.55)`.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `wavelengthUm`: wavelength in micron. Finite and above 0, inside the range of the curve.
- **Result:** The value k(lambda) = A(lambda) / E(B-V), in magnitudes for each magnitude of E(B-V). It is `r_v` times the ratio.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `dustExtinctionMagnitudeWith`

- **Call:** `astro.f64.dustExtinctionMagnitudeWith(settings, wavelengthUm, colourExcess)`. Use `astro.f32.dustExtinctionMagnitudeWith(...)` for single precision.
- **In plain words:** Gives the extinction in magnitudes with the curve and `R_V` of the settings. Example: `dust_extinction_magnitude_with(&Settings::DEFAULT, 0.55, 0.1)`.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `wavelengthUm`: wavelength in micron. Finite and above 0, inside the range of the curve.
  - `colourExcess`: the colour excess E(B-V), in magnitudes. Any finite number.
- **Result:** The extinction k(lambda) E(B-V), in magnitudes.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `stellarColourExcessWith`

- **Call:** `astro.f64.stellarColourExcessWith(settings, nebularColourExcess)`. Use `astro.f32.stellarColourExcessWith(...)` for single precision.
- **In plain words:** Gives the stellar colour excess with the factor of the settings (0.44 by default). Example: `stellar_colour_excess_with(&Settings::DEFAULT, 1.0)` gives 0.44.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `nebularColourExcess`: the colour excess of the gas, in magnitudes. Finite.
- **Result:** The colour excess of the stars, in magnitudes. It is `nebular_colour_excess` times `stellar_to_nebular`.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `airRefractivityWith`

- **Call:** `astro.f64.airRefractivityWith(settings, vacuumWavelength)`. Use `astro.f32.airRefractivityWith(...)` for single precision.
- **In plain words:** Gives n - 1 of air at a vacuum wavelength in angstrom with the air index set of the settings. Example: `air_refractivity_with(&Settings::DEFAULT, 5000.0)`.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `vacuumWavelength`: the wavelength in angstrom. Finite and at least 2000.
- **Result:** The refractivity n - 1 of air. It has no unit. 1 plus the result is the index for `refraction_from_true`.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `airWavelengthFromVacuumWith`

- **Call:** `astro.f64.airWavelengthFromVacuumWith(settings, vacuumWavelength)`. Use `astro.f32.airWavelengthFromVacuumWith(...)` for single precision.
- **In plain words:** Gives the air wavelength of a vacuum wavelength with the air index set of the settings. Example: `air_wavelength_from_vacuum_with(&Settings::DEFAULT, 5000.0)`.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `vacuumWavelength`: the wavelength in angstrom. Finite and at least 2000.
- **Result:** The wavelength in air, in angstrom.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `vacuumWavelengthFromAirWith`

- **Call:** `astro.f64.vacuumWavelengthFromAirWith(settings, airWavelength)`. Use `astro.f32.vacuumWavelengthFromAirWith(...)` for single precision.
- **In plain words:** Gives the vacuum wavelength of an air wavelength with the air index set of the settings. Example: `vacuum_wavelength_from_air_with(&Settings::DEFAULT, 5000.0)`.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `airWavelength`: the wavelength in air, in angstrom. Finite and at least 2000.
- **Result:** The wavelength in vacuum, in angstrom.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `velocityFromRedshiftWith`

- **Call:** `astro.f64.velocityFromRedshiftWith(settings, redshift)`. Use `astro.f32.velocityFromRedshiftWith(...)` for single precision.
- **In plain words:** Gives the velocity in km/s of a redshift with the velocity convention of the settings (optical by default). Example: `velocity_from_redshift_with(&Settings::DEFAULT, 0.1)`.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `redshift`: the redshift z. Finite and above -1.
- **Result:** The velocity, in kilometres per second. A positive value means that the source moves away.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `redshiftFromVelocityWith`

- **Call:** `astro.f64.redshiftFromVelocityWith(settings, velocityKmS)`. Use `astro.f32.redshiftFromVelocityWith(...)` for single precision.
- **In plain words:** The inverse of [velocity_from_redshift_with](#velocity_from_redshift_with). Example: `redshift_from_velocity_with(&Settings::DEFAULT, 0.0)` gives 0.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `velocityKmS`: the velocity, in kilometres per second. Finite and inside the range of the convention (below the speed of light).
- **Result:** The redshift z. It has no unit.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `velocityFromWavelengthWith`

- **Call:** `astro.f64.velocityFromWavelengthWith(settings, wavelength, restWavelength)`. Use `astro.f32.velocityFromWavelengthWith(...)` for single precision.
- **In plain words:** Gives the velocity in km/s of a wavelength against a rest wavelength with the convention of the settings. Example: `velocity_from_wavelength_with(&Settings::DEFAULT, 5000.0, 5000.0)` gives 0.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `wavelength`: the observed wavelength, in vacuum. Finite and above 0.
  - `restWavelength`: the wavelength at rest, in the same unit. Finite and above 0.
- **Result:** The velocity, in kilometres per second.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `abMagnitudeWith`

- **Call:** `astro.f64.abMagnitudeWith(settings, fluxDensity)`. Use `astro.f32.abMagnitudeWith(...)` for single precision.
- **In plain words:** Gives the AB magnitude of a flux density in jansky with the AB zero point of the settings (48.60 for erg/s/cm^2/Hz by default). Example: `ab_magnitude_with(&Settings::DEFAULT, 3631.0)` is near 0.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `fluxDensity`: flux density per unit of frequency, in jansky. Finite and above 0.
- **Result:** The AB magnitude, in magnitudes.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `fluxDensityFromAbWith`

- **Call:** `astro.f64.fluxDensityFromAbWith(settings, magnitude)`. Use `astro.f32.fluxDensityFromAbWith(...)` for single precision.
- **In plain words:** The inverse of [ab_magnitude_with](#ab_magnitude_with): the flux density in jansky of an AB magnitude. Example: `flux_density_from_ab_with(&Settings::DEFAULT, 8.9)` is near 1.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `magnitude`: AB magnitude. Any finite number.
- **Result:** The flux density per unit of frequency, in jansky.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `stMagnitudeWith`

- **Call:** `astro.f64.stMagnitudeWith(settings, fluxDensity)`. Use `astro.f32.stMagnitudeWith(...)` for single precision.
- **In plain words:** Gives the ST magnitude of a flux density per wavelength with the ST zero point of the settings (21.10 by default). Example: `st_magnitude_with(&Settings::DEFAULT, 3.63e-9)` is near 0.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `fluxDensity`: flux density per unit of wavelength, in erg per second per square centimetre per angstrom. Finite and above 0.
- **Result:** The ST magnitude, in magnitudes.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `fluxDensityFromStWith`

- **Call:** `astro.f64.fluxDensityFromStWith(settings, magnitude)`. Use `astro.f32.fluxDensityFromStWith(...)` for single precision.
- **In plain words:** The inverse of [st_magnitude_with](#st_magnitude_with). Example: `flux_density_from_st_with(&Settings::DEFAULT, 0.0)`.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `magnitude`: ST magnitude. Any finite number.
- **Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `dawesLimitWith`

- **Call:** `astro.f64.dawesLimitWith(settings, aperture)`. Use `astro.f32.dawesLimitWith(...)` for single precision.
- **In plain words:** Gives the Dawes limit in radians of an aperture in millimetres with the coefficient of the settings (116 arcsecond times millimetre by default). Example: `dawes_limit_with(&Settings::DEFAULT, 100.0)`.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `aperture`: diameter of the telescope opening, in millimetres. Finite and above 0.
- **Result:** The Dawes limit, the smallest angle between two stars that can just be told apart, in radians. It is 116 divided by the aperture in millimetres, in arcseconds.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.
- **Example:**

```js
console.log(astro.f64.dawesLimitWith(new astro.Settings(), 100));
```

Printed result:

```text
0.000005623838700870617
```

### `seeingFwhmFriedWith`

- **Call:** `astro.f64.seeingFwhmFriedWith(settings, wavelength, r0)`. Use `astro.f32.seeingFwhmFriedWith(...)` for single precision.
- **In plain words:** Gives the Fried seeing FWHM in radians with the factor of the settings (0.98 by default). Example: `seeing_fwhm_fried_with(&Settings::DEFAULT, 5.0e-7, 0.1)`.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `wavelength`: of the light. Finite and above 0. Same length unit as `r0`.
  - `r0`: the Fried coherence length of the air at the wavelength. Finite and above 0.
- **Result:** The full width at half maximum of the star image, in radians. It is 0.98 times `wavelength` divided by `r0`.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `seeingFwhmPowerWith`

- **Call:** `astro.f64.seeingFwhmPowerWith(settings, fwhmRef, wavelength, referenceWavelength)`. Use `astro.f32.seeingFwhmPowerWith(...)` for single precision.
- **In plain words:** Scales a seeing FWHM to another wavelength with the exponent of the settings (-1/5 by default). Example: `seeing_fwhm_power_with(&Settings::DEFAULT, 1.0, 1.0, 1.0)` gives 1.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `fwhmRef`: star width measured at the reference wavelength, in radians. Finite and above 0.
  - `wavelength`: the wavelength you want. Finite and above 0. Same unit as `reference_wavelength`.
  - `referenceWavelength`: the wavelength of the measurement. Finite and above 0.
- **Result:** The star width at `wavelength`, in radians. It scales as the wavelength to the power minus one fifth.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

### `rayleighOpticalDepthWith`

- **Call:** `astro.f64.rayleighOpticalDepthWith(settings, tauRef, wavelength, wavelengthRef, pressure, pressureRef)`. Use `astro.f32.rayleighOpticalDepthWith(...)` for single precision.
- **In plain words:** Gives the Rayleigh optical depth at a wavelength and pressure with the wavelength exponent of the settings (4 by default). Example: `rayleigh_optical_depth_with(&Settings::DEFAULT, 0.1, 0.5, 1.0, 900.0, 900.0)` gives 1.6.
- **Inputs:**
  - `settings`: a settings object that the library made. It holds the constants of the formula.
  - `tauRef`: optical depth at the reference color and pressure. Finite and at least 0.
  - `wavelength`: the color you want, in any length unit. Finite and above 0.
  - `wavelengthRef`: the reference color, in the same unit. Finite and above 0.
  - `pressure`: the air pressure at your site, in any pressure unit. Finite and at least 0.
  - `pressureRef`: the reference pressure, in the same unit. Finite and above 0.
- **Result:** The optical depth at `wavelength` and `pressure`. It has no unit.
- **Errors:** Throws `AstroObsError` with `invalid_input` for an input outside its range, or `no_value` for a result that is not finite.

## Errors

A failed call throws `AstroObsError`, a subclass of `Error`.
Its members are:

- `status`: a number. 1 + 256 * the position of the argument for `invalid_input` (positions start at 1), or a plain status number.
- `code`: the name of the status, as text.
- `input`: the name of the argument that failed. It is an empty string when no argument is the cause.
- `reason`: a short text that says why.

| Status | Code | Cause and what to correct |
|---|---|---|
| 0 | `ok` | No error. |
| 1 + 256 * argument position | `invalid_input` | An argument is not a finite number or is outside its limits. Correct the argument that `input` names. |
| 2 | `no_value` | The arguments are valid but the result does not exist or is too large. Change the values. |
| 5 | `unknown_error` | An unknown status. Report it on the issues page. |
| 100 | `BAD_CALL` | The function name is unknown, or there are too many arguments. Correct the call. |

The object `STATUS` holds the kinds `OK`, `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` and `BAD_CALL` (100).
A panic in the module is a `WebAssembly.RuntimeError`, not an `AstroObsError`.
Do not use the instance after a panic.

## Number types

Plain functions take JavaScript numbers (64-bit floating point). Their names and results
stay the same. Each precision namespace also has these endings:

```js
console.log(astro.f64.plateScaleF32(2)); // 0.5
console.log(astro.f64.plateScaleI64(2n)); // { num: 1n, den: 2n }
console.log(astro.f64.plateScaleRatio({ num: 2n, den: 3n })); // { num: 3n, den: 2n }
console.log(astro.f64.airmassPlaneParallelRatio(0n)); // 1
```

`F32` rounds each real input with `Math.fround` and computes in the existing single
precision lane. Its result is a single precision value carried in a JavaScript number.
The existing `astro.f32.name(...)` calls remain available too.

`I64` takes bigint integers. `Ratio` takes a bigint or `{ num, den }` with bigint parts
for each real input; the two input kinds may be mixed. Each input part must fit a signed
64-bit integer. A zero denominator is an error. Ratios are reduced and their sign is
placed in the numerator. The two exact results, `plateScale` and `lineWidthKmS`, return
`{ num, den }`; the other functions return a number (or the existing `LineFit` record).
For rounded results, an integral value that cannot be represented exactly as a JavaScript
number is an error, including `2n ** 53n + 1n`. Exact results preserve that integer.
Passing an ordinary number to an integer or ratio input is an error.

List inputs keep their existing array shape, with each element using the chosen number
type. The library uses the caller's lists without allocating working storage.
Selectors such as a curve number and `Settings` objects keep their existing types.
- `fraction`: no number forms because the present binding has no Fraction constructor
  or Fraction structure ABI. The manifest entry describes that Rust constructor.
All other functions in the number-form index have the forms marked as available there.

Angles are in radians. Other units are in the table of each function. An argument list
above 16,777,216 values is refused. Use one module instance for each thread.
TypeScript declares `Ratio`, `RatioInput`, and every form on `Precision`.

## Accuracy

The library results were compared with reference values from mpmath (a high-precision Python package) at 60 digits.
The check has 1,821 rows for `f64` and 1,812 rows for `f32`, over 39 of the 53 functions.
The largest measured value is 10.46, for `stMagnitude` in `f64`.
This value is the error divided by the machine epsilon and a scale for how much the function amplifies input errors. It is not a relative error.
The other 15 functions are not in that comparison.
The WebAssembly module gives the same bits as the native Rust library in both precisions.

## Measured numbers

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md): when to use it, warnings, and unavailable outputs.

This section is for a number that you measured and that has an uncertainty (a standard deviation).
You do not need it for the calls above. A plain call with plain numbers does not change: same name, same
arguments, same result, same errors.

Pass `{ value, stdDev }` in place of a number. You can mix records and plain numbers in one call, in the
usual argument order. A plain number counts as exact (`stdDev` 0). The call returns `value`, `stdDev`
and `gradient` (the derivative of the result with respect to each argument).

Side by side:

```js
import { load } from "@ricemath/astro-obs";

const astro = await load();
// Plain call: a number.
console.log(astro.f64.absoluteMagnitude(12.5, 100)); // prints: 7.5
// Measured call: a record for the magnitude, a plain number for the distance.
const r = astro.f64.absoluteMagnitude({ value: 12.5, stdDev: 0.05 }, 100);
console.log(r.value, r.stdDev, r.gradient); // prints: 7.5 0.05 [ 1, -0.02171472409516259 ]
```

`r.value` is the same number as the plain call, bit for bit. The inputs are independent: the call
does not know that two measurements share an error. If your inputs are correlated, use the gradient
`g` and your own covariance matrix: the variance is the sum over i and j of `g[i] * g[j] * cov[i][j]`.

```js
const a = { value: 10, stdDev: 0.1 };
const b = { value: 11, stdDev: 0.2 };
const r = astro.f64.magnitudeSum(a, b);
console.log(r.stdDev); // independent inputs: about 0.0914
const [g1, g2] = r.gradient;
const rho = 0.5; // correlation of the two inputs
const variance = (g1 * a.stdDev) ** 2 + (g2 * b.stdDev) ** 2 + 2 * rho * g1 * a.stdDev * g2 * b.stdDev;
console.log(Math.sqrt(variance)); // correlated inputs: about 0.1115
```

Rules:

- A negative, infinite or NaN `stdDev` throws `AstroObsError` with the reason `std_dev is negative, infinite or NaN`.
- An object from a RiceMath Uncertain type throws `TypeError`: a record would lose its correlations.
- A nominal value that the plain call rejects throws the same error as the plain call.
- If the interval of two standard deviations leaves the range of an input, the result has a `near_limit` entry in `warnings`, and `console.warn` names the input.
- If the standard deviation cannot be calculated near a jump, `stdDev` and `gradient` are `null` and `unavailable` has the reason. `value` stays normal.
- Functions that take arrays (`langleyFit`, `magnitudeTotal`, the ozone table functions) have no measured form.
- `f32` rounds each value to f32; the gradient is calculated in f64.


Not in this language: airmass_plane_parallel_batch, observed_magnitude_batch, signal_to_noise_batch.

The batch calls are available in Rust, C and Python.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/CHANGELOG.md).

- Unreleased: no change for users yet.
- First release on npm. It needs Node 22 or later. It wraps a WebAssembly module and has TypeScript types.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-astro-obs/issues).

## Technical notes

- The wrapper has no import, no network and no table of function numbers. It finds a number by name in `functionNames`.
- The module has no imports: `WebAssembly.Module.imports` gives `[]`.
- Memory views are made again after each export call.
- `wasm/build-npm.sh` builds the module and copies it and the licence files into `wasm/js/`.
- The numbers of the functions, the module ABI and the build checks are in [docs/wasm.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
