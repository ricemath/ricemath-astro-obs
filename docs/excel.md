# Excel add-in

## Status

Nothing is published: no AppSource listing or npm package. The Office.js add-in
uses the WebAssembly wrapper; the native XLL chain follows in later work.
The package in `excel/` is private and has no runtime dependency.

## Functions

The namespace is `ASTROOBS`: enter `=ASTROOBS.AIRMASS_PLANE_PARALLEL(0.5)`
in a worksheet cell. All calculations use double precision (Rust `f64`); there is
no Excel `f32` API. Formula examples use comma argument separators and decimal
points; use your Excel locale's separators when needed.

The table lists all 53 IDs from `excel/generated/functions.json`. Arguments are
in formula order. All scalar inputs must be finite. Angles are radians; `pi`
means π, with bounds rounded to double precision. Use a common length unit for
focal-plane lengths and for wavelength/aperture pairs. CCD rates share one time
unit: source rates are total electrons/time, sky and dark rates are
electrons/pixel/time, and read and digitization noise are rms electrons/pixel.
`A^-1` in flux units means per angstrom. Convert degree cells with `RADIANS`.

Ranges are read row by row. `MAGNITUDE_TOTAL` consumes a nonempty range;
`LANGLEY_FIT` consumes equal-length ranges with at least two points and spills
one row of two cells: slope (mag/airmass), then intercept (mag). Leave the
adjacent cell empty. Scalar functions return one cell. The Rust column names
the core function (the crate also re-exports these at its root).

