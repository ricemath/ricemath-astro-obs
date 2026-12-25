# WebAssembly module

## Install from npm

```sh
npm install @ricemath/astro-obs
```

Use Node 22 or later. The npm page is <https://www.npmjs.com/package/@ricemath/astro-obs>.
The package holds the module and the JavaScript wrapper. To build the module from source, read the text below.

The `ricemath-astro-obs-wasm` crate exposes a plain C ABI without imports or bindings dependencies.
Build it with:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-astro-obs-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_astro_obs_wasm.wasm`.

## Module ABI

Call `rm_astroobs_wasm_args(count)` to allocate an argument list and obtain its byte address
in the exported `memory`. Write `count` little-endian f64 values there, in the order below.
Call `rm_astroobs_wasm_call(number)` for f64, or `rm_astroobs_wasm_call_f32(number)` for
arguments rounded individually to f32 and results widened to f64. Recreate memory views after
an export that can allocate: memory growth may invalidate an earlier view.

A successful call returns status 0. Read `rm_astroobs_wasm_result_len()` f64 values at
`rm_astroobs_wasm_result_ptr()`. Scalar functions return one value; `langley_fit` returns
slope followed by intercept. Calls clear the preceding result, including on failure.
The maximum argument count is 16,777,216; an allocation request above it returns address 0.

Core errors use the C library status codes: invalid input is `1 + 256 * argument_position`
(positions start at 1), no value is 2, and an unknown core error is 5.
Status 100 means an unknown function number or wrong argument count. Failed calls have
an empty result list. `rm_astroobs_wasm_error_ptr()` points to the last call's C-layout
`RmAstroobsErrorDetail` record. Its field and reason arrays contain zero-terminated text.
See [C API](c-api.md) for the detail record.

`rm_astroobs_wasm_function_count()` returns 77. Function numbers remain stable.
`rm_astroobs_wasm_function_name(number)` returns the address of its zero-terminated name,
or 0 for an unknown number. `rm_astroobs_wasm_status_name(status)` and
`rm_astroobs_wasm_version()` return addresses of zero-terminated text.

| Number | Function | Arguments, in order |
|---|---|---|
| 0 | `airmass_plane_parallel` | `zenith` |
| 1 | `airmass_spherical` | `zenith`, `radius_ratio` |
| 2 | `airmass_exponential` | `zenith`, `radius_ratio` |
| 3 | `refraction_from_apparent` | `apparent_zenith`, `index` |
| 4 | `refraction_from_true` | `true_zenith`, `index` |
| 5 | `differential_refraction` | `true_zenith`, `index_1`, `index_2` |
| 6 | `refraction_tan_series` | `apparent_zenith`, `a`, `b` |
| 7 | `zenith_distance` | `hour_angle`, `declination`, `latitude` |
| 8 | `parallactic_angle` | `hour_angle`, `declination`, `latitude` |
| 9 | `hour_angle_at_zenith_distance` | `zenith`, `declination`, `latitude` |
| 10 | `observed_magnitude` | `magnitude`, `coefficient`, `airmass` |
| 11 | `extra_atmospheric_magnitude` | `magnitude`, `coefficient`, `airmass` |
| 12 | `transmission` | `optical_depth`, `airmass` |
| 13 | `extinction_from_optical_depth` | `optical_depth` |
| 14 | `optical_depth_from_extinction` | `coefficient` |
| 15 | `magnitude_from_flux_ratio` | `ratio` |
| 16 | `flux_ratio_from_magnitude` | `magnitude_difference` |
| 17 | `magnitude_sum` | `magnitude_1`, `magnitude_2` |
| 18 | `distance_modulus` | `distance_pc` |
| 19 | `distance_from_modulus` | `modulus` |
| 20 | `absolute_magnitude` | `magnitude`, `distance_pc` |
| 21 | `magnitude_per_pixel` | `surface_brightness`, `pixel_area` |
| 22 | `count_rate` | `magnitude`, `zero_point` |
| 23 | `ab_magnitude` | `flux_density` |
| 24 | `flux_density_from_ab` | `magnitude` |
| 25 | `st_magnitude` | `flux_density` |
| 26 | `flux_density_from_st` | `magnitude` |
| 27 | `flux_nu_from_lambda` | `flux_density`, `wavelength` |
| 28 | `flux_lambda_from_nu` | `flux_density`, `wavelength` |
| 29 | `plate_scale` | `focal_length` |
| 30 | `angular_size` | `size`, `focal_length` |
| 31 | `size_from_angle` | `angle`, `focal_length` |
| 32 | `focal_plane_angle` | `offset`, `focal_length` |
| 33 | `focal_plane_offset` | `angle`, `focal_length` |
| 34 | `diffraction_limit` | `wavelength`, `aperture` |
| 35 | `signal_to_noise` | `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `pixels`, `exposure` |
| 36 | `exposure_time` | `snr`, `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `pixels` |
| 37 | `limiting_source_rate` | `snr`, `exposure`, `sky_rate`, `dark_rate`, `read_noise`, `pixels` |
| 38 | `langley_fit` | `n`, `airmass[n]`, `magnitude[n]` |
| 39 | `optical_depth_power_law` | `tau_ref`, `wavelength`, `wavelength_ref`, `exponent` |
| 40 | `angstrom_exponent` | `tau_1`, `wavelength_1`, `tau_2`, `wavelength_2` |
| 41 | `rayleigh_optical_depth` | `tau_ref`, `wavelength`, `wavelength_ref`, `pressure`, `pressure_ref` |
| 42 | `zenith_distance_rate` | `hour_angle`, `declination`, `latitude` |
| 43 | `parallactic_angle_rate` | `hour_angle`, `declination`, `latitude` |
| 44 | `magnitude_total` | `magnitudes...` (the entire list, nonempty) |
| 45 | `surface_brightness` | `magnitude`, `pixel_area` |
| 46 | `apparent_magnitude` | `absolute`, `distance_pc` |
| 47 | `magnitude_error_from_snr` | `snr` |
| 48 | `refraction_shell_from_apparent` | `apparent_zenith`, `index`, `radius_ratio` |
| 49 | `refraction_shell_from_true` | `true_zenith`, `index`, `radius_ratio` |
| 50 | `signal_to_noise_ccd` | `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels`, `exposure` |
| 51 | `exposure_time_ccd` | `snr`, `source_rate`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels` |
| 52 | `limiting_source_rate_ccd` | `snr`, `exposure`, `sky_rate`, `dark_rate`, `read_noise`, `digitization_noise`, `pixels`, `sky_pixels` |

