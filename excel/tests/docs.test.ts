import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";

import { example } from "../examples/example.ts";
import { CALLS, functionExamples } from "../examples/function_examples.ts";

const root = path.resolve(import.meta.dirname, "../..");
const read = (file: string): string => readFileSync(path.join(root, file), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string, after = ""): { text: string; line: number } {
  const offset = after ? document.indexOf(after) : 0;
  assert.ok(offset >= 0, `missing marker: ${after}`);
  const start = document.indexOf(`\x60\x60\x60${language}\n`, offset);
  assert.ok(start >= 0, `missing ${language} block`);
  const content = start + language.length + 4;
  const end = document.indexOf("\x60\x60\x60", content);
  assert.ok(end >= content, `unclosed ${language} block`);
  return {
    text: document.slice(content, end),
    line: document.slice(0, content).split("\n").length,
  };
}

function compareOutput(document: string, output: string): void {
  const expected = block(document, "text", marker);
  const actual = output.split("\n");
  const lines = expected.text.split("\n");
  for (let i = 0; i < Math.max(actual.length, lines.length); i += 1) {
    assert.equal(actual[i], lines[i], `docs/excel.md line ${String(expected.line + i)}`);
  }
}

await test("Given the document, when the example runs, then output matches each line", async (): Promise<void> => {
  const document = read("docs/excel.md");
  const module = process.env.RICEMATH_ASTRO_OBS_WASM;
  assert.ok(module, "RICEMATH_ASTRO_OBS_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", module],
    { cwd: root, encoding: "utf8", timeout: 10_000 },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
  assert.equal(await example(module), result.stdout);
  const expected = block(document, "text", marker);
  const lines = expected.text.trimEnd().split("\n");
  for (const [index, line] of lines.entries()) {
    const changed = document.replace(expected.text, expected.text.replace(line, `${line} changed`));
    assert.throws(
      (): void => {
        compareOutput(changed, result.stdout);
      },
      new RegExp(`docs/excel.md line ${String(expected.line + index)}\\b`),
    );
  }
  assert.throws(
    (): void => {
      compareOutput(document, result.stdout.split("\n").slice(1).join("\n"));
    },
    new RegExp(`docs/excel.md line ${String(expected.line)}\\b`),
  );
  assert.throws(
    (): void => {
      compareOutput(document, result.stdout + "extra line\n");
    },
    new RegExp(`docs/excel.md line ${String(expected.line + lines.length)}\\b`),
  );
});

await test("Given the example source, when read, then the ts block is identical", (): void => {
  assert.equal(block(read("docs/excel.md"), "ts").text, read("excel/examples/example.ts"));
});

await test("Given metadata, when the document is read, then every function has a full section", (): void => {
  const document = read("docs/excel.md");
  const data = JSON.parse(read("excel/generated/functions.json")) as {
    functions: { id: string; parameters: { name: string; description: string }[] }[];
  };
  for (const fn of data.functions) {
    if (fn.id.endsWith("_U")) {
      // A _U function has a row in the table of the Uncertainty section, not a section of its own.
      assert.ok(document.includes(`| \x60ASTROOBS.${fn.id}\x60 |`), `missing _U row: ${fn.id}`);
      continue;
    }
    assert.ok(
      document.includes(`| [\x60ASTROOBS.${fn.id}\x60](#${fn.id.toLowerCase()}) |`),
      `missing index row: ${fn.id}`,
    );
    const start = document.indexOf(`\n### \x60${fn.id}\x60\n`);
    assert.ok(start >= 0, `missing section: ${fn.id}`);
    const next = document.indexOf("\n### ", start + 5);
    const section = document.slice(start, next < 0 ? undefined : next);
    for (const label of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ]) {
      assert.ok(section.includes(`- **${label}:**`), `${fn.id}: ${label}`);
    }
    assert.ok(section.includes(`\x60=ASTROOBS.${fn.id}(`), `${fn.id}: call`);
    for (const param of fn.parameters) {
      assert.ok(section.includes(`| \x60${param.name}\x60 |`), `${fn.id}: ${param.name}`);
    }
  }
});

await test("Given the document, when each function example runs, then it matches the page", async (): Promise<void> => {
  const document = read("docs/excel.md");
  const module = process.env.RICEMATH_ASTRO_OBS_WASM;
  assert.ok(module, "RICEMATH_ASTRO_OBS_WASM must name the wasm module");
  const lines = await functionExamples(module);
  assert.equal(lines.size, CALLS.length);
  for (const [id, line] of lines) {
    const start = document.indexOf(`\n### \x60${id}\x60\n`);
    assert.ok(start >= 0, `missing section: ${id}`);
    const shown = block(document.slice(start), "text").text.trim();
    assert.equal(shown, line, `docs/excel.md example of ${id}`);
    assert.throws(
      (): void => {
        assert.equal(`${shown} changed`, line, `docs/excel.md example of ${id}`);
      },
      new RegExp(`example of ${id}`),
    );
  }
});

await test("Given the document, when read, then all user sections and install steps exist", (): void => {
  const document = read("docs/excel.md");
  for (const heading of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${heading}\n`), heading);
  }
  for (const heading of ["Status", "How it works", "Lint and tests", "Example"]) {
    assert.ok(document.includes(`### ${heading}\n`), heading);
  }
  assert.match(document, /not run by the gate/);
  assert.match(document, /Insert > Add-ins > Upload My Add-in/);
  assert.match(document, /office-addin-manifest validate/);
  assert.doesNotMatch(document, /TODO/);
  assert.ok(document.trimEnd().endsWith("<!-- user-page -->"));
  assert.ok(
    read("README.md").includes(
      "[docs/excel.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md)",
    ),
  );
});
