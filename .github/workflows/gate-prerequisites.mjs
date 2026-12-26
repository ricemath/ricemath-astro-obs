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
  "R Rscript dotnet"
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
  if (module === "pytest") stub("python3", "exit 1");
  if (module === "testthat") stub("Rscript", "exit 1");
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
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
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
for (const module of ["FFI::Platypus", "Test2::V0", "pytest", "testthat"]) {
  test(`missing module ${module} fails before builds`, (t) => {
    const language = module === "pytest" ? "Python" : module === "testthat" ? "R" : "Perl";
    const noun = module === "testthat" ? "package" : "module";
    rejected(runGate(t, { module }), `required ${language} ${noun} ${module} is missing`);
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
      /SKIPPED: ((gprbuild|gnatformat|gnatcheck|gnatprove)|no C files|no JavaScript files|excel\/(tools\/addin\.mjs|manifest\.xml) is not present)/,
    );
  }
  // Given no gprbuild or no AUnit project, when the AUnit step runs, then it fails and names the tool.
  assert.match(gate, /fail "gprbuild is missing: the Ada AUnit tests cannot run"/);
  assert.match(gate, /fail "AUnit is missing: aunit\.gpr is not on GPR_PROJECT_PATH"/);
  assert.doesNotMatch(gate, /SKIPPED: (aunit|gprbuild \(AUnit tests\))/);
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

test("ci workflow runs the gate on push and pull request with pinned actions", () => {
  const ci = readFileSync(join(repo, ".github/workflows/ci.yml"), "utf8");
  assert.match(ci, /^name: gate$/m);
  assert.match(ci, /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\n/m);
  assert.match(ci, /^permissions:\n {2}contents: read$/m);
  assert.match(ci, /runs-on: ubuntu-24\.04/);
  assert.match(
    ci,
    /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/,
  );
  assert.match(ci, /rustup default 1\.100\.1/);
  assert.doesNotMatch(ci, /dtolnay\/rust-toolchain/);
  assert.match(ci, /bash \.github\/workflows\/gate-setup\.sh/);
  assert.match(ci, /node --test \.github\/workflows\/gate-prerequisites\.mjs/);
  assert.match(ci, /nice -n 10 tools\/gate\.sh/);
  assert.match(ci, /node-version: 22\.22\.1/);
  assert.match(ci, /go-version: '1\.26\.11'/);
  assert.match(ci, /cache: false/);
  const uses = ci.split("\n").filter((line) => /^\s*(?:-\s*)?uses\s*:/.test(line));
  assert.equal(uses.length, 3);
  for (const line of uses) {
    assert.match(
      line,
      /^\s*(?:-\s*)?uses: [A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[a-fA-F0-9]{40} # \S.*$/,
    );
  }
  assert.match(ci, /actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1/);
  assert.match(ci, /actions\/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7\.2\.0/);
  assert.match(ci, /actions\/setup-go@d8cbb8045d7f43706b9177cceb36c1f91a6644d5 # v7\.1\.0/);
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

test("gate-setup.sh installs the gate prerequisites", () => {
  const setup = readFileSync(join(repo, ".github/workflows/gate-setup.sh"), "utf8");
  const result = spawnSync("/bin/bash", ["-n", join(repo, ".github/workflows/gate-setup.sh")], {
    encoding: "utf8",
  });
  assert.equal(result.status, 0, result.stderr);
  assert.match(setup, /sudo apt-get install -y/);
  for (const pkg of [
    "binutils",
    "build-essential",
    "clang-tidy",
    "cppcheck",
    "gcc-mingw-w64-x86-64",
    "libffi-platypus-perl",
    "octave-dev",
    "libperl-critic-perl",
    "libtest2-suite-perl",
    "octave",
    "python3-venv",
    "cpanminus",
    "wine",
    "wine64",
  ]) {
    assert.match(setup, new RegExp(`\\b${pkg}\\b`));
  }
  assert.match(
    setup,
    /rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu/,
  );
  assert.match(setup, /typescript@5\.9\.3/);
  assert.match(setup, /ruff==0\.17\.6/);
  assert.match(setup, /pytest==9\.2\.0/);
  assert.match(setup, /miss_hit==0\.9\.44/);
  assert.match(setup, /mvdan\.cc\/gofumpt@v0\.8\.0/);
  assert.match(setup, /golang\.org\/x\/tools\/cmd\/goimports@v0\.31\.0/);
  assert.match(setup, /honnef\.co\/go\/tools\/cmd\/staticcheck@v0\.8\.2/);
  assert.match(setup, /github\.com\/golangci\/golangci-lint\/v2\/cmd\/golangci-lint@v2\.15\.0/);
  assert.match(setup, /cargo fetch --locked\n/);
  assert.match(setup, /cargo fetch --locked --manifest-path capi\/Cargo\.toml/);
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
  assert.equal(uses.length, 5);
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

// Each entry maps gate commands to the install command that provides them.
const providers = [
  ["binutils", ["nm"]],
  ["build-essential", ["c++", "cc", "g++", "gcc"]],
  ["clang-tidy", ["clang-tidy"]],
  ["cppcheck", ["cppcheck"]],
  ["gfortran", ["gfortran"]],
  ["gnucobol", ["cobc"]],
  ["gcc-mingw-w64-x86-64", ["x86_64-w64-mingw32-gcc"]],
  ["libffi-platypus-perl", ["FFI::Platypus"]],
  ["libperl-critic-perl", ["perlcritic"]],
  ["libtest2-suite-perl", ["Test2::V0"]],
  ["octave", ["octave"]],
  ["octave-dev", ["mkoctfile"]],
  ["wine", ["wine"]],
];
const pythonPins = [
  "ruff==0.17.6",
  "pytest==9.2.0",
  "miss_hit==0.9.44",
  "maturin==1.16.0",
  "setuptools==78.1.1",
  "wheel==0.46.3",
];
const goPins = [
  "mvdan.cc/gofumpt@v0.8.0",
  "golang.org/x/tools/cmd/goimports@v0.31.0",
  "honnef.co/go/tools/cmd/staticcheck@v0.8.2",
  "github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0",
];
const jsPins = [
  "typescript@5.9.3",
  "eslint@9.39.5",
  "typescript-eslint@8.74.0",
  "prettier@3.10.1",
  "@types/node@22.20.7",
];

function setupErrors(source) {
  const commands = source
    .replace(/\\\n/g, " ")
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => !line.startsWith("#"));
  const errors = [];
  function needs(name, predicate) {
    if (!commands.some(predicate)) errors.push(name);
  }
  function hasToken(line, token) {
    return line.split(/\s+/).includes(token);
  }
  for (const [pkg] of providers) {
    needs(pkg, (line) => line.startsWith("sudo apt-get install ") && hasToken(line, pkg));
  }
  needs(
    "python3-venv",
    (line) => line.startsWith("sudo apt-get install ") && hasToken(line, "python3-venv"),
  );
  needs(
    "cpanminus",
    (line) => line.startsWith("sudo apt-get install ") && hasToken(line, "cpanminus"),
  );
  for (const pin of pythonPins) {
    needs(
      pin.split("==")[0],
      (line) => line.startsWith("python3 -m pip install ") && hasToken(line, pin),
    );
  }
  for (const pin of goPins) {
    const name = pin.split("@")[0].split("/").at(-1);
    needs(name, (line) => line === `go install ${pin}`);
  }
  for (const pin of jsPins) {
    needs(
      pin.split("@").filter(Boolean)[0],
      (line) => line.startsWith('npm install --prefix "$JS_TOOLS" ') && hasToken(line, pin),
    );
  }
  needs(
    "Perl::Tidy",
    (line) => line === 'cpanm --local-lib "$HOME/perl5" --notest Perl::Tidy@20260826',
  );
  for (const target of targets) {
    needs(target, (line) => line.startsWith("rustup target add ") && hasToken(line, target));
  }
  for (const manifest of ["Cargo.toml", "capi/Cargo.toml", "python/pyo3/Cargo.toml"]) {
    const command =
      manifest === "Cargo.toml"
        ? "cargo fetch --locked"
        : `cargo fetch --locked --manifest-path ${manifest}`;
    needs(manifest.replace("Cargo.toml", "Cargo.lock"), (line) => line === command);
  }
  return errors;
}

const setupSource = readFileSync(join(repo, ".github/workflows/gate-setup.sh"), "utf8");

test("setup covers all gate tools, modules, targets and lockfiles", () => {
  assert.deepEqual(setupErrors(setupSource), []);
  // These commands are in the Ubuntu runner image or its Rust, Node and Go setup steps.
  const image = (
    "awk basename bash cat chmod cmp cp cut diff dirname env find git grep id mkdir " +
    "mktemp nice rmdir sed sort tail tar timeout cargo go node perl podchecker prove python3 rustup " +
    "R Rscript dotnet"
  ).split(" ");
  const supplied = new Set([
    ...image,
    ...providers.flatMap(([, names]) => names),
    "gofumpt",
    "goimports",
    "golangci-lint",
    "staticcheck",
    "perltidy",
    "mh_lint",
    "mh_metric",
    "mh_style",
    "ruff",
    "tsc",
    "maturin",
    "eslint",
    "prettier",
  ]);
  const required = gate
    .match(/for tool in ([\s\S]*?); do/)[1]
    .replace(/\\/g, "")
    .trim()
    .split(/\s+/);
  required.push(...[...gate.matchAll(/^require_tool (\S+)/gm)].map((match) => match[1]));
  required.push(...[...gate.matchAll(/command -v ([a-z][a-z0-9+-]*)/g)].map((match) => match[1]));
  for (const tool of required) assert.ok(supplied.has(tool), `unmapped gate tool ${tool}`);
  const gateTargets = gate.match(/for target in ([^;]+); do/)[1].split(/\s+/);
  assert.deepEqual(gateTargets, targets, "each gate target must have setup coverage");
  for (const match of gate.matchAll(/python3 -c 'import ([a-z_, ]+)/g)) {
    for (const name of match[1].split(/,\s*/)) {
      assert.ok(
        ["os", "sys"].includes(name) || pythonPins.some((pin) => pin.startsWith(`${name}==`)),
        `unmapped Python module ${name}`,
      );
    }
  }
  for (const match of gate.matchAll(/--manifest-path ([a-z/]+Cargo\.toml)/g)) {
    assert.ok(
      setupSource.includes(`cargo fetch --locked --manifest-path ${match[1]}`),
      `unfetched lockfile for ${match[1]}`,
    );
  }
});

for (const token of [
  ...providers.map(([pkg]) => pkg),
  "python3-venv",
  "cpanminus",
  ...pythonPins,
  ...jsPins,
  ...goPins,
  "Perl::Tidy@20260826",
  ...targets,
  "cargo fetch --locked\n",
  "--manifest-path capi/Cargo.toml",
  "--manifest-path python/pyo3/Cargo.toml",
]) {
  test(`setup removal is diagnosed: ${token.trim()}`, () => {
    assert.ok(setupSource.includes(token), `setup is missing ${token.trim()}`);
    const changed = setupSource.replace(token, "removed-prerequisite");
    const errors = setupErrors(changed);
    const name =
      token.includes("Cargo.toml") || token.startsWith("cargo fetch")
        ? "Cargo.lock"
        : goPins.includes(token)
          ? token.split("@")[0].split("/").at(-1)
          : token.split(/==|@/).filter(Boolean)[0].trim();
    assert.ok(
      errors.some((error) => error.includes(name)),
      `removing ${token.trim()} must name ${name}: ${errors}`,
    );
  });
}

test("Perl formatter setup and gate use the same fixed version", () => {
  assert.match(setupSource, /Perl::Tidy@20260826/);
  assert.match(gate, /step "Perl: perltidy 20260826 -st shows no change"/);
  assert.match(gate, /Perl::Tidy::VERSION.*20260826/);
});
