#!/usr/bin/env bash
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."
export RICEMATH_SWIFT_ROOT="$PWD"
mkdir -p target/swift
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-finite-fields-codes-capi
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results -- --before 57 > target/swift/fixture_results.tsv
# Keep all SwiftPM caches and build products in target, including on a clean clone.
SWIFT_OPTIONS=(--package-path swift --scratch-path "$PWD/target/swift" --cache-path "$PWD/target/swift/cache" --config-path "$PWD/target/swift/config" --security-path "$PWD/target/swift/security" -j 2 -Xswiftc -warnings-as-errors -Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release")
mkdir -p target/swift/cache target/swift/config target/swift/security
nice -n 10 swift test "${SWIFT_OPTIONS[@]}" 2>&1 | tee target/swift/test-output.txt
python3 -I - <<'PY'
import re
from pathlib import Path
text = Path('target/swift/test-output.txt').read_text()
counts = re.findall(r'Executed (\d+) tests?, with (\d+) failures?', text)
assert counts and max(int(n) for n, _ in counts) > 0, 'No executed XCTest tests'
assert all(int(f) == 0 for _, f in counts), 'XCTest failures'
assert not re.search(r'(?:\bSKIPPED\b|\bskipped\b|warning:)', text), 'A warning or skipped test is an error'
PY
nice -n 10 swift run "${SWIFT_OPTIONS[@]}" RiceMathFiniteFieldsCodesExample > target/swift/example-actual.txt 2> target/swift/example-build.txt
cat target/swift/example-build.txt
python3 -I - <<'PY'
import re
from pathlib import Path
build = Path('target/swift/example-build.txt').read_text()
assert not re.search(r'(?:\bSKIPPED\b|\bskipped\b|warning:)', build), 'Example build warning or skip'
page = Path('swift/README.md').read_text()
source = Path('swift/Sources/RiceMathFiniteFieldsCodesExample/main.swift').read_text()
assert '```swift\n' + source + '```' in page, 'Example source differs from page'
expected = re.search(r'Output:\n\n```text\n(.*?)```', page, re.S)
assert expected is not None, 'Example output missing from page'
assert Path('target/swift/example-actual.txt').read_text() == expected[1], 'Example output differs from page'
PY
echo "Swift: tests and page example passed"
