# @ricemath/astro-obs

This package calculates observational astronomy values: airmass, refraction, extinction, photometry, plate scale, and signal to noise.
Every number comes from the packaged `astro-obs.wasm` file.
The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/astro-obs
```

Use Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import { load, AstroObsError } from "@ricemath/astro-obs";

const astro = await load();
console.log(astro.f64.airmassPlaneParallel(0.5)); // prints: 1.139493927324549
console.log(astro.f64.distanceModulus(100)); // prints: 5
try {
  astro.f64.airmassPlaneParallel(Number.NaN);
} catch (e) {
  if (e instanceof AstroObsError) console.log(e.code, e.input, e.reason); // prints: invalid_input zenith must be finite
}
```

Call `load()` with no argument.
It reads `astro-obs.wasm` from the package.

## Example (browser)

Call `load()` with no argument.
It fetches `astro-obs.wasm` from the folder of `astro-obs.js`.
A bundler can move the `.wasm` file.
Then load the file yourself and pass the bytes or a `WebAssembly.Module` to `load`.

```js
import { load } from "@ricemath/astro-obs";

const bytes = await (await fetch("/assets/astro-obs.wasm")).arrayBuffer();
const astro = await load(bytes);
// or: const astro = await load(await WebAssembly.compile(bytes));
console.log(astro.f64.plateScale(1000));
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
The objects `f64` and `f32` have the same members.
The `f32` calls round each argument to f32.

| Function or group | Use |
|---|---|
| `load(source?)` | Returns a promise of the module object. |
| `f64.call(name, args)` | Calls a function by its snake_case name with a flat argument list. |
| `airmassPlaneParallel`, `airmassSpherical`, `airmassExponential` | Airmass models. |
| `refractionFromApparent`, `refractionFromTrue`, `differentialRefraction`, `refractionTanSeries`, `refractionShellFromApparent`, `refractionShellFromTrue` | Atmospheric refraction. |
| `zenithDistance`, `parallacticAngle`, `hourAngleAtZenithDistance`, `zenithDistanceRate`, `parallacticAngleRate` | Position of a star in the sky. |
| `observedMagnitude`, `extraAtmosphericMagnitude`, `transmission`, `extinctionFromOpticalDepth`, `opticalDepthFromExtinction`, `langleyFit` | Extinction. `langleyFit` returns `{ slope, intercept }`. |
| `opticalDepthPowerLaw`, `angstromExponent`, `rayleighOpticalDepth` | Optical depth laws. |
| `magnitudeFromFluxRatio`, `fluxRatioFromMagnitude`, `magnitudeSum`, `magnitudeTotal`, `magnitudeErrorFromSnr` | Magnitude arithmetic. |
| `distanceModulus`, `distanceFromModulus`, `absoluteMagnitude`, `apparentMagnitude` | Distance and magnitude. |
| `magnitudePerPixel`, `surfaceBrightness`, `countRate` | Pixel and count rate values. |
| `abMagnitude`, `fluxDensityFromAb`, `stMagnitude`, `fluxDensityFromSt`, `fluxNuFromLambda`, `fluxLambdaFromNu` | Flux density and magnitude systems. |
| `plateScale`, `angularSize`, `sizeFromAngle`, `focalPlaneAngle`, `focalPlaneOffset`, `diffractionLimit` | Optics and plate scale. |
| `signalToNoise`, `exposureTime`, `limitingSourceRate` | Signal to noise. |
| `signalToNoiseCcd`, `exposureTimeCcd`, `limitingSourceRateCcd` | Signal to noise with CCD terms. |

The types are in `astro-obs.d.ts`.

## Errors

A failed call throws `AstroObsError`.
Its members are `status`, `code`, `input` and `reason`.
The member `code` is the name of the status.
The member `input` is the name of the argument that failed.

| Status | Code |
|---|---|
| 0 | `ok` |
| 1 + 256 * argument position | `invalid_input` |
| 2 | `no_value` |
| 5 | `unknown_error` |
| 100 | Unknown function name or wrong argument count. |

The object `STATUS` holds the kinds `OK`, `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`, and `BAD_CALL` (100).
Argument positions start at 1.
A panic in the module is a `WebAssembly.RuntimeError`.
Do not use the instance after a panic.

## Numbers and accuracy

All arguments and results are JavaScript numbers (f64).
Angles are in radians.
Other units follow the Rust core functions.
The module has no imports.
Use one module instance for each thread.
The module gives the same bits as the native Rust library in both precisions.
An argument list above 16,777,216 values is refused.

## Documentation

The function numbers, units and status codes are in [docs/wasm.md](https://github.com/ricemath/ricemath-astro-obs/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
