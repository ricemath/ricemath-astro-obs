#!/usr/bin/env bash
# Install the tools and Rust targets that tools/gate.sh requires.
# Downloads stay here. tools/gate.sh stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."

export DEBIAN_FRONTEND=noninteractive
sudo apt-get update
sudo apt-get install -y \
  binutils \
  build-essential \
  clang-tidy \
  cppcheck \
  gcc-mingw-w64-x86-64 \
  libffi-platypus-perl \
  liboctave-dev \
  libperl-critic-perl \
  libtest2-suite-perl \
  octave \
  perltidy \
  wine \
  wine64

rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu

sudo npm install --global typescript@5.9.3

python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 \
  pytest==9.2.0 \
  miss_hit==0.9.44

gopath_bin="$(go env GOPATH)/bin"
export PATH="${gopath_bin}:${HOME}/.local/bin:${PATH}"
if [ -n "${GITHUB_PATH:-}" ]; then
  printf '%s\n' "${gopath_bin}" "${HOME}/.local/bin" >> "${GITHUB_PATH}"
fi
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
