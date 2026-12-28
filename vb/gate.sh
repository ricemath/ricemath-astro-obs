#!/usr/bin/env bash
# Gate of the Visual Basic package: build, replay, error check, page names and the example of the page.
set -euo pipefail
here="${BASH_SOURCE[0]}"
case "$here" in */*) dir="${here%/*}" ;; *) dir=. ;; esac
cd "$dir/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

echo "== Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-astro-obs-capi
lib="$PWD/target/release/libricemath_astro_obs_capi.so"
test -f "$lib"

echo "== Visual Basic: replay data (the data of the C# step)"
rm -rf target/vb/nosrc
mkdir -p target/vb/nosrc target/vb/example
cargo run --offline --locked --quiet -p ricemath-astro-obs-wasm --example fixture_results -- --ozone \
  > target/vb/fixture_results.tsv

echo "== Visual Basic: restore with no package source, build with warnings as errors"
for project in vb/tests/RiceMath.AstroObs.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$PWD/target/vb/nosrc"
  dotnet build "$project" -c Release --no-restore -warnaserror
done

echo "== Visual Basic: tests"
RICEMATH_ASTRO_OBS_LIB="$lib" \
  dotnet target/vb/artifacts/bin/RiceMath.AstroObs.Vb.Tests/release/RiceMath.AstroObs.Vb.Tests.dll \
  target/vb/fixture_results.tsv tests/data/uncertain_reference.tsv vb/README.md

echo "== Visual Basic: example of the page and its output"
awk '/^```vb$/ { block = 1; next } block && /^```$/ { exit } block { print }' vb/README.md > target/vb/example/Program.vb
awk '/^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' vb/README.md > target/vb/example.expected
test -s target/vb/example/Program.vb
test -s target/vb/example.expected
cmp -s target/vb/example/Program.vb vb/example/Program.vb || { echo "Visual Basic: vb/example/Program.vb differs from the page" >&2; exit 1; }
RICEMATH_ASTRO_OBS_LIB="$lib" \
  dotnet target/vb/artifacts/bin/Example/release/Example.dll > target/vb/example.actual
diff -u target/vb/example.expected target/vb/example.actual
echo "Visual Basic: gate passed"
