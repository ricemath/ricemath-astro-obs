// Checks the names of wasm/js/astro-obs.d.ts against wasm/js/astro-obs.js and the package file.
// Usage: node check-types.mjs <module.wasm>
import { readFile } from "node:fs/promises";

const [wasmPath] = process.argv.slice(2);
if (!wasmPath) {
  console.error("usage: node check-types.mjs <module.wasm>");
  process.exit(1);
}
const dir = new URL("../js/", import.meta.url);
const problems = [];

const js = await readFile(new URL("astro-obs.js", dir), "utf8");
const dts = await readFile(new URL("astro-obs.d.ts", dir), "utf8");
const pkg = JSON.parse(await readFile(new URL("package.json", dir), "utf8"));
const lib = await import(new URL("astro-obs.js", dir).href);

if (/^\s*export\s*\{/m.test(js) || /^\s*export\s+default/m.test(js)) {
  problems.push("astro-obs.js uses `export {` or `export default`");
}
/** @param {string} text */
const valueExports = (text) =>
  [...text.matchAll(/^export\s+(?:declare\s+)?(?:async\s+)?(?:const|function|class)\s+(\w+)/gm)].map((x) => x[1]);
const inJs = valueExports(js).sort();
const inDts = valueExports(dts).sort();
const real = Object.keys(lib).sort();
if (JSON.stringify(inJs) !== JSON.stringify(real)) {
  problems.push(`exports in astro-obs.js ${inJs} differ from the module ${real}`);
}
for (const n of real) if (!inDts.includes(n)) problems.push(`no declaration for ${n}`);
for (const n of inDts) if (!real.includes(n)) problems.push(`declaration ${n} has no export`);

const body = /export interface Functions(?: extends \w+)? \{([\s\S]*?)\n\}/.exec(dts);
const declared = body ? [...body[1].matchAll(/^\s{2}(\w+)\(/gm)].map((x) => x[1]).filter((n, i, all) => all.indexOf(n) === i).sort() : [];
const m = await lib.load(await readFile(wasmPath));
const generated = await readFile(new URL("number-form-types.d.ts", dir), "utf8");
const extraDeclarations = [...generated.matchAll(/^  (\w+)\(/gm)].map((x) => x[1]);
const withBody = /export interface WithFunctions \{([\s\S]*?)\n\}/.exec(dts);
const withDeclarations = withBody ? [...withBody[1].matchAll(/^  (\w+)\(/gm)].map((x) => x[1]) : [];
declared.push(...extraDeclarations, ...withDeclarations);
declared.sort();
const members = Object.getOwnPropertyNames(m.f64).filter((k) => k !== "call").sort();
if (declared.length === 0 || JSON.stringify(declared) !== JSON.stringify(members)) {
  const extra = declared.filter((k) => !members.includes(k));
  const lacking = members.filter((k) => !declared.includes(k));
  problems.push(`Functions differs from f64: only declared [${extra}], only in f64 [${lacking}]`);
}

if (pkg.private !== undefined) problems.push("package.json has a private key");
if (pkg.publishConfig?.access !== "public") problems.push("package.json has no publishConfig access public");
if (!Array.isArray(pkg.files) || !pkg.files.includes("astro-obs.wasm")) problems.push("package.json files lacks astro-obs.wasm");
for (const key of ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"]) {
  if (pkg[key] !== undefined && Object.keys(pkg[key]).length > 0) problems.push(`package.json has ${key}`);
}

if (problems.length > 0) {
  for (const p of problems) console.error(p);
  process.exit(1);
}
console.log(`types check: ${real.length} value exports, ${members.length} functions, package public`);
