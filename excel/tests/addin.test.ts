import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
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
await test("Given JSDoc, when checked, then metadata has all 53 ids and range shapes", (): void => {
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const data = JSON.parse(
    readFileSync(path.join(root, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string; result: { dimensionality: string } }[];
  };
  assert.equal(data.functions.length, 53);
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
    ["0.1.0.0", "0.2.0.0"],
  ]) {
    writeFileSync(file, original.replace(before!, after!));
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
await test("Given the runtime map, when compared, then it binds exactly the metadata ids", (): void => {
  const source = readFileSync(path.join(root, "excel/src/register.ts"), "utf8");
  const ids = Array.from(source.matchAll(/^  ([A-Z_]+): functions\.([a-z_]+),$/gm));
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
