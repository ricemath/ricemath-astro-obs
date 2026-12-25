// The settings of the JavaScript wrapper against the answers of the Rust crate for the cases of
// tools/settings_cases/cases.tsv (no expected value is typed here).
// Usage: node settings.mjs <module.wasm> <cases.tsv> <settings_results.tsv>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { SettingsConfigError, load } from "../js/astro-obs.js";

const [wasmPath, casesPath, resultsPath] = process.argv.slice(2);
if (!wasmPath || !casesPath || !resultsPath) {
  console.error("usage: node settings.mjs <module.wasm> <cases.tsv> <settings_results.tsv>");
  process.exit(1);
}
const { f64, Settings } = await load(await readFile(wasmPath));
const unescape = (/** @type {string} */ s) =>
  s.replace(/\\(.)/g, (_, c) => (c === "n" ? "\n" : c === "t" ? "\t" : c === "r" ? "\r" : c));
const cases = (await readFile(casesPath, "utf8")).split("\n").filter((l) => l && !l.startsWith("#"));
const results = (await readFile(resultsPath, "utf8")).split("\n").filter(Boolean).map((l) => l.split("\t"));
const hex = (/** @type {bigint} */ n) => n.toString(16).padStart(16, "0");

test("the fingerprint of the defaults equals the Rust value", () => {
  assert.equal(hex(new Settings().fingerprint()), results[0][1]);
});

test("the config cases give the Rust answers", () => {
  const rows = results.slice(1, 1 + cases.length);
  assert.equal(rows.length, cases.length);
  for (const [i, line] of cases.entries()) {
    const [mode, ...rest] = line.split("\t");
    const s = new Settings();
    const want = rows[i];
    try {
      let n = 1;
      if (mode === "yaml") n = s.applyYaml(unescape(rest.join("\t")));
      else if (mode === "env") n = s.applyEnvText(unescape(rest.join("\t")));
      else if (mode === "set") s.set(rest[0], Number(rest[1]));
      else s.setNamed(rest[0], rest[1]);
      assert.deepEqual(["ok", String(n), hex(s.fingerprint())], want, line);
    } catch (e) {
      if (!(e instanceof SettingsConfigError)) throw e;
      assert.deepEqual(["err", e.kind, String(e.line), String(e.start), String(e.end)], want, line);
      assert.equal(hex(s.fingerprint()), results[0][1], `an error changes nothing: ${line}`);
    }
  }
});

test("the written text gives an equal record; get and getNamed read back", () => {
  const s = Settings.fromYaml("astroobs:\n  dust_curve: calzetti00\n  ab_zero_point: 48.5\n  velocity_convention: radio\n");
  assert.equal(Settings.fromYaml(s.yaml()).fingerprint(), s.fingerprint());
  assert.equal(s.get("ab_zero_point"), 48.5);
  assert.equal(s.getNamed("dust_curve"), "calzetti00");
  assert.equal(Settings.fromEnvText("RICEMATH_ASTROOBS_AB_ZERO_POINT=48.5\n").get("ab_zero_point"), 48.5);
});

test("a function with a changed setting; the default gives the plain bits", () => {
  const bits = (/** @type {number} */ x) => new BigUint64Array(new Float64Array([x]).buffer)[0].toString(16).padStart(16, "0");
  const row = (/** @type {string} */ k) => results.find((r) => r[0] === k)?.[1];
  const changed = new Settings();
  changed.set("ab_zero_point", 48.5);
  assert.equal(bits(f64.abMagnitude(2)), row("plain"));
  assert.equal(bits(f64.abMagnitudeWith(new Settings(), 2)), row("with_default"));
  assert.equal(bits(f64.abMagnitudeWith(changed, 2)), row("with_changed"));
  assert.notEqual(row("with_changed"), row("with_default"));
});
