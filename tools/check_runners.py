"""Fail when a workflow file under .github/workflows/ names a retired macOS runner.

GitHub retired the runners macos-13 and macos-14. A job on them never starts, so the
gate rejects them. Standard library only. Run with --self-test to check the rule itself.
"""

import re
import sys
from pathlib import Path

RETIRED = re.compile(r"macos-1[34](?![0-9])")
WORKFLOWS = Path(".github/workflows")


def retired_lines(text: str) -> list[tuple[int, str]]:
    """Return the (number, line) pairs of text that name a retired runner."""
    return [(n, line) for n, line in enumerate(text.splitlines(), 1) if RETIRED.search(line)]


def self_test() -> None:
    """Check the rule on known good and bad lines."""
    assert retired_lines("runs-on: macos-13\n") == [(1, "runs-on: macos-13")]
    assert retired_lines("os: macos-14, target: aarch64\n") != []
    assert retired_lines("runs-on: macos-15-intel\n") == []
    assert retired_lines("runs-on: macos-15\n") == []
    assert retired_lines("runs-on: macos-latest\n") == []
    assert retired_lines("runs-on: macos-130\n") == []
    print("check_runners: self-test passed")


def main() -> None:
    """Scan the workflow files, or run the self-test with --self-test."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    found: list[str] = []
    for path in sorted(WORKFLOWS.glob("*.yml")):
        for number, line in retired_lines(path.read_text(encoding="utf-8")):
            found.append(f"{path}:{number}: {line.strip()}")
    if found:
        report = "\n".join(found)
        raise SystemExit("retired macOS runner (macos-13 or macos-14) in a workflow:\n" + report)
    print("check_runners: no retired macOS runner in .github/workflows")


if __name__ == "__main__":
    main()
