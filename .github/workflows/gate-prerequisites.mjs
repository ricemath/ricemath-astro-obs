import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const tools = (
  "c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint " +
  "mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy " +
  "podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc"
).split(" ");
const targets = "thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu".split(" ");

function sandbox(t) {
  const root = mkdtempSync(join(tmpdir(), "gate-prerequisites-"));
  // Temporary test directories are owned by this test alone.
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, "tools"));
  mkdirSync(join(root, "bin"));
  writeFileSync(join(root, "tools/gate.sh"), gate);
  return root;
}

function runGate(
  t,
  { missingTool, missingTarget, rustupFails, otherToolchain, module, component } = {},
) {
  const root = sandbox(t);
  function stub(name, body) {
    writeFileSync(join(root, "bin", name), `#!/bin/bash\n${body}\n`, {
      mode: 0o755,
    });
  }
  stub("dirname", '/usr/bin/dirname "$@"');
  for (const tool of tools) {
    if (tool !== missingTool) stub(tool, "exit 0");
  }
  if (missingTool !== "cargo") {
    stub(
      "cargo",
      `if [[ "$*" == "fmt --version" || "$*" == "clippy --version" ]]; then
  [[ "$1" != "${component ?? ""}" ]]
  exit $?
fi
printf '%s\\n' 'unexpected cargo invocation' >&2
exit 73`,
    );
  }
  if (missingTool !== "rustup") {
    stub(
      "rustup",
      rustupFails
        ? "exit 9"
        : `if [[ "$*" == "toolchain list" ]]; then
  printf '%s\\n' alternate-toolchain
elif [[ -n "${otherToolchain ? "${RUSTUP_TOOLCHAIN:-}" : ""}" ]]; then
  printf '%s\\n' ${targets.join(" ")}
else
  printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(" ")}
fi`,
    );
  }
  if (module?.startsWith("FFI") || module === "Test2::V0") {
    stub("perl", `[[ "$1" != "-M${module}" ]]`);
  }
  if (module === "pytest") stub("python3", "exit 1");
  return spawnSync("/bin/bash", ["tools/gate.sh"], {
    cwd: root,
    env: {
      HOME: root,
      PATH: join(root, "bin"),
      RICEMATH_JS_TOOLS: join(root, "js"),
    },
    encoding: "utf8",
    timeout: 3000,
  });
}

function rejected(result, message) {
  assert.equal(result.status, 1, result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED|GATE GREEN|unexpected cargo invocation/,
  );
}

test("gate parses as a complete shell script", () => {
  const result = spawnSync("/bin/bash", ["-n"], {
    input: gate,
    encoding: "utf8",
  });
  assert.equal(result.status, 0, result.stderr);
});

test("installed prerequisites reach the normal cargo checks", (t) => {
  const result = runGate(t);
  assert.equal(result.status, 73, result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stderr, /gate: ERROR:/);
});

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, (t) => {
    rejected(runGate(t, { missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`missing target ${target} fails before cargo`, (t) => {
    rejected(
      runGate(t, { missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
}
test("target installed only in another toolchain fails before cargo", (t) => {
  const target = "x86_64-pc-windows-gnu";
  rejected(
    runGate(t, { missingTarget: target, otherToolchain: true }),
    `required Rust target ${target} is not installed (rustup target add ${target})`,
  );
});
test("rustup failure is diagnosed", (t) => {
  rejected(runGate(t, { rustupFails: true }), "cannot list installed Rust targets");
});
for (const module of ["FFI::Platypus", "Test2::V0", "pytest"]) {
  test(`missing module ${module} fails before builds`, (t) => {
    const language = module === "pytest" ? "Python" : "Perl";
    rejected(runGate(t, { module }), `required ${language} module ${module} is missing`);
  });
}
for (const component of ["fmt", "clippy"]) {
  test(`missing cargo ${component} component fails before builds`, (t) => {
    const name = component === "fmt" ? "rustfmt" : "clippy";
    rejected(runGate(t, { component }), `required Rust component ${name} is not installed`);
  });
}

test("gate has only repository-file skips and no missing-tool fallbacks", () => {
  for (const line of gate.split("\n").filter((line) => line.includes("SKIPPED:"))) {
    assert.match(
      line,
      /SKIPPED: (no C files|no JavaScript files|excel\/(tools\/addin\.mjs|manifest\.xml) is not present)/,
    );
  }
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|\bxll_ready\b|rustc --print sysroot/);
  assert.match(gate, /node --test \.github\/workflows\/gate-prerequisites\.mjs/);
});

function workflowCheck(t, contents) {
  const root = sandbox(t);
  if (contents !== undefined) {
    mkdirSync(join(root, ".github/workflows"), { recursive: true });
    writeFileSync(join(root, ".github/workflows/ci.yml"), contents);
  }
  const marker = 'step "workflow actions are pinned by full commit hash"';
  const start = gate.indexOf(marker);
  assert.notEqual(start, -1, "gate must validate workflow action pins");
  const end = gate.indexOf('\nstep "', start + marker.length);
  const script = gate.slice(start + marker.length, end < 0 ? undefined : end);
  return spawnSync("/bin/bash", ["-c", `set -euo pipefail\n${script}`], {
    cwd: root,
    env: process.env,
    encoding: "utf8",
    timeout: 3000,
  });
}
for (const [name, contents, status] of [
  ["no workflow directory", undefined, 0],
  ["empty workflow directory", "name: CI\n", 0],
  ["unpinned action", "steps:\n  - uses: actions/checkout@v4\n", 1],
  ["pinned action", `steps:\n  - uses: actions/checkout@${"a".repeat(40)} # v4\n`, 0],
  ["nested action path", `steps:\n  - uses: owner/repo/path@${"B".repeat(40)} # v1\n`, 0],
  ["missing tag comment", `steps:\n  - uses: actions/checkout@${"a".repeat(40)}\n`, 1],
  ["job action", "jobs:\n  call:\n    uses: owner/repo/workflow.yml@v1\n", 1],
]) {
  test(`workflow pins: ${name}`, (t) => {
    const result = workflowCheck(t, contents);
    assert.equal(result.status, status, result.stdout + result.stderr);
  });
}
