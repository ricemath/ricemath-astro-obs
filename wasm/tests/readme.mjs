// Test of wasm/js/README.md (the npm page): `node --test wasm/tests/readme.mjs`. It runs the first
// `## Example (Node)` code block against the package files, compares the output with the
// `// prints:` comments, checks the section order, the links and the old repository name.
// The module file is wasm/js/astro-obs.wasm (wasm/build-npm.sh) or target/wasm/ (tools/gate.sh).
// Network: none.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const js = join(root, "wasm/js");
const readme = readFileSync(join(js, "README.md"), "utf8");
const OLD_REPO = "ricemath-astro-obs-rust";
const SECTIONS = [
  "# @ricemath/astro-obs",
  "## Install",
  "## Example (Node)",
  "## Example (browser)",
  "## Functions",
  "## Errors",
  "## Numbers and accuracy",
  "## Documentation",
  "## Licence",
];

/**
 * Returns the heading lines of a document, outside code blocks.
 * @param {string} text
 * @returns {string[]}
 */
const headings = (text) => {
  let fenced = false;
  const found = [];
  for (const line of text.split("\n")) {
    if (line.startsWith("```")) fenced = !fenced;
    else if (!fenced && line.startsWith("#")) found.push(line);
  }
  return found;
};

/**
 * Returns the lines that name the old repository, as "line N: text".
 * @param {string} text
 * @returns {string[]}
 */
const oldRepoLines = (text) =>
  text.split("\n").flatMap((l, i) => (l.includes(OLD_REPO) ? [`line ${i + 1}: ${l}`] : []));

/**
 * Returns the targets of the Markdown links that do not start with https://.
 * @param {string} text
 * @returns {string[]}
 */
const badLinks = (text) =>
  [...text.matchAll(/\]\(([^)]*)\)/g)].map((m) => m[1] ?? "").filter((t) => !t.startsWith("https://"));

/**
 * Returns the first code block of the section `## Example (Node)`.
 * @param {string} text
 * @returns {string}
 */
const nodeExample = (text) => {
  const start = text.indexOf("\n## Example (Node)\n");
  assert.ok(start >= 0, "no ## Example (Node)");
  const open = text.indexOf("```js\n", start);
  assert.ok(open >= 0, "no js code block in ## Example (Node)");
  const close = text.indexOf("\n```", open + 6);
  return text.slice(open + 6, close + 1);
};

test("the first Node example runs on the package and prints the expected output", () => {
  const code = nodeExample(readme);
  const expected = code.split("\n").flatMap((l) => {
    const at = l.indexOf("// prints: ");
    return at >= 0 ? [l.slice(at + "// prints: ".length)] : [];
  });
  assert.ok(expected.length >= 2, "the example needs expected output in comments");
  const wasm = [join(js, "astro-obs.wasm"), join(root, "target/wasm/astro-obs.wasm"), join(root, "target/wasm/ricemath_astro_obs_wasm.wasm")].find(existsSync);
  assert.ok(wasm, "no module file: run wasm/build-npm.sh first");
  const work = mkdtempSync(join(tmpdir(), "astro-obs-readme-"));
  try {
    const pkg = join(work, "node_modules/@ricemath/astro-obs");
    mkdirSync(pkg, { recursive: true });
    for (const f of ["astro-obs.js", "astro-obs.d.ts", "package.json"]) copyFileSync(join(js, f), join(pkg, f));
    copyFileSync(wasm, join(pkg, "astro-obs.wasm"));
    writeFileSync(join(work, "example.mjs"), code);
    const out = execFileSync("node", ["example.mjs"], { cwd: work, encoding: "utf8" });
    assert.deepEqual(out.trimEnd().split("\n"), expected);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});

test("the sections come in the order of the row", () => {
  const found = headings(readme).filter((h) => SECTIONS.includes(h));
  assert.deepEqual(found, SECTIONS);
});

test("every link starts with https://", () => {
  assert.deepEqual(badLinks(readme), []);
  assert.ok(readme.includes("https://github.com/ricemath/ricemath-astro-obs/blob/HEAD/docs/wasm.md"));
  assert.deepEqual(badLinks("[a](docs/wasm.md) [b](https://x.y)"), ["docs/wasm.md"]);
});

test("no line names the old repository, and a failing line is named", () => {
  assert.deepEqual(oldRepoLines(readme), []);
  const sample = `fine\nsee https://github.com/ricemath/${OLD_REPO}/x\n`;
  assert.deepEqual(oldRepoLines(sample), [`line 2: see https://github.com/ricemath/${OLD_REPO}/x`]);
});