| Excel name | Arguments (units and ranges), in order | Rust function |
|---|---|---|
| `ASTROOBS.AIRMASS_PLANE_PARALLEL` | `zenith`: Zenith distance in radians, finite in [0, pi/2). | `airmass_plane_parallel` |
| `ASTROOBS.AIRMASS_SPHERICAL` | `zenith`: Zenith distance in radians, finite in [0, pi/2].; `radius_ratio`: Planet radius / atmosphere height, dimensionless, finite in (0, Number.MAX_VALUE/4]. | `airmass_spherical` |
| `ASTROOBS.AIRMASS_EXPONENTIAL` | `zenith`: Zenith distance in radians, finite in [0, pi/2].; `radius_ratio`: Planet radius / scale height, dimensionless, finite in (0, Number.MAX_VALUE/4]. | `airmass_exponential` |
| `ASTROOBS.OBSERVED_MAGNITUDE` | `magnitude`: Extra-atmospheric magnitude in mag, finite.; `coefficient`: Extinction in mag per unit airmass, finite, either sign.; `airmass`: Dimensionless airmass, finite and at least zero. | `observed_magnitude` |
| `ASTROOBS.EXTRA_ATMOSPHERIC_MAGNITUDE` | `magnitude`: Observed magnitude in mag, finite.; `coefficient`: Extinction in mag per unit airmass, finite, either sign.; `airmass`: Dimensionless airmass, finite and at least zero. | `extra_atmospheric_magnitude` |
| `ASTROOBS.TRANSMISSION` | `optical_depth`: Dimensionless optical depth, finite and at least zero.; `airmass`: Dimensionless airmass, finite and at least zero. | `transmission` |
| `ASTROOBS.EXTINCTION_FROM_OPTICAL_DEPTH` | `optical_depth`: Dimensionless optical depth, finite, either sign. | `extinction_from_optical_depth` |
| `ASTROOBS.OPTICAL_DEPTH_FROM_EXTINCTION` | `coefficient`: Extinction in mag per unit airmass, finite, either sign. | `optical_depth_from_extinction` |
| `ASTROOBS.OPTICAL_DEPTH_POWER_LAW` | `tau_ref`: Dimensionless reference optical depth, finite and at least zero.; `wavelength`: Target wavelength in a common wavelength unit, finite and above zero.; `wavelength_ref`: Reference wavelength in a common wavelength unit, finite and above zero.; `exponent`: Dimensionless exponent, finite, either sign. | `optical_depth_power_law` |
| `ASTROOBS.ANGSTROM_EXPONENT` | `tau_1`: Dimensionless first optical depth, finite and above zero.; `wavelength_1`: First wavelength in a common wavelength unit, finite and above zero.; `tau_2`: Dimensionless second optical depth, finite and above zero.; `wavelength_2`: Second wavelength in a common wavelength unit, finite and above zero. | `angstrom_exponent` |
| `ASTROOBS.RAYLEIGH_OPTICAL_DEPTH` | `tau_ref`: Dimensionless reference optical depth, finite and at least zero.; `wavelength`: Target wavelength in a common wavelength unit, finite and above zero.; `wavelength_ref`: Reference wavelength in a common wavelength unit, finite and above zero.; `pressure`: Pressure in the reference pressure unit, finite and at least zero.; `pressure_ref`: Reference pressure in the same unit, finite and above zero. | `rayleigh_optical_depth` |
| `ASTROOBS.AB_MAGNITUDE` | `flux_density`: Flux density in Jy, finite and above zero. | `ab_magnitude` |
| `ASTROOBS.FLUX_DENSITY_FROM_AB` | `magnitude`: AB magnitude in mag, finite. | `flux_density_from_ab` |
| `ASTROOBS.ST_MAGNITUDE` | `flux_density`: Flux density in erg s^-1 cm^-2 A^-1, finite and above zero. | `st_magnitude` |
| `ASTROOBS.FLUX_DENSITY_FROM_ST` | `magnitude`: ST magnitude in mag, finite. | `flux_density_from_st` |
| `ASTROOBS.FLUX_NU_FROM_LAMBDA` | `flux_density`: Flux density in erg s^-1 cm^-2 A^-1, finite, either sign.; `wavelength`: Wavelength in angstrom, finite and above zero. | `flux_nu_from_lambda` |
| `ASTROOBS.FLUX_LAMBDA_FROM_NU` | `flux_density`: Flux density in Jy, finite, either sign.; `wavelength`: Wavelength in angstrom, finite and above zero. | `flux_lambda_from_nu` |
| `ASTROOBS.ZENITH_DISTANCE` | `hour_angle`: Westward hour angle in radians, finite.; `declination`: Northward declination in radians, finite in [-pi/2, pi/2].; `latitude`: Northward latitude in radians, finite in [-pi/2, pi/2]. | `zenith_distance` |
| `ASTROOBS.PARALLACTIC_ANGLE` | `hour_angle`: Westward hour angle in radians, finite.; `declination`: Northward declination in radians, finite in [-pi/2, pi/2].; `latitude`: Northward latitude in radians, finite in [-pi/2, pi/2]. | `parallactic_angle` |
| `ASTROOBS.HOUR_ANGLE_AT_ZENITH_DISTANCE` | `zenith`: Zenith distance in radians, finite in [0, pi].; `declination`: Northward declination in radians, finite in [-pi/2, pi/2].; `latitude`: Northward latitude in radians, finite in [-pi/2, pi/2]. | `hour_angle_at_zenith_distance` |
| `ASTROOBS.ZENITH_DISTANCE_RATE` | `hour_angle`: Westward hour angle in radians, finite.; `declination`: Northward declination in radians, finite in [-pi/2, pi/2].; `latitude`: Northward latitude in radians, finite in [-pi/2, pi/2]. | `zenith_distance_rate` |
| `ASTROOBS.PARALLACTIC_ANGLE_RATE` | `hour_angle`: Westward hour angle in radians, finite.; `declination`: Northward declination in radians, finite in [-pi/2, pi/2].; `latitude`: Northward latitude in radians, finite in [-pi/2, pi/2]. | `parallactic_angle_rate` |
| `ASTROOBS.MAGNITUDE_FROM_FLUX_RATIO` | `ratio`: Dimensionless flux ratio F1/F2, finite and above zero. | `magnitude_from_flux_ratio` |
| `ASTROOBS.FLUX_RATIO_FROM_MAGNITUDE` | `magnitude_difference`: Magnitude difference m1-m2 in mag, finite. | `flux_ratio_from_magnitude` |
| `ASTROOBS.MAGNITUDE_SUM` | `magnitude_1`: First magnitude in the same system, in mag, finite.; `magnitude_2`: Second magnitude in the same system, in mag, finite. | `magnitude_sum` |
| `ASTROOBS.DISTANCE_MODULUS` | `distance_pc`: Distance in parsecs, finite and above zero. | `distance_modulus` |
| `ASTROOBS.DISTANCE_FROM_MODULUS` | `modulus`: Distance modulus in mag, finite. | `distance_from_modulus` |
| `ASTROOBS.ABSOLUTE_MAGNITUDE` | `magnitude`: Apparent magnitude in mag, finite.; `distance_pc`: Distance in parsecs, finite and above zero. | `absolute_magnitude` |
| `ASTROOBS.LANGLEY_FIT` | `airmass`: Dimensionless range, row by row, at least two finite values, either sign.; `magnitude`: Range in mag, row by row, finite values, same count as airmass. | `langley_fit` |
| `ASTROOBS.MAGNITUDE_PER_PIXEL` | `surface_brightness`: Brightness in mag per square arcsecond, finite.; `pixel_area`: Area in square arcseconds, finite and above zero. | `magnitude_per_pixel` |
| `ASTROOBS.COUNT_RATE` | `magnitude`: Magnitude in mag, finite.; `zero_point`: Magnitude in mag giving one count per time unit, finite. | `count_rate` |
| `ASTROOBS.MAGNITUDE_TOTAL` | `magnitudes`: Nonempty range of finite magnitudes in mag in one system, read row by row. | `magnitude_total` |
| `ASTROOBS.SURFACE_BRIGHTNESS` | `magnitude`: Magnitude in mag, finite.; `pixel_area`: Area in square arcseconds, finite and above zero. | `surface_brightness` |
| `ASTROOBS.APPARENT_MAGNITUDE` | `absolute`: Magnitude in mag, finite.; `distance_pc`: Distance in parsecs, finite and above zero. | `apparent_magnitude` |
| `ASTROOBS.MAGNITUDE_ERROR_FROM_SNR` | `snr`: Signal-to-noise ratio, dimensionless, finite and above zero. | `magnitude_error_from_snr` |
| `ASTROOBS.PLATE_SCALE` | `focal_length`: Length in the common length unit, finite and above zero. | `plate_scale` |
| `ASTROOBS.ANGULAR_SIZE` | `size`: Centred size in the common length unit, finite and at least zero.; `focal_length`: Length in the common length unit, finite and above zero. | `angular_size` |
| `ASTROOBS.SIZE_FROM_ANGLE` | `angle`: Angular size in radians, finite in [0, pi).; `focal_length`: Length in the common length unit, finite and above zero. | `size_from_angle` |
| `ASTROOBS.FOCAL_PLANE_ANGLE` | `offset`: Offset in the common length unit, finite, either sign.; `focal_length`: Length in the common length unit, finite and above zero. | `focal_plane_angle` |
| `ASTROOBS.FOCAL_PLANE_OFFSET` | `angle`: Field angle in radians, finite with absolute value below pi/2.; `focal_length`: Length in the common length unit, finite and above zero. | `focal_plane_offset` |
| `ASTROOBS.DIFFRACTION_LIMIT` | `wavelength`: Length in the common length unit, finite and above zero.; `aperture`: Length in the common length unit, finite and above zero. | `diffraction_limit` |
| `ASTROOBS.REFRACTION_FROM_APPARENT` | `apparent_zenith`: Zenith distance in radians, finite in [0, pi/2].; `index`: Refractive index, dimensionless, finite and at least 1. | `refraction_from_apparent` |
| `ASTROOBS.REFRACTION_FROM_TRUE` | `true_zenith`: Zenith distance in radians, finite in [0, pi/2].; `index`: Refractive index, dimensionless, finite and at least 1. | `refraction_from_true` |
| `ASTROOBS.DIFFERENTIAL_REFRACTION` | `true_zenith`: Zenith distance in radians, finite in [0, pi/2].; `index_1`: Refractive index, dimensionless, finite and at least 1.; `index_2`: Refractive index, dimensionless, finite and at least 1. | `differential_refraction` |
| `ASTROOBS.REFRACTION_TAN_SERIES` | `apparent_zenith`: Zenith distance in radians, finite in [0, pi/2).; `a`: First coefficient in radians, finite.; `b`: Cubic coefficient in radians, finite. | `refraction_tan_series` |
| `ASTROOBS.REFRACTION_SHELL_FROM_APPARENT` | `apparent_zenith`: Zenith distance in radians, finite in [0, pi/2].; `index`: Refractive index, dimensionless, finite and at least 1.; `radius_ratio`: Planet radius / shell height, dimensionless, finite in (0, Number.MAX_VALUE/4]. | `refraction_shell_from_apparent` |
| `ASTROOBS.REFRACTION_SHELL_FROM_TRUE` | `true_zenith`: Zenith distance in radians, finite in [0, pi/2].; `index`: Refractive index, dimensionless, finite and at least 1.; `radius_ratio`: Planet radius / shell height, dimensionless, finite in (0, Number.MAX_VALUE/4]. | `refraction_shell_from_true` |
| `ASTROOBS.SIGNAL_TO_NOISE` | `source_rate`: Whole-source electrons per time unit, finite and at least zero.; `sky_rate`: Sky electrons per pixel per time unit, finite and at least zero.; `dark_rate`: Dark electrons per pixel per time unit, finite and at least zero.; `read_noise`: Read noise in electrons rms per pixel, finite and at least zero.; `pixels`: Aperture pixel count, may be fractional, finite and above zero.; `exposure`: Exposure in the rate time unit, finite and above zero. | `signal_to_noise` |
| `ASTROOBS.EXPOSURE_TIME` | `snr`: Signal-to-noise ratio, dimensionless, finite and above zero.; `source_rate`: Whole-source electrons per time unit, finite and above zero.; `sky_rate`: Sky electrons per pixel per time unit, finite and at least zero.; `dark_rate`: Dark electrons per pixel per time unit, finite and at least zero.; `read_noise`: Read noise in electrons rms per pixel, finite and at least zero.; `pixels`: Aperture pixel count, may be fractional, finite and above zero. | `exposure_time` |
| `ASTROOBS.LIMITING_SOURCE_RATE` | `snr`: Signal-to-noise ratio, dimensionless, finite and above zero.; `exposure`: Exposure in the rate time unit, finite and above zero.; `sky_rate`: Sky electrons per pixel per time unit, finite and at least zero.; `dark_rate`: Dark electrons per pixel per time unit, finite and at least zero.; `read_noise`: Read noise in electrons rms per pixel, finite and at least zero.; `pixels`: Aperture pixel count, may be fractional, finite and above zero. | `limiting_source_rate` |
| `ASTROOBS.SIGNAL_TO_NOISE_CCD` | `source_rate`: Whole-source electrons per time unit, finite and at least zero.; `sky_rate`: Sky electrons per pixel per time unit, finite and at least zero.; `dark_rate`: Dark electrons per pixel per time unit, finite and at least zero.; `read_noise`: Read noise in electrons rms per pixel, finite and at least zero.; `digitization_noise`: Digitization noise in electrons rms per pixel, finite and at least zero.; `pixels`: Aperture pixel count, may be fractional, finite and above zero.; `sky_pixels`: Sky-estimate pixel count, finite and above zero.; `exposure`: Exposure in the rate time unit, finite and above zero. | `signal_to_noise_ccd` |
| `ASTROOBS.EXPOSURE_TIME_CCD` | `snr`: Signal-to-noise ratio, dimensionless, finite and above zero.; `source_rate`: Whole-source electrons per time unit, finite and above zero.; `sky_rate`: Sky electrons per pixel per time unit, finite and at least zero.; `dark_rate`: Dark electrons per pixel per time unit, finite and at least zero.; `read_noise`: Read noise in electrons rms per pixel, finite and at least zero.; `digitization_noise`: Digitization noise in electrons rms per pixel, finite and at least zero.; `pixels`: Aperture pixel count, may be fractional, finite and above zero.; `sky_pixels`: Sky-estimate pixel count, finite and above zero. | `exposure_time_ccd` |
| `ASTROOBS.LIMITING_SOURCE_RATE_CCD` | `snr`: Signal-to-noise ratio, dimensionless, finite and above zero.; `exposure`: Exposure in the rate time unit, finite and above zero.; `sky_rate`: Sky electrons per pixel per time unit, finite and at least zero.; `dark_rate`: Dark electrons per pixel per time unit, finite and at least zero.; `read_noise`: Read noise in electrons rms per pixel, finite and at least zero.; `digitization_noise`: Digitization noise in electrons rms per pixel, finite and at least zero.; `pixels`: Aperture pixel count, may be fractional, finite and above zero.; `sky_pixels`: Sky-estimate pixel count, finite and above zero. | `limiting_source_rate_ccd` |

