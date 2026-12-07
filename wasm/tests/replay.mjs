// Replays the R lines of the native example `fixture_results` through the module under Node.
// Usage: node replay.mjs <module.wasm> <fixture_results.tsv>
// Exit 1 on a difference of status, bits or detail field, a wrong count or a function with no line.
import { readFile } from "node:fs/promises";
import { AstroObsError, load } from "../js/astro-obs.js";

const [wasmPath, resultsPath] = process.argv.slice(2);
if (!wasmPath || !resultsPath) {
  console.error("usage: node replay.mjs <module.wasm> <fixture_results.tsv>");
  process.exit(1);
}

const bytes = await readFile(wasmPath);
const imports = WebAssembly.Module.imports(new WebAssembly.Module(bytes));
if (imports.length !== 0) {
  console.error(`the module has imports: ${JSON.stringify(imports)}`);
  process.exit(1);
}
const m = await load(bytes);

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
/** @param {string} list */
const split = (list) => (list === "-" ? [] : list.split(","));

const lines = (await readFile(resultsPath, "utf8")).split("\n").filter((l) => l !== "");
const last = lines.pop() ?? "";
const end = /^END (\d+)$/.exec(last);
const differences = [];
const seen = new Set();
let rows = 0;
for (const line of lines) {
  const [tag, type, number, id, args, results, status, detail] = line.split("\t");
  if (tag !== "R" || (type !== "f64" && type !== "f32") || detail === undefined) {
    differences.push(`bad line: ${line}`);
    continue;
  }
  rows += 1;
  seen.add(Number(number));
  const name = m.functionNames[Number(number)];
  let got = { status: 0, bits: /** @type {string[]} */ ([]), detail: "-" };
  try {
    const r = m[type].call(name ?? "", split(args).map(valueOf));
    const list = typeof r === "number" ? [r] : [r.slope, r.intercept];
    got = { status: 0, bits: list.map(bitsOf), detail: "-" };
  } catch (e) {
    if (!(e instanceof AstroObsError)) throw e;
    got = { status: e.status, bits: [], detail: e.input === "" ? "-" : e.input };
  }
  const want = { status: Number(status), bits: split(results), detail };
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    differences.push(`${id} ${name}: wasm ${JSON.stringify(got)}, native ${JSON.stringify(want)}`);
  }
}
if (differences.length > 0) {
  for (const d of differences.slice(0, 20)) console.error(d);
  console.error(`wasm replay: ${differences.length} differences`);
  process.exit(1);
}
if (!end || Number(end[1]) !== rows) {
  console.error(`wasm replay: ${rows} lines, the END line says ${end ? end[1] : "nothing"}`);
  process.exit(1);
}
const missing = m.functionNames.filter((_, i) => !seen.has(i));
if (missing.length > 0) {
  console.error(`wasm replay: no line for ${missing.join(", ")}`);
  process.exit(1);
}

// Three named members give the bits of `call`.
const members = [
  ["airmassPlaneParallel", "airmass_plane_parallel", [0.5]],
  ["langleyFit", "langley_fit", [[1, 2, 3], [10.1, 10.2, 10.31]]],
  ["magnitudeTotal", "magnitude_total", [[10, 12, 13.5]]],
];
for (const lane of ["f64", "f32"]) {
  for (const [member, name, args] of members) {
    const list = args.flat();
    const viaCall = m[lane].call(name, name === "langley_fit" ? [args[0].length, ...list] : list);
    const viaMember = m[lane][member](...args);
    if (JSON.stringify(viaCall, (_, v) => (typeof v === "number" ? bitsOf(v) : v)) !==
        JSON.stringify(viaMember, (_, v) => (typeof v === "number" ? bitsOf(v) : v))) {
      console.error(`${lane}.${member} differs from call("${name}")`);
      process.exit(1);
    }
  }
}
// Alternating success and failure: a failure keeps its own status and input name, and the
// next success is not changed by it. An empty slice is rejected.
for (const lane of ["f64", "f32"]) {
  const good = bitsOf(m[lane].airmassPlaneParallel(0.5));
  /** @type {string[]} */
  const seenErrors = [];
  for (let i = 0; i < 3; i += 1) {
    try {
      m[lane].airmassPlaneParallel(3);
      console.error(`${lane}: zenith 3 did not fail`);
      process.exit(1);
    } catch (e) {
      if (!(e instanceof AstroObsError) || e.status === 0) throw e;
      seenErrors.push(`${e.status}/${e.input}/${e.reason}`);
    }
    if (bitsOf(m[lane].airmassPlaneParallel(0.5)) !== good) {
      console.error(`${lane}: a success after a failure changed`);
      process.exit(1);
    }
  }
  if (new Set(seenErrors).size !== 1) {
    console.error(`${lane}: repeated error details differ: ${seenErrors.join(" | ")}`);
    process.exit(1);
  }
  const total = bitsOf(m[lane].magnitudeTotal([10, 12, 13.5]));
  try {
    m[lane].magnitudeTotal([]);
    console.error(`${lane}: empty slice did not fail`);
    process.exit(1);
  } catch (e) {
    if (!(e instanceof AstroObsError) || e.status === 0) throw e;
  }
  if (bitsOf(m[lane].magnitudeTotal([10, 12, 13.5])) !== total) {
    console.error(`${lane}: slice result changed after a failure`);
    process.exit(1);
  }
}
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
