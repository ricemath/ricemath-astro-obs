#!/usr/bin/env bash
# Usage: build_sdist.sh OUT_FOLDER
# Builds the Python source package into OUT_FOLDER. maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE
# from the root crate, so any copies of them in python/ are moved out before the build and put back on
# exit, also after a failure. MATURIN overrides the maturin command.
set -euo pipefail
out=${1:?output folder}
repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)
stash=$(mktemp -d)
restore() {
  for f in "${licences[@]}"; do
    if [ -e "$stash/$f" ]; then
      mv -f "$stash/$f" "$repo/python/$f"
    fi
  done
  rm -rf "$stash"
}
trap restore EXIT
for f in "${licences[@]}"; do
  if [ -e "$repo/python/$f" ]; then
    mv "$repo/python/$f" "$stash/$f"
  fi
done
mkdir -p "$out"
out=$(cd "$out" && pwd)
(cd "$repo/python" && ${MATURIN:-maturin} sdist --manifest-path pyo3/Cargo.toml --out "$out")
