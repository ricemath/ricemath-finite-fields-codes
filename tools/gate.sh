#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
# Resolve the repository toolchain before rustup or cargo inspects prerequisites.
cd "${BASH_SOURCE[0]%/*}/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    # A file, not bash -c: the first line of the shorter gate reads BASH_SOURCE, which bash -c leaves unset.
    if env -u SKYBUILD_REVIEW_BASE bash target/gate-scoped.sh; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
# Tool folders this gate adds, once, before any build.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$HOME/perl5/bin:$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/.local/rlang/bin"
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
for tool in c++ cargo cc clang-tidy cobc cppcheck dotnet fpm g++ gcc gfortran go gofumpt goimports \
  golangci-lint java javac javadoc mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic \
  perltidy prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
cobc --version | head -n 1 | grep -Eq 'GnuCOBOL\) ([3-9]|[1-9][0-9])\.' || fail "required cobc is not GnuCOBOL 3 or later"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null || fail "required Rust component clippy is not installed"

J="-j 2"

step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs tools/tests/language-gate.mjs

step "no tracked scratch, build or object file"
# Patterns mirror .gitignore for scratch and build output, plus object and library binaries.
scratch_re='(\.(o|so|a|dll|exe|class|pyc|orig|tmp)$|(^|/)\.grok-write-|(^|/)\.scratch[^/]*/|^perl/(blib/|pm_to_blib|MYMETA\.)|^python/build/|(^|/)obj/)'
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  tracked=$(git ls-files)
else
  # A copy without git: its own file list, without the build folder target/.
  tracked=$(find . -type f -not -path './target/*' -not -path './.git/*' | sed 's|^\./||')
fi
bad=$(printf '%s\n' "$tracked" | grep -E "$scratch_re" || true)
if [ -n "$bad" ]; then fail "tracked scratch, build or object file (git rm it and ignore it): $bad"; fi

step "third-party notices: NOTICE holds the licence texts of the compiled crates (fails when old)"
python3 -I tools/third_party_notices.py
python3 -I - <<'NOTICE_COPIES'
# The npm package and the C archive carry the same three licence files as the root.
from pathlib import Path
import re
root = Path(".")
build = (root / "wasm/build-npm.sh").read_text(encoding="utf-8")
assert "for f in LICENSE-MIT LICENSE-APACHE NOTICE" in build, "wasm/build-npm.sh does not copy all three files"
pkg = (root / "wasm/js/package.json").read_text(encoding="utf-8")
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    assert f'"{name}"' in pkg, f"wasm/js/package.json files lacks {name}"
capi = (root / ".github/workflows/c-release.yml").read_text(encoding="utf-8")
assert re.search(r"cp LICENSE-MIT LICENSE-APACHE NOTICE \"\$package/\"", capi), "c-release.yml lacks NOTICE"
NOTICE_COPIES

step "bibliography register: functions, methods, sources and written files"
python3 -I tools/bibliography.py --check

step "user pages: plain words, footer and banned text"
python3 tools/check_pages.py --self-test
python3 tools/check_pages.py

step "user text: no plan row, no task name in pages, citations or doc comments; check and self-test"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "workflow actions are pinned by full commit hash"
pin_re='^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]*[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)+@[0-9a-fA-F]{40}[[:space:]]+#[[:space:]]*[^[:space:]]+[[:space:]]*$'
if [ -d .github/workflows ]; then
  while IFS= read -r -d '' f; do
    while IFS= read -r line || [ -n "$line" ]; do
      case "$line" in
        *uses:*) [[ "$line" =~ $pin_re ]] || fail "workflow action is not pinned by full commit hash: $line" ;;
      esac
    done < "$f"
  done < <(find .github/workflows -maxdepth 1 -name '*.yml' -print0)
fi

step "workflows name no retired macOS runner (macos-13, macos-14); check and self-test"
python3 -I tools/check_runners.py --self-test
python3 -I tools/check_runners.py

step "workflow action pins: no bad publish pin, every uses: sha is 40 lowercase hex; check and self-test"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm.yml publishes only from tag npm-v* in environment npm; check and self-test"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "maven.yml publishes only on a v* tag, pins every action and calls no workflow of another repository"
python3 -I - <<'MAVEN_YML'
import re
from pathlib import Path
text = Path(".github/workflows/maven.yml").read_text(encoding="utf-8")
assert "tags: ['v*']" in text and text.count("push:") == 1
assert "refs/tags/v" in text and "environment: maven-central" in text
for line in text.splitlines():
    match = re.search(r"uses:\s*(\S+)", line)
    if match:
        assert re.fullmatch(r"[\w./-]+@[0-9a-f]{40}", match.group(1)), line
        assert not match.group(1).startswith("ricemath/") and ".yml@" not in match.group(1), line
assert text.count("publish:") == 1
assert "--example fixture_results -- --before 57 > fixture_results.tsv" in text
MAVEN_YML

