#!/usr/bin/env bash
# Gate of the PHP package: generated files, syntax, replay, coverage, errors, loader and page.
set -euo pipefail
here="${BASH_SOURCE[0]}"
case "$here" in */*) dir="${here%/*}" ;; *) dir=. ;; esac
cd "$dir/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

echo "== PHP: version and FFI extension"
if ! php -r 'exit(version_compare(PHP_VERSION, "8.2.0", ">=") ? 0 : 1);'; then
  echo "PHP: PHP $(php -r 'echo PHP_VERSION;') is older than 8.2" >&2
  exit 1
fi
if ! php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
  echo "PHP: the ffi extension is not loaded" >&2
  exit 1
fi

echo "== PHP: generated files are up to date"
python3 -I tools/gen_php.py --check

echo "== PHP: build the C library"
cargo build --release --offline --locked -p ricemath-astro-obs-capi
lib="$PWD/target/release/libricemath_astro_obs_capi.so"
test -f "$lib"

echo "== PHP: replay data (the data of the Java step)"
mkdir -p target/php
cargo run --offline --locked --quiet -p ricemath-astro-obs-wasm --example fixture_results -- --ozone \
  > target/php/fixture_results.tsv

echo "== PHP: syntax of each file"
while IFS= read -r file; do
  php -l "$file" >/dev/null
done < <(find php/src php/tests -name '*.php' | LC_ALL=C sort)

echo "== PHP: tests and the example of the page"
export RICEMATH_ASTRO_OBS_LIB="$lib"
for test in coverage replay errors loader page; do
  if [ "$test" = replay ]; then
    php -d ffi.enable=1 -d error_reporting=-1 php/tests/replay.php target/php/fixture_results.tsv
  else
    php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php"
  fi
done
echo "PHP: gate passed"
