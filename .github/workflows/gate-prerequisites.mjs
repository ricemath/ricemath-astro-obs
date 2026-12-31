import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const tools = (
  "c++ cargo cc clang-tidy cobc cppcheck g++ gcc gfortran go gofumpt goimports golangci-lint " +
  "mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy " +
  "podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc " +
  "R Rscript dotnet gprbuild gprls gnatformat gnatcheck gnatprove maturin javac java javadoc jar " +
  "eslint prettier kotlinc php swift gofmt rustc git"
).split(" ");
const targets = "thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu".split(" ");
// One limit for every child process of this check: a busy computer can need
// far longer than 10 seconds to start python3, node or sh.
const CHILD_TIMEOUT_MS = 60000;

// Names the command and the limit when a child process was stopped by the limit.
function limitMessage(result, command, limit = CHILD_TIMEOUT_MS) {
  const stopped = result.error?.code === "ETIMEDOUT" || (result.status === null && result.signal);
  if (!stopped) return null;
  return `time limit of ${limit} ms reached: ${command}`;
}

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
  if (["pytest", "setuptools", "wheel"].includes(module)) {
    stub("python3", `[[ "$*" != "-c import ${module}" ]]`);
  }
  if (["testthat", "codetools"].includes(module)) {
    stub("Rscript", `[[ "$*" != *'"${module}"'* ]]`);
  }
  for (const name of ["@types/node", "typescript-eslint"]) {
    if (name !== module) mkdirSync(join(root, "js/node_modules", name), { recursive: true });
  }
  return spawnSync("/bin/bash", ["tools/gate.sh"], {
    cwd: root,
    env: {
      HOME: root,
      PATH: join(root, "bin"),
      RICEMATH_JS_TOOLS: join(root, "js"),
    },
    encoding: "utf8",
    timeout: CHILD_TIMEOUT_MS,
  });
}

function rejected(result, message) {
  assert.equal(result.status, 1, result.stderr);
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED|GATE GREEN|unexpected cargo invocation/,
  );
}