step "nuget.yml builds on a v* tag, uploads nuget-package, has no publish step and no key, pins every action and calls no workflow of another repository"
python3 -I - <<'NUGET_YML'
import re
from pathlib import Path
text = Path(".github/workflows/nuget.yml").read_text(encoding="utf-8")
assert "tags: ['v*']" in text and text.count("push:") == 1
assert "refs/tags/v" not in text and "environment: nuget" not in text and text.count("publish:") == 0
assert "NUGET_API_KEY" not in text and "secrets." not in text and "dotnet nuget push" not in text
assert "name: nuget-package" in text and "bash csharp/pack.sh" in text
for line in text.splitlines():
    match = re.search(r"uses:\s*(\S+)", line)
    if match:
        assert re.fullmatch(r"[\w./-]+@[0-9a-f]{40}", match.group(1)), line
        assert not match.group(1).startswith("ricemath/") and ".yml@" not in match.group(1), line
for rid in ("linux-x64", "linux-arm64", "osx-x64", "osx-arm64", "win-x64", "win-arm64"):
    assert f"rid: {rid}" in text, rid
assert "aarch64-pc-windows-msvc" in text and "windows-11-arm" in text
NUGET_YML

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "wheels.yml publishes on py-v* tags with trusted publishing only"
python3 -I - <<'PY'
import re
from pathlib import Path

text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
lines = text.splitlines()


def fail(message):
    raise SystemExit(f"wheels.yml: {message}")


tag_triggers = re.findall(r"^\s*tags:\s*\[(.*?)\]", text, re.MULTILINE)
if tag_triggers != ["'py-v*'"]:
    fail("the only tag trigger must be py-v*")
if not re.search(r"^  workflow_dispatch:\s*$", text, re.MULTILINE):
    fail("workflow_dispatch trigger is missing")
if re.search(r"""(?<![-\w])v\*""", text.split("\njobs:\n", 1)[0]):
    fail("a v* tag trigger is still present")

# Split the jobs: a job starts at a two-space indented key under "jobs:".
jobs_part = text.split("\njobs:\n", 1)[1]
job_starts = [m for m in re.finditer(r"^  ([A-Za-z0-9_-]+):\s*$", jobs_part, re.MULTILINE)]
jobs = {}
for i, m in enumerate(job_starts):
    end = job_starts[i + 1].start() if i + 1 < len(job_starts) else len(jobs_part)
    jobs[m.group(1)] = jobs_part[m.start():end]
if "publish" not in jobs:
    fail("job publish is missing")
publish = jobs["publish"]
build_jobs = [name for name in jobs if name != "publish"]
if not build_jobs:
    fail("no build job")
needs = re.search(r"^    needs:\s*(.+?)\s*$", publish, re.MULTILINE)
if not needs:
    fail("publish has no needs")
needed = re.findall(r"[A-Za-z0-9_-]+", needs.group(1))
if not needed or not set(needed) <= set(build_jobs):
    fail("publish must need the build jobs")
if not re.search(r"^    environment:\s*\n\s+name:\s*pypi\s*\n\s+url:\s*https://pypi\.org/p/pyrmathfinitefieldscodes\s*$",
                 publish, re.MULTILINE):
    fail("publish environment must be pypi with the pyrmathfinitefieldscodes url")
if not re.search(r"startsWith\(github\.ref, 'refs/tags/py-v'\)", publish):
    fail("publish must run only for refs/tags/py-v")
if "ubuntu-24.04" not in re.findall(r"runs-on:\s*(\S+)", publish):
    fail("publish must run on ubuntu-24.04")
if not re.search(r"^      id-token: write\s*$", publish, re.MULTILINE):
    fail("publish needs id-token: write")
for name, body in jobs.items():
    if name != "publish" and "id-token" in body:
        fail(f"job {name} must not have id-token")
if "id-token" in text.split("\njobs:\n", 1)[0]:
    fail("top-level permissions must not have id-token")
if not re.search(r"pattern:\s*wheels-\*", publish) or not re.search(r"merge-multiple:\s*true", publish):
    fail("publish must download wheels-* with merge-multiple")
if "python/pyproject.toml" not in publish or "GITHUB_REF#refs/tags/py-v" not in publish:
    fail("publish needs the version check against the py-v tag")
if "pyrmathfinitefieldscodes-" not in publish:
    fail("publish needs the dist file name check")
if not re.search(r"uses:\s*pypa/gh-action-pypi-publish@[0-9a-f]{40}\s+#\s*v\S+", publish):
    fail("publish must use a pinned pypa/gh-action-pypi-publish")
if not re.search(r"packages-dir:\s*dist", publish):
    fail("publish must set packages-dir: dist")
for line in lines:
    if re.search(r"^\s*(-\s*)?uses:", line) and not re.search(r"@[0-9a-f]{40}\s+#\s*v\S+\s*$", line):
        fail(f"unpinned action: {line.strip()}")
PY

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(f"release files: {message}")


citation = Path("CITATION.cff").read_text(encoding="utf-8")


def values(key):
    return re.findall(rf"^\s*(?:-\s*)?{re.escape(key)}:\s*(.*?)\s*$", citation, re.MULTILINE)


