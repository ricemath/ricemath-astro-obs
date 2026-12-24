import * as fs from "node:fs";
import { spawnSync } from "node:child_process";
import path from "node:path";
const root = path.resolve(import.meta.dirname, "../..");
const read = (file) => fs.readFileSync(path.join(root, file), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function metadata() {
  const functions = [];
  for (const file of fs
    .readdirSync(path.join(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\)\s*:\s*([^\{]+)\{/g,
    )) {
      const [, block, member, args, resultType] = match;
      const lines = block.split("\n").map((line) => line.replace(/^\s*\*?\s?/, "").trim());
      const id = lines.find((line) => line.startsWith("@customfunction "))?.split(/\s+/)[1];
      if (!id) continue;
      const firstTag = lines.findIndex((line) => line.startsWith("@"));
      const description = lines.slice(0, firstTag).join(" ").trim();
      if (!description) fail(`${id}: missing description`);
      const shape = (type) => {
        const mixed = /^\(number \| string\)\[\]\[\]$/.test(type.trim());
        if (!mixed && !/^number(?:\[\]\[\])?$/.test(type.trim()))
          fail(`${id}: unsupported type ${type}`);
        return {
          type: mixed ? "any" : "number",
          dimensionality: type.includes("[]") ? "matrix" : "scalar",
        };
      };
      const parameters = args
        .split(",")
        .filter((arg) => arg.trim())
        .map((arg) => {
          const [name, type] = arg.trim().split(/\s*:\s*/);
          const doc = lines
            .find((line) => line.startsWith(`@param ${name} `))
            ?.slice(name.length + 8)
            .trim();
          if (!doc) fail(`${id}: missing @param ${name} text`);
          return { name, description: doc, ...shape(type) };
        });
      functions.push({ id, name: id, description, parameters, result: shape(resultType) });
      if (member.toUpperCase() !== id) fail(`${id}: unexpected member ${member}`);
    }
  }
  if (new Set(functions.map((fn) => fn.id)).size !== functions.length)
    fail("duplicate function id");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const wanted = JSON.stringify(data, null, 2) + "\n";
  const file = "excel/generated/functions.json";
  if (check) {
    const actual = fs.existsSync(path.join(root, file)) ? read(file) : "";
    const lines = wanted.split("\n");
    const old = actual.split("\n");
    const line = lines.findIndex((text, i) => text !== old[i]);
    if (actual !== wanted) {
      const offset = lines.slice(0, line < 0 ? lines.length : line + 1).join("\n");
      const id = [...offset.matchAll(/"id": "([^"]+)"/g)].at(-1)?.[1] ?? "metadata";
      fail(`${id}: ${file} differs at line ${line < 0 ? lines.length : line + 1}`);
    }
  } else {
    fs.mkdirSync(path.join(root, "excel/generated"), { recursive: true });
    fs.writeFileSync(path.join(root, file), wanted);
  }
}
// Accept the manifest's XML subset; reject declarations, malformed attributes and entities.
function xmlElements(xml) {
  const stack = [],
    elements = [];
  const clean = xml.replace(/<!--(?:[^-]|-(?!-))*-->/g, "").replace(/^<\?xml[^?]*\?>/, "");
  let consumed = 0,
    roots = 0;
  for (const match of clean.matchAll(/<([^<>]+)>/g)) {
    const text = clean.slice(consumed, match.index);
    if (text.includes("<") || (!stack.length && text.trim())) fail("malformed XML text");
    if (/&(?!(?:amp|lt|gt|apos|quot|#\d+|#x[\da-fA-F]+);)/.test(text)) fail("malformed XML entity");
    consumed = match.index + match[0].length;
    const tag = match[1];
    if (tag.startsWith("/")) {
      if (stack.pop() !== tag.slice(1).trim()) fail("mismatched XML tag");
      continue;
    }
    const name = /^[A-Za-z_][\w:.-]*/.exec(tag)?.[0];
    if (!name) fail("invalid XML tag");
    const attrs = {},
      tail = tag.slice(name.length).replace(/\/$/, "");
    const rest = tail.replace(/\s+([\w:.-]+)\s*=\s*("[^"<]*"|'[^'<]*')/g, (_, key, value) => {
      if (key in attrs || /&(?!(?:amp|lt|gt|apos|quot);)/.test(value))
        fail("invalid XML attribute");
      attrs[key] = value.slice(1, -1);
      return "";
    });
    if (rest.trim()) fail("malformed XML attributes");
    if (!stack.length && ++roots !== 1) fail("multiple XML roots");
    elements.push({ name, attrs });
    if (!tag.endsWith("/")) stack.push(name);
  }
  if (stack.length || roots !== 1 || clean.slice(consumed).trim()) fail("incomplete XML");
  return elements;
}
const assets = {
  "excel/src/functions.html": "excel/src/functions.html",
  "excel/src/register.js": "excel/src/register.ts",
  "excel/generated/functions.json": "excel/generated/functions.json",
};
function checkManifest() {
  const xml = read("excel/manifest.xml"),
    elements = xmlElements(xml);
  const value = (tag) => new RegExp(`<${tag}>([^<]+)</${tag}>`).exec(xml)?.[1];
  if (!/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i.test(value("Id") ?? ""))
    fail("invalid manifest Id");
  if (value("Version") !== JSON.parse(read("excel/package.json")).version + ".0")
    fail("manifest Version mismatch");
  const namespace = elements.find((el) => el.name === "Namespace")?.attrs.resid;
  if (
    !namespace ||
    !elements.some((el) => el.attrs.id === namespace && el.attrs.DefaultValue === "ASTROOBS")
  )
    fail("manifest namespace must be ASTROOBS");
  const resources = new Set(elements.map((el) => el.attrs.id).filter(Boolean));
  for (const el of elements) {
    if (el.attrs.resid && !resources.has(el.attrs.resid))
      fail(`missing resource ${el.attrs.resid}`);
    for (const url of Object.values(el.attrs).filter((v) =>
      v.startsWith("https://localhost:3000/"),
    )) {
      const file = url.slice("https://localhost:3000/".length);
      if (!assets[file] || !fs.existsSync(path.join(root, assets[file])))
        fail(`missing manifest file ${file}`);
    }
    if (
      (el.name.endsWith("Url") || el.name === "SourceLocation") &&
      el.attrs.DefaultValue &&
      !el.attrs.DefaultValue.startsWith("https://localhost:3000/")
    )
      fail("unexpected resource URL");
  }
}
function build(out) {
  if (!out) fail("build requires an output directory");
  checkManifest();
  functionsJson(true);
  const dest = path.resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", "excel/tsconfig.json", "--rootDir", ".", "--outDir", dest],
    { cwd: root, stdio: "inherit" },
  );
  if (result.error || result.status !== 0) fail("tsc failed");
  const copy = (source, target = source) => {
    fs.mkdirSync(path.dirname(path.join(dest, target)), { recursive: true });
    fs.copyFileSync(path.join(root, source), path.join(dest, target));
  };
  for (const file of [
    "wasm/js/astro-obs.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    copy(file);
  const wasm = "target/wasm/ricemath_astro_obs_wasm.wasm";
  if (fs.existsSync(path.join(root, wasm))) copy(wasm, "excel/src/ricemath_astro_obs_wasm.wasm");
  else console.log("SKIPPED: wasm module is not built");
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build") build(arg);
  else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
