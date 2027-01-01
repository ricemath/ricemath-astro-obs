// Test of wasm/js/README.md (the npm page): `node --test wasm/tests/readme.mjs`. It runs the first
// `## Quick start` code blocks against the package files and compares the output with the
// `// prints:` comments. It also runs the example block of each function section and compares
// its output with the text block after it. It checks the section order, the links and the old
// repository name.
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
  "# @ricemath/astro-obs, for JavaScript and TypeScript",
  "## Install",
  "## Quick start",
  "## Functions",
  "## Errors",
  "## Number types",
  "## Accuracy",
  "## Measured numbers",
  "## Release notes",
  "## Help",
  "## Technical notes",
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
 * Returns the targets of the Markdown links that do not start with https:// or #.
 * @param {string} text
 * @returns {string[]}
 */
const badLinks = (text) =>
  [...text.matchAll(/\]\(([^)]*)\)/g)].map((m) => m[1] ?? "").filter((t) => !t.startsWith("https://") && !t.startsWith("#"));

/**
 * Returns the js code blocks of the section `## Quick start` that have `// prints:` comments.
 * @param {string} text
 * @returns {string[]}
 */
const quickStartBlocks = (text) => {
  const start = text.indexOf("\n## Quick start\n");
  assert.ok(start >= 0, "no ## Quick start");
  const end = text.indexOf("\n## ", start + 4);
  const part = text.slice(start, end);
  return [...part.matchAll(/```js\n([\s\S]*?)\n```/g)].map((m) => `${m[1] ?? ""}\n`).filter((b) => b.includes("// prints: "));
};

/**
 * Returns the examples of the function sections: a js block and the text block after it.
 * @param {string} text
 * @returns {{ name: string, code: string, expected: string[] }[]}
 */
const functionExamples = (text) => {
  const start = text.indexOf("\n## Functions\n");
  const end = text.indexOf("\n## Errors\n");
  assert.ok(start >= 0 && end > start, "no ## Functions section");
  const found = [];
  for (const sec of text.slice(start, end).split("\n### `").slice(1)) {
    const name = sec.slice(0, sec.indexOf("`"));
    const m = /- \*\*Example:\*\*\n\n```js\n([\s\S]*?)\n```\n\nPrinted result:\n\n```text\n([\s\S]*?)\n```/.exec(sec);
    // One example for each group: the sections of the settings forms (`...With`) share one example.
    assert.ok(m || name.endsWith("With"), `no example in the section of ${name}`);
    found.push({ name, code: m?.[1] ?? "", expected: (m?.[2] ?? "").split("\n") });
  }
  return found;
};

/**
 * Runs `main` as a program in a copy of the package and returns its output lines.
 * @param {string} main
 * @returns {string[]}
 */
const runInPackage = (main) => {
  const wasm = [join(js, "astro-obs.wasm"), join(root, "target/wasm/astro-obs.wasm"), join(root, "target/wasm/ricemath_astro_obs_wasm.wasm")].find(existsSync);
  assert.ok(wasm, "no module file: run wasm/build-npm.sh first");
  const work = mkdtempSync(join(tmpdir(), "astro-obs-readme-"));
  try {
    const pkg = join(work, "node_modules/@ricemath/astro-obs");
    mkdirSync(pkg, { recursive: true });
    for (const f of ["astro-obs.js", "astro-obs.d.ts", "number-forms.js", "number-form-runtime.js", "number-form-types.d.ts", "package.json"]) copyFileSync(join(js, f), join(pkg, f));
    copyFileSync(wasm, join(pkg, "astro-obs.wasm"));
    writeFileSync(join(work, "example.mjs"), main);
    return execFileSync("node", ["example.mjs"], { cwd: work, encoding: "utf8" }).trimEnd().split("\n");
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
};

test("the Quick start programs run on the package and print the expected output", () => {
  const blocks = quickStartBlocks(readme);
  assert.ok(blocks.length >= 2, "the quick start needs a result program and an error program");
  for (const code of blocks) {
    const expected = code.split("\n").flatMap((l) => {
      const at = l.indexOf("// prints: ");
      return at >= 0 ? [l.slice(at + "// prints: ".length)] : [];
    });
    assert.deepEqual(runInPackage(code), expected);
  }
});

test("each function example prints the text block that follows it", () => {
  const examples = functionExamples(readme);
  const dts = readFileSync(join(js, "astro-obs.d.ts"), "utf8");
  const names = [/export interface Functions(?: extends \w+)? \{([\s\S]*?)\n\}/, /export interface WithFunctions \{([\s\S]*?)\n\}/]
    .map((re) => re.exec(dts)?.[1] ?? "").join("\n")
    .split("\n").flatMap((l) => /^ {2}(\w+)\(/.exec(l)?.[1] ?? [])
    // A function with a measured form has a second (overload) line.
    .filter((n, i, all) => all.indexOf(n) === i);
  assert.deepEqual(examples.map((e) => e.name).sort(), [...names].sort());
  const main = [
    'import { load } from "@ricemath/astro-obs";',
    'import { format } from "node:util";',
    "const astro = await load();",
    "const all = {};",
    ...examples.filter((e) => e.code !== "").map((e) => `{ const o = []; const console = { log: (...a) => o.push(format(...a)) }; ${e.code.replaceAll("\n", " ")} all[${JSON.stringify(e.name)}] = o; }`),
    "console.log(JSON.stringify(all));",
  ].join("\n");
  const got = JSON.parse(runInPackage(main).join("\n"));
  for (const e of examples.filter((x) => x.code !== "")) assert.deepEqual(got[e.name], e.expected, e.name);
});

test("the sections come in the order of the row", () => {
  const found = headings(readme).filter((h) => SECTIONS.includes(h));
  assert.deepEqual(found, SECTIONS);
});

test("every link starts with https://", () => {
  assert.deepEqual(badLinks(readme), []);
  assert.ok(readme.includes("https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/wasm.md"));
  assert.deepEqual(badLinks("[a](docs/wasm.md) [b](https://x.y) [c](#in-page)"), ["docs/wasm.md"]);
});

test("no line names the old repository, and a failing line is named", () => {
  assert.deepEqual(oldRepoLines(readme), []);
  const sample = `fine\nsee https://github.com/ricemath/${OLD_REPO}/x\n`;
  assert.deepEqual(oldRepoLines(sample), [`line 2: see https://github.com/ricemath/${OLD_REPO}/x`]);
});