// Test of the limit itself: a 100 ms limit must stop the process and name it.
test("a child process stopped by the limit names the command and the limit", () => {
  const result = spawnSync(process.execPath, ["-e", "setTimeout(() => {}, 60000)"], {
    encoding: "utf8",
    timeout: 100,
  });
  assert.equal(
    limitMessage(result, "node -e (sleep)", 100),
    "time limit of 100 ms reached: node -e (sleep)",
  );
  assert.equal(limitMessage({ status: 0, signal: null }, "node"), null);
  assert.equal(
    limitMessage({ status: null, signal: "SIGTERM" }, "sh", 60000),
    "time limit of 60000 ms reached: sh",
  );
});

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
    rejected(runGate(t, { missingTool: tool }), `MISSING TOOL: ${tool}`);
  });
}
test("all missing programs are reported together before builds", (t) => {
  const root = sandbox(t);
  const result = spawnSync("/bin/bash", ["tools/gate.sh"], {
    cwd: root,
    env: { HOME: root, PATH: join(root, "bin"), RICEMATH_JS_TOOLS: join(root, "js") },
    encoding: "utf8",
    timeout: CHILD_TIMEOUT_MS,
  });
  assert.equal(result.status, 1, result.stderr);
  for (const tool of tools) assert.ok(result.stderr.includes(`MISSING TOOL: ${tool}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /GATE GREEN|unexpected cargo invocation/);
});

test("program, target, module and component failures are reported together", (t) => {
  const target = targets[0];
  const result = runGate(t, { missingTool: "swift", missingTarget: target, module: "wheel", component: "fmt" });
  for (const message of ["swift", `Rust target ${target}`, "Python module wheel", "Rust component rustfmt"]) {
    rejected(result, `MISSING TOOL: ${message}`);
  }
});

for (const target of targets) {
  test(`missing target ${target} fails before cargo`, (t) => {
    rejected(
      runGate(t, { missingTarget: target }),
      `MISSING TOOL: Rust target ${target} (rustup target add ${target})`,
    );
  });
}
test("target installed only in another toolchain fails before cargo", (t) => {
  const target = "x86_64-pc-windows-gnu";
  rejected(
    runGate(t, { missingTarget: target, otherToolchain: true }),
    `MISSING TOOL: Rust target ${target} (rustup target add ${target})`,
  );
});
test("rustup failure is diagnosed", (t) => {
  rejected(runGate(t, { rustupFails: true }), "cannot list installed Rust targets");
});
for (const module of ["FFI::Platypus", "Test2::V0", "pytest", "setuptools", "wheel", "testthat", "codetools"]) {
  test(`missing module ${module} fails before builds`, (t) => {
    const language = ["pytest", "setuptools", "wheel"].includes(module) ? "Python" : ["testthat", "codetools"].includes(module) ? "R" : "Perl";
    const noun = ["testthat", "codetools"].includes(module) ? "package" : "module";
    rejected(runGate(t, { module }), `MISSING TOOL: ${language} ${noun} ${module}`);
  });
}
for (const module of ["@types/node", "typescript-eslint"]) {
  test(`missing JavaScript package ${module} fails before builds`, (t) => {
    rejected(runGate(t, { module }), `MISSING TOOL: JavaScript package ${module}`);
  });
}

test("maturin needs the program alone, without its Python module", (t) => {
  assert.doesNotMatch(gate, /import maturin/);
  const result = runGate(t, { module: "maturin" });
  assert.equal(result.status, 73, result.stderr);
});

for (const component of ["fmt", "clippy"]) {
  test(`missing cargo ${component} component fails before builds`, (t) => {
    const name = component === "fmt" ? "rustfmt" : "clippy";
    rejected(runGate(t, { component }), `MISSING TOOL: Rust component ${name}`);
  });
}

test("gate has only repository-file skips and no missing-tool fallbacks", () => {
  assert.doesNotMatch(gate, /SKIPPED/);
  // Given no gprbuild or no AUnit project, when the AUnit step runs, then it fails and names the tool.
  assert.match(gate, /require_tool gprbuild/);
  assert.match(gate, /MISSING TOOL: AUnit/);
  assert.doesNotMatch(gate, /SKIPPED: (aunit|gprbuild \(AUnit tests\))/);
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|\bxll_ready\b|rustc --print sysroot/);
  assert.match(gate, /node --test \.github\/workflows\/gate-prerequisites\.mjs/);
});

for (const [script, tool] of [
  ["kotlin/gate.sh", "kotlinc"],
  ["php/gate.sh", "php"],
  ["swift/gate.sh", "swift"],
  ["vb/gate.sh", "dotnet"],
  ["cobol/tools/run_tests.sh", "cobc"],
  ["fortran/tools/run_tests.sh", "gfortran"],
  ["csharp/pack.sh", "dotnet"],
]) {
  test(`${script} rejects a missing ${tool} when run alone`, (t) => {
    const root = sandbox(t);
    writeFileSync(join(root, "bin/dirname"), '#!/bin/bash\n/usr/bin/dirname "$@"\n', { mode: 0o755 });
    const path = new URL(`../../${script}`, import.meta.url);
    const contents = readFileSync(path, "utf8");
    assert.doesNotMatch(contents, /SKIPPED/);
    const result = spawnSync("/bin/bash", [fileURLToPath(path)], {
      env: { HOME: root, PATH: join(root, "bin") },
      encoding: "utf8",
      timeout: CHILD_TIMEOUT_MS,
    });
    rejected(result, `MISSING TOOL: ${tool}`);
  });
}

test("the package-user check clears repository mode", () => {
  assert.match(gate, /export RICEMATH_REPO_TESTS=1/);
  assert.match(gate, /env\.pop\("RICEMATH_REPO_TESTS", None\)/);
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
    timeout: CHILD_TIMEOUT_MS,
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

const repo = fileURLToPath(new URL("../..", import.meta.url));

function releaseStepScript() {
  const marker = 'step "release files: CITATION.cff and .zenodo.json"';
  const start = gate.indexOf(marker);
  assert.notEqual(start, -1, "gate must check CITATION.cff and .zenodo.json");
  const end = gate.indexOf('\nstep "', start + marker.length);
  assert.notEqual(end, -1, "release-file step must end before the next step");
  return gate.slice(start + marker.length, end);
}

function runReleaseStep(cwd) {
  return spawnSync("/bin/bash", ["-c", `set -euo pipefail\n${releaseStepScript()}`], {
    cwd,
    env: process.env,
    encoding: "utf8",
    timeout: CHILD_TIMEOUT_MS,
  });
}

test("release files: real CITATION.cff and .zenodo.json pass", () => {
  const result = runReleaseStep(repo);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test("release files: a filled doi in .zenodo.json fails", (t) => {
  const root = sandbox(t);
  writeFileSync(join(root, "CITATION.cff"), readFileSync(join(repo, "CITATION.cff")));
  const zenodo = JSON.parse(readFileSync(join(repo, ".zenodo.json"), "utf8"));
  zenodo.doi = "10.5281/zenodo.1";
  writeFileSync(join(root, ".zenodo.json"), `${JSON.stringify(zenodo, null, 2)}\n`);
  const result = runReleaseStep(root);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: \.zenodo\.json doi must be empty/);
});

test("release files: a filled doi in CITATION.cff fails", (t) => {
  const root = sandbox(t);
  const citation = readFileSync(join(repo, "CITATION.cff"), "utf8");
  writeFileSync(
    join(root, "CITATION.cff"),
    `${citation.replace(/\s*$/, "")}\ndoi: "10.5281/zenodo.1"\n`,
  );
  writeFileSync(join(root, ".zenodo.json"), readFileSync(join(repo, ".zenodo.json")));
  const result = runReleaseStep(root);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: CITATION\.cff doi must be absent or ""/);
});

const GATE_IMAGE =
  "ghcr.io/ricemath/ricemath-gate@sha256:228e761ebd0252ddda32759ecacd9cf058e94b2e3def95fdd3ce17352bf61bed";

test("ci workflow runs the gate in the shared image with a full checkout", () => {
  const ci = readFileSync(join(repo, ".github/workflows/ci.yml"), "utf8");
  assert.match(ci, /^name: gate$/m);
  assert.match(ci, /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\n/m);
  assert.match(ci, /^permissions:\n {2}contents: read$/m);
  assert.match(ci, /^ {4}runs-on: ubuntu-24\.04$/m);
  // The job runs in the image by its sha256 digest, never by a tag.
  assert.ok(ci.includes(`    container:\n      image: ${GATE_IMAGE}\n`), "job must use the gate image digest");
  assert.doesNotMatch(ci, /image: [^@\s]+:[^@\s]+$/m, "image must not use a tag");
  // The checkout keeps the full history, and the safe.directory line is there.
  assert.match(ci, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n {8}with:\n {10}fetch-depth: 0\n/);
  assert.match(ci, /^ {6}- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
  // No tool installation: the image has the tools.
  assert.doesNotMatch(ci, /setup-node|setup-go|rust-toolchain|rustup|apt-get|pip|npm install|go install/);
  assert.match(ci, /^ {6}- run: bash \.github\/workflows\/gate-setup\.sh$/m);
  assert.match(ci, /^ {6}- run: node --test \.github\/workflows\/gate-prerequisites\.mjs$/m);
  assert.match(ci, /^ {6}- run: nice -n 10 tools\/gate\.sh$/m);
  const uses = ci.split("\n").filter((line) => /^\s*(?:-\s*)?uses\s*:/.test(line));
  assert.equal(uses.length, 1);
});

test("ci workflow: an image tag or a shallow checkout fails the rules", () => {
  const ci = readFileSync(join(repo, ".github/workflows/ci.yml"), "utf8");
  const tagged = ci.replace(`@sha256:${GATE_IMAGE.split("@sha256:")[1]}`, ":latest");
  assert.notEqual(tagged, ci);
  assert.ok(!tagged.includes(`image: ${GATE_IMAGE}`));
  const shallow = ci.replace("fetch-depth: 0", "fetch-depth: 1");
  assert.notEqual(shallow, ci);
  assert.doesNotMatch(shallow, /fetch-depth: 0/);
});

test("gate-setup.sh installs no tool and fetches only the tracked lockfiles", () => {
  const setup = readFileSync(join(repo, ".github/workflows/gate-setup.sh"), "utf8");
  const syntax = spawnSync("/bin/bash", ["-n", join(repo, ".github/workflows/gate-setup.sh")], {
    encoding: "utf8",
  });
  assert.equal(syntax.status, 0, syntax.stderr);
  for (const forbidden of [
    /apt-get|\bsudo\b/,
    /\bnpm\s+install\b/,
    /\bpip3?\s+install\b/,
    /\bgo\s+install\b/,
    /\brustup\b/,
    /\bcpanm\b/,
  ]) {
    assert.doesNotMatch(setup, forbidden);
  }
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});

test("committed workflow actions are pinned by full commit hash", () => {
  const marker = 'step "workflow actions are pinned by full commit hash"';
  const start = gate.indexOf(marker);
  assert.notEqual(start, -1);
  const end = gate.indexOf('\nstep "', start + marker.length);
  const script = gate.slice(start + marker.length, end);
  const result = spawnSync("/bin/bash", ["-c", `set -euo pipefail\n${script}`], {
    cwd: repo,
    env: process.env,
    encoding: "utf8",
    timeout: CHILD_TIMEOUT_MS,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

function packageStepScript() {
  const marker = 'step "crates.io package: file list and size"';
  const start = gate.indexOf(marker);
  assert.notEqual(start, -1, "gate must check the crates.io package");
  const end = gate.indexOf('\nstep "', start + marker.length);
  assert.notEqual(end, -1, "package step must end before the next step");
  return gate.slice(start + marker.length, end);
}

// The files of this repository that the include list of Cargo.toml selects, as cargo lists them.
function repositoryPackageList() {
  const tracked = spawnSync(
    "git",
    ["-C", repo, "ls-files", "--", "src", "tests", "examples", "spec", "docs/guide"],
    { encoding: "utf8" },
  );
  assert.equal(tracked.status, 0, tracked.stderr);
  return [
    ".cargo_vcs_info.json", "Cargo.lock", "Cargo.toml", "Cargo.toml.orig", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
    "docs/metadata.toml", "docs/sverif/report.md", "tools/gate.sh",
    "tools/lint/check_fn_docs.py", "tools/lint/check_lints.py",
    ...tracked.stdout.split("\n").filter((line) => line !== ""),
  ];
}

function runPackageStep(t, { list, cargoStatus = 0 }) {
  const root = sandbox(t);
  writeFileSync(join(root, "list.txt"), `${list.join("\n")}\n`);
  writeFileSync(
    join(root, "bin/cargo"),
    `#!/bin/bash\n/bin/cat '${join(root, "list.txt")}'\nexit ${cargoStatus}\n`,
    { mode: 0o755 },
  );
  return spawnSync("/bin/bash", ["-c", `set -euo pipefail\n${packageStepScript()}`], {
    cwd: repo,
    env: { ...process.env, PATH: `${join(root, "bin")}:${process.env.PATH}` },
    encoding: "utf8",
    timeout: CHILD_TIMEOUT_MS,
  });
}

test("crates.io package: the list of this repository passes", (t) => {
  const list = repositoryPackageList();
  const result = runPackageStep(t, { list });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, new RegExp(`crates\\.io package: ${list.length} files, archive \\d+ bytes`));
});

test("crates.io package: an extra path fails and the message names it", (t) => {
  const result = runPackageStep(t, { list: [...repositoryPackageList(), "tools/check_specs.py"] });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: path tools\/check_specs\.py is not allowed/);
});

