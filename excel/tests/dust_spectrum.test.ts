import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/astro-obs.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const source = process.env.RICEMATH_ASTRO_OBS_WASM;
assert.ok(source, "RICEMATH_ASTRO_OBS_WASM must name the wasm module");
const wrapper = await load(await readFile(source));
setEngine(wrapper);

await test("dust and spectrum functions give the bits of the wrapper", (): void => {
  assert.ok(
    Object.is(
      functions.dust_extinction_ratio(0, 0.5, 3.1),
      wrapper.f64.dustExtinctionRatio(0, 0.5, 3.1),
    ),
  );
  assert.ok(Object.is(functions.air_refractivity(3, 5000), wrapper.f64.airRefractivity(3, 5000)));
  assert.ok(
    Object.is(functions.velocity_from_redshift(2, 0.3), wrapper.f64.velocityFromRedshift(2, 0.3)),
  );
  assert.ok(Object.is(functions.log10_nu_l_nu(1, 5500, 1e6), wrapper.f64.log10NuLNu(1, 5500, 1e6)));
});

await test("one invalid input of each group is an error that names it", (): void => {
  assert.throws((): number => functions.dust_extinction_ratio(0, 100, 3.1), /#NUM!/);
  assert.throws((): number => functions.air_refractivity(0, 1000), /vacuum_wavelength/);
  assert.throws((): number => functions.velocity_from_redshift(0, -1), /redshift/);
});
