import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/astro-obs.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

type Arg = number | number[][];
type Fn = (...args: Arg[]) => number | number[][];

/** One realistic call for each Excel function: the id and its arguments in formula order. */
export const CALLS: [string, Arg[]][] = [
  ["OZONE_COLUMN_FROM_DOBSON", [1]],
  ["OZONE_OPTICAL_DEPTH", [3e-21, 300]],
  ["OZONE_EXTINCTION_MAGNITUDE", [0.1, 2]],
  ["OZONE_CROSS_SECTION_INTERPOLATED", [[[500, 600]], [[2e-21, 4e-21]], 550]],
  ["OZONE_OPTICAL_DEPTH_FROM_TABLE", [[[500, 600]], [[2e-21, 4e-21]], 550, 300]],
  ["AIRMASS_PLANE_PARALLEL", [0.5]],
  ["AIRMASS_SPHERICAL", [0.5, 800]],
  ["AIRMASS_EXPONENTIAL", [0.5, 800]],
  ["OBSERVED_MAGNITUDE", [12, 0.2, 1.5]],
  ["EXTRA_ATMOSPHERIC_MAGNITUDE", [12.3, 0.2, 1.5]],
  ["TRANSMISSION", [0.1, 1.5]],
  ["EXTINCTION_FROM_OPTICAL_DEPTH", [0.1]],
  ["OPTICAL_DEPTH_FROM_EXTINCTION", [0.1]],
  ["OPTICAL_DEPTH_POWER_LAW", [0.1, 700, 550, 1.3]],
  ["ANGSTROM_EXPONENT", [0.2, 400, 0.1, 800]],
  ["RAYLEIGH_OPTICAL_DEPTH", [0.1, 450, 550, 900, 1013]],
  ["AB_MAGNITUDE", [0.5]],
  ["FLUX_DENSITY_FROM_AB", [20]],
  ["ST_MAGNITUDE", [3.6e-9]],
  ["FLUX_DENSITY_FROM_ST", [21]],
  ["FLUX_NU_FROM_LAMBDA", [1e-9, 5500]],
  ["FLUX_LAMBDA_FROM_NU", [0.5, 5500]],
  ["ZENITH_DISTANCE", [0.3, 0.2, 0.7]],
  ["PARALLACTIC_ANGLE", [0.3, 0.2, 0.7]],
  ["HOUR_ANGLE_AT_ZENITH_DISTANCE", [1, 0.2, 0.7]],
  ["ZENITH_DISTANCE_RATE", [0.3, 0.2, 0.7]],
  ["PARALLACTIC_ANGLE_RATE", [0.3, 0.2, 0.7]],
  ["MAGNITUDE_FROM_FLUX_RATIO", [2]],
  ["FLUX_RATIO_FROM_MAGNITUDE", [1]],
  ["MAGNITUDE_SUM", [10, 11]],
  ["DISTANCE_MODULUS", [100]],
  ["DISTANCE_FROM_MODULUS", [5]],
  ["ABSOLUTE_MAGNITUDE", [4.8, 10]],
  ["LANGLEY_FIT", [[[1, 1.5, 2, 2.5]], [[12.3, 12.4, 12.5, 12.6]]]],
  ["MAGNITUDE_PER_PIXEL", [21, 0.25]],
  ["COUNT_RATE", [15, 25]],
  ["MAGNITUDE_TOTAL", [[[10, 11, 12]]]],
  ["SURFACE_BRIGHTNESS", [18, 0.25]],
  ["APPARENT_MAGNITUDE", [4.8, 10]],
  ["MAGNITUDE_ERROR_FROM_SNR", [50]],
  ["PLATE_SCALE", [1000]],
  ["ANGULAR_SIZE", [10, 1000]],
  ["SIZE_FROM_ANGLE", [0.01, 1000]],
  ["FOCAL_PLANE_ANGLE", [5, 1000]],
  ["FOCAL_PLANE_OFFSET", [0.005, 1000]],
  ["DIFFRACTION_LIMIT", [0.00055, 200]],
  ["DAWES_LIMIT", [200]],
  ["AIRMASS_YOUNG_IRVINE", [0.5]],
  ["AIRMASS_HARDIE", [0.5]],
  ["AIRMASS_ROZENBERG", [0.5]],
  ["AIRMASS_KASTEN_YOUNG", [0.5]],
  ["AIRMASS_YOUNG", [0.5]],
  ["AIRMASS_PICKERING", [0.5]],
  ["SEEING_FWHM_FRIED", [0.00055, 0.1]],
  ["SEEING_FWHM_POWER", [1e-6, 0.00055, 0.0005]],
  ["REFRACTION_FROM_APPARENT", [1, 1.0003]],
  ["REFRACTION_FROM_TRUE", [1, 1.0003]],
  ["DIFFERENTIAL_REFRACTION", [1, 1.0003, 1.0004]],
  ["REFRACTION_TAN_SERIES", [1, 0.0002, -0.0000003]],
  ["REFRACTION_SHELL_FROM_APPARENT", [1, 1.0003, 800]],
  ["REFRACTION_SHELL_FROM_TRUE", [1, 1.0003, 800]],
  ["SIGNAL_TO_NOISE", [100, 20, 0.01, 5, 25, 60]],
  ["EXPOSURE_TIME", [10, 100, 20, 0.01, 5, 25]],
  ["LIMITING_SOURCE_RATE", [10, 60, 20, 0.01, 5, 25]],
  ["SIGNAL_TO_NOISE_CCD", [100, 20, 0.01, 5, 0.3, 25, 100, 60]],
  ["EXPOSURE_TIME_CCD", [10, 100, 20, 0.01, 5, 0.3, 25, 100]],
  ["LIMITING_SOURCE_RATE_CCD", [10, 60, 20, 0.01, 5, 0.3, 25, 100]],
  ["DUST_EXTINCTION_RATIO", [0, 0.5, 3.1]],
  ["DUST_EXTINCTION_COEFFICIENT", [0, 0.5, 3.1]],
  ["DUST_EXTINCTION_MAGNITUDE", [0, 0.5, 3.1, 0.3]],
  ["FLUX_CORRECTED_FOR_EXTINCTION", [1, 0.5]],
  ["COLOUR_EXCESS_FROM_LINE_RATIO", [3.5, 2.86, 3.33, 4.6]],
  ["STELLAR_COLOUR_EXCESS", [1, 0.44]],
  ["AIR_REFRACTIVITY", [0, 5000]],
  ["AIR_WAVELENGTH_FROM_VACUUM", [0, 5000]],
  ["VACUUM_WAVELENGTH_FROM_AIR", [0, 5000]],
  ["VELOCITY_FROM_REDSHIFT", [1, 0.1]],
  ["REDSHIFT_FROM_VELOCITY", [1, 29979.2458]],
  ["VELOCITY_FROM_WAVELENGTH", [1, 6570, 6562.8]],
  ["LINE_WIDTH_KM_S", [2, 6563]],
  ["LINE_WIDTH_INTRINSIC", [3, 1]],
  ["K_CORRECTION_POWER_LAW", [0.5, 0]],
  ["LOG10_NU_L_NU", [1, 5500, 1000000.0]],
];

