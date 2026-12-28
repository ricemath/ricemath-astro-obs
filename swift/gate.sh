#!/usr/bin/env bash
# Swift package: wrapper check, tests, and the example of the page. Run from any folder.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
command -v python3 >/dev/null 2>&1 || { echo "ERROR: Swift: python3 is not installed"; exit 1; }

echo "== Swift: generated files match the C headers"
python3 -I tools/gen_swift.py --check

echo "== Swift: build the C library"
cargo build --release --offline --locked -p ricemath-astro-obs-capi
release="$PWD/target/release"
[ -f "$release/libricemath_astro_obs_capi.so" ] \
  || { echo "ERROR: Swift: the C library was not built"; exit 1; }

out="$PWD/target/swift"
mkdir -p "$out/example"
echo "== Swift: replay data"
cargo run --offline --locked -j 2 --quiet -p ricemath-astro-obs-wasm --example fixture_results -- --ozone > "$out/fixture_results.tsv"

link=(-Xlinker "-L$release" -Xlinker -rpath -Xlinker "$release")
echo "== Swift: build with warnings as errors"
swift build --package-path swift --scratch-path "$out" -Xswiftc -warnings-as-errors "${link[@]}"

echo "== Swift: tests"
swift test --package-path swift --scratch-path "$out" -Xswiftc -warnings-as-errors "${link[@]}" 2>&1 | tee "$out/test.log"
executed="$(grep -E 'Executed [0-9]+ tests?' "$out/test.log" | tail -1 | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')"
[ -n "$executed" ] && [ "$executed" -gt 0 ] \
  || { echo "ERROR: Swift: no XCTest test ran"; exit 1; }
if grep -qE "with [1-9][0-9]* failures?|error:|skipped" "$out/test.log"; then
  echo "ERROR: Swift: a test failed or was skipped"; exit 1
fi

echo "== Swift: example of the page and its output"
awk '/^## Example/ { example = 1 } example && /^```swift$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  swift/README.md > "$out/example/main.swift"
awk '/^## Example/ { example = 1 } example && /^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  swift/README.md > "$out/example.expected"
[ -s "$out/example/main.swift" ] && [ -s "$out/example.expected" ] \
  || { echo "ERROR: Swift: the page has no example or no output"; exit 1; }
diff -u "$out/example/main.swift" swift/Sources/RiceMathAstroObsExample/main.swift \
  || { echo "ERROR: Swift: the example of the page is not the example program"; exit 1; }
"$out/debug/RiceMathAstroObsExample" > "$out/example.actual"
diff -u "$out/example.expected" "$out/example.actual"
echo "Swift: PASS ($executed tests)"
