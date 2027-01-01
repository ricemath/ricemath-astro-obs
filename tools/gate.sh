#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$HOME/.local/rlang/bin:$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
# Prefer the installed Ada checker before checking the prerequisites.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
# Check the whole list before returning so one run names every absent program.
require_tools() {
  local tool missing=0
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$tool" >&2
      missing=1
    fi
  done
  return "$missing"
}
require_tool() { require_tools "$@"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) return 0 ;;
  esac
  fail "MISSING TOOL: Rust target $1 (rustup target add $1)"
}

# Program, target and module failures accumulate before any check or build starts.
check_prerequisites() {
  local missing=0 target module component
  require_tools "$@" || missing=1
  if command -v rustup >/dev/null 2>&1; then
    for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
      (require_target "$target") || missing=1
    done
  fi
  if command -v perl >/dev/null 2>&1; then
    for module in FFI::Platypus Test2::V0; do
      perl -M"$module" -e1 >/dev/null 2>&1 || {
        printf 'MISSING TOOL: Perl module %s\n' "$module" >&2; missing=1;
      }
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pytest setuptools wheel; do
      python3 -c "import $module" >/dev/null 2>&1 || {
        printf 'MISSING TOOL: Python module %s\n' "$module" >&2; missing=1;
      }
    done
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for module in testthat codetools; do
      Rscript -e "quit(status = if (requireNamespace(\"$module\", quietly = TRUE)) 0L else 1L)" \
        >/dev/null 2>&1 || {
          printf 'MISSING TOOL: R package %s\n' "$module" >&2; missing=1;
        }
    done
  fi
  if command -v cargo >/dev/null 2>&1; then
    for component in fmt clippy; do
      cargo "$component" --version >/dev/null 2>&1 || {
        if [ "$component" = fmt ]; then component=rustfmt; fi
        printf 'MISSING TOOL: Rust component %s\n' "$component" >&2; missing=1;
      }
    done
  fi
  for module in @types/node typescript-eslint; do
    [ -d "$JS_TOOLS/node_modules/$module" ] || {
      printf 'MISSING TOOL: JavaScript package %s\n' "$module" >&2; missing=1;
    }
  done
  return "$missing"
}

check_prerequisites c++ cargo cc clang-tidy cobc cppcheck g++ gcc gfortran go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy \
  podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc \
  R Rscript dotnet gprbuild gprls gnatformat gnatcheck gnatprove maturin javac java javadoc jar \
  eslint prettier kotlinc php swift gofmt rustc git

cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "checked copy of ricemath-core matches its SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "NOTICE carries the licence texts of the compiled-in crates (tools/third_party_notices.py --check)"
python3 -I tools/third_party_notices.py --check

step "no tracked scratch-* folder or msg.tmp/ at the repository root"
bad_paths=$(git ls-files | grep -E '^(scratch-[^/]*|msg\.tmp)(/|$)' || true)
if [ -n "$bad_paths" ]; then
  while IFS= read -r bad; do
    printf 'gate: ERROR: tracked scratch path at the repository root: %s\n' "$bad" >&2
  done <<< "$bad_paths"
  fail "remove the tracked scratch paths named above (git rm -r)"
fi

step "no tracked scratch, build or compiled files (git ls-files, or the files of a copy without git)"
scratch_re='(^|/)\.grok-write-[^/]*$|(^|/)\.scratch[^/]*/|(^|/)obj/|^python/build/|^perl/(blib/|pm_to_blib$|MYMETA\.)|\.(orig|tmp|o|so|a|dll|exe|class|pyc)$'
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  tracked_files=$(git ls-files 2>/dev/null || true)
else
  tracked_files=$(find . -type f -not -path './target/*' -not -path './.git/*' 2>/dev/null | sed 's|^\./||' 2>/dev/null || true)
fi
bad_files=$(printf '%s\n' "$tracked_files" | grep -E "$scratch_re" || true)
if [ -n "$bad_files" ]; then
  while IFS= read -r bad; do
    printf 'gate: ERROR: tracked scratch, build or compiled file: %s\n' "$bad" >&2
  done <<< "$bad_files"
  fail "git rm the files named above (scratch, build or compiled output is never tracked)"
fi

