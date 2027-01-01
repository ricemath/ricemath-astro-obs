import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { test } from "node:test";

const root = path.resolve(import.meta.dirname, "../..");

// A C name that the add-in does not have as a function of the same name, with the reason.
const PLAIN_EXCEPTIONS: Record<string, string> = {
  error_kind: "a status code is not a worksheet value; an error is #NUM!, #N/A or #VALUE!",
  error_kind_name: "a status code is not a worksheet value; an error is #NUM!, #N/A or #VALUE!",
  version: "the add-in has no function for the library version; the manifest holds it",
};
const SETTINGS_REASON =
  "the add-in has no settings argument, and the plain _with form is not in the add-in either";
const UNCERTAIN_EXCEPTIONS: Record<string, string> = {
  dust_extinction_magnitude_with: SETTINGS_REASON,
  stellar_colour_excess_with: SETTINGS_REASON,
};

/** The names after the prefix rm_astroobs_ that a header declares. */
export function cNames(text: string): string[] {
  return [
    ...new Set([...text.matchAll(/\brm_astroobs_([a-z0-9_]+)\s*\(/g)].map((m) => m[1] ?? "")),
  ];
}

/** The plain C names without a reason in the lists above that the source does not export. */
export function missingPlain(headers: string[], source: string): string[] {
  const exported = new Set([...source.matchAll(/^export function (\w+)\(/gm)].map((m) => m[1]));
  const names = new Set(headers.flatMap(cNames));
  const wanted = new Set<string>();
  for (const name of names) {
    const plain = name.replace(/_(?:f32|ratio|i64)$/, "");
    // The forms of this language come with its own task; still require the plain function.
    const base = names.has(plain) ? plain : name;
    // The _with forms and the settings functions are not in Excel: the page says so.
    if (base.endsWith("_with") || base.startsWith("settings_")) continue;
    if (base in PLAIN_EXCEPTIONS) continue;
    wanted.add(base);
  }
  return [...wanted].filter((name) => !exported.has(name)).sort();
}

/** The C names with a _u or _propagate form that the source has no _u function for. */
export function missingMeasured(header: string, source: string): string[] {
  const exported = new Set([...source.matchAll(/^export function (\w+)\(/gm)].map((m) => m[1]));
  const wanted = new Set<string>();
  for (const name of cNames(header)) {
    const m = /^(.+?)(?:_f32)?_(?:u|propagate)$/.exec(name);
    if (m?.[1] && !(m[1] in UNCERTAIN_EXCEPTIONS)) wanted.add(m[1]);
  }
  return [...wanted].filter((name) => !exported.has(`${name}_u`)).sort();
}

const read = (...parts: string[]): Promise<string> => readFile(path.join(root, ...parts), "utf8");
const plainHeaders = [
  await read("capi/include/ricemath_astroobs.h"),
  await read("capi/include/ricemath_astroobs_settings.h"),
];
const measuredHeader = await read("capi/include/ricemath_astro_obs_uncertain.h");
const plainSource = await read("excel/src/functions.ts");
const measuredSource = await read("excel/src/functions_u.ts");

await test("Given the C headers, when the add-in is read, then each plain C function has a function", (): void => {
  assert.deepEqual(missingPlain(plainHeaders, plainSource), []);
});

await test("Given the C header with measured forms, when the add-in is read, then each has a _U function", (): void => {
  assert.deepEqual(missingMeasured(measuredHeader, measuredSource), []);
});

await test("Given a copy without one function, when the coverage runs, then it fails and names it", (): void => {
  const plain = plainSource.replace(
    "export function plate_scale(",
    "export function plate_scale_gone(",
  );
  assert.deepEqual(missingPlain(plainHeaders, plain), ["plate_scale"]);
  const measured = measuredSource.replace("export function plate_scale_u(", "export function x_u(");
  assert.deepEqual(missingMeasured(measuredHeader, measured), ["plate_scale"]);
});

await test("Given C number forms, when coverage runs, then only forms with a declared plain function are deferred", (): void => {
  const headers = [
    "int32_t rm_astroobs_sample(double x);",
    ...["f32", "ratio", "i64"].map((form) => `int32_t rm_astroobs_sample_${form}();`),
  ];
  assert.deepEqual(missingPlain(headers, "export function sample() {}"), []);
  assert.deepEqual(missingPlain(headers, ""), ["sample"]);
  for (const form of ["f32", "ratio", "i64"]) {
    const name = `orphan_${form}`;
    assert.deepEqual(missingPlain([`int32_t rm_astroobs_${name}();`], ""), [name]);
  }
});

await test("Given a plain C name ending in ratio, when coverage runs, then it still requires its worksheet function", (): void => {
  const headers = [
    "int32_t rm_astroobs_dust_extinction_ratio();",
    "int32_t rm_astroobs_dust_extinction_ratio_ratio();",
    "int32_t rm_astroobs_dust_extinction_ratio_i64();",
  ];
  assert.deepEqual(missingPlain(headers, ""), ["dust_extinction_ratio"]);
  assert.deepEqual(missingPlain(headers, "export function dust_extinction_ratio() {}"), []);
});
