#!/usr/bin/env bash
# Build and run every COBOL test against the C library.
# Usage: cobol/tools/run_tests.sh <folder of libricemath_astro_obs_capi> <folder of tests/data> <folder of tests/fixtures>
# A missing cobc is an error. Run offline.
set -euo pipefail
command -v cobc >/dev/null 2>&1 || { echo "MISSING TOOL: cobc" >&2; exit 1; }
# The C compiler that cobc calls must find the GnuCOBOL runtime headers (libcob.h, gmp.h): use the
# system compiler when the caller did not choose one.
if [ -z "${COB_CC:-}" ] && [ -x /usr/bin/gcc ]; then export COB_CC=/usr/bin/gcc; fi
libdir=$(cd "$1" && pwd)
data=$(cd "$2" && pwd)
fixtures=$(cd "$3" && pwd)
cd "$(dirname "$0")/../.."
out=target/cobol_tests
mkdir -p "$out"
build() { # build <name> <sources...>
  local name=$1
  shift
  cobc -x -free -Wall -I cobol/copy -o "$out/$name" "$@" \
    -L "$libdir" -l ricemath_astro_obs_capi -Q "-Wl,-rpath,$libdir"
}
for bits in 64 32; do
  build "replay$bits" "cobol/tests/replay$bits.cob" "cobol/src/RMCALL$bits.cob"
  build "ozone$bits" "cobol/tests/ozone$bits.cob" "cobol/src/RMCALL$bits.cob"
done
build uncertain64 cobol/tests/uncertain_conformance.cob cobol/src/RMUNC64.cob cobol/src/RMCALL64.cob
build note_example cobol/tests/note_example.cob cobol/src/RMUNC64.cob
for f in "$fixtures"/*.tsv; do
  case $f in *_f32.tsv) bin=replay32 ;; *) bin=replay64 ;; esac
  "$out/$bin" "$f"
done
"$out/ozone64" "$data/ozone.tsv"
"$out/ozone32" "$data/ozone_f32.tsv"
"$out/uncertain64" "$data/uncertain_reference.tsv" | tee "$out/uncertain.out"
grep -q "CONFORMANCE OK" "$out/uncertain.out"
"$out/note_example" | tee "$out/note.out"
grep -q "NOTE EXAMPLE OK" "$out/note.out"
build dust_spectrum cobol/tests/dust_spectrum.cob cobol/src/RMCALL64.cob
"$out/dust_spectrum" "$data/spectrum.tsv" | tee "$out/dust_spectrum.out"
grep -q "DUST SPECTRUM OK" "$out/dust_spectrum.out"
build page_dust cobol/tests/page_dust.cob cobol/src/RMCALL64.cob
"$out/page_dust" | tee "$out/page_dust.out"
grep -q "PAGE DUST OK" "$out/page_dust.out"
# Config inputs and answers use the existing cross-language Rust oracle.
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-astro-obs-wasm \
  --example settings_results -- tools/settings_cases/cases.tsv > "$out/settings_results.tsv"
build settings cobol/tests/settings.cob
"$out/settings" tools/settings_cases/cases.tsv "$out/settings_results.tsv"
