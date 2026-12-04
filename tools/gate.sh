#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
# Tool folders this gate adds, once, before any build.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export CARGO_NET_OFFLINE=true

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed line found=0
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r line; do
    if [ "$line" = "$1" ]; then found=1; break; fi
  done <<< "$installed"
  [ "$found" -eq 1 ] || fail "required Rust target $1 is not installed (rustup target add $1)"
}

# Prerequisites fail before any build, so a missing tool or target cannot pass.
for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove \
  python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null || fail "required Rust component clippy is not installed"

cd "$(dirname "$0")/.."
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
pin_re='^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]*[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)+@[0-9a-f]{40}[[:space:]]+#[[:space:]]*[^[:space:]]+[[:space:]]*$'
if [ -d .github/workflows ]; then
  while IFS= read -r -d '' f; do
    while IFS= read -r line || [ -n "$line" ]; do
      case "$line" in
        *uses:*) [[ "$line" =~ $pin_re ]] || fail "workflow action is not pinned by full commit hash: $line" ;;
      esac
    done < "$f"
  done < <(find .github/workflows -maxdepth 1 -name '*.yml' -print0)
fi

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public function rustdoc sections"
python3 -I tools/lint/check_fn_docs.py
python3 -I tools/lint/check_fn_docs.py --self-test

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then
  echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Perl: perl -c and podchecker (perl/)"
while IFS= read -r -d '' f; do
  perl -Iperl/lib -c "$f"
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print0)
while IFS= read -r -d '' f; do
  if ! pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
    printf '%s\n' "$pod_output" >&2
    exit 1
  fi
  printf '%s\n' "$pod_output"
  case "$pod_output" in *WARNING*|*ERROR*) exit 1 ;; esac
done < <(find perl -type f -name '*.pm' -print0)

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl -MFile::Find -e '
  my $bad = 0;
  find({ no_chdir => 1, wanted => sub {
    return unless -f $_;
    open my $fh, "<", $_ or die "Cannot open $_: $!";
    while (my $line = <$fh>) {
      if ($line =~ /##\s*no\s+critic\b/ &&
          $line !~ /## no critic \([A-Za-z]\w*(?:::\w+)*(?:\s*,\s*[A-Za-z]\w*(?:::\w+)*)*\) -- \S/) {
        print STDERR "$_:$.: lint exception needs a named policy and -- reason\n";
        $bad = 1;
      }
    }
    close $fh or die "Cannot close $_: $!";
  }}, "perl");
  exit $bad;
'
if have perlcritic; then
  perlcritic --profile perl/.perlcriticrc perl
fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  while IFS= read -r -d '' f; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print0)
fi

step "Perl: tests under prove"
if perl -MTest2::V0 -e1 2>/dev/null; then
  prove -I perl/lib -r perl/t
else
  echo "SKIPPED: Test2::V0 is not installed; Perl tests under prove"
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-finite-fields-codes-capi
mkdir -p target/capi

step "C library: header names equal the exported symbols"
if have nm; then
  H=capi/include/ricemath_finitefieldscodes.h
  grep -o 'rm_finitefieldscodes_[a-z0-9_]*(' "$H" | tr -d '(' | sort >target/capi/declared.txt
  nm -D --defined-only target/release/libricemath_finite_fields_codes_capi.so | awk '{print $3}' |
    grep '^rm_finitefieldscodes_' | sort >target/capi/exported.txt
  diff -u target/capi/declared.txt target/capi/exported.txt
fi

step "C library: header is valid C99 and C++11"
if have cc && have c++; then
  printf '#include "ricemath_finitefieldscodes.h"\nint main(void) { return 0; }\n' >target/capi/check.c
  cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include -fsyntax-only target/capi/check.c
  cp target/capi/check.c target/capi/check.cpp
  c++ -std=c++11 -Wall -Wextra -Werror -pedantic -Icapi/include -fsyntax-only target/capi/check.cpp
fi

