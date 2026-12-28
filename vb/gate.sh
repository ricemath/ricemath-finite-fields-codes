#!/usr/bin/env bash
# Visual Basic: build the example and the tests over the C# assembly, run both, check the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
echo "== Visual Basic: build, tests and the example of the page =="
cargo build --release --offline --locked -p ricemath-finite-fields-codes-capi
LIB="$PWD/target/release/libricemath_finite_fields_codes_capi.so"
mkdir -p target/vb target/vb/nosrc
cargo run --offline --locked --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results -- --before 57 > target/vb/fixture_results.tsv
for project in vb/example/Example.vbproj vb/tests/RiceMath.FiniteFieldsCodes.Vb.Tests.vbproj; do
  dotnet restore "$project" "-p:RestoreSources=$PWD/target/vb/nosrc"
  dotnet build "$project" --no-restore --no-incremental -c Release -warnaserror
done
RICEMATH_FINITE_FIELDS_CODES_LIB="$LIB" \
  dotnet run --no-build -c Release --project vb/tests/RiceMath.FiniteFieldsCodes.Vb.Tests.vbproj -- "$PWD"
RICEMATH_FINITE_FIELDS_CODES_LIB="$LIB" \
  dotnet run --no-build -c Release --project vb/example/Example.vbproj > target/vb/example-actual.txt
python3 -I - <<'PAGE'
from pathlib import Path
text = Path("vb/README.md").read_text(encoding="utf-8")
example = Path("vb/example/Program.vb").read_text(encoding="utf-8")
assert "```vb\n" + example + "```" in text, "Visual Basic example source differs from page"
expected = text.split("Output:\n\n```text\n", 1)[1].split("```", 1)[0]
assert Path("target/vb/example-actual.txt").read_text(encoding="utf-8") == expected, "example output differs from page"
PAGE
echo "Visual Basic: tests and example passed"