## Errors

| Failure | Cell | Hover message |
|---|---|---|
| Invalid input (including a non-finite value or violated range) | `#NUM!` | Input name and the core reason. |
| Valid inputs with no value (including overflow, an unreachable geometry or a degenerate fit) | `#NUM!` | Core reason; no input name when none is supplied. |
| Other WebAssembly wrapper errors (including bad calls and panic status) | `#VALUE!` | Wrapper reason, with an input name when supplied. |

The message has the form `input: reason`, or just `reason` if no input is named.
Excel shows the error code in the cell and the supplied message on hover.
For example, `=ASTROOBS.PLATE_SCALE(0)` gives `#NUM!` and names `focal_length`.
`#N/A` is available in the error factory but no current wrapper status maps to it.
Exceptions that are not `AstroObsError` propagate without this mapping; workbook
input errors and host loading errors are handled by Excel itself.

## How it works

`excel/manifest.xml` selects the `ASTROOBS` namespace and the shared runtime page
`excel/src/functions.html`. That page loads Office.js and `register.js`.
After `Office.onReady`, the runtime fetches its sibling
`ricemath_astro_obs_wasm.wasm`, loads it through `wasm/js/astro-obs.js`, calls
`setEngine`, installs the Excel error factory and associates every ID with its
TypeScript function.

