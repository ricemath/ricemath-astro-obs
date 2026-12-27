#!/usr/bin/env bash
# Kotlin package: wrapper check, tests, and the example of the page. Run from any folder.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java python3; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: Kotlin: $tool is not installed"; exit 1; }
done
kotlin_home="$(dirname "$(readlink -f "$(command -v kotlinc)")")/.."
stdlib="$kotlin_home/lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "ERROR: Kotlin: kotlin-stdlib.jar is not in $kotlin_home/lib"; exit 1; }

echo "== Kotlin: generated files match the Java sources and the C headers"
python3 -I tools/gen_kotlin.py --check

echo "== Kotlin: build the C library"
cargo build --release --offline --locked -p ricemath-astro-obs-capi
lib="$PWD/target/release/libricemath_astro_obs_capi.so"
[ -f "$lib" ] || { echo "ERROR: Kotlin: $lib was not built"; exit 1; }

out=target/kotlin
mkdir -p "$out/java" "$out/classes" "$out/test" "$out/example"
echo "== Kotlin: replay data"
cargo run --offline --locked -j 2 --quiet -p ricemath-astro-obs-wasm --example fixture_results -- --ozone > "$out/fixture_results.tsv"

echo "== Kotlin: compile Java sources and the Kotlin package"
javac --release 22 -d "$out/java" java/src/main/java/com/ricemath/astroobs/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  kotlin/src/main/kotlin/com/ricemath/astroobs/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/test" \
  kotlin/src/test/kotlin/TestMain.kt

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.astro-obs.lib="$lib" \
    -cp "$out/java:$out/classes:$stdlib:$1" "${@:2}"
}
for name in coverage errors page; do
  echo "== Kotlin: test $name"
  run "$out/test" TestMainKt "$name"
done
echo "== Kotlin: test replay"
run "$out/test" TestMainKt replay "$out/fixture_results.tsv" tests/data/airmass_formulas.tsv \
  tests/data/uncertain_reference.tsv

echo "== Kotlin: example of the page and its output"
awk '/^```kotlin$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  kotlin/README.md > "$out/example/Example.kt"
awk '/^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  kotlin/README.md > "$out/example.expected"
[ -s "$out/example/Example.kt" ] && [ -s "$out/example.expected" ] \
  || { echo "ERROR: Kotlin: the page has no example or no output"; exit 1; }
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example" "$out/example/Example.kt"
run "$out/example" ExampleKt > "$out/example.actual"
diff -u "$out/example.expected" "$out/example.actual"
echo "Kotlin: PASS"
