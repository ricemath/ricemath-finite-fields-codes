#!/usr/bin/env bash
set -euo pipefail
trap 'exit 1' ERR
cd -- "${BASH_SOURCE[0]%/*}/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'if (PHP_VERSION_ID < 80200 || !extension_loaded("ffi")) { fwrite(STDERR, "PHP 8.2 or later with ext-ffi is required\n"); exit(1); }'
python3 -I tools/gen_php.py --check
mkdir -p target/php
nice -n 10 cargo build -j 2 --release --offline --locked -p ricemath-finite-fields-codes-capi
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results -- --before 57 > target/php/fixture_results.tsv
export RICEMATH_FINITE_FIELDS_CODES_LIB="$PWD/target/release/libricemath_finite_fields_codes_capi.so"
for file in php/src/*.php php/tests/*.php; do php -l "$file"; done
for test in coverage errors loader replay replay_gf2m replay_ntt page; do
    php -d ffi.enable=1 -d error_reporting=32767 "php/tests/$test.php" target/php/fixture_results.tsv
done
echo 'PHP GATE GREEN'
