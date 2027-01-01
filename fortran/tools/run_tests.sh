#!/usr/bin/env bash
# Build and run every Fortran test against the C library.
# Usage: fortran/tools/run_tests.sh <folder of libricemath_astro_obs_capi> <folder of tests/data>
# A missing gfortran is an error. Run offline.
set -euo pipefail
command -v gfortran >/dev/null 2>&1 || { echo "MISSING TOOL: gfortran" >&2; exit 1; }
libdir=$(cd "$1" && pwd)
data=$(cd "$2" && pwd)
cd "$(dirname "$0")/../.."
work=target/fortran_tests
mkdir -p "$work"
link=(-L"$libdir" -lricemath_astro_obs_capi "-Wl,-rpath,$libdir")
flags=(-Wall -Wextra -Werror "-J$work")
src=fortran/src/ricemath_astro_obs.f90
gfortran "${flags[@]}" "$src" fortran/test/replay_dispatch.f90 fortran/test/ozone_replay.f90 \
  "${link[@]}" -o "$work/ozone_replay"
"$work/ozone_replay" "$data"
gfortran "${flags[@]}" "$src" fortran/test/replay_dispatch.f90 fortran/test/spectrum_replay.f90 \
  "${link[@]}" -o "$work/spectrum_replay"
"$work/spectrum_replay" "$data"
gfortran "${flags[@]}" "$src" fortran/test/uncertain_dispatch.f90 fortran/test/uncertain_conformance.f90 \
  "${link[@]}" -o "$work/uncertain_conformance"
"$work/uncertain_conformance" "$data/uncertain_reference.tsv" | tee "$work/uncertain.out"
grep -q "CONFORMANCE OK" "$work/uncertain.out"
gfortran "${flags[@]}" "$src" fortran/test/replay_dispatch.f90 fortran/test/settings_replay.f90 \
  "${link[@]}" -o "$work/settings_replay"
"$work/settings_replay" "$data"