require(values("cff-version") == ["1.2.0"], "CITATION.cff needs cff-version: 1.2.0")
require(values("license") == ['"MIT OR Apache-2.0"'], "CITATION.cff license is invalid")
titles = values("title")
require(len(titles) == 1, "CITATION.cff needs one title")
title = titles[0].strip('"\'')
require(bool(title), "CITATION.cff title is empty")
for key in ("orcid", "doi", "date-released"):
    require(all(value == '""' for value in values(key)), f"CITATION.cff {key} must be empty")

metadata = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(metadata, dict), ".zenodo.json must be an object")
require(metadata.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(metadata.get("license") == "MIT OR Apache-2.0", ".zenodo.json license is invalid")
for key in ("doi", "publication_date"):
    require(metadata.get(key) == "", f".zenodo.json {key} must be empty")
creators = metadata.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json needs creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import subprocess
import tarfile
import tempfile

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
PREFIXES = ("src/", "tests/", "examples/", "benches/")
# Extra paths of the Cargo.toml include list; src/lib.rs reads each (docs/release-checklist-0.1.md).
EXTRA = ("docs/validation-report.json", "docs/readme-reference-tables.md", "docs/release-checklist-0.1.md")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    raise SystemExit(f"crates.io package: {message}")


def allowed(path):
    if path in ALLOWED or path.startswith(PREFIXES):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if result.returncode != 0:
    fail(f"cargo package --list failed with exit {result.returncode}: {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: every named bench, test and example file is packed (standard-library check)"
python3 -I tools/check_package_files.py --self-test
cargo package --list --allow-dirty --offline | python3 -I tools/check_package_files.py

step "crates.io package: the unpacked package passes cargo test with no python3, node or git"
python3 -I - <<'PY'
import glob
import os
import re
import shutil
import stat
import subprocess
import tarfile
import tempfile

NAME = "ricemath-finite-fields-codes"
ROOT = os.path.abspath(os.getcwd())
CORE_PATCH = f"patch.crates-io.ricemath-core.path='{ROOT}/vendor/generated/num-core'"
for old in glob.glob(f"target/package/{NAME}-*.crate"):
    os.remove(old)
built = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline",
                        "--config", CORE_PATCH], check=False)
if built.returncode != 0:
    raise SystemExit("package test: cargo package failed")
crates = glob.glob(f"target/package/{NAME}-*.crate")
if len(crates) != 1:
    raise SystemExit(f"package test: expected exactly one .crate file, found {len(crates)}")