`excel/generated/functions.json` is generated from the JSDoc in
`excel/src/functions.ts`; it supplies names, descriptions and parameter/result
shapes to Excel. Do not edit the generated metadata by hand. The build preserves
relative imports and rewrites `.ts` imports to `.js`.

Each function calls the wrapper's `f64` member. The Rust core uses `libm` for
transcendental math, and the existing replay tests compare the unformatted Excel
results with native Rust result bits. Displaying 12 significant digits in the
example below rounds the display only. The Node tests need no running Excel.
See [the WebAssembly guide](wasm.md) for the module ABI and validation routes.

## Build and sideload

Owner steps (not run by the gate):

1. Use an Excel host with the manifest's `CustomFunctionsRuntime 1.1` and
   `SharedRuntime 1.1` requirements and custom-function sideload support.
   Install the `wasm32-unknown-unknown` Rust target if needed, and build locally:

   ```sh
   nice -n 10 cargo build --offline --locked --release -j 2 --target wasm32-unknown-unknown -p ricemath-astro-obs-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_astro_obs_wasm.wasm target/wasm/ricemath_astro_obs_wasm.wasm
   ```

2. Put the host TypeScript tools on `PATH` as described below. Check metadata and
   the manifest, then build the static assets:

   ```sh
   node excel/tools/addin.mjs functions-json --check
   node excel/tools/addin.mjs check-manifest
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build copies the module from `target/wasm/` when present. A message
   `SKIPPED: wasm module is not built` means you must build it and repeat this
   step before sideloading.

3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`,
   using a certificate trusted by your Excel host. Choose and configure the
   HTTPS server yourself. The `https://localhost:3000/` URLs in the manifest are
   sideload placeholders, not a deployed service. Preserve the directory layout;
   the runtime page is `/excel/src/functions.html`.
