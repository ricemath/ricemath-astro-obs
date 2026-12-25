import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
const root = path.resolve(import.meta.dirname, "../..");
function run(cwd: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, ["excel/tools/addin.mjs", ...args], { cwd, encoding: "utf8" });
}
function sandbox(): string {
  const dir = mkdtempSync(path.join(tmpdir(), "astroobs-addin-"));
  cpSync(path.join(root, "excel"), path.join(dir, "excel"), { recursive: true });
  return dir;
}
await test("Given JSDoc, when checked, then metadata has all 108 ids and range shapes", (): void => {
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const data = JSON.parse(
    readFileSync(path.join(root, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string; result: { dimensionality: string } }[];
  };
  assert.equal(data.functions.length, 108);
  assert.equal(
    data.functions.find((f): boolean => f.id === "LANGLEY_FIT")?.result.dimensionality,
    "matrix",
  );
});
await test("Given changed or empty param text, when checked, then the function is named", (): void => {
  const dir = sandbox();
  const file = path.join(dir, "excel/src/functions.ts");
  const original = readFileSync(file, "utf8");
  for (const replacement of ["@param zenith Changed description.", "@param zenith"]) {
    writeFileSync(file, original.replace(/@param zenith[^\n]*/, replacement));
    const result = run(dir, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /AIRMASS_PLANE_PARALLEL/);
  }
  writeFileSync(file, original.replace("Airmass of a plane-parallel atmosphere.", ""));
  assert.match(String(run(dir, "functions-json", "--check").stderr), /AIRMASS_PLANE_PARALLEL/);
});
await test("Given invalid manifest variants, when checked, then validation fails", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
  const dir = sandbox();
  const file = path.join(dir, "excel/manifest.xml");
  const original = readFileSync(file, "utf8");
  for (const [before, after] of [
    ['DefaultValue="ASTROOBS"', 'DefaultValue="WRONG"'],
    ["functions.html", "missing.html"],
    ["</Version>", "</Broken>"],
    ["0.1.2.0", "0.2.0.0"],
  ] as const) {
    writeFileSync(file, original.replace(before, after));
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
await test("Given the runtime map, when compared, then it binds exactly the metadata ids", (): void => {
  const source = readFileSync(path.join(root, "excel/src/register.ts"), "utf8");
  const ids = Array.from(source.matchAll(/^  ([A-Z0-9_]+): functions(?:_u)?\.([a-z0-9_]+),$/gm));
  const data = JSON.parse(
    readFileSync(path.join(root, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  assert.deepEqual(
    ids.map((m): string | undefined => m[1]).sort(),
    data.functions.map((f): string => f.id).sort(),
  );
  for (const match of ids) assert.equal(match[1]?.toLowerCase(), match[2]);
});
await test(
  "Given tsc, when built, then browser assets preserve relative imports",
  {
    skip: spawnSync("tsc", ["--version"]).status !== 0,
  },
  (): void => {
    const out = mkdtempSync(path.join(tmpdir(), "astroobs-dist-"));
    const result = run(root, "build", out);
    assert.equal(result.status, 0, String(result.stderr));
    for (const file of [
      "excel/src/register.js",
      "excel/src/functions.js",
      "excel/src/engine.js",
      "excel/src/functions.html",
      "excel/generated/functions.json",
      "excel/manifest.xml",
      "wasm/js/astro-obs.js",
    ])
      assert.ok(existsSync(path.join(out, file)), file);
    const wasm = "ricemath_astro_obs_wasm.wasm";
    if (existsSync(path.join(root, "target/wasm", wasm))) {
      assert.deepEqual(
        readFileSync(path.join(out, "excel/src", wasm)),
        readFileSync(path.join(root, "target/wasm", wasm)),
      );
    } else assert.match(String(result.stdout), /SKIPPED: wasm module is not built/);
  },
);