step "C library: C99 smoke test"
if have cc; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_finite_fields_codes_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if have cc; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_finite_fields_codes_capi.a -ldl -lpthread -lm -o target/capi/example-static
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_finite_fields_codes_capi -Wl,-rpath,"$PWD/target/release" -o target/capi/example-shared
  awk '
    $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/c-api.md >target/capi/example-expected.txt
  test -s target/capi/example-expected.txt
  target/capi/example-static >target/capi/example-static.txt
  target/capi/example-shared >target/capi/example-shared.txt
  diff -u target/capi/example-expected.txt target/capi/example-static.txt
  diff -u target/capi/example-expected.txt target/capi/example-shared.txt
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if have node; then
  if [ -d "$(rustc --print sysroot)/lib/rustlib/wasm32-unknown-unknown" ]; then
    cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-finite-fields-codes-wasm
    mkdir -p target/wasm
    cp target/wasm32-unknown-unknown/release/ricemath_finite_fields_codes_wasm.wasm target/wasm/finite_fields_codes.wasm
    node wasm/tests/check-types.mjs target/wasm/finite_fields_codes.wasm
    cargo run --offline --locked $J --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results >target/wasm/fixture_results.tsv
    node wasm/tests/replay.mjs target/wasm/finite_fields_codes.wasm target/wasm/fixture_results.tsv
  else
    echo "SKIPPED: the target wasm32-unknown-unknown is not installed"
  fi
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if have node; then
  if [ -d "$(rustc --print sysroot)/lib/rustlib/wasm32-unknown-unknown" ]; then
    awk '
      $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
      marker && $0 == "```text" { block = 1; next }
      block && $0 == "```" { exit }
      block { print }
    ' docs/wasm.md >target/wasm/example-expected.txt
    test -s target/wasm/example-expected.txt
    node wasm/js/example.mjs target/wasm/finite_fields_codes.wasm >target/wasm/example-actual.txt
    diff -u target/wasm/example-expected.txt target/wasm/example-actual.txt
  else
    echo "SKIPPED: the target wasm32-unknown-unknown is not installed"
  fi
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml --select ALL python && ruff format --config tools/lint/ruff.toml --check python
fi

step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' 2>/dev/null; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_FIELDS_CODES_LIB="$PWD/target/release/libricemath_finite_fields_codes_capi.so" RICEMATH_FINITE_FIELDS_CODES_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed"
fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PYTHON'
import pathlib
import re
for path in pathlib.Path("matlab").rglob("*.m"):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style -- \S", line):
            raise SystemExit(f"{path}: style exception needs -- reason")
        if "pragma Justify" in line and not re.search(r'Justify\(mh_metric, "[^"]+", "[^"\s][^"]*"\);', line):
            raise SystemExit(f"{path}: metric exception needs a reason")
PYTHON
for tool in mh_style mh_lint; do if have "$tool"; then "$tool" matlab/; fi; done
if have mh_metric; then mh_metric --ci matlab/; fi
step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  MEX_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
  MEX_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla)
  if have gcc; then gcc -std=c99 "${MEX_WARN[@]}" -fanalyzer "${MEX_INC[@]}" -c matlab/src/mex_core.c -o /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MEX_WARN[@]}" "${MEX_INC[@]}"; fi
  # cppcheck supports -I, but interprets -isystem as an exclusion named "system".
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c; fi
fi
step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-finite-fields-codes-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_finite_fields_codes_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_finitefieldscodes_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_FINITE_FIELDS_CODES_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  if have node; then node excel/tools/addin.mjs functions-json --check; fi
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi

step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else echo "SKIPPED: @types/node is not installed; Excel test types"; fi
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PYTHON'
import pathlib
import re
for path in pathlib.Path("excel").rglob("*"):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*", line
        ):
            raise SystemExit(f"{path}:{number}: eslint-disable needs a rule and -- reason")
PYTHON
if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  if have eslint; then eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests; fi
else echo "SKIPPED: eslint requires typescript-eslint, which is not installed"; fi
if have prettier; then prettier --config excel/package.json --check excel; fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  if have node; then node excel/tools/addin.mjs check-manifest; fi
else echo "SKIPPED: excel/manifest.xml is not present"; fi

step "Excel: custom functions under Node over the wasm module"
if have node; then
  if [ -d "$(rustc --print sysroot)/lib/rustlib/wasm32-unknown-unknown" ] && [ -f target/wasm/finite_fields_codes.wasm ]; then
    RICEMATH_FINITE_FIELDS_CODES_WASM="$PWD/target/wasm/finite_fields_codes.wasm" RICEMATH_FINITE_FIELDS_CODES_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
  else echo "SKIPPED: the target wasm32-unknown-unknown is not installed"; fi
fi

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  if have node && have tsc; then node excel/tools/addin.mjs build target/excel/dist; fi
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  if ! have "$XLL_CC"; then return 1; fi
  if [ ! -d "$(rustc --print sysroot)/lib/rustlib/$XLL_TARGET/lib" ]; then
    echo "SKIPPED: the Rust target $XLL_TARGET is not installed"; return 1
  fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-finite-fields-codes-capi
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-finite-fields-codes-capi --crate-type staticlib -- --print native-static-libs 2>&1)
  NATIVE=$(printf '%s\n' "$NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_finite_fields_codes_capi.a"
  $XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_finitefieldscodes.xll
  $XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  XLL_INCLUDE="$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include"
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -isystem "$XLL_INCLUDE" -std=c11 -Icapi/include -Iexcel-xll/src
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi
step "XLL: UDF harness under wine"
if xll_ready && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_finitefieldscodes.xll target/xll/fixture_results.tsv tests/fixtures
fi

printf '\nGATE GREEN\n'
