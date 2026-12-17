#!/usr/bin/env bash
# Build and test the Fortran package: fortran/tools/test.sh <folder of libricemath_astro_obs_capi>
set -euo pipefail
libdir=$(cd "$1" && pwd)
export PATH="$HOME/.local/rlang/bin:$PATH"
cd "$(dirname "$0")/.."
fpm test --flag "-Wall -Wextra -Werror" --link-flag "-L$libdir -Wl,-rpath,$libdir"
