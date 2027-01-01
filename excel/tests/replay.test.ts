import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/astro-obs.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";
type Binding = (...args: number[]) => number;
const bound: Record<string, unknown> = functions;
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
const excelNames = wrapper.functionNames;
const camel = (name: string): string =>
  name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase());
function coverage(bindings: Record<string, unknown>, names: readonly string[]): void {
  for (const name of names)
    assert.equal(typeof bindings[name], "function", `missing custom function: ${name}`);
}
await test("every f64 member has exactly one documented custom function", async (): Promise<void> => {
  coverage(bound, excelNames);
  assert.deepEqual(
    Object.keys(wrapper.f64)
      .filter((name): boolean => {
        if (name === "call") return false;
        // Excel cells cannot carry bigint ratios; precision forms share the plain worksheet function.
        const base = name.replace(/(?:F32|Ratio|I64)$/, "");
        return base === name || !excelNames.map(camel).includes(base);
      })
      .sort(),
    excelNames.map(camel).sort(),
  );
  const text = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...text.matchAll(/@customfunction\s+(\w+)/g)].map((match): string => match[1] ?? "");
  assert.deepEqual(ids.sort(), excelNames.map((name): string => name.toUpperCase()).sort());
  const { plate_scale: omitted, ...missing } = bound;
  assert.equal(typeof omitted, "function");
  assert.throws((): void => {
    coverage(missing, excelNames);
  }, /missing custom function: plate_scale/);
});
const DUST_AND_SPECTRUM = [
  "dust_extinction_ratio",
  "dust_extinction_coefficient",
  "dust_extinction_magnitude",
  "flux_corrected_for_extinction",
  "colour_excess_from_line_ratio",
  "stellar_colour_excess",
  "air_refractivity",
  "air_wavelength_from_vacuum",
  "vacuum_wavelength_from_air",
  "velocity_from_redshift",
  "redshift_from_velocity",
  "velocity_from_wavelength",
  "line_width_km_s",
  "line_width_intrinsic",
  "k_correction_power_law",
  "log10_nu_l_nu",
];
function invoke(name: string, args: number[]): number[] {
  if (name === "magnitude_total") {
    return [(bound[name] as (range: number[][]) => number)([args.slice(0, 2), args.slice(2)])];
  }
  if (name === "langley_fit") {
    const [length = 0, ...values] = args;
    const fit = bound[name] as (x: number[][], y: number[][]) => number[][];
    const range = (v: number[]): number[][] => [v.slice(0, 2), v.slice(2)];
    const result = fit(range(values.slice(0, length)), range(values.slice(length)));
    assert.equal(result.length, 1, "Langley result is one row");
    return result.flat();
  }
  if (name === "ozone_cross_section_interpolated" || name === "ozone_optical_depth_from_table") {
    const [nx = 0, ny = 0, ...values] = args;
    const fn = bound[name] as (x: number[][], y: number[][], ...tail: number[]) => number;
    return [fn([values.slice(0, nx)], [values.slice(nx, nx + ny)], ...values.slice(nx + ny))];
  }
  return [(bound[name] as Binding)(...args)];
}
await test("every bound f64 fixture preserves native bits or mapped Excel errors", async (): Promise<void> => {
  const files = new Map<string, string[]>();
  const seen = new Set<string>();
  let replayed = 0;
  const members = new Set<string>();
  for (const [tag, lane, id, row, args, output, status, field] of await results(source)) {
    assert.equal(tag, "R");
    if (lane !== "f64") continue;
    assert.ok(row && args && output && status && field);
    const [file = "", index = ""] = row.split(":");
    if (!files.has(file)) files.set(file, await fixtures(file));
    const fixture = index === "invalid" ? row.split(":")[2] : files.get(file)?.[Number(index) - 1];
    assert.ok(fixture, row);
    assert.ok(!seen.has(row), `duplicate ${row}`);
    seen.add(row);
    const name = wrapper.functionNames[Number(id)];
    assert.equal(name, fixture, row);
    assert.ok(name);
    assert.equal(typeof bound[name], "function", `missing custom function: ${name}`);
    members.add(name);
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
  assert.equal(files.size, 9);
  // Each of the six air mass functions also has one invalid-input row.
  assert.equal(seen.size, [...files.values()].flat().length + 6);
  assert.equal(replayed, seen.size);
  // The dust and spectrum functions have no row in the native fixture files; the wasm test
  // wasm/tests/spectrum.mjs replays tests/data/spectrum.tsv, and the examples of the add-in check the rest.
  const unfixtured = new Set(DUST_AND_SPECTRUM);
  assert.deepEqual(
    [...members].sort(),
    excelNames.filter((name): boolean => !unfixtured.has(name)).sort(),
  );
  console.log(
    `Excel replay: ${String(replayed)} f64 fixture rows with equal bits or mapped errors`,
  );
});
