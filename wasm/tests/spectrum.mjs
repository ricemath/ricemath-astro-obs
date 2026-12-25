// Dust and spectrum calls of the JavaScript wrapper against tests/data/spectrum.tsv (same 1e-13
// relative tolerance as tests/spectrum.rs), identities of the dust curves and one invalid input each.
// Usage: node spectrum.mjs <module.wasm> <spectrum.tsv>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { AstroObsError, load } from "../js/astro-obs.js";

const [wasmPath, tsvPath] = process.argv.slice(2);
if (!wasmPath || !tsvPath) {
  console.error("usage: node spectrum.mjs <module.wasm> <spectrum.tsv>");
  process.exit(1);
}
const { f64 } = await load(await readFile(wasmPath));
const camel = (/** @type {string} */ s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const SETS = { ciddor: 0, peck: 1, edlen: 2, iugg: 3 };
const CONVENTIONS = { radio: 0, optical: 1, relativistic: 2 };

test("the reference rows agree within 1e-13", () => {
  /** @type {Record<string, any>} */
  const api = f64;
  let rows = 0;
  /** @type {string[]} */
  return readFile(tsvPath, "utf8").then((text) => {
    for (const line of text.split("\n").slice(2)) {
      if (!line || line.startsWith("#")) continue;
      const c = line.split("\t");
      const a = c.slice(2, 5).map(Number);
      const want = Number(c[5]);
      const name = camel(c[0] === "log10_nu_l_nu" ? "log10_nu_l_nu" : c[0]);
      /** @type {number} */
      let got;
      if (c[0].startsWith("air_") || c[0].startsWith("vacuum_")) {
        got = api[name](/** @type {Record<string, number>} */ (SETS)[c[1]], a[0]);
      } else if (c[0].startsWith("velocity_")) {
        got = api[name](/** @type {Record<string, number>} */ (CONVENTIONS)[c[1]], ...a.slice(0, c[0] === "velocity_from_wavelength" ? 2 : 1));
      } else {
        got = api[name](...a.slice(0, c[0] === "k_correction_power_law" ? 2 : 3));
      }
      assert.ok(Math.abs((got - want) / Math.max(Math.abs(want), 1e-300)) <= 1e-13, `${line}: ${got}`);
      rows += 1;
    }
    assert.ok(rows > 100);
  });
});

test("the dust curves give the identities of tests/dust.rs", () => {
  for (const curve of [0, 1]) assert.ok(Math.abs(f64.dustExtinctionRatio(curve, 1 / 1.82, 3.1) - 1) < 1e-12);
  assert.ok(Math.abs(f64.dustExtinctionCoefficient(2, 0.55, 4.05) - 4.05) < 0.01);
  assert.equal(f64.stellarColourExcess(1, 0.44), 0.44);
});

test("an invalid input gives an error that names it", () => {
  assert.throws(() => f64.dustExtinctionRatio(0, 100, 3.1), (/** @type {any} */ e) => e instanceof AstroObsError && e.code === "invalid_input");
  assert.throws(() => f64.airRefractivity(0, 1000), (/** @type {any} */ e) => e instanceof AstroObsError && e.input === "vacuum_wavelength");
  assert.throws(() => f64.velocityFromRedshift(0, -1), (/** @type {any} */ e) => e instanceof AstroObsError && e.input === "redshift");
  assert.throws(() => f64.dustExtinctionRatio(9, 0.5, 3.1), (/** @type {any} */ e) => e instanceof AstroObsError && e.status === 100);
});