function show(arg: Arg): string {
  if (typeof arg === "number") return String(arg);
  return `{${arg.map((row: number[]): string => row.join(",")).join(";")}}`;
}

function cells(rows: number[][]): string {
  const texts = rows.map((row: number[]): string => row.map(digits).join(", "));
  return texts.join("; ");
}

function digits(n: number): string {
  return n.toPrecision(12);
}

/** Return the formula text for one call, as a person types it in a cell. */
export function formula(id: string, args: Arg[]): string {
  return `=ASTROOBS.${id}(${args.map(show).join(",")})`;
}

/** Run every call through the add-in code; return `formula | value` for each id. */
export async function functionExamples(module: string): Promise<Map<string, string>> {
  setEngine(await load(await readFile(module)));
  const table = functions as unknown as Record<string, Fn>;
  const lines = new Map<string, string>();
  for (const [id, args] of CALLS) {
    const fn = table[id.toLowerCase()];
    if (!fn) throw new Error(`no function ${id}`);
    const result = fn(...args);
    const value = typeof result === "number" ? result.toPrecision(12) : cells(result);
    lines.set(id, `${formula(id, args)} | ${value}`);
  }
  return lines;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const module = process.argv[2];
  if (!module)
    throw new Error(
      "usage: node --experimental-strip-types excel/examples/function_examples.ts <module>",
    );
  for (const [id, line] of await functionExamples(module)) process.stdout.write(`${id}\t${line}\n`);
}
