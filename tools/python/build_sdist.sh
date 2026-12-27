#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: tools/python/build_sdist.sh OUT_FOLDER
# Builds the Python source package. maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE from the
# root crate, so copies of them in python/ make it stop ("File ... was already added"). This script
# moves those copies out of python/ for the build and puts them back at EXIT, also after a failure.
set -euo pipefail
out="${1:?output folder}"
repo="$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd)"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)
parked="$(mktemp -d)"
restore() {
  for name in "${licences[@]}"; do
    if [ -e "$parked/$name" ]; then
      mv -f "$parked/$name" "$repo/python/$name"
    fi
  done
  rm -rf "$parked"
}
trap restore EXIT
for name in "${licences[@]}"; do
  if [ -e "$repo/python/$name" ]; then
    mv "$repo/python/$name" "$parked/$name"
  fi
done
(cd "$repo/python" && "${MATURIN:-maturin}" sdist --out "$out")