4. In a supported Excel host, choose **Insert > Add-ins > Upload My Add-in** and
   select `target/excel/dist/excel/manifest.xml`. Wait for the runtime to load,
   then enter `=ASTROOBS.AIRMASS_PLANE_PARALLEL(0.5)` in a cell.
5. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
   command is an owner check with separately installed tooling and network
   access. The gate performs only its local manifest checks. It does not run
   the online validator, serve HTTPS, open Excel or publish anything.

## Lint and tests

Host tool installation is an owner step, outside the repository and the gate:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another tool prefix. No `node_modules` directory,
lock file or runtime npm dependency is required in this repository. Node 22 with
TypeScript stripping support runs the erasable TypeScript directly.

Run the project checks from the checkout root:

```sh
nice -n 10 tools/gate.sh
```

The gate checks generated `functions.json` against JSDoc; runs strict `tsc
--noEmit` on the source and Node tests; checks ESLint with
`typescript-eslint` strict type checking and Prettier; validates the local
manifest; runs all `excel/tests/*.test.ts` over the built WebAssembly module;
and builds the static add-in into `target/excel/dist`. It never installs npm
tools. Missing tools or a missing WebAssembly target produce explicit `SKIPPED:`
messages; inspect them even when the final line is `GATE GREEN`.

Lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>` on the
smallest applicable line. The gate rejects unnamed rules and missing reasons.
The TypeScript uses erasable syntax and no runtime dependency.

To run the Excel tests alone after the WebAssembly gate step has produced the
module and native reference results:

```sh
RICEMATH_ASTRO_OBS_WASM="$PWD/target/wasm/ricemath_astro_obs_wasm.wasm" RICEMATH_ASTRO_OBS_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
```

The existing tests cover dispatch, errors, range shapes, all 53 registrations,
metadata and manifest validation, the build layout, and f64 fixture replay with
equal result bits. `excel/tests/docs.test.ts` runs the example, compares every
output line with the block below, checks the source block and all function IDs,
and checks the document sections. Its mutation checks change each displayed line
in memory and require a failure naming that document line. Missing and extra
output lines must also fail.

## Example

Run from the checkout root with a built module as the first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_astro_obs_wasm.wasm
```

