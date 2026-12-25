#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <replay results file>
# Installs the source package in a new virtual environment with NO built C library, then runs the
# replay test on it. The C exports must come from the pyo3 module file.
set -euo pipefail
dir="${1:?folder with the source package}"
results="${2:?replay results file}"
repo="$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd)"
dir="$(cd "$dir" && pwd)"
results="$(cd "$(dirname "$results")" && pwd)/$(basename "$results")"
archive=$(ls "$dir"/*.tar.gz | head -n 1)
test -f "$archive" || { echo "no .tar.gz in $dir" >&2; exit 1; }
work="$(mktemp -d)"
cleanup() { python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$work"; }
trap cleanup EXIT
unset RICEMATH_FINITE_FIELDS_CODES_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --no-deps --no-build-isolation "$archive"
else
  mkdir "$work/unpacked"
  tar -xzf "$archive" -C "$work/unpacked"
  src=$(ls -d "$work"/unpacked/*/ | head -n 1)
  (cd "$src" && maturin build --release --offline --out "$work/wheelhouse")
  "$py" -m pip install --no-deps --no-index --find-links "$work/wheelhouse" pyrmathfinitefieldscodes
fi
site=$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
if [ -e "$site/pyrmathfinitefieldscodes/_lib" ]; then
  echo "sdist_install_check: _lib/ exists in the install" >&2
  exit 1
fi
mkdir "$work/run"
cd "$work/run"
loaded=$("$py" -c '
import importlib.util
from pyrmathfinitefieldscodes import _native
origin = importlib.util.find_spec("pyrmathfinitefieldscodes._native_pyo3").origin
assert _native.LIB._name == origin, (_native.LIB._name, origin)
print(origin)
')
echo "ctypes layer loaded $loaded"
PYRMATHFINITEFIELDSCODES_BACKEND=pyo3 RICEMATH_FINITE_FIELDS_CODES_RESULTS="$results" \
  "$py" -m pytest -q -p no:cacheprovider "$repo/python/tests/test_replay.py"
echo "sdist_install_check: ok"
