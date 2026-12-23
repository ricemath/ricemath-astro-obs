#!/bin/sh
# Build the COBOL test programs into target/cobol. Run from the repository root.
# cobc 3.x (GnuCOBOL) and the C library (target/release/libricemath_astro_obs_capi) are needed.
set -eu
out=target/cobol
mkdir -p "$out"
for bits in 64 32; do
  cobc -x -free -I cobol/copy -o "$out/replay$bits" "cobol/tests/replay$bits.cob" "cobol/src/RMCALL$bits.cob" \
    -L target/release -l ricemath_astro_obs_capi
done
for bits in 64 32; do
  cobc -x -free -I cobol/copy -o "$out/ozone$bits" "cobol/tests/ozone$bits.cob" "cobol/src/RMCALL$bits.cob" \
    -L target/release -l ricemath_astro_obs_capi
done
