// Measured calls of the JavaScript wrapper: plain calls unchanged, the mpmath reference of
// tests/data/uncertain_reference.tsv, errors, warnings and the correlated example of the pages.
// Usage: node measured.mjs <module.wasm> <uncertain_reference.tsv>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { AstroObsError, load } from "../js/astro-obs.js";

const [wasmPath, tsvPath] = process.argv.slice(2);
if (!wasmPath || !tsvPath) {
  console.error("usage: node measured.mjs <module.wasm> <uncertain_reference.tsv>");
  process.exit(1);
}
const m = await load(await readFile(wasmPath));
const camel = (/** @type {string} */ s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const bits = (/** @type {number} */ x) => new BigUint64Array(new Float64Array([x]).buffer)[0];

/** @param {() => any} f */
const quiet = (f) => {
  const saved = console.warn;
  /** @type {string[]} */
  const seen = [];
  console.warn = (/** @type {string} */ s) => void seen.push(s);
  try {
    return { result: f(), seen };
  } finally {
    console.warn = saved;
  }
};

const rows = (await readFile(tsvPath, "utf8"))
  .split("\n")
  .filter((l) => l !== "" && !l.startsWith("#"))
  .map((l) => l.split("\t"));

test("Preserve plain JavaScript calls: bits equal the generic call, errors unchanged", () => {
  assert.equal(bits(m.f64.airmassSpherical(0.5, 758)), bits(/** @type {number} */ (m.f64.call("airmass_spherical", [0.5, 758]))));
  assert.equal(typeof m.f64.zenithDistance(0.3, 0.2, 0.7), "number");
  assert.throws(() => m.f64.airmassPlaneParallel(Number.NaN), AstroObsError);
  assert.equal(m.f64.airmassPlaneParallel("0.5"), m.f64.airmassPlaneParallel(0.5));
});

test("Match JavaScript uncertainty references: nominal bits, stdDev and gradient", () => {
  let checked = 0;
  for (const [name = "", n, ...rest] of rows) {
    const count = Number(n);
    const v = rest.slice(0, count).map(Number);
    const g = rest.slice(8, 8 + count).map(Number);
    const f = /** @type {any} */ (m.f64)[camel(name)];
    const sds = v.map((x, i) => (i % 2 === 0 ? 1e-6 * (1 + Math.abs(x)) : 0));
    const args = v.map((x, i) => (i % 2 === 0 ? { value: x, stdDev: sds[i] } : x));
    const plain = f(...v);
    const { result } = quiet(() => f(...args));
    assert.equal(bits(result.value), bits(plain), name);
    let variance = 0;
    for (let i = 0; i < count; i += 1) {
      const want = g[i] ?? 0;
      const got = result.gradient[i];
      assert.ok(Math.abs(got - want) <= 1e-9 * Math.abs(want) + 1e-12 * Math.max(1, ...g.map(Math.abs)), `${name} g${i}: ${got} vs ${want}`);
      variance += (want * (sds[i] ?? 0)) ** 2;
    }
    assert.ok(Math.abs(result.stdDev - Math.sqrt(variance)) <= 1e-8 * Math.sqrt(variance) + 1e-300, `${name} stdDev`);
    // All inputs exact: zero deviation, same value.
    const exact = f(...v.map((x) => ({ value: x, stdDev: 0 })));
    assert.equal(exact.stdDev, 0);
    assert.equal(bits(exact.value), bits(plain));
    checked += 1;
  }
  assert.ok(checked > 50);
});

test("Reject invalid JavaScript inputs", () => {
  for (const bad of [-1, Number.POSITIVE_INFINITY, Number.NaN]) {
    assert.throws(
      () => m.f64.airmassSpherical({ value: 0.5, stdDev: bad }, 758),
      (/** @type {any} */ e) => e instanceof AstroObsError && e.input === "zenith" && /std_dev/.test(e.reason),
    );
  }
  class Uncertain {}
  assert.throws(() => m.f64.airmassPlaneParallel(new Uncertain()), /correlations/);
  assert.throws(
    () => m.f64.airmassPlaneParallel({ value: 2, stdDev: 0.01 }),
    (/** @type {any} */ e) => e instanceof AstroObsError && e.input === "zenith" && e.reason !== "",
  );
});

test("Warn at JavaScript input limits", () => {
  const { result, seen } = quiet(() => m.f64.airmassPlaneParallel({ value: 1.4, stdDev: 0.1 }));
  assert.deepEqual(result.warnings, [{ kind: "near_limit", input: "zenith" }]);
  assert.equal(seen.length, 1);
  assert.match(seen[0] ?? "", /near_limit.*zenith/);
  assert.ok(Number.isFinite(result.stdDev));
});

test("Mixed arguments keep the plain order; f32 value is the plain f32 result", () => {
  const r = m.f64.opticalDepthPowerLaw(0.1, { value: 550, stdDev: 5 }, 500, 1.3);
  assert.equal(bits(r.value), bits(m.f64.opticalDepthPowerLaw(0.1, 550, 500, 1.3)));
  assert.equal(r.gradient.length, 4);
  const s = m.f32.opticalDepthPowerLaw(0.1, { value: 550, stdDev: 5 }, 500, 1.3);
  assert.equal(bits(s.value), bits(m.f32.opticalDepthPowerLaw(0.1, 550, 500, 1.3)));
});

test("Explain JavaScript measured calls: correlated variance from the gradient", () => {
  const r = m.f64.magnitudeSum({ value: 10, stdDev: 0.1 }, { value: 11, stdDev: 0.2 });
  const rho = 0.5;
  const [g1 = 0, g2 = 0] = r.gradient;
  const independent = Math.hypot(g1 * 0.1, g2 * 0.2);
  assert.ok(Math.abs(r.stdDev - independent) < 1e-12);
  const correlated = Math.sqrt((g1 * 0.1) ** 2 + (g2 * 0.2) ** 2 + 2 * rho * g1 * 0.1 * g2 * 0.2);
  assert.ok(correlated > independent);
});