tmp = tempfile.mkdtemp(prefix="ffcodes-package-")
try:
    with tarfile.open(crates[0]) as tar:
        tar.extractall(tmp, filter="data")
    dirs = glob.glob(os.path.join(tmp, f"{NAME}-*"))
    if len(dirs) != 1:
        raise SystemExit("package test: the crate holds no single folder")
    bindir = os.path.join(tmp, "bin")
    os.mkdir(bindir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, os.path.join(bindir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bindir, tool)
        with open(path, "w") as handle:
            handle.write(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    env = dict(os.environ, PATH=bindir, CARGO_TARGET_DIR=os.path.abspath("target/package-test"))
    for key in ("CARGO_HOME", "RUSTUP_HOME"):
        if key not in env and os.path.isdir(os.path.expanduser(f"~/.{key.split('_')[0].lower()}")):
            env[key] = os.path.expanduser(f"~/.{key.split('_')[0].lower()}")
    # The tar keeps old file times, so cargo would reuse a test binary of an earlier run with the
    # path of a deleted temporary folder in it (CARGO_MANIFEST_DIR). Clean the package first.
    subprocess.run(["cargo", "clean", "--offline", "-p", NAME, "--config", CORE_PATCH], cwd=dirs[0], env=env,
                   capture_output=True, text=True, check=False)
    run = subprocess.run(["cargo", "test", "--offline", "--config", CORE_PATCH], cwd=dirs[0], env=env,
                         capture_output=True, text=True, check=False)
    if run.returncode != 0:
        print(run.stdout)
        print(run.stderr)
        raise SystemExit("package test: cargo test failed in the unpacked package")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        raise SystemExit("package test: no test ran")
finally:
    shutil.rmtree(tmp, ignore_errors=True)
PY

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
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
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

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for fixture_copy in go/testdata/fixtures/*; do
  fixture_name=$(basename "$fixture_copy")
  cmp -s "$fixture_copy" "tests/fixtures/$fixture_name" || fail "$fixture_copy differs from tests/fixtures/$fixture_name"
done
(cd go && go build ./... && go vet ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-${TMPDIR:-/tmp}/golangci-lint-cache}" golangci-lint run --allow-serial-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
go_alone=$(mktemp -d)
# Check the current sources, including changes that have not been committed.
tar -cf - go | tar -xf - -C "$go_alone"
(
  cd "$go_alone/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/finite-fields-codes
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$go_alone"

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

step "Perl: perltidy 20260826 -st shows no change"
perl -MPerl::Tidy -e 'exit($Perl::Tidy::VERSION eq "20260826" ? 0 : 1)' || fail "required Perl::Tidy version is 20260826"
while IFS= read -r -d '' f; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print0)

step "Perl: tests under prove"
prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball outside the repository"
python3 -I - <<'PY_CPAN'
import pathlib
import shutil
import subprocess
import tarfile
import tempfile

with tempfile.TemporaryDirectory(prefix="ricemath-cpan-build-") as build_dir, \
     tempfile.TemporaryDirectory(prefix="ricemath-cpan-test-") as test_dir:
    source = pathlib.Path(build_dir) / "perl"
    shutil.copytree("perl", source)
    for command in (["perl", "Makefile.PL"], ["make", "-j", "2", "distcheck"],
                    ["make", "-j", "2", "dist"]):
        subprocess.run(command, cwd=source, check=True)
    name = "Math-RiceMath-FiniteFieldsCodes-v0.1.2"
    with tarfile.open(source / (name + ".tar.gz")) as archive:
        archive.extractall(test_dir, filter="data")
    unpacked = pathlib.Path(test_dir) / name
    for command in (["perl", "Makefile.PL"], ["make", "-j", "2", "test"]):
        subprocess.run(command, cwd=unpacked, check=True)
PY_CPAN

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-finite-fields-codes-capi
mkdir -p target/capi

step "C library: header names equal the exported symbols"
H=capi/include/ricemath_finitefieldscodes.h
grep -o 'rm_finitefieldscodes_[a-z0-9_]*(' "$H" | tr -d '(' | sort >target/capi/declared.txt
nm -D --defined-only target/release/libricemath_finite_fields_codes_capi.so | awk '{print $3}' |
  grep '^rm_finitefieldscodes_' | sort >target/capi/exported.txt
diff -u target/capi/declared.txt target/capi/exported.txt

step "C library: header is valid C99 and C++11"
printf '#include "ricemath_finitefieldscodes.h"\nint main(void) { return 0; }\n' >target/capi/check.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include -fsyntax-only target/capi/check.c
cp target/capi/check.c target/capi/check.cpp
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -Icapi/include -fsyntax-only target/capi/check.cpp

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_finite_fields_codes_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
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

step "Fortran: fixture replay and the example of fortran/README.md (fortran/)"
(
  cd fortran
  flags=(--c-flag "-I$PWD/../capi/include" --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release")
  fpm test --flag "-std=f2018 -Wall -Werror -fimplicit-none" "${flags[@]}"
  fpm run --example "${flags[@]}" >../target/capi/fortran-example.txt
)
awk '
  $0 == "<!-- expected output of fortran/example/example.f90 -->" { marker = 1; next }
  marker && $0 == "```text" { copy = 1; next }
  copy && $0 == "```" { exit }
  copy { print }
' fortran/README.md >target/capi/fortran-expected.txt
test -s target/capi/fortran-expected.txt
sed -n '/^codeword:/,$p' target/capi/fortran-example.txt | diff -u target/capi/fortran-expected.txt -

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-finite-fields-codes-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_finite_fields_codes_wasm.wasm target/wasm/finite_fields_codes.wasm
node wasm/tests/check-types.mjs target/wasm/finite_fields_codes.wasm
cargo run --offline --locked $J --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results >target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/finite_fields_codes.wasm target/wasm/fixture_results.tsv
node wasm/tests/rs_gf2m.mjs target/wasm/finite_fields_codes.wasm
node --test wasm/tests/readme.mjs

step "WebAssembly: number theoretic transform precision above 2^53 and combined size limits"
node wasm/tests/ntt-precision.mjs target/wasm/finite_fields_codes.wasm
node wasm/tests/ntt-limits.mjs target/wasm/finite_fields_codes.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md >target/wasm/example-expected.txt
test -s target/wasm/example-expected.txt
node wasm/js/example.mjs target/wasm/finite_fields_codes.wasm >target/wasm/example-actual.txt
diff -u target/wasm/example-expected.txt target/wasm/example-actual.txt

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python

step "Python: pyright --verifytypes reports 100 percent (python/)"
command -v pyright >/dev/null 2>&1 || fail "pyright is not installed; the Python type completeness step cannot run"
PYTHONPATH=python pyright --verifytypes pyrmathfinitefieldscodes --ignoreexternal

step "Python: source package, keep.rs and free-threaded feature"
python3 -I tools/gen_keep.py --check
python3 -I - <<'PY_EXTRA'
import re
from pathlib import Path

text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
for job in ("sdist", "freethreaded"):
    if not re.search(rf"^  {job}:\s*$", text, re.MULTILINE):
        raise SystemExit(f"wheels.yml: job {job} is missing")
names = re.findall(r"^\s+name:\s*(extra-.+|wheels-.+?)\s*$", text, re.MULTILINE)
if not any(n.startswith("extra-sdist") for n in names) or not any(n.startswith("extra-freethreaded-") for n in names):
    raise SystemExit("wheels.yml: the artifacts of sdist and freethreaded must start with extra-")
PY_EXTRA
bash tools/python/build_sdist.sh target/sdist-out
python3 -I - target/sdist-out <<'PY_SDIST'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if not archives:
    raise SystemExit("no source package")
with tarfile.open(archives[-1]) as tar:
    names = tar.getnames()
rel = {n.split("/", 1)[1] for n in names if "/" in n}
for need in ("Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs",
             "python/pyo3/src/keep.rs", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"):
    if need not in rel:
        raise SystemExit(f"source package lacks {need}")
bad = [n for n in rel if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    raise SystemExit(f"source package holds built files: {bad}")
PY_SDIST
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results -- --before 57 > target/python/fixture_results.tsv
bash tools/python/sdist_install_check.sh target/sdist-out "$PWD/target/python/fixture_results.tsv"
(cd python/pyo3 && cargo check --offline --no-default-features --features free-threaded)

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results -- --before 57 > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_FIELDS_CODES_LIB="$PWD/target/release/libricemath_finite_fields_codes_capi.so" RICEMATH_FINITE_FIELDS_CODES_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Java: Java 22 compilation, native fixture replay, errors, threads and user example"
mkdir -p target/java/classes target/java/javadoc
javac --release 22 -Xlint:all -Werror -parameters -d target/java/classes java/src/main/java/com/ricemath/finitefieldscodes/*.java java/src/test/java/*.java
javadoc -quiet -Xdoclint:all -Werror -d target/java/javadoc java/src/main/java/com/ricemath/finitefieldscodes/*.java
JAVA_NATIVE=(-Dricemath.finite-fields-codes.lib="$PWD/target/release/libricemath_finite_fields_codes_capi.so" --enable-native-access=ALL-UNNAMED -cp target/java/classes)
java "${JAVA_NATIVE[@]}" BindingTest
java "${JAVA_NATIVE[@]}" LoaderTest
java "${JAVA_NATIVE[@]}" ReplayTest target/python/fixture_results.tsv
java "${JAVA_NATIVE[@]}" Gf2mReplayTest
java "${JAVA_NATIVE[@]}" NttReplayTest tests/data/ntt.tsv
java "${JAVA_NATIVE[@]}" Example > target/java/example-actual.txt
python3 -I - <<'JAVA_POM'
import re
import xml.etree.ElementTree as ET
from pathlib import Path
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
def field(path):
    node = root.find(path, ns)
    assert node is not None and (node.text or "").strip(), "pom.xml lacks " + path
    return node.text.strip()
for path in ("m:groupId", "m:artifactId", "m:version", "m:name", "m:description", "m:url",
             "m:scm/m:url", "m:scm/m:connection", "m:developers/m:developer/m:name"):
    field(path)
assert field("m:groupId") == "com.ricemath" and field("m:artifactId") == "ricemath-finite-fields-codes"
assert {n.text for n in root.findall("m:licenses/m:license/m:name", ns)} == {"MIT License", "Apache License, Version 2.0"}
cargo = re.search(r'^version = "([^"]*)"', Path("Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)
assert field("m:version") == cargo, "pom.xml version differs from Cargo.toml"
assert root.find("m:dependencies", ns) is None, "pom.xml has a dependency"
JAVA_POM
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) JAVA_PLATFORM=linux-x86_64 ;;
  Linux-aarch64|Linux-arm64) JAVA_PLATFORM=linux-aarch64 ;;
  Darwin-x86_64) JAVA_PLATFORM=macos-x86_64 ;;
  Darwin-arm64) JAVA_PLATFORM=macos-aarch64 ;;
  *) echo "gate: unsupported platform for the Java jar" >&2; exit 1 ;;
esac
rm -rf target/java/jar-root target/java/native
mkdir -p "target/java/native/$JAVA_PLATFORM" target/java/jar-root
cp target/release/libricemath_finite_fields_codes_capi.so "target/java/native/$JAVA_PLATFORM/" 2>/dev/null \
  || cp target/release/libricemath_finite_fields_codes_capi.dylib "target/java/native/$JAVA_PLATFORM/"
cp -R target/java/classes/. target/java/jar-root/
mkdir -p target/java/jar-root/native
cp -R "target/java/native/$JAVA_PLATFORM" target/java/jar-root/native/
jar --create --file target/java/finite-fields-codes.jar -C target/java/jar-root .
env -u RICEMATH_FINITE_FIELDS_CODES_LIB java -Djava.library.path= --enable-native-access=ALL-UNNAMED -cp target/java/finite-fields-codes.jar ReplayTest target/python/fixture_results.tsv
python3 -I - <<'JAVA_PAGE'
from pathlib import Path
text = Path("java/README.md").read_text(encoding="utf-8")
example = Path("java/src/test/java/Example.java").read_text(encoding="utf-8")
assert "```java\n" + example + "```" in text, "Java example source differs from page"
expected = text.split("Output:\n\n```text\n", 1)[1].split("```", 1)[0]
assert Path("target/java/example-actual.txt").read_text(encoding="utf-8") == expected
JAVA_PAGE

step "C#: build without a package source, format check and tests (csharp/)"
dotnet build csharp/tests/RiceMath.FiniteFieldsCodes.Tests.csproj --no-incremental -c Release
dotnet format csharp/tests/RiceMath.FiniteFieldsCodes.Tests.csproj --verify-no-changes --no-restore
RICEMATH_FINITE_FIELDS_CODES_LIB="$PWD/target/release/libricemath_finite_fields_codes_capi.so" \
  dotnet run --no-build -c Release --project csharp/tests/RiceMath.FiniteFieldsCodes.Tests.csproj -- "$PWD"

step "C#: pack the NuGet package for this platform, check its metadata and run the replay from it (target/nuget)"
CS_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
case "$(uname -m)" in x86_64) CS_RID=linux-x64 ;; aarch64) CS_RID=linux-arm64 ;; *) echo "no NuGet runtime folder for $(uname -m)"; exit 1 ;; esac
rm -rf target/nuget target/nuget-native target/nuget-cache target/csharp/RiceMath.FiniteFieldsCodes.Tests-package
mkdir -p target/nuget "target/nuget-native/$CS_RID/native"
cp target/release/libricemath_finite_fields_codes_capi.so "target/nuget-native/$CS_RID/native/"
dotnet pack csharp/src/RiceMath.FiniteFieldsCodes.csproj -c Release -o target/nuget
python3 -I - "$CS_VERSION" "$CS_RID" <<'NUGET_PACKAGE'
import re
import sys
import zipfile
from pathlib import Path

version, rid = sys.argv[1], sys.argv[2]
package = Path(f"target/nuget/RiceMath.FiniteFieldsCodes.{version}.nupkg")
assert package.is_file(), f"{package} was not built"
with zipfile.ZipFile(package) as archive:
    names = archive.namelist()
    spec = archive.read("RiceMath.FiniteFieldsCodes.nuspec").decode("utf-8")
assert f"runtimes/{rid}/native/libricemath_finite_fields_codes_capi.so" in names, names
assert "README.md" in names and "lib/net10.0/RiceMath.FiniteFieldsCodes.dll" in names, names
assert "lib/net10.0/RiceMath.FiniteFieldsCodes.xml" in names, "XML documentation is missing"
assert "<id>RiceMath.FiniteFieldsCodes</id>" in spec and f"<version>{version}</version>" in spec
assert "<license type=\"expression\">MIT OR Apache-2.0</license>" in spec
assert "<readme>README.md</readme>" in spec and "<repository " in spec and "<projectUrl>https://ricemath.com/</projectUrl>" in spec
assert not re.search(r"<dependency ", spec), "the package has a dependency"
NUGET_PACKAGE
dotnet restore csharp/tests/RiceMath.FiniteFieldsCodes.Tests.csproj -p:FromPackage=true "-p:PackageVersion=$CS_VERSION" -p:RestoreSources="$PWD/target/nuget" "-p:RestorePackagesPath=$PWD/target/nuget-cache"
dotnet build csharp/tests/RiceMath.FiniteFieldsCodes.Tests.csproj --no-restore --no-incremental -c Release -p:FromPackage=true "-p:PackageVersion=$CS_VERSION"
env -u RICEMATH_FINITE_FIELDS_CODES_LIB \
  dotnet run --no-build -c Release --project csharp/tests/RiceMath.FiniteFieldsCodes.Tests.csproj -p:FromPackage=true "-p:PackageVersion=$CS_VERSION" -- "$PWD"

step "C#: csharp/pack.sh packs the package, checks its metadata and replays from it (target/csharp/pkg)"
bash csharp/pack.sh

step "R: install the package over the C library and run testthat (r/)"
rm -rf target/r
mkdir -p target/r/lib target/r/pkg
cp -R r/. target/r/pkg/
RICEMATH_FFC_INCLUDE="$PWD/capi/include" RICEMATH_FFC_LIBDIR="$PWD/target/release" \
  R CMD INSTALL --no-test-load --library="$PWD/target/r/lib" target/r/pkg
RICEMATH_FFC_FIXTURES="$PWD/tests/fixtures/values.tsv" R_LIBS="$PWD/target/r/lib" \
  Rscript -e 'library(testthat); library(ricemathfinitefieldscodes); test_dir("r/tests/testthat", stop_on_failure = TRUE)'
R_SO=target/r/lib/ricemathfinitefieldscodes/libs/ricemathfinitefieldscodes.so
if ldd "$R_SO" | grep -q 'ricemath_finite_fields_codes_capi'; then fail "the R package links the shared C library"; fi
if readelf -d "$R_SO" | grep -qi 'rpath\|runpath'; then fail "the R package stores a run path"; fi

step "Python pyo3: cargo fmt, build, clippy and test of python/pyo3; pytest of its exception classes and function parity"
PYO3_TOML=python/pyo3/Cargo.toml
cargo fmt --manifest-path "$PYO3_TOML" --check
cargo build --offline --locked $J --manifest-path "$PYO3_TOML"
cargo clippy --offline --locked $J --manifest-path "$PYO3_TOML" --all-targets -- -D warnings
cargo test --offline --locked $J --manifest-path "$PYO3_TOML"
PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_FIELDS_CODES_LIB="$PWD/target/release/libricemath_finite_fields_codes_capi.so" PYRMATHFINITEFIELDSCODES_PYO3_LIB="$PWD/python/pyo3/target/debug/lib_native_pyo3.so" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests

step "Python: wheel build with maturin (pyo3 module and ctypes layer), fresh venv install, pyo3 replay"
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing (the wheel step builds with it)"
mkdir -p target/wheels target/wheel-run
find target/wheels -maxdepth 1 -name 'pyrmathfinitefieldscodes-*.whl' -delete
bash tools/python/stage_licences.sh
(cd python && maturin build --release --locked --offline --quiet --out ../target/wheels)
python3 -I tools/python/check_wheel_licences.py target/wheels
mapfile -t WHEELS < <(find target/wheels -maxdepth 1 -name 'pyrmathfinitefieldscodes-0.1.2-cp311-abi3-*.whl')
test "${#WHEELS[@]}" -eq 1 || { echo "expected one pyrmathfinitefieldscodes abi3 wheel, found ${#WHEELS[@]}"; exit 1; }
python3 -I - "${WHEELS[0]}" <<'PY'
import re
import sys
import zipfile

names = set(zipfile.ZipFile(sys.argv[1]).namelist())
package = "pyrmathfinitefieldscodes/"
layer = ["__init__.py", "_errors.py", "_functions.py", "_native.py", "_types.py", "py.typed"]
missing = [package + name for name in layer if package + name not in names]
native = [n for n in names if re.fullmatch(r"pyrmathfinitefieldscodes/_native_pyo3\.(abi3\.so|pyd)", n)]
if missing or len(native) != 1:
    sys.exit(f"wheel content: missing ctypes layer files {missing}, pyo3 abi3 extension {native}")
# The wheel carries the three licence files, equal to the root files.
archive = zipfile.ZipFile(sys.argv[1])
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    inside = [n for n in archive.namelist() if n.endswith(".dist-info/licenses/" + name)]
    if len(inside) != 1 or archive.read(inside[0]) != open(name, "rb").read():
        sys.exit(f"wheel content: {name} is missing or differs from the root file: {inside}")
PY
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "${WHEELS[0]}"
(
  cd target/wheel-run
  unset RICEMATH_FINITE_FIELDS_CODES_LIB PYTHONPATH
  "$OLDPWD/target/wheel-venv/bin/python" -I -c 'import sys, pyrmathfinitefieldscodes as p, pyrmathfinitefieldscodes._native_pyo3 as n; sys.exit(0 if "site-packages" in p.__file__ and p.BACKEND == "pyo3" and n.__file__.endswith((".abi3.so", ".pyd")) else "not the installed pyo3 wheel: " + p.__file__ + " " + p.BACKEND)'
  PYTHONDONTWRITEBYTECODE=1 PYRMATHFINITEFIELDSCODES_BACKEND=pyo3 RICEMATH_FINITE_FIELDS_CODES_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider -rs "$OLDPWD/python/tests/test_replay.py"
)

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
mh_metric --ci matlab/
step "MATLAB: MEX gateway C lint"
MEX_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
MEX_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla)
gcc -std=c99 "${MEX_WARN[@]}" -fanalyzer "${MEX_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MEX_WARN[@]}" "${MEX_INC[@]}"
# cppcheck supports -I, but interprets -isystem as an exclusion named "system".
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-finite-fields-codes-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_finite_fields_codes_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_finitefieldscodes_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FINITE_FIELDS_CODES_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
if [ ! -d "$JS_TOOLS/node_modules/@types/node" ]; then
  fail "required tool @types/node is not installed"
fi
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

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
if [ ! -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  fail "required tool typescript-eslint is not installed"
fi
require_tool eslint
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
require_tool prettier
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else echo "SKIPPED: excel/manifest.xml is not present"; fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_FINITE_FIELDS_CODES_WASM="$PWD/target/wasm/finite_fields_codes.wasm" RICEMATH_FINITE_FIELDS_CODES_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-finite-fields-codes-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-finite-fields-codes-capi --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_finite_fields_codes_capi.a"
# Keep the GCC unwinder in the add-in; Wine must not need a separate runtime DLL.
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_finitefieldscodes.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
# Keep Clang standard headers before the Windows system headers.
XLL_INCLUDE="$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -idirafter "$XLL_INCLUDE" -std=c11 -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_finitefieldscodes.xll target/xll/fixture_results.tsv tests/fixtures tests/data/rs_gf2m.tsv
python3 -I excel-xll/tests/check_coverage.py capi/include/ricemath_finitefieldscodes.h excel-xll docs/excel-xll.md

step "COBOL: cases from the fixtures, build over the C library, replay and extra checks (cobol/)"
mkdir -p target/cobol
python3 -I cobol/tools/gen_cases.py tests/fixtures/values.tsv target/cobol/cases.txt tests/data/ntt.tsv tests/data/ntt_more.tsv
cargo build --offline --locked $J --release -p ricemath-finite-fields-codes-capi
COBOL_OUTPUT=$(cobc -x -free -I cobol/copy -j=target/cobol/cases.txt -o target/cobol/replay cobol/tests/replay.cob \
  target/release/libricemath_finite_fields_codes_capi.a -ldl -lpthread -lm)
printf '%s\n' "$COBOL_OUTPUT"
grep -q 'COBOL REPLAY OK' <<< "$COBOL_OUTPUT"
python3 -I cobol/tools/check_coverage.py capi/include/ricemath_finitefieldscodes.h cobol
python3 -I cobol/tools/gen_gf2m_cases.py tests/data/rs_gf2m.tsv target/cobol/gf2m_cases.txt
GF2M_OUTPUT=$(cobc -x -free -I cobol/copy -j=target/cobol/gf2m_cases.txt -o target/cobol/gf2m cobol/tests/gf2m.cob \
  target/release/libricemath_finite_fields_codes_capi.a -ldl -lpthread -lm)
printf '%s\n' "$GF2M_OUTPUT"
grep -q 'COBOL GF2M REPLAY OK' <<< "$GF2M_OUTPUT"
step "COBOL: example of cobol/README.md, output as in the page"
cobc -x -free -I cobol/copy -j -o target/cobol/example cobol/examples/example.cob \
  target/release/libricemath_finite_fields_codes_capi.a -ldl -lpthread -lm > target/cobol/example-actual.txt
awk '
  $0 == "<!-- expected output of cobol/examples/example.cob -->" { marker = 1; next }
  marker && /^```/ { fence++; next }
  marker && fence == 1 { print }
  fence == 2 { exit }
' cobol/README.md > target/cobol/example-expected.txt
diff -u target/cobol/example-expected.txt target/cobol/example-actual.txt

step "Ada: build with warnings as errors, format, gnatcheck, gnatprove, AUnit tests (ada/)"
node --test ada/tests/gate.test.mjs ada/tests/coverage.test.mjs
export RICEMATH_ADA_OBJ="$PWD/target/ada"
mkdir -p "$RICEMATH_ADA_OBJ/lib" "$RICEMATH_ADA_OBJ/obj"
# The gnatcheck tool is in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; fi
# Find AUnit: the project path first, then the system folder. No Alire build folder (it can be built by another GNAT).
ADA_AUNIT=""
ADA_PROJECT_PATH=${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}${ADA_SYSTEM_GPR_DIR:-/usr/share/gpr}
for gpr in ${ADA_PROJECT_PATH//:/ }; do
  if [ -f "$gpr/aunit.gpr" ]; then ADA_AUNIT="$gpr"; break; fi
done
ada_run() { # tool, then its arguments; prints one skip line when the tool is missing
  if command -v "$1" >/dev/null 2>&1; then (cd ada && "$@"); else echo "SKIPPED: $1"; fi
}
GPR=ricemath_finite_fields_codes.gpr
# gprbuild builds the Ada package and its tests: a missing gprbuild is an error, not a skipped step.
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "ERROR: the tool gprbuild is not installed: install the package gprbuild to build and test the Ada package"
  exit 1
fi
ada_run gprbuild -p -q -P $GPR
ada_run gnatformat --check -P $GPR
# gnatcheck -q prints nothing on a finding; its findings are only in gnatcheck.out (object folder).
GNATCHECK_OUT="$RICEMATH_ADA_OBJ/obj/gnatcheck.out"
if [ -d "${GNATCHECK_OUT%/*}" ]; then : > "$GNATCHECK_OUT"; fi # empty any old file (no external rm: the gate PATH may lack it)
if ! ada_run gnatcheck -q -P $GPR -rules -from=gnatcheck.rules; then
  if [ -f "$GNATCHECK_OUT" ] && grep -E '[^[:space:]]+:[0-9]+:[0-9]+' "$GNATCHECK_OUT" >/dev/null; then
    grep -E '[^[:space:]]+:[0-9]+:[0-9]+' "$GNATCHECK_OUT"
  else
    echo "gnatcheck failed with no finding that names a file, a line and a column"
    echo "looked for: $GNATCHECK_OUT"
    if [ -f "$GNATCHECK_OUT" ]; then cat "$GNATCHECK_OUT"; fi
  fi
  exit 1
fi
# Eight prover jobs: a serial proof does not end in the time of the gate,
# and one job for each core needs too much memory on a large machine.
ada_run gnatprove -P $GPR --level=2 --mode=silver -j8 -q
if [ -z "$ADA_AUNIT" ]; then
  echo "ERROR: AUnit (aunit.gpr) is not found: install AUnit (/usr/share/gpr/aunit.gpr); gprbuild is installed but the Ada tests cannot be built without it"
  exit 1
fi
GPR_PROJECT_PATH="$ADA_AUNIT${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}" gprbuild -p -q -P ada/tests/ricemath_tests.gpr
ADA_TEST_OUTPUT=$("$RICEMATH_ADA_OBJ/tests_bin/test_runner")
printf '%s\n' "$ADA_TEST_OUTPUT"
grep -q 'Failed Assertions: 0' <<< "$ADA_TEST_OUTPUT"
grep -q 'Unexpected Errors: 0' <<< "$ADA_TEST_OUTPUT"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
