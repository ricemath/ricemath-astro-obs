// Test of the npm package @ricemath/astro-obs: `node --test wasm/tests/package.mjs` after
// `bash wasm/build-npm.sh`. It packs wasm/js with `npm pack`, installs the tarball offline into a
// temporary folder, imports the package from there and checks `load()` and `load(bytes)` against
// the results the native example `fixture_results` records. Network: none.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const js = join(root, "wasm/js");
const manifest = JSON.parse(readFileSync(join(js, "package.json"), "utf8"));
const work = mkdtempSync(join(tmpdir(), "astro-obs-npm-"));
const app = join(work, "app");

/** @type {{path: string}[]} */
let packed = [];
/** @type {any} */
let pkg;
/** @type {string[]} */
let rows = [];

const f64 = new Float64Array(1);
const u64 = new BigUint64Array(f64.buffer);
/** @param {number} x */
const bitsOf = (x) => {
  f64[0] = x;
  return (u64[0] ?? 0n).toString(16).padStart(16, "0");
};
/** @param {string} h */
const valueOf = (h) => {
  u64[0] = BigInt(`0x${h}`);
  return f64[0] ?? Number.NaN;
};

/** Checks one recorded line of each precision with status 0 against a loaded module. */
const checkRecorded = (/** @type {any} */ m) => {
  let checked = 0;
  for (const type of ["f64", "f32"]) {
    const line = rows.find((l) => l.split("\t")[1] === type && l.split("\t")[6] === "0");
    assert.ok(line, `no recorded ${type} line with status 0`);
    const [, , number, id, args, results] = line.split("\t");
    const name = m.functionNames[Number(number)];
    const r = m[type].call(name, args === "-" ? [] : args.split(",").map(valueOf));
    const list = typeof r === "number" ? [r] : [r.slope, r.intercept];
    assert.deepEqual(list.map(bitsOf), results.split(","), `${id} ${name} ${type}`);
    checked += 1;
  }
  return checked;
};

before(() => {
  // Output of wasm/build-npm.sh.
  for (const f of ["astro-obs.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    let bytes;
    try {
      bytes = readFileSync(join(js, f));
    } catch {
      assert.fail(`wasm/js/${f} is missing: run wasm/build-npm.sh first`);
    }
    if (f !== "astro-obs.wasm") assert.deepEqual(bytes, readFileSync(join(root, f)), `${f} differs`);
  }
  const results = execFileSync(
    "cargo",
    ["run", "--offline", "--locked", "--quiet", "-p", "ricemath-astro-obs-wasm", "--example", "fixture_results"],
    { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 },
  );
  rows = results.split("\n").filter((l) => l.startsWith("R\t"));

  const out = execFileSync("npm", ["pack", "--json", "--pack-destination", work], { cwd: js, encoding: "utf8" });
  const [info] = JSON.parse(out);
  packed = info.files;
  mkdirSync(app);
  writeFileSync(join(app, "package.json"), JSON.stringify({ name: "probe", private: true, type: "module" }));
  execFileSync(
    "npm",
    ["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", join(work, info.filename)],
    { cwd: app, encoding: "utf8" },
  );
  writeFileSync(join(app, "probe.mjs"), 'export * from "@ricemath/astro-obs";\n');
});

after(() => rmSync(work, { recursive: true, force: true }));

test("package.json: public, version of Cargo.toml, files list", () => {
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
  const version = /^version = "([^"]+)"/m.exec(cargo)?.[1];
  assert.equal(manifest.private, undefined);
  assert.equal(manifest.name, "@ricemath/astro-obs");
  assert.equal(manifest.version, version);
  for (const f of ["astro-obs.js", "astro-obs.d.ts", "astro-obs.wasm", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.ok(manifest.files.includes(f), `files lacks ${f}`);
  }
});

const OLD_REPO = "ricemath-astro-obs-rust";

/**
 * Returns the list of failed checks of the repository fields. Each entry names the field.
 * @param {any} pkgJson parsed wasm/js/package.json
 * @param {string} cargoText text of the root Cargo.toml
 * @returns {string[]}
 */