| 53 | `dawes_limit` | `aperture` |
| 54 | `seeing_fwhm_fried` | `wavelength`, `r0` |
| 55 | `seeing_fwhm_power` | `fwhm_ref`, `wavelength`, `reference_wavelength` |
| 56 | `ozone_column_from_dobson` | `dobson` |
| 57 | `ozone_optical_depth` | `cross_section`, `dobson` |
| 58 | `ozone_extinction_magnitude` | `optical_depth`, `airmass` |
| 59 | `ozone_cross_section_interpolated` | `nx`, `ny`, `wavelengths[nx]`, `cross_sections[ny]`, `wavelength` |
| 60 | `ozone_optical_depth_from_table` | `nx`, `ny`, `wavelengths[nx]`, `cross_sections[ny]`, `wavelength`, `dobson` |

The slice call `magnitude_total` takes all argument values as magnitudes, with no length prefix.
An empty or nonfinite magnitude slice is a core input error, not status 100.
Angles are radians; other units and domains follow the corresponding Rust core functions.

## JavaScript wrapper

Part 3 (the JavaScript wrapper and its types) status: `done`.

The files `wasm/js/astro-obs.js` (ES module for Node 22 and browsers, JSDoc types),
`wasm/js/astro-obs.d.ts` (declarations written by hand) and `wasm/js/package.json`
(`@ricemath/astro-obs`) give named functions and result objects. The wrapper has no
import, no network and no table of function numbers: it finds a number by its name in
`functionNames`, and it computes nothing.

Exports:

- `STATUS`: frozen object with the C kinds (`OK`, `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`,
  `PANIC`, `UNKNOWN_ERROR`) and `BAD_CALL: 100`.
- `AstroObsError extends Error`: members `status`, `code` (name of the status), `input` (the
  field of the detail record) and `reason`.
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. It
  returns a promise of exactly `version`, `exports`, `functionNames`, `f64` and `f32`.

Each of `f64` and `f32` has `call(name, args)` (the flat argument list of the ABI; an unknown name
throws status 100 and makes no call) and one camelCase member per function. The members come
from one table in the module: the camelCase form of the function name, with the arguments in the
order of the table above. `langleyFit(airmass, magnitude)` takes two arrays and returns the frozen
object `{ slope, intercept }`; `magnitudeTotal(magnitudes)` takes one array. A failed call
throws `AstroObsError`. Memory views are made again after each export call.