step "install lines of the documentation name no version number"
python3 -I tools/check_install_versions.py --self-test
python3 -I tools/check_install_versions.py

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
let invalid = false;
if (existsSync(folder)) {
  for (const name of readdirSync(folder).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(`${folder}/${name}`, 'utf8').split('\n');
    for (const [index, line] of lines.entries()) {
      if (/^\s*(?:-\s*)?uses\s*:/.test(line) &&
          !/^\s*(?:-\s*)?uses: [A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[a-fA-F0-9]{40} # \S.*$/.test(line)) {
        console.error(`gate: ERROR: ${folder}/${name}:${index + 1}: action must use a full commit hash and # TAG`);
        invalid = true;
      }
    }
  }
}
if (invalid) process.exit(1);
JS

step "versions: python/pyproject.toml matches Cargo.toml"
python3 -I - <<'PY'
import sys
import tomllib
from pathlib import Path

crate = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
python = tomllib.loads(Path("python/pyproject.toml").read_text(encoding="utf-8"))["project"]["version"]
if python != crate:
    sys.exit(f"gate: ERROR: python/pyproject.toml version {python} differs from Cargo.toml version {crate}")
PY

step "release workflow: py-v* trigger, publish job, pinned actions, id-token only in publish"
python3 -I - "${WHEELS_YML:-.github/workflows/wheels.yml}" <<'PY'
import re
import sys
from pathlib import Path


def fail(message):
    print(f"gate: ERROR: wheels.yml: {message}", file=sys.stderr)
    sys.exit(1)


path = Path(sys.argv[1])
if not path.is_file():
    fail(f"{path} is missing")
text = path.read_text(encoding="utf-8")
lines = text.splitlines()

if not re.search(r'^\s*tags:\s*\["py-v\*"\]\s*$', text, re.M):
    fail('trigger must be tags ["py-v*"]')
if re.search(r'tags:\s*\[\s*"v\*"', text):
    fail('a "v*" tag trigger must not start the workflow')
if not re.search(r"^on:", text, re.M) or not re.search(r"^  workflow_dispatch:", text, re.M):
    fail("workflow_dispatch trigger is missing")

starts = [i for i, line in enumerate(lines) if re.match(r"^  publish:\s*$", line)]
if len(starts) != 1:
    fail("job publish is missing")
publish = lines[starts[0]:]
body = "\n".join(publish)
if not re.search(r"^    needs: wheels\s*$", body, re.M):
    fail("job publish must need the build job wheels")
if "refs/tags/py-v" not in body or "startsWith(github.ref, 'refs/tags/py-v')" not in body:
    fail("job publish must run only for refs/tags/py-v")
if not re.search(r"^      name: pypi\s*$", body, re.M):
    fail("job publish environment must be pypi")
if "url: https://pypi.org/p/pyrmathastroobs" not in body:
    fail("job publish environment url must be https://pypi.org/p/pyrmathastroobs")
if "pypa/gh-action-pypi-publish@" not in body or "packages-dir: dist" not in body:
    fail("job publish must publish with pypa/gh-action-pypi-publish and packages-dir dist")
if "python/pyproject.toml" not in body or "GITHUB_REF_NAME#py-v" not in body:
    fail("job publish must check the version against the tag")
if "pattern: wheels-*" not in body or "merge-multiple: true" not in body:
    fail("job publish must download the wheels-* artifacts")
if "pyrmathastroobs-" not in body:
    fail("job publish must check the file names of dist")

id_token = [i for i, line in enumerate(lines) if "id-token: write" in line]
if len(id_token) != 1 or id_token[0] <= starts[0]:
    fail("id-token: write must appear only in job publish")

for number, line in enumerate(lines, 1):
    if re.match(r"^\s*(?:-\s*)?uses\s*:", line) and not re.match(
            r"^\s*(?:-\s*)?uses: [A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*@[a-fA-F0-9]{40} # \S.*$", line):
        fail(f"line {number}: uses must be pinned to a full 40-hex commit with a version comment")
PY

step "workflows: no retired macOS runner (macos-13, macos-14)"
python3 -I - <<'PY'
import re
import sys
from pathlib import Path

# GitHub retired these runners. Use macos-15-intel (x86_64) and macos-15 (arm64).
RETIRED = re.compile(r"\bmacos-1[34]\b")


def retired_lines(name, text):
    return [f"{name}:{n}: retired macOS runner (use macos-15-intel or macos-15)"
            for n, line in enumerate(text.splitlines(), 1) if RETIRED.search(line)]


# Self-test: the check fails on a retired runner and accepts the current ones.
assert len(retired_lines("t.yml", "    runs-on: macos-13\n")) == 1
assert len(retired_lines("t.yml", "    os: macos-14\n")) == 1
assert retired_lines("t.yml", "os: macos-15-intel\nos: macos-15\nos: macos-latest\n") == []

errors = []
for path in sorted(Path(".github/workflows").glob("*.y*ml")):
    errors += retired_lines(str(path), path.read_text(encoding="utf-8"))
for error in errors:
    print(f"gate: ERROR: {error}", file=sys.stderr)
sys.exit(1 if errors else 0)
PY

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import re
import sys
from pathlib import Path


def fail(message):
    print(f"gate: ERROR: {message}", file=sys.stderr)
    sys.exit(1)


def unquote(value):
    value = value.strip()
    if len(value) >= 2 and value[0] == value[-1] and value[0] in {'"', "'"}:
        return value[1:-1]
    return value


def parse_citation(text):
    top = {}
    owner = {"orcid": [], "doi": [], "date-released": []}
    owner_re = re.compile(r"^[ \t]*-?[ \t]*(orcid|doi|date-released):\s*(.*)$")
    top_re = re.compile(r"^([A-Za-z0-9_-]+):\s*(.*)$")
    for raw in text.splitlines():
        if not raw.strip() or raw.lstrip().startswith("#"):
            continue
        owner_match = owner_re.match(raw)
        if owner_match:
            key = owner_match.group(1)
            value = owner_match.group(2).strip()
            owner[key].append(unquote(value) if value else "")
        if raw[0] not in " \t":
            top_match = top_re.match(raw)
            if top_match:
                key = top_match.group(1)
                value = top_match.group(2).strip()
                top[key] = unquote(value) if value else ""
    return top, owner


def require_empty(value, label):
    if value != "":
        fail(f"{label} must be empty")


zenodo_path = Path(".zenodo.json")
citation_path = Path("CITATION.cff")
if not zenodo_path.is_file():
    fail(".zenodo.json is missing")
if not citation_path.is_file():
    fail("CITATION.cff is missing")
try:
    zenodo = json.loads(zenodo_path.read_text(encoding="utf-8"))
except json.JSONDecodeError as exc:
    fail(f".zenodo.json is not JSON ({exc})")
if not isinstance(zenodo, dict):
    fail(".zenodo.json must be a JSON object")
try:
    citation_text = citation_path.read_text(encoding="utf-8")
except OSError as exc:
    fail(f"CITATION.cff cannot be read ({exc})")

top, owner = parse_citation(citation_text)
if top.get("cff-version") != "1.2.0":
    fail("CITATION.cff cff-version must be 1.2.0")
title = top.get("title") or ""
if title == "":
    fail("CITATION.cff title is missing")
if top.get("license") != "MIT OR Apache-2.0":
    fail('CITATION.cff license must be "MIT OR Apache-2.0"')
for key in ("orcid", "doi", "date-released"):
    for value in owner[key]:
        if value != "":
            fail(f'CITATION.cff {key} must be absent or ""')
if zenodo.get("title") != title:
    fail(".zenodo.json title must equal the CITATION.cff title")
if zenodo.get("license") != "MIT OR Apache-2.0":
    fail(".zenodo.json license must be MIT OR Apache-2.0")
require_empty(zenodo.get("doi", ""), ".zenodo.json doi")
require_empty(zenodo.get("publication_date", ""), ".zenodo.json publication_date")
creators = zenodo.get("creators", [])
if not isinstance(creators, list):
    fail(".zenodo.json creators must be a list")
for index, creator in enumerate(creators):
    if not isinstance(creator, dict):
        fail(f".zenodo.json creators[{index}] must be an object")
    require_empty(creator.get("orcid", ""), f".zenodo.json creators[{index}].orcid")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

LIMIT = 5000000
ROOT_FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# Paths outside FOLDERS that tests read; each one is in the include list of Cargo.toml.
EXTRA = (
    "spec/", "docs/guide/", "docs/metadata.toml", "docs/sverif/report.md", "tools/gate.sh",
    "tools/lint/check_fn_docs.py", "tools/lint/check_lints.py",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def fail(message):
    print(f"gate: ERROR: {message}", file=sys.stderr)
    sys.exit(1)


def allowed(path):
    if path in ROOT_FILES or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if result.returncode != 0:
    fail(f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"crates.io package: path {path} is not allowed")
for path in REQUIRED:
    if path not in paths:
        fail(f"crates.io package: required file {path} is missing")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.unlink(archive)
if size > LIMIT:
    fail(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: tests run in the unpacked package, with no python3, node or git"
python3 -I - <<'PY'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

root = os.getcwd()
target = os.path.join(root, "target", "package-test")
env = dict(os.environ)
env.pop("CARGO_TARGET_DIR", None)
# The package check models a user without repository-only programs.
env.pop("RICEMATH_REPO_TESTS", None)
# A build in an old package folder has its path in the test binaries (env!); start clean.
shutil.rmtree(target, ignore_errors=True)
for old in glob.glob(os.path.join(root, "target", "package", "ricemath-astro-obs-*.crate")):
    os.unlink(old)
# While ricemath-core 0.1.3 is not published, the checked copy stands in for it (the same
# patch as [patch.crates-io] in Cargo.toml, which cargo package does not apply).
patch = []
vendor_core = os.path.join(root, "vendor", "generated", "num-core")
if os.path.isfile(os.path.join(vendor_core, "Cargo.toml")):
    patch = ["--config", f'patch.crates-io.ricemath-core.path="{vendor_core}"']
run = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline", *patch],
    capture_output=True, text=True, check=False, env=env,
)
if run.returncode != 0:
    print(run.stdout + run.stderr)
    sys.exit("gate: ERROR: cargo package failed")
crates = glob.glob(os.path.join(root, "target", "package", "ricemath-astro-obs-*.crate"))
if len(crates) != 1:
    sys.exit(f"gate: ERROR: expected exactly one .crate file, found {len(crates)}")
work = tempfile.mkdtemp(prefix="astroobs-package-test-")
try:
    unpack = os.path.join(work, "unpacked")
    bin_dir = os.path.join(work, "bin")
    os.mkdir(unpack)
    os.mkdir(bin_dir)
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(unpack)
    folders = os.listdir(unpack)
    if len(folders) != 1:
        sys.exit("gate: ERROR: the .crate file must hold one folder")
    package_dir = os.path.join(unpack, folders[0])
    search = env.get("PATH", "")
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name, path=search)
        if found:
            os.symlink(found, os.path.join(bin_dir, name))
    for name in ("python3", "node", "git"):
        path = os.path.join(bin_dir, name)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(f'#!/bin/sh\necho "{name}: not available in the package test" >&2\nexit 127\n')
        os.chmod(path, 0o755)
    env["PATH"] = bin_dir
    env["CARGO_TARGET_DIR"] = target
    env.setdefault("HOME", os.path.expanduser("~"))
    test = subprocess.run(
        ["cargo", "test", "--offline", *patch], cwd=package_dir, env=env,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, check=False,
    )
    if test.returncode != 0:
        print(test.stdout)
        sys.exit(f"gate: ERROR: cargo test in the unpacked package failed (exit {test.returncode})")
    total = sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", test.stdout, re.M))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        sys.exit("gate: ERROR: the unpacked package ran 0 tests")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "user text: no plan row, no task name, no Row or task before a task name (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "bibliography register: tests of the check, then the check (standard-library check)"
python3 -I tests/bibliography/run.py
python3 -I tools/bibliography.py --check
python3 -I tools/gen_uncertain_rest.py --check

step "repository basics: files, one version, workflows, links, words, package (standard-library check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "exact numbers: no rounded decimal literal in the files of tools/exact_scope.txt (standard-library check)"
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "action pins"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py
step "npm workflow: publish only on tag npm-v*, manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No C files to check"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
OLD_PREFIX=$(git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/' || true)
if [ -n "$OLD_PREFIX" ]; then
  printf '%s\n' "$OLD_PREFIX"
  fail "old Python name prefix: rename to pyrmath"
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "No JavaScript files to check"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json
cargo test --offline --locked $J --example validation_report

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-astro-obs-capi
mkdir -p target/capi
step "C library: header names equal the exported symbols"
sed -n 's/.*\b\(rm_astro_\?obs_[a-z0-9_]*\)(.*/\1/p' capi/include/ricemath_astroobs.h capi/include/ricemath_astroobs_settings.h capi/include/ricemath_astro_obs_uncertain.h capi/include/ricemath_astroobs_batch.h | LC_ALL=C sort > target/capi/header-names
nm -D --defined-only target/release/libricemath_astro_obs_capi.so | awk '$3 ~ /^rm_astro_?obs_/ {print $3}' | LC_ALL=C sort > target/capi/export-names
diff -u target/capi/header-names target/capi/export-names
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_astro_obs_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: parts list and pkg-config file"
sbom_work=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-astro-obs-capi "$sbom_work/capi.cdx.json"
test -s "$sbom_work/capi.cdx.json"
mkdir -p "$sbom_work/pkg/include" "$sbom_work/pkg/lib"
cp capi/include/*.h "$sbom_work/pkg/include/"
cp target/release/libricemath_astro_obs_capi.so "$sbom_work/pkg/lib/"
python3 -I tools/c_pkg_config.py "$sbom_work/pkg" ricemath_astro_obs_capi
PKG_CONFIG_PATH="$sbom_work/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_astro_obs_capi
cc -std=c99 $(PKG_CONFIG_PATH="$sbom_work/pkg/lib/pkgconfig" pkg-config --cflags ricemath_astro_obs_capi) capi/examples/example.c $(PKG_CONFIG_PATH="$sbom_work/pkg/lib/pkgconfig" pkg-config --libs ricemath_astro_obs_capi) -o "$sbom_work/example"
LD_LIBRARY_PATH="$sbom_work/pkg/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "$sbom_work/example" > "$sbom_work/example.actual"
test -s "$sbom_work/example.actual"
step "Java: required JDK tools, release 22, strict lint and documentation"
for tool in javac java javadoc jar; do
  require_tool "$tool"
done
mkdir -p target/java/classes target/java/javadoc
step "Java: Maven workflow tag guard, action pins and no foreign workflow"
rustc --edition 2024 -D warnings --test java/tests/maven_workflow.rs -o target/java/maven-workflow-test
target/java/maven-workflow-test
javac --release 22 -Xlint:all -Werror -d target/java/classes \
  java/src/main/java/com/ricemath/astroobs/*.java java/src/test/java/com/ricemath/astroobs/*.java
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/javadoc \
  java/src/main/java/com/ricemath/astroobs/*.java
step "Java: fixture bounds, native replay, header coverage, error details and four threads"
cargo run --offline --locked $J --quiet -p ricemath-astro-obs-wasm --example fixture_results -- --ozone > target/java/fixture_results.tsv
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.astro-obs.lib="$PWD/target/release/libricemath_astro_obs_capi.so" \
  -cp target/java/classes com.ricemath.astroobs.BindingTest target/java/fixture_results.tsv
step "Java: Measured overloads and Propagate methods match the C header and the references"
python3 -I tools/gen_java_propagate.py --check
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.astro-obs.lib="$PWD/target/release/libricemath_astro_obs_capi.so" \
  -cp target/java/classes com.ricemath.astroobs.PropagateTest tests/data/uncertain_reference.tsv \
  capi/include/ricemath_astro_obs_uncertain.h
step "Java: plain calls keep their signatures, result bits and errors"
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.astro-obs.lib="$PWD/target/release/libricemath_astro_obs_capi.so" \
  -cp target/java/classes com.ricemath.astroobs.PlainCompatTest tests/data/plain_api.txt \
  docs/uncertainty-scope.md
step "Java: air mass formulas replay the reference table"
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.astro-obs.lib="$PWD/target/release/libricemath_astro_obs_capi.so" \
  -cp target/java/classes com.ricemath.astroobs.AirmassFormulasTest tests/data/airmass_formulas.tsv
step "Java: settings type and settings argument"
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.astro-obs.lib="$PWD/target/release/libricemath_astro_obs_capi.so" \
  -cp target/java/classes com.ricemath.astroobs.SettingsTest
step "Java: user page example and its output"
awk '/^```java$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  java/README.md > target/java/Example.java
awk '/^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  java/README.md > target/java/example.expected
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/classes target/java/Example.java
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.astro-obs.lib="$PWD/target/release/libricemath_astro_obs_capi.so" \
  -cp target/java/classes Example > target/java/example.actual
diff -u target/java/example.expected target/java/example.actual
step "Java: jar with the library for this platform, replay from the jar, pom.xml"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) java_platform=linux-x86_64; java_file=libricemath_astro_obs_capi.so ;;
  Linux-aarch64|Linux-arm64) java_platform=linux-aarch64; java_file=libricemath_astro_obs_capi.so ;;
  *) fail "Java jar check: unsupported build platform $(uname -s)-$(uname -m)" ;;
esac
rm -rf target/java/jar target/java/jar-test
mkdir -p "target/java/jar/native/$java_platform" target/java/jar-test
javac --release 22 -Xlint:all -Werror -d target/java/jar \
  java/src/main/java/com/ricemath/astroobs/*.java
cp "target/release/$java_file" "target/java/jar/native/$java_platform/$java_file"
jar --create --file target/java/ricemath-astro-obs.jar -C target/java/jar .
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-astro-obs.jar -d target/java/jar-test \
  java/src/test/java/com/ricemath/astroobs/*.java
env -u RICEMATH_ASTRO_OBS_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED \
  -Djava.library.path=/nonexistent \
  -cp "target/java/ricemath-astro-obs.jar:target/java/jar-test" \
  com.ricemath.astroobs.BindingTest target/java/fixture_results.tsv
python3 -I - <<'PY'
import sys
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path

ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
crate = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
def text(path):
    node = root.find(path, ns)
    return (node.text or "").strip() if node is not None else ""
errors = []
for path in ("m:groupId", "m:artifactId", "m:version", "m:name", "m:description", "m:url",
             "m:scm/m:url", "m:scm/m:connection", "m:developers/m:developer/m:name"):
    if not text(path):
        errors.append(f"pom.xml: missing {path}")
if text("m:groupId") != "com.ricemath" or text("m:artifactId") != "ricemath-astro-obs":
    errors.append("pom.xml: wrong coordinates")
if text("m:version") != crate:
    errors.append(f"pom.xml: version {text('m:version')} differs from Cargo.toml {crate}")
names = [(n.text or "") for n in root.findall("m:licenses/m:license/m:name", ns)]
if len(names) != 2 or not any("MIT" in n for n in names) or not any("Apache" in n for n in names):
    errors.append("pom.xml: licences must be MIT and Apache-2.0")
if root.find("m:dependencies", ns) is not None:
    errors.append("pom.xml: no dependency allowed")
plugins = {(n.text or "") for n in root.findall(".//m:plugin/m:artifactId", ns)}
for plugin in ("maven-source-plugin", "maven-javadoc-plugin"):
    if plugin not in plugins:
        errors.append(f"pom.xml: missing {plugin}")
for error in errors:
    print(f"gate: ERROR: {error}", file=sys.stderr)
sys.exit(1 if errors else 0)
PY

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-astro-obs-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_astro_obs_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_astro_obs_capi -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
# In the repository a missing file is a fault, not a skip.
export RICEMATH_REPO_TESTS=1
# A read-only home cache makes staticcheck, golangci-lint and go test exit 1. Keep the caches in the build tree.
mkdir -p target/tool-cache/go-build target/tool-cache/golangci-lint target/tool-cache/xdg
export GOCACHE="$PWD/target/tool-cache/go-build"
export GOLANGCI_LINT_CACHE="$PWD/target/tool-cache/golangci-lint"
GATE_XDG_CACHE_HOME="$PWD/target/tool-cache/xdg"

step "settings: answers of the Rust crate for the config cases"
mkdir -p target
cargo run --offline --locked $J --quiet -p ricemath-astro-obs-wasm --example settings_results -- tools/settings_cases/cases.tsv > target/settings_results.tsv

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for copy in go/testdata/fixtures/*; do
  name=$(basename "$copy")
  cmp -s "$copy" "tests/fixtures/$name" || fail "$copy differs from tests/fixtures/$name"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && XDG_CACHE_HOME="$GATE_XDG_CACHE_HOME" staticcheck -tags ricemath_capi ./...)
# Gates in other worktrees can run at the same time; each has its own cache, so the global lock only causes
# "parallel golangci-lint is running" failures. The lint checks are unchanged.
(cd go && XDG_CACHE_HOME="$GATE_XDG_CACHE_HOME" golangci-lint run --allow-parallel-runners --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar HEAD go > "$tmp/go.tar"
tar -xf "$tmp/go.tar" -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/astro-obs
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

ADA_OBJ="$PWD/target/ada"
tmp_ada_out="$PWD/target/ada_tests.out"
# gprls does not search the folders where the AUnit project aunit.gpr is installed.
GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
export GPR_PROJECT_PATH

step "Ada: build with warnings as errors (ada/)"
require_tool gprbuild
gprbuild -P ada/ricemath_astro_obs.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ" -p -q

step "Ada: each C function with an uncertainty form has one in ada/ (coverage test)"
python3 -I tests/test_bdd_ada_uncertain_coverage.py

step "Ada: each C function of the plain headers has a function in ada/ (coverage test)"
python3 -I tests/coverage/ada_function_coverage.py
python3 -I tests/coverage/ada_function_coverage.py --self-test

step "Ada: gnatformat --check"
require_tool gnatformat
(cd ada && gnatformat --check -P ricemath_astro_obs.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ")

step "Ada: gnatcheck with ada/gnatcheck.rules"
require_tool gnatcheck
gc_rc=0
gc_log="$PWD/target/gnatcheck.stdout"
(cd ada && gnatcheck -P ricemath_astro_obs.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ" -rules -from=gnatcheck.rules) >"$gc_log" 2>&1 || gc_rc=$?
if [ "$gc_rc" -ne 0 ]; then
  if [ -s "$ADA_OBJ/gnatcheck.out" ]; then cat "$ADA_OBJ/gnatcheck.out"; else cat "$gc_log"; fi
  fail "gnatcheck exited with $gc_rc"
fi

step "Ada: gnatprove level 2, silver, on the SPARK units"
require_tool gnatprove
(cd ada && gnatprove -P ricemath_astro_obs.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ" --level=2 --mode=silver -j2)

step "Ada: AUnit tests for Float and Long_Float"
mkdir -p "$ADA_OBJ/tests"   # gprls fails on a project whose object directory does not exist
require_tool gprbuild
if ! gprls -P ada/tests/ricemath_astro_obs_tests.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ" >/dev/null 2>&1; then fail "MISSING TOOL: AUnit (aunit.gpr is not on GPR_PROJECT_PATH)"
else
  rm -rf "$ADA_OBJ/tests"
  gprbuild -P ada/tests/ricemath_astro_obs_tests.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ" -p -q
  ada_test_out="$tmp_ada_out"
  ada_status=0
  (cd ada && "$ADA_OBJ/tests/tests") > "$ada_test_out" 2>&1 || ada_status=$?
  cat "$ada_test_out"
  if [ "$ada_status" -ne 0 ]; then fail "Ada AUnit tests failed (exit status $ada_status)"; fi
  grep -E "Total Tests Run" "$ada_test_out" || fail "Ada AUnit output has no count of tests run"
fi

step "Ada: settings and config text equal the Rust answers"
require_tool gprbuild
gprbuild -P ada/tests/settings_check.gpr -XRICEMATH_ADA_OBJ="$ADA_OBJ" -p -q
"$ADA_OBJ/settings_check/settings_check" tools/settings_cases/cases.tsv target/settings_results.tsv

step "Ada: no 'Epsilon attribute in ada/ (use 'Model_Epsilon, the machine epsilon)"
ada_epsilon_hits=$(grep -rn -- "'Epsilon" ada/ || true)
if [ -n "$ada_epsilon_hits" ]; then
  printf '%s\n' "$ada_epsilon_hits" >&2
  fail "ada/ uses the 'Epsilon attribute (file:line above); use 'Model_Epsilon"
fi

step "Fortran: build and run every test of fortran/ against the C library (gfortran, -Wall -Wextra -Werror)"
bash fortran/tools/run_tests.sh target/release tests/data

step "Fortran and XLL: every function of the C header is in the Fortran module and in the XLL list"
cargo test --offline --locked $J --test fortran_xll_coverage

step "COBOL: build and run every test of cobol/ against the C library (cobc 3 or later)"
cobc_major=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\.[0-9].*/\1/p')
[ "${cobc_major:-0}" -ge 3 ] || fail "required cobc is GnuCOBOL 3 or later"
python3 -I cobol/tools/gen_cobol.py --check
python3 -I fortran/tools/gen_fortran.py --check
bash cobol/tools/run_tests.sh target/release tests/data tests/fixtures

step "COBOL: every function with an uncertainty form in capi/include/ has a -U entry; the user page examples run"
cargo test --offline --locked $J --test cobol_uncertain_coverage

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-astro-obs-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_astro_obs_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs target/wasm/ricemath_astro_obs_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-astro-obs-wasm --example fixture_results -- --ozone > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_astro_obs_wasm.wasm target/wasm/fixture_results.tsv
node --test wasm/tests/readme.mjs
node wasm/tests/measured.mjs target/wasm/ricemath_astro_obs_wasm.wasm tests/data/uncertain_reference.tsv
node wasm/tests/spectrum.mjs target/wasm/ricemath_astro_obs_wasm.wasm tests/data/spectrum.tsv
cargo run --offline --locked $J --quiet -p ricemath-astro-obs-wasm --example settings_results -- tools/settings_cases/cases.tsv > target/wasm/settings_results.tsv
node wasm/tests/settings.mjs target/wasm/ricemath_astro_obs_wasm.wasm tools/settings_cases/cases.tsv target/wasm/settings_results.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
node wasm/js/example.mjs target/wasm/ricemath_astro_obs_wasm.wasm > target/wasm/example.actual
diff -u target/wasm/example.expected target/wasm/example.actual

perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort; }

step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  rc=0
  out=$(podchecker -warnings -warnings "$f" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || printf '%s\n' "$out" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then
    printf '%s\n' "$out"
    exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perlcritic --profile perl/.perlcriticrc $(perl_files)
if grep -nE '##[[:space:]]*no critic' $(perl_files) | grep -vE '## no critic \([A-Za-z:]+\) -- .+'; then
  echo "a ## no critic line needs a named policy and ' -- ' reason"
  exit 1
fi

step "Perl: perltidy 20260826 -st shows no change"
perl -MPerl::Tidy -e 'exit($Perl::Tidy::VERSION eq "20260826" ? 0 : 1)' \
  || fail "required Perl::Tidy version is 20260826"
for f in $(perl_files); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-astro-obs-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-astro-obs-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_ASTRO_OBS_LIB="$PWD/target/release/libricemath_astro_obs_capi.so" RICEMATH_ASTRO_OBS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "R: generated files are current, package installs, testthat passes (r/)"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -I r/tools/gen_wrappers.py
git diff --exit-code -- r/src/wrappers.c r/R/functions.R r/NAMESPACE r/man/ricemathastroobs.Rd \
  || fail "r/ generated files differ from the output of r/tools/gen_wrappers.py"
cargo build --offline --locked $J --release -p ricemath-astro-obs-capi
r_work=$(mktemp -d "$PWD/target/r-XXXXXX")
mkdir -p "$r_work/lib" "$r_work/tree" target/perl
cargo run --offline --locked $J --quiet -p ricemath-astro-obs-wasm --example fixture_results > target/perl/fixture_results.tsv
# The copy keeps r/ and capi/ side by side, so ../../capi/include in r/src/Makevars resolves.
cp -R r "$r_work/tree/r"
cp -R capi "$r_work/tree/capi"
RICEMATH_ASTRO_OBS_LIBDIR="$PWD/target/release" R CMD INSTALL --library="$r_work/lib" "$r_work/tree/r"
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" R_LIBS="$r_work/lib" \
  RICEMATH_ASTRO_OBS_RESULTS="$PWD/target/perl/fixture_results.tsv" \
  Rscript -e 'library(testthat); library(ricemathastroobs); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'

step "Perl: standalone CPAN tarball outside the repository"
python3 -I - <<'PYTHON'
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

root = Path.cwd()
library = next((root / "target/release" / name for name in (
    "libricemath_astro_obs_capi.so", "libricemath_astro_obs_capi.dylib",
    "ricemath_astro_obs_capi.dll", "libricemath_astro_obs_capi.dll",
) if (root / "target/release" / name).is_file()), None)
if library is None:
    raise SystemExit("standalone Perl test requires the built C library")
env = {key: value for key, value in os.environ.items()
       if not (key.startswith("RICEMATH_") and key.endswith("_RESULTS"))}
env["RICEMATH_ASTRO_OBS_LIB"] = str(library)
with tempfile.TemporaryDirectory(prefix="astroobs-cpan-build-") as build:
    source = Path(build) / "perl"
    shutil.copytree(root / "perl", source)
    for command in (["perl", "Makefile.PL"], ["make", "distcheck"], ["make", "dist"]):
        subprocess.run(command, cwd=source, env=env, check=True)
    archive = source / "Math-RiceMath-AstroObs-v0.1.2.tar.gz"
    with tempfile.TemporaryDirectory(prefix="astroobs-cpan-test-") as unpack:
        with tarfile.open(archive) as package:
            package.extractall(unpack, filter="data")
        distribution = Path(unpack) / "Math-RiceMath-AstroObs-v0.1.2"
        subprocess.run(["perl", "Makefile.PL"], cwd=distribution, env=env, check=True)
        subprocess.run(["make", "test"], cwd=distribution, env=env, check=True)
PYTHON

step "Python bindings: lint and format"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python bindings: pytest against Rust core bits"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-astro-obs-wasm --example fixture_results -- --ozone > target/python/fixture_results.tsv
PYTHONPATH="$PWD/python" RICEMATH_ASTRO_OBS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q python/tests

step "Python: licence files for the wheel are copies of the root files"
mkdir -p python/licenses && cp LICENSE-MIT LICENSE-APACHE NOTICE python/licenses/

step "Python: wheel build (maturin, pyo3 abi3), install and replay"
rm -rf target/wheels target/wheel-venv target/wheel-run target/python-build
# maturin builds pyrmathastroobs._native_pyo3 from python/pyo3 and packs it with the ctypes layer.
command -v maturin >/dev/null 2>&1 || fail "MISSING TOOL: maturin"
(cd python && maturin build --quiet --release --locked --offline --manifest-path pyo3/Cargo.toml --compatibility linux \
  --interpreter python3 --target-dir ../target/pyo3 --out ../target/wheels)
WHEEL=$(python3 -I - <<'PY'
import sys
import zipfile
from pathlib import Path

wheels = sorted(Path("target/wheels").glob("pyrmathastroobs-*.whl"))
if len(wheels) != 1:
    sys.exit(f"gate: ERROR: expected one pyrmathastroobs wheel, found {[w.name for w in wheels]}")
name = wheels[0].name
if not name.startswith("pyrmathastroobs-0.1.2-cp311-abi3-"):
    sys.exit(f"gate: ERROR: wheel {name} is not pyrmathastroobs-0.1.2-cp311-abi3-<platform>")
members = zipfile.ZipFile(wheels[0]).namelist()
if "pyrmathastroobs/_native_pyo3.abi3.so" not in members or "pyrmathastroobs/_native.py" not in members:
    sys.exit(f"gate: ERROR: wheel {name} lacks the pyo3 module or the ctypes layer")
print(wheels[0])
PY
)
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$WHEEL"
mkdir -p target/wheel-run
# The replay runs through the installed pyo3 module: RICEMATH_ASTRO_OBS_EXPECT_BACKEND makes the
# replay test fail if the package fell back to ctypes.
(cd target/wheel-run && env -u RICEMATH_ASTRO_OBS_LIB -u PYTHONPATH \
  RICEMATH_ASTRO_OBS_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
  RICEMATH_ASTRO_OBS_WHEEL="$OLDPWD/$WHEEL" RICEMATH_ASTRO_OBS_EXPECT_BACKEND=pyo3 \
  timeout 60 "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --durations=0 \
  --rootdir . "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py" \
  "$OLDPWD/python/tests/test_assistant.py")

step "Python: source package (content, install with no built C library, free-threaded check)"
python3 -I tools/gen_keep.py --check
rm -rf target/sdist
python3 -I tools/check_sdist_build.py
bash tools/python/build_sdist.sh target/sdist
python3 -I - target/sdist <<'PY'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("pyrmathastroobs-*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"gate: ERROR: expected one source package, found {[a.name for a in archives]}")
with tarfile.open(archives[0]) as tar:
    names = [n.split("/", 1)[1] for n in tar.getnames() if "/" in n]
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    sys.exit(f"gate: ERROR: source package holds built files: {bad[:5]}")
for want in ("Cargo.toml", "Cargo.lock", "LICENSE-APACHE", "LICENSE-MIT", "NOTICE", "src/lib.rs", "capi/src/lib.rs",
             "capi/Cargo.toml", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs", "python/pyo3/Cargo.toml"):
    if want not in names:
        sys.exit(f"gate: ERROR: source package lacks {want}")
for prefix in ("src/", "capi/src/", "python/pyo3/src/"):
    if not any(n.startswith(prefix) and n.endswith(".rs") for n in names):
        sys.exit(f"gate: ERROR: source package has no Rust file under {prefix}")
if any("/_lib/" in f"/{n}" for n in names):
    sys.exit("gate: ERROR: source package holds _lib/")
PY
timeout 120 bash tools/python/sdist_install_check.sh target/sdist target/python/fixture_results.tsv
(cd python/pyo3 && cargo check --offline --locked --quiet --no-default-features --features free-threaded --target-dir ../../target/pyo3)

step "Python: pyo3 module and error parity"
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --all-targets -- -D warnings
rm -rf target/python-pyo3
mkdir -p target/python-pyo3
cp target/pyo3/release/lib_native_pyo3.so target/python-pyo3/_native_pyo3.abi3.so
PYTHONPATH="$PWD/python" RICEMATH_ASTRO_OBS_PYO3_DIR="$PWD/target/python-pyo3" \
  timeout 60 python3 -m pytest -q -p no:cacheprovider --durations=0 python/tests/test_bdd_pyo3_errors.py python/tests/test_bdd_pyo3_parity.py

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
for t in mh_style mh_lint mh_metric; do
  # Only mh_metric supports --ci; style and lint already fail on findings.
  # --single skips the shared-memory worker pool. That pool cannot start when
  # /dev/shm is not writable, and the findings are the same in one process.
  if [ "$t" = mh_metric ]; then "$t" --single --ci matlab; else "$t" --single matlab; fi
done
if grep -rnE 'mh:ignore_style([^-]|-[^-]|$)|mh:ignore_style *--? *$|pragma Justify *\( *[a-z_]+ *, *"[^"]*" *\)|pragma Justify *\( *[a-z_]+ *, *"[^"]*" *, *"" *\)' matlab --include='*.m'; then
  echo "a lint exception needs a reason"; exit 1
fi

step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $(mkoctfile -p OCTINCLUDEDIR)"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla $M_INC -c matlab/src/mex_core.c -o /dev/null
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla $M_INC -c matlab/src/mex_settings.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC
# cppcheck needs -I: it interprets -isystem as -i system and scans the next directory.
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-astro-obs-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -O2 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_astro_obs_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_astroobs_mex.mex
CFLAGS="-std=c99 -O2 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include matlab/src/mex_settings.c target/release/libricemath_astro_obs_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_astroobs_settings_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-astro-obs-wasm --example fixture_results -- --ozone > target/matlab/fixture_results.tsv
RICEMATH_ASTRO_OBS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ ! -f excel/tools/addin.mjs ]; then echo "No excel/tools/addin.mjs to check"
else node excel/tools/addin.mjs functions-json --check; fi

step "Excel: tsc --strict --noEmit"
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "MISSING TOOL: JavaScript package @types/node"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
require_tool eslint
require_tool prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "MISSING TOOL: JavaScript package typescript-eslint"
if grep -rn 'eslint-disable' excel --include='*.ts' --include='*.mjs' --include='*.js' | grep -vE ':[[:space:]]*// eslint-disable-next-line [@a-zA-Z0-9_/-]+(, [@a-zA-Z0-9_/-]+)* -- [^[:space:]].*$'; then
  echo "an eslint-disable comment needs a named rule and ' -- ' reason"; exit 1
fi
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ ! -f excel/manifest.xml ]; then echo "No excel/manifest.xml to check"
else node excel/tools/addin.mjs check-manifest; fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_ASTRO_OBS_WASM="$PWD/target/wasm/ricemath_astro_obs_wasm.wasm" RICEMATH_ASTRO_OBS_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ ! -f excel/tools/addin.mjs ]; then echo "No excel/tools/addin.mjs to check"
else node excel/tools/addin.mjs build target/excel/dist; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-astro-obs-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
native_output=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-astro-obs-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1) || { printf '%s\n' "$native_output"; exit 1; }
NATIVE=$(printf '%s\n' "$native_output" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_astro_obs_capi.a"
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_astroobs.xll
$XLL_CC $XLL_FLAGS -Wl,--export-all-symbols excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$(dirname "$($XLL_CC -print-file-name=libmingw32.a)")/../include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-astro-obs-wasm --example fixture_results -- --ozone > target/xll/fixture_results.tsv
# wineserver stores its socket in /run/user/$uid/wine. When that directory cannot
# be created, map it into the build tree. A writable host uses the system directory.
wine_parent="/run/user/$(id -u)/wine"
if [ ! -e "$wine_parent" ]; then
  mkdir -p "$wine_parent"
  python3 -c 'import os,sys; os.chmod(sys.argv[1], 0o700)' "$wine_parent"
fi
if mkdir -p "$wine_parent" 2>/dev/null && mkdir "$wine_parent/gate-probe" 2>/dev/null; then
  rmdir "$wine_parent/gate-probe"
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_astroobs.xll target/xll/fixture_results.tsv tests/fixtures
else
  wine_to="$PWD/target/xll/run"
  mkdir -p "$wine_to"
  python3 -c 'import os,sys; os.chmod(sys.argv[1], 0o700)' "$wine_to"
  cat > target/xll/winepath.c <<'EOF'
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/un.h>
#include <unistd.h>
static const char *from_path(void) {
    const char *v = getenv("WINE_PATH_FROM");
    return v != NULL ? v : "";
}
static const char *to_path(void) {
    const char *v = getenv("WINE_PATH_TO");
    return v != NULL ? v : "";
}
static const char *map_path(const char *in, char *buf, size_t n) {
    const char *from = from_path();
    size_t flen = strlen(from);
    if (in == NULL || flen == 0 || strncmp(in, from, flen) != 0) return in;
    if (in[flen] != '\0' && in[flen] != '/') return in;
    if ((size_t)snprintf(buf, n, "%s%s", to_path(), in + flen) >= n) return in;
    return buf;
}
static int map_unix(const struct sockaddr *addr, socklen_t len, struct sockaddr_un *out, socklen_t *outlen) {
    char path[sizeof out->sun_path + 1], mapped[sizeof out->sun_path];
    size_t max;
    if (addr == NULL || addr->sa_family != AF_UNIX || len <= offsetof(struct sockaddr_un, sun_path)) return 0;
    max = len - offsetof(struct sockaddr_un, sun_path);
    if (max > sizeof out->sun_path) max = sizeof out->sun_path;
    memcpy(path, ((const struct sockaddr_un *)addr)->sun_path, max);
    path[max] = '\0';
    if (path[0] == '\0' || map_path(path, mapped, sizeof mapped) == path) return 0;
    memset(out, 0, sizeof *out);
    out->sun_family = AF_UNIX;
    snprintf(out->sun_path, sizeof out->sun_path, "%s", mapped);
    *outlen = (socklen_t)(offsetof(struct sockaddr_un, sun_path) + strlen(out->sun_path) + 1);
    return 1;
}
int mkdir(const char *path, mode_t mode) {
    static int (*real)(const char *, mode_t);
    char buf[512];
    if (real == NULL) real = dlsym(RTLD_NEXT, "mkdir");
    return real(map_path(path, buf, sizeof buf), mode);
}
int chdir(const char *path) {
    static int (*real)(const char *);
    char buf[512];
    if (real == NULL) real = dlsym(RTLD_NEXT, "chdir");
    return real(map_path(path, buf, sizeof buf));
}
int open(const char *path, int flags, ...) {
    static int (*real)(const char *, int, ...);
    char buf[512];
    mode_t mode = 0;
    if (flags & O_CREAT) {
        va_list ap;
        va_start(ap, flags);
        mode = (mode_t)va_arg(ap, int);
        va_end(ap);
    }
    if (real == NULL) real = dlsym(RTLD_NEXT, "open");
    return real(map_path(path, buf, sizeof buf), flags, mode);
}
int stat(const char *path, struct stat *st) {
    static int (*real)(const char *, struct stat *);
    char buf[512];
    if (real == NULL) real = dlsym(RTLD_NEXT, "stat");
    return real(map_path(path, buf, sizeof buf), st);
}
int lstat(const char *path, struct stat *st) {
    static int (*real)(const char *, struct stat *);
    char buf[512];
    if (real == NULL) real = dlsym(RTLD_NEXT, "lstat");
    return real(map_path(path, buf, sizeof buf), st);
}
int chmod(const char *path, mode_t mode) {
    static int (*real)(const char *, mode_t);
    char buf[512];
    if (real == NULL) real = dlsym(RTLD_NEXT, "chmod");
    return real(map_path(path, buf, sizeof buf), mode);
}
int bind(int fd, const struct sockaddr *addr, socklen_t len) {
    static int (*real)(int, const struct sockaddr *, socklen_t);
    struct sockaddr_un mapped;
    socklen_t mapped_len = 0;
    if (real == NULL) real = dlsym(RTLD_NEXT, "bind");
    if (map_unix(addr, len, &mapped, &mapped_len)) return real(fd, (struct sockaddr *)&mapped, mapped_len);
    return real(fd, addr, len);
}
int connect(int fd, const struct sockaddr *addr, socklen_t len) {
    static int (*real)(int, const struct sockaddr *, socklen_t);
    struct sockaddr_un mapped;
    socklen_t mapped_len = 0;
    if (real == NULL) real = dlsym(RTLD_NEXT, "connect");
    if (map_unix(addr, len, &mapped, &mapped_len)) return real(fd, (struct sockaddr *)&mapped, mapped_len);
    return real(fd, addr, len);
}
EOF
  gcc -shared -fPIC -O2 -o target/xll/winepath.so target/xll/winepath.c
  LD_PRELOAD="$PWD/target/xll/winepath.so" WINE_PATH_FROM="$wine_parent" WINE_PATH_TO="$wine_to" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_astroobs.xll target/xll/fixture_results.tsv tests/fixtures
fi

step "C#: tool dotnet checked at the start"
step "C#: restore with no package source, build with warnings as errors, format check"
rm -rf target/csharp/no-packages
mkdir -p target/csharp/no-packages target/csharp/example
dotnet restore csharp/tests/RiceMath.AstroObs.Tests.csproj --artifacts-path target/csharp -p:RestoreSources="$PWD/target/csharp/no-packages"
dotnet build csharp/tests/RiceMath.AstroObs.Tests.csproj --no-restore --artifacts-path target/csharp -warnaserror
dotnet format csharp/tests/RiceMath.AstroObs.Tests.csproj --verify-no-changes --no-restore
step "C#: fixture replay, native replay, header coverage, error details and four threads"
cargo run --offline --locked $J --quiet -p ricemath-astro-obs-wasm --example fixture_results -- --ozone > target/csharp/fixture_results.tsv
RICEMATH_ASTRO_OBS_LIB="$PWD/target/release/libricemath_astro_obs_capi.so" \
  dotnet target/csharp/bin/RiceMath.AstroObs.Tests/debug/RiceMath.AstroObs.Tests.dll target/csharp/fixture_results.tsv
step "C#: user page example and its output"
awk '/^```csharp$/ { block = 1; next } block && /^```$/ { exit } block { print }' csharp/README.md > target/csharp/example/Program.cs
awk '/^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' csharp/README.md > target/csharp/example.expected
printf '%s\n' '<Project Sdk="Microsoft.NET.Sdk">' '  <PropertyGroup>' '    <OutputType>Exe</OutputType>' \
  '    <TargetFramework>net10.0</TargetFramework>' '    <Nullable>enable</Nullable>' '    <ImplicitUsings>enable</ImplicitUsings>' \
  '  </PropertyGroup>' '  <ItemGroup>' '    <ProjectReference Include="../../../csharp/src/RiceMath.AstroObs.csproj" />' \
  '  </ItemGroup>' '</Project>' > target/csharp/example/Example.csproj
dotnet build target/csharp/example/Example.csproj --artifacts-path target/csharp/example-out -p:RestoreSources="$PWD/target/csharp/no-packages" -warnaserror
RICEMATH_ASTRO_OBS_LIB="$PWD/target/release/libricemath_astro_obs_capi.so" \
  dotnet target/csharp/example-out/bin/Example/debug/Example.dll > target/csharp/example.actual
diff -u target/csharp/example.expected target/csharp/example.actual
step "C#: measured example and its output; generated overloads are current"
python3 -I tools/gen_csharp_propagate.py --check
awk '/^```csharp uncertain$/ { block = 1; next } block && /^```$/ { exit } block { print }' csharp/README.md > target/csharp/example/Program.cs
awk '/^```text uncertain$/ { block = 1; next } block && /^```$/ { exit } block { print }' csharp/README.md > target/csharp/example.expected
dotnet build target/csharp/example/Example.csproj --artifacts-path target/csharp/example-out -p:RestoreSources="$PWD/target/csharp/no-packages" -warnaserror
RICEMATH_ASTRO_OBS_LIB="$PWD/target/release/libricemath_astro_obs_capi.so" \
  dotnet target/csharp/example-out/bin/Example/debug/Example.dll > target/csharp/example.actual
diff -u target/csharp/example.expected target/csharp/example.actual
step "C#: nuget.yml publishes only on a v tag, pins each action, names no workflow of another repository"
python3 -I - <<'PY'
import re
import sys
from pathlib import Path

text = Path(".github/workflows/nuget.yml").read_text(encoding="utf-8")
bad = []
for want in ("tags: ['v*']", "workflow_dispatch:", "name: nuget-package", "bash csharp/pack.sh"):
    if want not in text:
        bad.append(f"missing {want}")
for banned in ("nuget push", "environment:", "NUGET_API_KEY", "id-token", "secrets."):
    if banned in text:
        bad.append(f"has {banned}")
for line in text.splitlines():
    if re.match(r"\s*(-\s*)?uses\s*:", line):
        spec = line.split("uses:", 1)[1].strip()
        if not re.match(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}( #.*)?$", spec):
            bad.append(f"action without a full commit id: {line.strip()}")
        if spec.startswith("ricemath/") or ".github/workflows" in spec:
            bad.append(f"workflow of another repository: {line.strip()}")
if bad:
    sys.exit("gate: ERROR: nuget.yml: " + "; ".join(bad))
PY
step "C#: NuGet package for this platform, checks, replay against the package only (csharp/pack.sh)"
bash csharp/pack.sh
python3 -I csharp/check_package.py "target/csharp/pkg/RiceMath.AstroObs.$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1).nupkg" "$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)" linux-x64

step "built wheel and npm package carry LICENSE-MIT, LICENSE-APACHE and NOTICE equal to the root files"
python3 -I - <<'PY'
import sys
import zipfile
from pathlib import Path

root = Path(".")
names = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
bad = []
for wheel in sorted(Path("target/wheels").glob("*.whl")):
    with zipfile.ZipFile(wheel) as archive:
        for name in names:
            members = [m for m in archive.namelist() if m.endswith("/licenses/" + name) or m.endswith("/" + name)]
            if not members:
                bad.append(f"{wheel.name}: no {name}")
                continue
            if any(archive.read(member) != (root / name).read_bytes() for member in members):
                bad.append(f"{wheel.name}: {name} differs from the root file")
for name in names:
    copy = Path("wasm/js") / name
    if copy.exists() and copy.read_bytes() != (root / name).read_bytes():
        bad.append(f"wasm/js/{name} differs from the root file")
if bad:
    sys.exit("gate: ERROR: " + "; ".join(bad))
PY
# The C archive and the npm package copy the same licence files (static check of their scripts).
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  grep -q "$f" .github/workflows/c-release.yml || fail "c-release.yml does not copy $f into the C archive"
  grep -q "$f" wasm/build-npm.sh || fail "wasm/build-npm.sh does not copy $f into the npm package"
  grep -q "\"$f\"" wasm/js/package.json || fail "wasm/js/package.json does not list $f in files"
done

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages match docs/pages/functions.md (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
printf '\nGATE GREEN\n'
