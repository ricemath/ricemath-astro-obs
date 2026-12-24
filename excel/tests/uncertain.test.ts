import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { test } from "node:test";
import { load } from "../../wasm/js/astro-obs.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as measured from "../src/functions_u.ts";

const root = path.resolve(import.meta.dirname, "../..");
const source = process.env.RICEMATH_ASTRO_OBS_WASM;
assert.ok(source, "RICEMATH_ASTRO_OBS_WASM must name the wasm module");
setEngine(await load(await readFile(source)));

type Fn = (...args: number[]) => unknown;
const plainFns = plain as unknown as Record<string, Fn>;
const measuredFns = measured as unknown as Record<string, Fn>;
const bits = (x: number): bigint => new BigUint64Array(new Float64Array([x]).buffer)[0] ?? 0n;
const table = (await readFile(path.join(root, "tests/data/uncertain_reference.tsv"), "utf8"))
  .split("\n")
  .filter((line) => line !== "" && !line.startsWith("#"))
  .map((line) => line.split("\t"));

await test("Given the reference table, when the _U functions run, then value and std_dev agree with it", (): void => {
  let checked = 0;
  for (const [name = "", n, ...rest] of table) {
    const uFn = measuredFns[`${name}_u`];
    const plainFn = plainFns[name];
    if (!uFn || !plainFn) continue;
    const count = Number(n);
    const v = rest.slice(0, count).map(Number);
    const g = rest.slice(8, 8 + count).map(Number);
    const sd = v.map((x, i) => (i % 2 === 0 ? 1e-6 * (1 + Math.abs(x)) : 0));
    const row = uFn(...v, ...sd) as [[number, number, string]];
    assert.equal(row.length, 1, name);
    const [value, stdDev] = row[0];
    assert.equal(bits(value), bits(plainFn(...v) as number), `${name} value bits`);
    const variance = g.reduce((sum, gi, i) => sum + (gi * (sd[i] ?? 0)) ** 2, 0);
    const want = Math.sqrt(variance);
    assert.ok(
      Math.abs(stdDev - want) <= 1e-8 * want + 1e-300,
      `${name} std_dev ${String(stdDev)} vs ${String(want)}`,
    );
    const exact = uFn(...v, ...v.map(() => 0)) as [[number, number, string]];
    assert.equal(exact[0][1], 0, `${name} exact inputs`);
    assert.equal(bits(exact[0][0]), bits(value), `${name} exact value`);
    checked += 1;
  }
  assert.ok(checked >= 25, `checked ${String(checked)} rows`);
});

await test("Given an empty std_dev cell, when the _U function runs, then it counts as 0", (): void => {
  const empty = measured.airmass_spherical_u(
    0.5,
    758,
    undefined as unknown as number,
    null as unknown as number,
  );
  const zero = measured.airmass_spherical_u(0.5, 758, 0, 0);
  assert.deepEqual(empty, zero);
  const first = empty.at(0);
  assert.deepEqual(first?.slice(1), [0, ""]);
});

await test("Given a bad std_dev, when the _U function runs, then the error names std_dev", (): void => {
  for (const bad of [-1, Number.POSITIVE_INFINITY, Number.NaN]) {
    assert.throws(
      (): unknown => measured.airmass_spherical_u(0.5, 758, bad, 0),
      /#NUM!: zenith: std_dev/,
    );
  }
  assert.throws((): unknown => measured.airmass_spherical_u(-1, 758, 0, 0), /#NUM!/);
});

await test("Given an input near its limit, when the _U function runs, then the note holds near_limit", (): void => {
  const row = measured.airmass_spherical_u(0, 758, 0.01, 0);
  assert.equal(typeof row[0]?.[0], "number");
  assert.match(String(row[0]?.[2]), /^near_limit: .*zenith/);
});
