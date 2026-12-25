import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
export function numbers(field: string): number[] {
  if (field === "-") return [];
  return field.split(",").map((hex: string): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export async function results(file: string): Promise<string[][]> {
  const lines = (await readFile(file, "utf8")).trim().split("\n");
  const rows = lines.filter((line: string): boolean => line.startsWith("R\t"));
  assert.equal(lines.at(-1), `END ${String(rows.length)}`, "complete native results");
  return rows.map((line: string): string[] => line.split("\t"));
}
export async function fixtures(name: string): Promise<string[]> {
  assert.match(
    name,
    /^(values|ccdeq|horizonrate|magsum|shellrefraction|wavelaw|seeing|ozone|airmass)(_f32)?$/,
  );
  if (name === "airmass") {
    // The air mass table has no header row: the function name is the first column.
    const table = await readFile(
      new URL("../../../tests/data/airmass_formulas.tsv", import.meta.url),
      "utf8",
    );
    return table
      .trim()
      .split("\n")
      .filter((line: string): boolean => !line.startsWith("#"))
      .map((line: string): string => line.split("\t")[0] ?? "");
  }
  const folder = name.startsWith("values") || name.startsWith("seeing") ? "fixtures" : "data";
  const text = await readFile(
    new URL(`../../../tests/${folder}/${name}.tsv`, import.meta.url),
    "utf8",
  );
  const lines = text
    .trim()
    .split("\n")
    .filter((line: string): boolean => !line.startsWith("#"));
  const header = lines.shift()?.split("\t");
  assert.ok(header);
  const column = header.indexOf("function");
  assert.ok(column >= 0);
  return lines.map((line: string): string => line.split("\t")[column] ?? "");
}
