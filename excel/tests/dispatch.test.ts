import assert from "node:assert/strict";
import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { AstroObsError, load, STATUS } from "../../wasm/js/astro-obs.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine.*initialized/i);
});

const source = process.env.RICEMATH_ASTRO_OBS_WASM;
assert.ok(source, "RICEMATH_ASTRO_OBS_WASM must name the wasm module");
const wrapper = await load(await readFile(source));
setEngine(wrapper);

await test("four custom functions preserve the wrapper's f64 bits", (): void => {
  for (const zenith of [0, 1e-8, 0.7, Math.PI / 2]) {
    if (zenith < Math.PI / 2) {
      assert.ok(
        Object.is(
          functions.airmass_plane_parallel(zenith),
          wrapper.f64.airmassPlaneParallel(zenith),
        ),
      );
    }
    for (const ratio of [0.1, 758, 1e6]) {
      assert.ok(
        Object.is(
          functions.airmass_spherical(zenith, ratio),
          wrapper.f64.airmassSpherical(zenith, ratio),
        ),
      );
      assert.ok(
        Object.is(
          functions.airmass_exponential(zenith, ratio),
          wrapper.f64.airmassExponential(zenith, ratio),
        ),
      );
    }
  }
  for (const coefficient of [-0.5, 0, 0.5]) {
    assert.ok(
      Object.is(
        functions.observed_magnitude(12, coefficient, 2),
        wrapper.f64.observedMagnitude(12, coefficient, 2),
      ),
    );
  }
});

await test("invalid inputs become #NUM! and name the input", (): void => {
  assert.throws((): number => functions.airmass_plane_parallel(-1), /#NUM!.*zenith/);
  assert.throws((): number => functions.airmass_plane_parallel(Math.PI / 2), /#NUM!.*zenith/);
  assert.throws((): number => functions.airmass_spherical(0, 0), /#NUM!.*radius_ratio/);
  assert.throws((): number => functions.airmass_exponential(0, Infinity), /#NUM!.*radius_ratio/);
  assert.throws((): number => functions.observed_magnitude(0, 0, -1), /#NUM!.*airmass/);
  assert.throws((): number => functions.observed_magnitude(0, Number.MAX_VALUE, 2), /#NUM!/);
});

await test("error factory receives numeric and other wrapper failures; other exceptions pass", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.PANIC, STATUS.BAD_CALL]) {
    const error = new AstroObsError(status, "test", "zenith", "reason");
    assert.throws(
      (): never =>
        call((): never => {
          throw error;
        }),
      status <= STATUS.NO_VALUE ? /#NUM!.*zenith.*reason/ : /#VALUE!.*zenith.*reason/,
    );
  }
  const sentinel = new Error("sentinel");
  assert.throws(
    (): never =>
      call((): never => {
        throw sentinel;
      }),
    (error: unknown): boolean => error === sentinel,
  );
  assert.equal(
    call((): number => 7),
    7,
  );
});

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const helpers = gate.slice(gate.indexOf("fail() {"), gate.indexOf("\nrequire_target()"));
const excelStart = gate.indexOf('step "Excel: tsc --strict --noEmit"');
const excelEnd = gate.indexOf('step "Excel: manifest check"');
const excelSteps = gate.slice(excelStart, excelEnd);
const script = `
set -euo pipefail
step() { :; }
JS_TOOLS="\${RICEMATH_JS_TOOLS:?}"
${helpers}
require_tool tsc
require_tool eslint
require_tool prettier
${excelSteps}
`;

await test("Excel gate rejects missing tools and malformed lint exceptions, and writes nothing", async (): Promise<void> => {
  const directory = await mkdtemp(path.join(tmpdir(), "astroobs-excel-"));
  const file = path.join(directory, "excel", "example.ts");
  const bin = path.join(directory, "bin");
  const directive = "// eslint-" + "disable";
  const run = (): ReturnType<typeof spawnSync> =>
    spawnSync("/bin/bash", ["-c", script], {
      cwd: directory,
      encoding: "utf8",
      env: {
        ...process.env,
        PATH: bin,
        RICEMATH_JS_TOOLS: directory,
        HOME: directory,
      },
    });
  const stub = async (name: string): Promise<void> => {
    await writeFile(path.join(bin, name), "#!/bin/sh\nexit 0\n", { mode: 0o755 });
  };
  try {
    await mkdir(path.dirname(file));
    await mkdir(bin);
    await writeFile(path.join(bin, "grep"), '#!/bin/sh\nexec /usr/bin/grep "$@"\n', {
      mode: 0o755,
    });
    await mkdir(path.join(directory, "node_modules", "@types", "node"), { recursive: true });
    await mkdir(path.join(directory, "node_modules", "typescript-eslint"), { recursive: true });
    await writeFile(file, "export const value = 1;\n");
    for (const tool of ["tsc", "eslint", "prettier"]) {
      for (const name of ["tsc", "eslint", "prettier"]) {
        if (name === tool) await rm(path.join(bin, name), { force: true });
        else await stub(name);
      }
      const missing = run();
      assert.equal(missing.status, 1, String(missing.stderr));
      assert.match(String(missing.stderr), new RegExp(`required tool ${tool} is not installed`));
      assert.doesNotMatch(`${missing.stdout ?? ""}${missing.stderr ?? ""}`, /SKIPPED/);
      assert.equal(await readFile(file, "utf8"), "export const value = 1;\n");
    }
    for (const name of ["tsc", "eslint", "prettier"]) await stub(name);
    for (const comment of [
      directive,
      `${directive}-next-line -- reason`,
      `${directive}-next-line rule`,
      `${directive}-next-line rule --   `,
      `/* ${directive} rule */`,
    ]) {
      await writeFile(file, `${comment}\n`);
      const rejected = run();
      assert.equal(rejected.status, 1, String(rejected.stderr));
      assert.match(String(rejected.stdout), /excel\/example.ts:1:/);
      assert.equal(await readFile(file, "utf8"), `${comment}\n`);
    }
    await writeFile(file, `${directive}-next-line rule -- documented reason\n`);
    const accepted = run();
    assert.equal(accepted.status, 0, String(accepted.stderr));
    assert.equal(
      await readFile(file, "utf8"),
      `${directive}-next-line rule -- documented reason\n`,
    );
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});
