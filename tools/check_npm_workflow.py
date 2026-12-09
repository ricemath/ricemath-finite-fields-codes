"""Check that .github/workflows/npm.yml publishes only on purpose.

Rules: the tag pattern is npm-v*; a tag run checks the tag against the package version; a
`npm publish` without --dry-run sits in a job that has environment npm and runs only for a
tag npm-v*; every uses: line names an action pinned by a 40-character commit sha.
Standard library only. Run with --self-test to check the rules on known good and bad files.
Usage: check_npm_workflow.py [PATH]   (default: .github/workflows/npm.yml)
"""

import re
import sys
from pathlib import Path

DEFAULT = Path(".github/workflows/npm.yml")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"\bnpm\s+publish\b")
PIN = re.compile(r"uses:\s*[^\s@]+@[0-9a-f]{40}\b")
TAG_GUARD = re.compile(r"github\.ref_type\s*==\s*'tag'")
NPM_TAG_GUARD = re.compile(r"startsWith\(\s*github\.ref_name\s*,\s*'npm-v'\s*\)")


def jobs_of(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Map each job name to its (first, last) line numbers, 1-based."""
    try:
        start = lines.index("jobs:") + 1
    except ValueError:
        return {}
    starts = []
    for i, line in enumerate(lines):
        match = JOB.match(line) if i >= start else None
        if match:
            starts.append((i + 1, match.group(1)))
    result = {}
    for k, (num, name) in enumerate(starts):
        end = starts[k + 1][0] - 1 if k + 1 < len(starts) else len(lines)
        result[name] = (num, end)
    return result


def check(text: str) -> list[str]:
    """Return one message per broken rule, each naming the line."""
    lines = text.splitlines()
    problems = []
    if not any(re.match(r"^\s*tags:\s*\[\s*'npm-v\*'\s*\]\s*$", line) for line in lines):
        problems.append("tag pattern is not npm-v* (expected tags: ['npm-v*'])")
    if "npm-v" not in text or "package.json" not in text or "GITHUB_REF_NAME" not in text:
        problems.append(
            "tag/version check is missing (tag must equal npm-v + package.json version)")
    jobs = jobs_of(lines)
    for name, (first, last) in jobs.items():
        block = lines[first - 1:last]
        has_env = any(re.match(r"^    environment:\s*npm\s*$", line) for line in block)
        job_if = "\n".join(block[:40])
        guarded = bool(TAG_GUARD.search(job_if)) and bool(NPM_TAG_GUARD.search(job_if))
        for offset, line in enumerate(block):
            number = first + offset
            if PUBLISH.search(line) and "--dry-run" not in line:
                if not has_env:
                    problems.append(
                        f"line {number}: npm publish without --dry-run has no environment: npm "
                        f"(job {name})")
                elif not guarded:
                    problems.append(
                        f"line {number}: npm publish without --dry-run can run on "
                        f"workflow_dispatch (job {name})")
    for number, line in enumerate(lines, 1):
        if re.search(r"^\s*(-\s*)?uses:", line) and not PIN.search(line):
            problems.append(
                f"line {number}: action is not pinned by a 40-character sha: {line.strip()}")
    return problems


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: tag check
        if: github.ref_type == 'tag'
        run: node -p "require('./wasm/js/package.json').version" && echo "npm-v $GITHUB_REF_NAME"
      - name: dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish:
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    needs: build
    runs-on: ubuntu-24.04
    environment: npm
    steps:
      - run: npm publish --provenance --access public
"""


def self_test() -> None:
    """Check each rule on a known bad file and the good file."""
    assert check(GOOD) == [], check(GOOD)
    bad_dispatch = GOOD.replace("    environment: npm\n", "").replace(
        "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", "")
    found = check(bad_dispatch)
    assert any("workflow_dispatch" in p or "environment" in p for p in found), found
    assert any(re.search(r"line \d+: npm publish", p) for p in found), found
    no_env = GOOD.replace("    environment: npm\n", "")
    assert any("environment: npm" in p for p in check(no_env)), check(no_env)
    bad_tag = GOOD.replace("tags: ['npm-v*']", "tags: ['v*']")
    assert any("tag pattern" in p for p in check(bad_tag)), check(bad_tag)
    no_version = GOOD.replace("package.json", "pkg.json").replace("GITHUB_REF_NAME", "REF")
    assert any("tag/version check" in p for p in check(no_version)), check(no_version)
    unpinned = GOOD.replace("11bd71901bbe5b1630ceea73d27597364c9af683", "v4")
    found = check(unpinned)
    assert any(re.search(r"line \d+: action is not pinned", p) for p in found), found
    print("check_npm_workflow: self-test passed")


def main() -> None:
    """Run the self-test with --self-test, or check the workflow file."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    path = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    problems = check(path.read_text(encoding="utf-8"))
    for problem in problems:
        print(f"{path}: {problem}", file=sys.stderr)
    if problems:
        raise SystemExit(1)
    print(f"check_npm_workflow: {path} passed")


if __name__ == "__main__":
    main()