The numeric rows show five modules with 12 significant digits. The error rows
show the cell code followed by its hover message. The final row deliberately
simulates a wrapper failure through the same error mapper: valid `PLATE_SCALE`
inputs ordinarily succeed. The example does not require Office.js or Excel.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Value (12 significant digits) or error: hover message
=ASTROOBS.AIRMASS_PLANE_PARALLEL(0.5) | 1.13949392732
=ASTROOBS.DISTANCE_MODULUS(100) | 5.00000000000
=ASTROOBS.PLATE_SCALE(1000) | 0.00100000000000
=ASTROOBS.ZENITH_DISTANCE(0.3,0.2,0.7) | 0.565906384520
=ASTROOBS.SIGNAL_TO_NOISE(100,20,0.01,5,25,60) | 31.3453784646
=ASTROOBS.PLATE_SCALE(0) | #NUM!: focal_length: must be finite and greater than 0
=ASTROOBS.PLATE_SCALE(1000) [simulated wrapper failure] | #VALUE!: simulated wrapper failure
```

The complete example source is checked against this block:

```ts
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { AstroObsError, load, STATUS } from "../../wasm/js/astro-obs.js";
import { call, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

function cell(fn: () => number): string {
  try {
    return fn().toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!):/.test(error.message)) throw error;
    return error.message;
  }
}

export async function example(module: string): Promise<string> {
  setEngine(await load(await readFile(module)));
  const rows: [string, () => number][] = [
    ["=ASTROOBS.AIRMASS_PLANE_PARALLEL(0.5)", (): number => functions.airmass_plane_parallel(0.5)],
    ["=ASTROOBS.DISTANCE_MODULUS(100)", (): number => functions.distance_modulus(100)],
    ["=ASTROOBS.PLATE_SCALE(1000)", (): number => functions.plate_scale(1000)],
    [
      "=ASTROOBS.ZENITH_DISTANCE(0.3,0.2,0.7)",
      (): number => functions.zenith_distance(0.3, 0.2, 0.7),
    ],
    [
      "=ASTROOBS.SIGNAL_TO_NOISE(100,20,0.01,5,25,60)",
      (): number => functions.signal_to_noise(100, 20, 0.01, 5, 25, 60),
    ],
    ["=ASTROOBS.PLATE_SCALE(0)", (): number => functions.plate_scale(0)],
    [
      "=ASTROOBS.PLATE_SCALE(1000) [simulated wrapper failure]",
      (): number =>
        call((): never => {
          throw new AstroObsError(STATUS.BAD_CALL, "BAD_CALL", "", "simulated wrapper failure");
        }),
    ],
  ];
  return (
    [
      "Formula | Value (12 significant digits) or error: hover message",
      ...rows.map(([formula, fn]: [string, () => number]): string => `${formula} | ${cell(fn)}`),
    ].join("\n") + "\n"
  );
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const module = process.argv[2];
  if (!module)
    throw new Error("usage: node --experimental-strip-types excel/examples/example.ts <module>");
  process.stdout.write(await example(module));
}
```
