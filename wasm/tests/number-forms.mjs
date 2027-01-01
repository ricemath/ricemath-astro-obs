// Given the manifest, when the binding loads, then every available form has a method or a page reason.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load } from "../js/astro-obs.js";

const astro = await load(await readFile(process.argv[2]));
const manifest = await readFile(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8");
const page = await readFile(new URL("../js/README.md", import.meta.url), "utf8");
const [header, ...lines] = manifest.trim().split("\n");
for (const line of lines) {
  const row = Object.fromEntries(header.split("\t").map((key, i) => [key, line.split("\t")[i]]));
  const member = row.function.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
  for (const [column, suffix] of [["f32", "F32"], ["ratio", "Ratio"]]) {
    if (row[column] === "-") continue;
    assert.ok(typeof astro.f64[member + suffix] === "function" || page.includes(`\`${row.function}\``), member + suffix);
  }
}
// Given an unrepresentable integer, when a rounded form receives it, then it errors.
assert.throws(() => astro.f64.airmassPlaneParallelRatio(2n ** 53n + 1n));
assert.throws(() => astro.f64.airmassPlaneParallelRatio({ num: 1n, den: 0n }));
assert.throws(() => astro.f64.airmassPlaneParallelF32(2 ** 128));
assert.deepEqual(astro.f64.plateScaleRatio(2n), { num: 1n, den: 2n });
console.log("number forms: manifest coverage and boundary checks passed");
