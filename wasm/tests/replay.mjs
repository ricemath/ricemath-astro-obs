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
// Given ozone oracle rows, when each named wrapper is called, then its value meets
// the Rust tolerance and every invalid row raises a binding error.
for (const lane of ["f64", "f32"]) {
  const file = lane === "f64" ? "ozone.tsv" : "ozone_f32.tsv";
  const data = await readFile(new URL(`../../tests/data/${file}`, import.meta.url), "utf8");
  const rows = data.trim().split("\n").filter((l) => !l.startsWith("#")).slice(1);
  for (const row of rows) {
    const [name, ...cells] = row.split("\t");
    const args = cells.slice(0, 4).filter((a) => a !== "-").map((a) => a.includes(",") ? a.split(",").map(Number) : Number(a));
    if (name === "ozone_cross_section_interpolated" || name === "ozone_optical_depth_from_table") {
      args[0] = Array.isArray(args[0]) ? args[0] : [args[0]];
      args[1] = Array.isArray(args[1]) ? args[1] : [args[1]];
    }
    const member = name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
    let value;
    try { value = m[lane][member](...args); }
    catch (error) {
      if (!(error instanceof AstroObsError) || cells[4] === "-") throw error;
      continue;
    }
    if (cells[4] !== "-") throw new Error(`ozone invalid input accepted: ${row}`);
    const tolerance = 16 * (lane === "f64" ? 2 ** -52 : 2 ** -23) * Number(cells[6]);
    if (Math.abs(value - Number(cells[5])) > tolerance) throw new Error(`ozone tolerance: ${row}`);
  }
}
// The dust and spectrum functions (from dust_extinction_ratio on) have text-valued fixture
// columns; spectrum.mjs replays them, so this stream needs no line for them.
const streamed = m.functionNames.indexOf("dust_extinction_ratio");
const missing = m.functionNames.filter((_, i) => i < streamed && !seen.has(i));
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
// Fresh route O rows: each lane meets abs(y - o) <= k * eps * scale with the row's own k and scale.
// A NaN first input fails with input position 0 and a name, and the next success is unchanged.
const freshText = await readFile(new URL("../../tests/sverif/generated/fresh_points.tsv", import.meta.url), "utf8");
const freshLines = freshText.split("\n").filter((l) => l !== "" && !l.startsWith("#"));
const freshHeader = (freshLines.shift() ?? "").split("\t");
const freshFailures = [];
const freshNames = new Set();
/** @type {Map<string, Record<string, string>>} */
const freshFirst = new Map();
let freshChecked = 0;
/** @param {string} lane @param {Record<string, string>} row @param {number[]} args */
const freshCall = (lane, row, args) => {
  const name = row.function ?? "";
  const r = m[lane].call(name, name === "langley_fit" ? [args.length / 2, ...args] : args);
  return typeof r === "number" ? r : row.variant === "slope" ? r.slope : r.intercept;
};
for (const line of freshLines) {
  const cells = line.split("\t");
  /** @type {Record<string, string>} */
  const row = Object.fromEntries(freshHeader.map((h, i) => [h, cells[i] ?? ""]));
  freshNames.add(row.function);
  if (!freshFirst.has(row.function ?? "")) freshFirst.set(row.function ?? "", row);
  const args = [1, 2, 3, 4, 5, 6, 7, 8].map((i) => row[`a${i}`] ?? "-").filter((v) => v !== "-").map(Number);
  for (const [lane, eps] of [["f64", 2 ** -52], ["f32", 2 ** -23]]) {
    if (lane === "f32" && row.types === "f64") continue;
    const got = freshCall(lane, row, lane === "f32" ? args.map(Math.fround) : args);
    const bound = Number(row.k) * Number(eps) * Number(row.scale);
    if (!(Math.abs(got - Number(row.o)) <= bound)) freshFailures.push(`${lane} ${line}: got ${got}, bound ${bound}`);
    freshChecked += 1;
  }
}
for (const [name, row] of freshFirst) {
  if (name === "langley_fit" || name === "magnitude_total") continue;
  const args = [1, 2, 3, 4, 5, 6, 7, 8].map((i) => row[`a${i}`] ?? "-").filter((v) => v !== "-").map(Number);
  for (const lane of ["f64", "f32"]) {
    const good = bitsOf(freshCall(lane, row, args));
    /** @type {Set<string>} */
    const details = new Set();
    for (let i = 0; i < 3; i += 1) {
      try {
        freshCall(lane, row, [Number.NaN, ...args.slice(1)]);
        freshFailures.push(`${lane} ${name}: NaN first input did not fail`);
      } catch (e) {
        if (!(e instanceof AstroObsError)) throw e;
        if (e.status === 0 || e.input === "" || (e.status >> 8) !== 1) {
          freshFailures.push(`${lane} ${name}: status ${e.status}, input "${e.input}"`);
        }
        details.add(`${e.status}/${e.input}/${e.reason}`);
      }
      if (bitsOf(freshCall(lane, row, args)) !== good) freshFailures.push(`${lane} ${name}: success changed`);
    }
    if (details.size !== 1) freshFailures.push(`${lane} ${name}: details differ: ${[...details].join(" | ")}`);
  }
}
if (freshFailures.length > 0 || freshNames.size !== 53 || freshChecked < 400) {
  for (const f of freshFailures.slice(0, 20)) console.error(f);
  console.error(`wasm fresh: ${freshFailures.length} failures, ${freshNames.size} functions, ${freshChecked} checks`);
  process.exit(1);
}
console.log(`wasm fresh: ${freshChecked} route O checks in ${freshNames.size} functions`);
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
