// Given the manifest, when the binding loads, then every available form has a method or a page reason.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load } from "../js/astro-obs.js";

const astro = await load(await readFile(process.argv[2]));
const manifest = await readFile(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8");
const page = await readFile(new URL("../js/README.md", import.meta.url), "utf8");
const [header, ...lines] = manifest.trim().split("\n");
const missingForms = (api) => {
  const missing = [];
  for (const line of lines) {
    const row = Object.fromEntries(header.split("\t").map((key, i) => [key, line.split("\t")[i]]));
    const member = row.function.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
    for (const [column, suffix] of [["f32", "F32"], ["ratio", "Ratio"], ["integer", "I64"]]) {
      if (row[column] === "-") {
        assert.equal(typeof api[member + suffix], "undefined");
        continue;
      }
      if (typeof api[member + suffix] !== "function" && !page.includes(`- \`${row.function}\`: no number forms because `)) {
        missing.push(member + suffix);
      }
    }
  }
  return missing;
};
assert.deepEqual(missingForms(astro.f64), []);
assert.deepEqual(missingForms(astro.f32), []);
// A mutable copy avoids the invariants of the frozen public object.
const incomplete = { ...astro.f64 };
for (const name of Object.getOwnPropertyNames(astro.f64)) incomplete[name] = astro.f64[name];
delete incomplete.airmassPlaneParallelF32;
assert.deepEqual(missingForms(incomplete), ["airmassPlaneParallelF32"]);
// Given an unrepresentable integer, when a rounded form receives it, then it errors.
assert.throws(() => astro.f64.airmassPlaneParallelRatio(2n ** 53n + 1n));
assert.throws(() => astro.f64.airmassPlaneParallelRatio({ num: 1n, den: 0n }));
assert.throws(() => astro.f64.airmassPlaneParallelF32(2 ** 128));
assert.deepEqual(astro.f64.plateScaleRatio(2n), { num: 1n, den: 2n });
console.log("number forms: manifest coverage and boundary checks passed");

// Given each manifest example, when each generated form runs, then it agrees with
// the existing precision lane or preserves the exact ratio.
const { EXAMPLES } = await import("./number-form-examples.mjs");
const { NUMBER_FORMS } = await import("../js/number-forms.js");
const same = (actual, expected) => {
  if (typeof actual !== "number") {
    assert.deepEqual(actual, expected);
  } else {
    assert.equal(Object.is(actual, expected), true, `${actual} versus ${expected}`);
  }
};
let calls = 0;
for (const [member, values] of EXAMPLES) {
  const [, skip, suffixes, settings, exact] = NUMBER_FORMS.find((row) => row[0] === member);
  const args = values.map((v, i) => settings && i === 0 ? new astro.Settings() : v);
  const mapReals = (args, convert) => args.map((v, i) => i < skip ? v : Array.isArray(v) ? v.map(convert) : convert(v));
  const number = (v) => Number(v.num) / Number(v.den);
  const plain = mapReals(args, number);
  for (const lane of ["f64", "f32"]) {
    for (const suffix of suffixes) {
      const input = suffix === "F32" ? plain : suffix === "I64" ? mapReals(args, (v) => v.num / v.den) : args;
      const baseline = suffix === "F32" ? astro.f32[member] : suffix === "I64" ? astro.f64[member + "Ratio"] : astro.f64[member];
      const baseArgs = suffix === "Ratio" ? plain : suffix === "F32" ? mapReals(plain, Math.fround) : input;
      let expected;
      try { expected = baseline(...baseArgs); }
      catch (error) {
        assert.throws(() => astro[lane][member + suffix](...input), { constructor: error.constructor });
        calls += 1;
        continue;
      }
      const actual = astro[lane][member + suffix](...input);
      if (exact && suffix === "Ratio") {
        assert.equal(typeof actual.num, "bigint");
        assert.ok(actual.den > 0n);
        assert.ok(Math.abs(number(actual) - expected) <= 4 * Number.EPSILON * Math.abs(expected));
      } else same(actual, expected);
      calls += 1;
    }
  }
}
assert.deepEqual(astro.f64.plateScaleRatio(2n ** 53n + 1n), { num: 1n, den: 2n ** 53n + 1n });
assert.deepEqual(astro.f64.lineWidthKmSRatio(1n, 5000n), { num: 149896229n, den: 2500000n });
assert.equal(astro.f64.plateScaleF32(2), 0.5);
assert.equal(astro.f64.airmassPlaneParallelRatio(0n), 1);
for (const bad of [2n ** 63n, -(2n ** 63n) - 1n, 1, {}, null, { num: 1n, den: 2n ** 63n }]) {
  assert.throws(() => astro.f64.plateScaleRatio(bad));
}
assert.throws(() => astro.f64.plateScaleRatio(0n));
assert.throws(() => astro.f64.plateScaleRatio(-1n));
assert.deepEqual(astro.f64.plateScaleRatio({ num: -2n, den: -3n }), { num: 3n, den: 2n });
assert.equal(astro.f64.airmassPlaneParallelRatio({ num: 0n, den: -(2n ** 63n) }), 1);
assert.equal(astro.f64.lineWidthIntrinsicRatio(5n, { num: 3n, den: 1n }), 4);
console.log(`number forms: ${calls} example calls and exact/domain/range regressions passed`);

assert.equal(astro.f64.observedMagnitudeRatio(-(2n ** 63n), 0n, 0n), -(2 ** 63));
assert.equal(astro.f64.observedMagnitudeRatio(2n ** 63n - 1024n, 0n, 0n), 2 ** 63 - 1024);
assert.throws(() => astro.f64.observedMagnitudeRatio(2n ** 63n - 1n, 0n, 0n));
assert.equal(astro.f64.observedMagnitudeRatio({ num: 2n ** 53n + 1n, den: 3n }, 0n, 0n), 3002399751580331);
assert.throws(() => astro.f64.plateScaleF32(2 ** -150));
assert.throws(() => astro.f64.plateScaleI64({ num: 2n, den: 1n }));
assert.throws(() => astro.f64.plateScaleF32());
assert.throws(() => astro.f64.plateScaleF32(1, 2));
