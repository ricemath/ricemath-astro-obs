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
  cpanminus \
  gfortran \
  gnucobol \
  gcc-mingw-w64-x86-64 \
  libffi-platypus-perl \
  octave-dev \
  libperl-critic-perl \
  libtest2-suite-perl \
  octave \
  python3-venv \
  wine \
  wine64

rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund --save-exact \
  typescript@5.9.3 \
  eslint@9.39.5 \
  typescript-eslint@8.74.0 \
  prettier@3.10.1 \
  @types/node@22.20.7

# Use the same formatter as the gate. Do not use the distribution formatter.
cpanm --local-lib "$HOME/perl5" --notest Perl::Tidy@20260826

python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 \
  pytest==9.2.0 \
  miss_hit==0.9.44 \
  maturin==1.16.0 \
  setuptools==78.1.1 \
  wheel==0.46.3

gopath_bin="$(go env GOPATH)/bin"
export PATH="${gopath_bin}:${HOME}/.local/bin:${HOME}/perl5/bin:${PATH}"
if [ -n "${GITHUB_PATH:-}" ]; then
  printf '%s\n' "${gopath_bin}" "${HOME}/.local/bin" "${HOME}/perl5/bin" >> "${GITHUB_PATH}"
fi
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
