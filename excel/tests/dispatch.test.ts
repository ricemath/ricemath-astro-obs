import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { AstroObsError, load, STATUS } from "../../wasm/js/astro-obs.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine.*initialized/i);
});

const source = process.env.RICEMATH_ASTRO_OBS_WASM;
assert.ok(source, "RICEMATH_ASTRO_OBS_WASM must name the wasm module");
const wrapper = await load(await readFile(source));
setEngine(wrapper);

await test("four custom functions preserve the wrapper's f64 bits", (): void => {
  for (const zenith of [0, 1e-8, 0.7, Math.PI / 2]) {
    if (zenith < Math.PI / 2) {
      assert.ok(
        Object.is(
          functions.airmass_plane_parallel(zenith),
          wrapper.f64.airmassPlaneParallel(zenith),
        ),
      );
    }
    for (const ratio of [0.1, 758, 1e6]) {
      assert.ok(
        Object.is(
          functions.airmass_spherical(zenith, ratio),
          wrapper.f64.airmassSpherical(zenith, ratio),
        ),
      );
      assert.ok(
        Object.is(
          functions.airmass_exponential(zenith, ratio),
          wrapper.f64.airmassExponential(zenith, ratio),
        ),
      );
    }
  }
  for (const coefficient of [-0.5, 0, 0.5]) {
    assert.ok(
      Object.is(
        functions.observed_magnitude(12, coefficient, 2),
        wrapper.f64.observedMagnitude(12, coefficient, 2),
      ),
    );
  }
});

await test("invalid inputs become #NUM! and name the input", (): void => {
  assert.throws((): number => functions.airmass_plane_parallel(-1), /#NUM!.*zenith/);
  assert.throws((): number => functions.airmass_spherical(0, 0), /#NUM!.*radius_ratio/);
  assert.throws((): number => functions.airmass_exponential(0, Infinity), /#NUM!.*radius_ratio/);
  assert.throws((): number => functions.observed_magnitude(0, 0, -1), /#NUM!.*airmass/);
});

await test("error factory receives numeric and other wrapper failures; other exceptions pass", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.PANIC, STATUS.BAD_CALL]) {
    const error = new AstroObsError(status, "test", "zenith", "reason");
    assert.throws(
      (): never =>
        call((): never => {
          throw error;
        }),
      status <= STATUS.NO_VALUE ? /#NUM!.*zenith.*reason/ : /#VALUE!.*zenith.*reason/,
    );
  }
  const sentinel = new Error("sentinel");
  assert.throws(
    (): never =>
      call((): never => {
        throw sentinel;
      }),
    (error: unknown): boolean => error === sentinel,
  );
  assert.equal(
    call((): number => 7),
    7,
  );
});
