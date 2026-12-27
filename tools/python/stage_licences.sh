#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: tools/python/stage_licences.sh   (run from the repository root, or from anywhere)
# Copies LICENSE-MIT, LICENSE-APACHE and NOTICE from the repository root into python/, so that
# maturin packs them into the wheel's *.dist-info/licenses/. Stops when one root file is missing.
set -euo pipefail
repo="$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd)"
cd "$repo"
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  test -f "$name" || { echo "stage_licences: root file $name is missing" >&2; exit 1; }
done
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
