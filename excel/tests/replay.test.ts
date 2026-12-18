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
const camel = (name: string): string =>
  name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase());
function coverage(bindings: Record<string, unknown>, names: readonly string[]): void {
  for (const name of names)
    assert.equal(typeof bindings[name], "function", `missing custom function: ${name}`);
}
const notBuiltInExcel = new Set(["dawes_limit", "seeing_fwhm_fried", "seeing_fwhm_power"]);
const expectedNames = wrapper.functionNames.filter((name): boolean => !notBuiltInExcel.has(name));
const expectedCamel = expectedNames.map(camel).sort();
await test("every f64 member has exactly one documented custom function", async (): Promise<void> => {
  coverage(bound, expectedNames);
  assert.deepEqual(
    Object.keys(wrapper.f64)
      .filter(
        (name): boolean =>
          name !== "call" &&
          !notBuiltInExcel.has(name.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`)),
      )
      .sort(),
    expectedCamel,
  );
  const text = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...text.matchAll(/@customfunction\s+(\w+)/g)].map((match): string => match[1] ?? "");
  assert.deepEqual(ids.sort(), expectedNames.map((name): string => name.toUpperCase()).sort());
  const { plate_scale: omitted, ...missing } = bound;
  assert.equal(typeof omitted, "function");
  assert.throws((): void => {
    coverage(missing, expectedNames);
  }, /missing custom function: plate_scale/);
});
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
  return [(bound[name] as Binding)(...args)];
}
await test("every bound f64 fixture preserves native bits or mapped Excel errors", async (): Promise<void> => {
  const files = new Map<string, string[]>();
  const seen = new Set<string>();
  let replayed = 0;
  let skipped = 0;
  const members = new Set<string>();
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
    if (notBuiltInExcel.has(name)) {
      skipped += 1;
      continue;
    }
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
  assert.equal(files.size, 7);
  assert.equal(seen.size, [...files.values()].flat().length);
  assert.equal(replayed + skipped, seen.size);
  assert.deepEqual([...members].sort(), [...expectedNames].sort());
  console.log(
    `Excel replay: ${String(replayed)} f64 fixture rows with equal bits or mapped errors`,
  );
});
