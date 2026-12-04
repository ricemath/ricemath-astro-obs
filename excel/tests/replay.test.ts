import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/astro-obs.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";
type Binding = (...args: number[]) => number;
const bound: Record<string, unknown> = functions;
const required = `extra_atmospheric_magnitude transmission extinction_from_optical_depth
optical_depth_from_extinction langley_fit optical_depth_power_law angstrom_exponent
rayleigh_optical_depth ab_magnitude flux_density_from_ab st_magnitude flux_density_from_st
flux_nu_from_lambda flux_lambda_from_nu zenith_distance parallactic_angle
hour_angle_at_zenith_distance zenith_distance_rate parallactic_angle_rate
magnitude_from_flux_ratio flux_ratio_from_magnitude magnitude_sum distance_modulus
 distance_from_modulus absolute_magnitude`.split(/\s+/);
await test("all 25 new custom functions exist", (): void => {
  assert.equal(required.length, 25);
  for (const name of required) assert.equal(typeof bound[name], "function", name);
});
await test("missing result fields decode as no values", (): void => {
  assert.deepEqual(numbers("-"), []);
  for (const value of [0, -0, Infinity, -Infinity, Number.MIN_VALUE]) {
    assert.deepEqual(numbers(bits(value)).map(bits), [bits(value)]);
  }
});
const source = process.env.RICEMATH_ASTRO_OBS_RESULTS;
assert.ok(source, "RICEMATH_ASTRO_OBS_RESULTS must name the native results file");
const wasm = process.env.RICEMATH_ASTRO_OBS_WASM;
assert.ok(wasm, "RICEMATH_ASTRO_OBS_WASM must name the wasm module");
const wrapper = await load(await readFile(wasm));
setEngine(wrapper);
setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
function invoke(name: string, args: number[]): number[] {
  if (name === "langley_fit") {
    const [length = 0, ...values] = args;
    const fit = bound[name] as (x: number[][], y: number[][]) => number[][];
    const range = (v: number[]): number[][] => [v.slice(0, 2), v.slice(2)];
    const result = fit(range(values.slice(0, length)), range(values.slice(length)));
    assert.equal(result.length, 1, "Langley result is one row");
    return result.flat();
  }
  return [(bound[name] as Binding)(...args)];
}
await test("every bound f64 fixture preserves native bits or mapped Excel errors", async (): Promise<void> => {
  const files = new Map<string, string[]>();
  const seen = new Set<string>();
  let replayed = 0;
  let unbound = 0;
  for (const [tag, lane, id, row, args, output, status, field] of await results(source)) {
    assert.equal(tag, "R");
    if (lane !== "f64") continue;
    assert.ok(row && args && output && status && field);
    const [file = "", index = ""] = row.split(":");
    if (!files.has(file)) files.set(file, await fixtures(file));
    const fixture = files.get(file)?.[Number(index) - 1];
    assert.ok(fixture, row);
    assert.ok(!seen.has(row), `duplicate ${row}`);
    seen.add(row);
    const name = wrapper.functionNames[Number(id)];
    assert.equal(name, fixture, row);
    assert.ok(name);
    if (typeof bound[name] !== "function") {
      unbound += 1;
      continue;
    }
    if (Number(status) === 0) {
      assert.deepEqual(invoke(name, numbers(args)).map(bits), numbers(output).map(bits), row);
    } else {
      const code = (Number(status) & 255) === 1 || Number(status) === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): number[] => invoke(name, numbers(args)),
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(`${code}:`) &&
          (field === "-" || error.message.includes(`${field}:`)),
        row,
      );
    }
    replayed += 1;
  }
  assert.equal(files.size, 6);
  assert.equal(seen.size, [...files.values()].flat().length);
  assert.ok(replayed > 0);
  console.log(
    `Excel replay: ${String(replayed)} f64 fixture rows with equal bits or mapped errors; ${String(unbound)} unbound`,
  );
});
