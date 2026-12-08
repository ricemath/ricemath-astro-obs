#!/usr/bin/env bash
# Builds the WebAssembly module and copies it and the licence files into wasm/js/ for `npm pack`
# and `npm publish`. The copied files are git-ignored. Extra arguments go to cargo (for example
# --offline).
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cargo build --locked --release --target wasm32-unknown-unknown \
  --manifest-path "$root/wasm/Cargo.toml" "$@"
target="${CARGO_TARGET_DIR:-$root/target}"
cp "$target/wasm32-unknown-unknown/release/ricemath_astro_obs_wasm.wasm" "$root/wasm/js/astro-obs.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$f" "$root/wasm/js/$f"
done
echo "wasm/build-npm.sh: wasm/js/astro-obs.wasm and the licence files are ready"
