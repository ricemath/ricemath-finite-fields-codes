#!/usr/bin/env bash
# Build the WebAssembly module and put it, with the licence files, into wasm/js/ for `npm pack` and
# `npm publish`. The copied files are git-ignored. Extra arguments go to cargo (for example --offline).
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
cargo build --release --target wasm32-unknown-unknown --manifest-path "$here/Cargo.toml" "$@"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_finite_fields_codes_wasm.wasm" "$here/js/finite-fields-codes.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$f" "$here/js/$f"
done
echo "build-npm: wasm/js/ holds finite-fields-codes.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE"
