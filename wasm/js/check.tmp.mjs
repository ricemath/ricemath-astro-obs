import fs from "node:fs";
import { load, AstroObsError } from "./astro-obs.js";

const m = await load(fs.readFileSync("target/wasm32-unknown-unknown/release/ricemath_astro_obs_wasm.wasm"));
console.log(m.version, Object.keys(m).join(), m.functionNames.length);
console.log(m.f64.airmassPlaneParallel(0.5), m.f32.plateScale(1000), m.f64.langleyFit([1, 2, 3], [10.1, 10.2, 10.31]), m.f64.magnitudeTotal([10, 10]));
const camel = (s) => s.replace(/_(\w)/g, (a, x) => x.toUpperCase());
console.log(m.functionNames.every((n) => typeof m.f64[camel(n)] === "function"));
for (const f of [() => m.f64.airmassPlaneParallel(NaN), () => m.f64.call("nope", [1]), () => m.f64.call("airmass_spherical", [1])]) {
  try { f(); } catch (e) { console.log(e instanceof AstroObsError, e.status, e.code, e.input, e.reason); }
}