```js
import { readFile } from "node:fs/promises";
import { load, AstroObsError } from "./astro-obs.js";

const m = await load(await readFile("ricemath_astro_obs_wasm.wasm"));
console.log(m.f64.airmassPlaneParallel(0.5), m.f64.langleyFit([1, 2, 3], [10.1, 10.2, 10.3]));
try {
  m.f64.airmassPlaneParallel(Number.NaN);
} catch (e) {
  if (e instanceof AstroObsError) console.log(e.status, e.input, e.reason);
}
```

## Build

The target is an owner step: `rustup target add wasm32-unknown-unknown`. Then run:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-astro-obs-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_astro_obs_wasm.wasm`.

## Use from Node

Import `load` from `wasm/js/astro-obs.js`, read the `.wasm` file and pass its bytes to `load`.
Then call the members of `f64` or `f32`, as in the JavaScript wrapper section and in the example below.

## Rules

- Use one module instance per thread; an instance has one argument list and one result list.
- The module has no imports: `WebAssembly.Module.imports` gives `[]`.
- The `f32` calls round each argument to f32 and widen the result to f64.
- An argument count above 16,777,216 values is refused.
- A panic is a `WebAssembly.RuntimeError`; the instance is not used after it.
- The npm package `@ricemath/astro-obs` (`wasm/js/`) holds the module as `astro-obs.wasm`;
  `load()` with no argument loads that file, `load(bytes)` loads the bytes you give.
  `wasm/build-npm.sh` builds the module and copies it and the licence files into `wasm/js/`
  (git-ignored). `.github/workflows/npm.yml` publishes on a tag `npm-v<version>` with npm trusted
  publishing (OIDC, no token secret); `wasm/tests/package.mjs` tests the `npm pack` tarball.

## Example

`wasm/js/example.mjs <module>` prints version, five typical results and one error.
`tools/gate.sh` runs it and compares its output with the block below.

<!-- expected output of wasm/js/example.mjs -->
```text
version 0.1.2
airmass_plane_parallel(0.5) = 1.139493927324549
zenith_distance(0.3, 0.2, 0.7) = 0.5659063845204186
distance_modulus(100) = 5
plate_scale(1000) = 0.001
langley_fit slope = 0.10000000000000053, intercept = 9.999999999999998
error: status 257, code invalid_input, input zenith, reason must be finite
```

## Measured numbers

Plain calls are as above and do not change. This section is for a number with a standard deviation.

Module: `rm_astroobs_wasm_call_u(function)` is the f64 call for a measured number. The argument list is the
values of the plain call, then the standard deviations in the same order (twice the count). The result list
is `kind` (0, or 1 when the standard deviation is unavailable), `value`, `std_dev`, `warning` (0, or the
1-based position of the input of a `near_limit` warning) and the gradient, one value for each input. When
`kind` is 1, `value` is the plain value, the other numbers are NaN and the reason is in the detail record.
A function with a list argument (`langley_fit`, `magnitude_total`, the ozone table functions) has no
measured form. The inputs are independent. The module calls the `_propagate` functions of the core crate.

JavaScript: pass `{ value, stdDev }` in place of a number. A plain number in the same call has `stdDev` 0.
The wrapper checks plain numbers first and looks for a record only at an argument that is not a number.

```js
const plain = f64.absoluteMagnitude(12.5, 100); // 7.5
const r = f64.absoluteMagnitude({ value: 12.5, stdDev: 0.05 }, 100);
// r.value is 7.5, r.stdDev is 0.05, r.gradient is [1, -0.02171472409516259]
```

The inputs are independent. For correlated inputs, use the gradient `g` and your covariance matrix: the
variance is the sum over i and j of `g[i] * g[j] * cov[i][j]`. A negative, infinite or NaN `stdDev` throws
`AstroObsError` (input name, reason `std_dev is negative, infinite or NaN`). An object of a RiceMath
Uncertain type throws `TypeError` because a record loses its correlations. A near-limit result has a
`near_limit` entry in `warnings` and calls `console.warn`. An unavailable `stdDev` and `gradient` are `null`,
with the reason in `unavailable`. `wasm/tests/measured.mjs` tests this against
`tests/data/uncertain_reference.tsv`.

## Validation

Native unit tests in `wasm/src/lib.rs` compare each numbered call with the direct core
function in both precisions. They check input error codes and fields, wrong counts,
unknown numbers, and clearing a preceding result. To check the module's imports with Node:

```sh
node -e 'const fs = require("node:fs"); const bytes = fs.readFileSync("target/wasm32-unknown-unknown/release/ricemath_astro_obs_wasm.wasm"); console.log(WebAssembly.Module.imports(new WebAssembly.Module(bytes)));'
```

The expected import list is `[]`.

## Tests and proof of equal bits

`tools/gate.sh` has a WebAssembly step. It is `SKIPPED:` when `node` or the target
`wasm32-unknown-unknown` is missing. Otherwise it builds the module, copies it to `target/wasm/`
and runs two Node scripts (standard library only):

- `wasm/tests/check-types.mjs <module>`: the value exports of `astro-obs.js` equal the keys of the
  imported module (no `export {` and no `export default`) and each has a declaration in
  `astro-obs.d.ts`, and back; the members of `Functions` equal the keys of `f64` without `call`;
  `package.json` has no `private` key, has `publishConfig.access` public, lists `astro-obs.wasm`
  in `files` and has no dependencies. It prints a `types check:` line.
- `wasm/tests/replay.mjs <module> <results>`: checks the import list, then calls each line of the
  results file through `call` and compares status, result bits (NaN by bits) and detail field.
  It fails on more than zero differences (20 printed), when the count differs from the `END`
  line, or when a function number has no line. It also checks three named members against `call`.
  It prints `wasm replay: <n> fixture rows with equal bits`.

The results file `target/wasm/fixture_results.tsv` comes from the native example
`wasm/examples/fixture_results.rs`, run with `--ozone` for Java and WebAssembly. It runs every row of the fixture files (`values`, `ccdeq`,
`horizonrate`, `magsum`, `shellrefraction`, `wavelaw`, `ozone`, each in f64 and f32) through the same `call`,
checks that a row with an error gives the error of its column, and prints one `R` line per row
(type, function number, case, arguments and results as 16 hex digits of `to_bits`, status, detail
field or `-`) and `END <count>`. A difference that shows only in WebAssembly is fixed in
`wasm/src/lib.rs` or `wasm/js/astro-obs.js`, never in a fixture.

## Settings

The module exports the settings record of the Rust crate and the wrapper has the class `Settings` (`load()` returns it as `Settings`). The wrapper reads no file: a program reads the text and passes it.

```js
const { Settings, f64 } = await load();
const s = Settings.fromYaml("astroobs:\n  ab_zero_point: 48.5\n");
s.set("rayleigh_exponent", 3.5);          // by key
s.setNamed("velocity_convention", "radio"); // a named set
s.applyEnvText("RICEMATH_ASTROOBS_DAWES_COEFFICIENT=120\n");
f64.abMagnitudeWith(s, 2);                 // the _with form of a function
s.yaml();                                  // the written text
s.fingerprint();                           // a BigInt, equal to the Rust value
```

`get`, `set`, `setNamed`, `getNamed`, `applyYaml`, `applyEnvText`, `yaml` and `fingerprint` are the members. An error is a `SettingsConfigError` with `kind`, `line`, `start` and `end`; an error changes nothing. The `_with` members of `f64` (and `f32`) are named after the plain function with `With`, for example `dustExtinctionRatioWith(settings, wavelengthUm)`; the record gives the curve, `R_V`, air set, convention, zero points and exponents. The module exports are `rm_astroobs_wasm_settings_*` and `rm_astroobs_wasm_call_with`; the test `wasm/tests/settings.mjs` compares the config cases with the answers of the Rust crate.

## Dust and spectrum calls

Numbers 61 to 76 are the dust and spectrum functions (`dust_extinction_ratio` to `log10_nu_l_nu`; the order is the list of `FUNCTION_NAMES`). A curve, an air set and a velocity convention are the first argument, as a number: curve 0 CCM 1989, 1 CCM with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar; set 0 Ciddor 1996, 1 Peck and Reeder 1972, 2 Edlen 1953, 3 IUGG 1999; convention 0 radio, 1 optical, 2 relativistic. A number that is not listed gives status 100 (`BAD_CALL`). The `f32` lane rounds the arguments and the result to `f32`. `wasm/tests/spectrum.mjs` replays `tests/data/spectrum.tsv` within 1e-13 relative and tests one invalid input for each group. The JavaScript page `wasm/js/README.md` has an example for each function.

## Ozone calls

### `ozoneColumnFromDobson`

- **Call:** `astro.f64.ozoneColumnFromDobson(dobson)`. Use `astro.f32.ozoneColumnFromDobson(...)` for single precision.
- **In plain words:** Changes Dobson units to molecules per square centimetre.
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
- **In plain words:** Gives the ozone optical depth for your cross section and column.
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
- **In plain words:** Gives the ozone extinction for an optical depth and airmass.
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
- **In plain words:** Interpolates your cross-section table at a wavelength.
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
- **In plain words:** Gives ozone optical depth from your cross-section table.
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

