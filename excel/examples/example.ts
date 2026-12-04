import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { AstroObsError, load, STATUS } from "../../wasm/js/astro-obs.js";
import { call, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

function cell(fn: () => number): string {
  try {
    return fn().toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!):/.test(error.message)) throw error;
    return error.message;
  }
}

export async function example(module: string): Promise<string> {
  setEngine(await load(await readFile(module)));
  const rows: [string, () => number][] = [
    ["=ASTROOBS.AIRMASS_PLANE_PARALLEL(0.5)", (): number => functions.airmass_plane_parallel(0.5)],
    ["=ASTROOBS.DISTANCE_MODULUS(100)", (): number => functions.distance_modulus(100)],
    ["=ASTROOBS.PLATE_SCALE(1000)", (): number => functions.plate_scale(1000)],
    [
      "=ASTROOBS.ZENITH_DISTANCE(0.3,0.2,0.7)",
      (): number => functions.zenith_distance(0.3, 0.2, 0.7),
    ],
    [
      "=ASTROOBS.SIGNAL_TO_NOISE(100,20,0.01,5,25,60)",
      (): number => functions.signal_to_noise(100, 20, 0.01, 5, 25, 60),
    ],
    ["=ASTROOBS.PLATE_SCALE(0)", (): number => functions.plate_scale(0)],
    [
      "=ASTROOBS.PLATE_SCALE(1000) [simulated wrapper failure]",
      (): number =>
        call((): never => {
          throw new AstroObsError(STATUS.BAD_CALL, "BAD_CALL", "", "simulated wrapper failure");
        }),
    ],
  ];
  return (
    [
      "Formula | Value (12 significant digits) or error: hover message",
      ...rows.map(([formula, fn]: [string, () => number]): string => `${formula} | ${cell(fn)}`),
    ].join("\n") + "\n"
  );
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const module = process.argv[2];
  if (!module)
    throw new Error("usage: node --experimental-strip-types excel/examples/example.ts <module>");
  process.stdout.write(await example(module));
}