const repositoryErrors = (pkgJson, cargoText) => {
  const errors = [];
  const repo = /^repository = "([^"]+)"/m.exec(cargoText)?.[1] ?? "";
  const version = /^version = "([^"]+)"/m.exec(cargoText)?.[1];
  const url = pkgJson?.repository?.url;
  if (url !== `git+${repo}.git`) errors.push(`repository.url must be "git+${repo}.git", got "${url}"`);
  if (typeof url === "string" && url.includes(OLD_REPO)) errors.push("repository.url names ricemath-astro-obs-rust");
  if (pkgJson?.repository?.directory !== "wasm/js") errors.push('repository.directory must be "wasm/js"');
  if (!String(pkgJson?.homepage ?? "").startsWith(repo)) errors.push(`homepage must start with "${repo}"`);
  if (!String(pkgJson?.bugs?.url ?? "").startsWith(repo)) errors.push(`bugs.url must start with "${repo}"`);
  if (!Array.isArray(pkgJson?.keywords) || pkgJson.keywords.length === 0) errors.push("keywords must be a non-empty list");
  if (pkgJson?.version !== version) errors.push(`version must equal the Cargo.toml version "${version}"`);
  return errors;
};

test("package.json: repository, homepage, bugs, keywords and version match Cargo.toml", () => {
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
  assert.deepEqual(repositoryErrors(manifest, cargo), []);
  assert.equal(manifest.repository.url, "git+https://github.com/ricemath/ricemath-astro-obs.git");
  assert.equal(manifest.repository.directory, "wasm/js");
});

test("the repository check fails and names repository.url for an old URL", () => {
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
  const old = structuredClone(manifest);
  old.repository.url = `git+https://github.com/ricemath/${OLD_REPO}.git`;
  const errors = repositoryErrors(old, cargo);
  assert.ok(errors.some((e) => e.startsWith("repository.url")), errors.join("; "));
});

test("the tarball contains no file that names the old repository", () => {
  const offenders = packed
    .map((f) => f.path)
    .filter((p) => readFileSync(join(app, "node_modules/@ricemath/astro-obs", p)).includes(OLD_REPO));
  assert.deepEqual(offenders, [], `files name ${OLD_REPO}`);
});

test("the tarball lists the .wasm file and no file outside the files list", () => {
  const paths = packed.map((f) => f.path).sort();
  assert.ok(paths.includes("astro-obs.wasm"));
  const allowed = new Set([...manifest.files, "package.json"]);
  assert.deepEqual(paths.filter((p) => !allowed.has(p)), []);
  assert.deepEqual([...allowed].filter((p) => !paths.includes(p)), []);
});

test("load() with no argument loads the packaged module from the installed tarball", async () => {
  pkg = await import(pathToFileURL(join(app, "probe.mjs")).href);
  const m = await pkg.load();
  assert.equal(m.version, manifest.version);
  assert.equal(checkRecorded(m), 2);
});

test("load(bytes) still works", async () => {
  const bytes = readFileSync(join(app, "node_modules/@ricemath/astro-obs/astro-obs.wasm"));
  const m = await pkg.load(bytes);
  assert.equal(checkRecorded(m), 2);
  const compiled = await pkg.load(new WebAssembly.Module(bytes));
  assert.equal(checkRecorded(compiled), 2);
});

test("Given the installed package, when number forms run, then code and declarations are included", async () => {
  const installed = await import(pathToFileURL(join(app, "probe.mjs")).href);
  const m = await installed.load();
  assert.equal(m.f64.plateScaleF32(2), 0.5);
  assert.deepEqual(m.f64.plateScaleRatio(2n ** 53n + 1n), { num: 1n, den: 2n ** 53n + 1n });
  assert.deepEqual(m.f64.plateScaleI64(2n), { num: 1n, den: 2n });
  assert.throws(() => m.f64.airmassPlaneParallelRatio(2n ** 53n + 1n), RangeError);
  const declarations = readFileSync(join(app, "node_modules/@ricemath/astro-obs/number-form-types.d.ts"), "utf8");
  assert.match(declarations, /plateScaleRatio\(focal_length: RatioInput\): Ratio/);
});
