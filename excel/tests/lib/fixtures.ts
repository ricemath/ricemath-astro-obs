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
  assert.equal(lines.at(-1), `END ${rows.length}`, "complete native results");
  return rows.map((line: string): string[] => line.split("\t"));
}

export async function fixtures(name: string): Promise<Record<string, string>[]> {
  assert.match(name, /^(values|ccdeq|horizonrate|magsum|shellrefraction|wavelaw)(_f32)?$/);
  const folder = name.startsWith("values") ? "fixtures" : "data";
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
  return lines.map((line: string): Record<string, string> => {
    const cells = line.split("\t");
    assert.equal(cells.length, header.length);
    return Object.fromEntries(
      header.map((key: string, i: number): [string, string] => [key, cells[i] ?? ""]),
    );
  });
}