test("crates.io package: a list without LICENSE-MIT fails", (t) => {
  const list = repositoryPackageList().filter((path) => path !== "LICENSE-MIT");
  const result = runPackageStep(t, { list });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: required file LICENSE-MIT is missing/);
});

test("crates.io package: a failing cargo fails", (t) => {
  const result = runPackageStep(t, { list: repositoryPackageList(), cargoStatus: 1 });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: cargo package --list failed \(exit 1\)/);
});

function checkReleaseWorkflow(release) {
  assert.match(release, /^name: release$/m);
  assert.match(release, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n/m);
  assert.match(release, /^permissions:\n {2}contents: read$/m);
  assert.doesNotMatch(release, /pull_request|schedule|branches/);
  assert.doesNotMatch(release, /secrets\./, "no stored secret");
  const [, check, publish] = release.split(/^ {2}(?:check|publish-crate):$/m);
  assert.ok(check !== undefined && publish !== undefined, "jobs check and publish-crate");
  assert.doesNotMatch(check, /id-token/, "id-token only in publish-crate");
  assert.match(publish, /^ {6}id-token: write$/m, "publish-crate has id-token: write");
  assert.match(publish, /^ {4}needs: check$/m);
  assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^ {4}environment: crates-io$/m, "publish-crate has the environment crates-io");
  assert.doesNotMatch(check, /tools\/gate\.sh/, "check job does not run the full gate");
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  assert.match(publish, /id: exists/);
  assert.match(publish, /index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  const publishSteps = publish.split(/^ {6}- /m).filter((step) =>
    /^run: cargo publish --locked$/m.test(step),
  );
  assert.equal(publishSteps.length, 1, "exactly one cargo publish step");
  const [publishStep] = publishSteps;
  assert.match(publishStep, /^ {8}if: steps\.exists\.outputs\.found == 'false'$/m);
  assert.match(
    publishStep,
    /^ {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}$(?!\n {10}\S)/m,
    "publish step must take the token from steps.auth.outputs.token",
  );
  const uses = release.split("\n").filter((line) => /^\s*(?:-\s*)?uses\s*:/.test(line));
  assert.equal(uses.length, 8);
  for (const line of uses) {
    assert.match(line, /^\s*(?:-\s*)?uses: [A-Za-z0-9_.\/-]+@[a-f0-9]{40} # \S+$/);
  }
}

test("release workflow: tag trigger, trusted publishing, pinned actions", () => {
  checkReleaseWorkflow(readFileSync(join(repo, ".github/workflows/release.yml"), "utf8"));
});

test("release workflow: a stored secret fails", () => {
  const release = readFileSync(join(repo, ".github/workflows/release.yml"), "utf8");
  const mutated = release.replace(
    "CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}",
    "CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}",
  );
  assert.notEqual(mutated, release);
  assert.throws(() => checkReleaseWorkflow(mutated), /stored secret/);
});

test("release workflow: id-token moved to the check job fails", () => {
  const release = readFileSync(join(repo, ".github/workflows/release.yml"), "utf8");
  const mutated = release
    .replace("      id-token: write\n", "")
    .replace(
      "  check:\n    runs-on: ubuntu-24.04\n",
      "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n",
    );
  assert.notEqual(mutated, release);
  assert.throws(() => checkReleaseWorkflow(mutated), /id-token/);
});

test("release workflow: removed environment fails", () => {
  const release = readFileSync(join(repo, ".github/workflows/release.yml"), "utf8");
  const mutated = release.replace("    environment: crates-io\n", "");
  assert.notEqual(mutated, release);
  assert.throws(() => checkReleaseWorkflow(mutated), /environment/);
});

test("release workflow: the full gate in the check job fails", () => {
  const release = readFileSync(join(repo, ".github/workflows/release.yml"), "utf8");
  const mutated = release.replace(
    "      - run: cargo fetch --locked\n",
    "      - run: cargo fetch --locked\n      - run: nice -n 10 tools/gate.sh\n",
  );
  assert.notEqual(mutated, release);
  assert.throws(() => checkReleaseWorkflow(mutated), /full gate/);
});

