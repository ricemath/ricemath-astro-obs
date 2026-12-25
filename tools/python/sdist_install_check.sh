#!/usr/bin/env bash
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the Python source package in a new virtual environment, with no built C library, and runs
# the replay test on it. The ctypes layer must load the pyo3 module file.
set -euo pipefail
dir=${1:?folder with the source package}
results=${2:?results file}
repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
results=$(cd "$(dirname "$results")" && pwd)/$(basename "$results")
archive=$(ls "$dir"/pyrmathastroobs-*.tar.gz | head -n 1)
archive=$(cd "$(dirname "$archive")" && pwd)/$(basename "$archive")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
unset RICEMATH_ASTRO_OBS_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  mkdir "$work/unpack" "$work/wheels"
  tar -xzf "$archive" -C "$work/unpack"
  src=$(ls -d "$work"/unpack/*/ | head -n 1)
  (cd "$src" && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps "$work"/wheels/pyrmathastroobs-*.whl
fi
site=$("$py" -I -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
if [ -e "$site/pyrmathastroobs/_lib" ]; then
  echo "sdist_install_check: _lib/ exists in the install" >&2
  exit 1
fi
mkdir "$work/run"
cd "$work/run"
"$py" - <<'PY'
from pathlib import Path

import pyrmathastroobs._native as native
import pyrmathastroobs._native_pyo3 as module

assert native.LIB._name == module.__file__, (native.LIB._name, module.__file__)
assert Path(native.LIB._name).is_file()
PY
RICEMATH_ASTRO_OBS_RESULTS="$results" RICEMATH_ASTRO_OBS_EXPECT_BACKEND=pyo3 \
  "$py" -m pytest -q -p no:cacheprovider --rootdir . "$repo/python/tests/test_replay.py"
