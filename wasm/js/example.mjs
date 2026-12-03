// Example of docs/wasm.md: load the module and print typical results.
import { readFile } from "node:fs/promises";
import { load, AstroObsError } from "./astro-obs.js";

const m = await load(await readFile(process.argv[2]));
const { f64 } = m;
console.log(`version ${m.version}`);
console.log(`airmass_plane_parallel(0.5) = ${f64.airmassPlaneParallel(0.5)}`);
console.log(`zenith_distance(0.3, 0.2, 0.7) = ${f64.zenithDistance(0.3, 0.2, 0.7)}`);
console.log(`distance_modulus(100) = ${f64.distanceModulus(100)}`);
console.log(`plate_scale(1000) = ${f64.plateScale(1000)}`);
const fit = f64.langleyFit([1, 2, 3], [10.1, 10.2, 10.3]);
console.log(`langley_fit slope = ${fit.slope}, intercept = ${fit.intercept}`);
try {
  f64.airmassPlaneParallel(Number.NaN);
} catch (e) {
  if (!(e instanceof AstroObsError)) throw e;
  console.log(`error: status ${e.status}, code ${e.code}, input ${e.input}, reason ${e.reason}`);
}
