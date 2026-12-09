"""Fail when a workflow pins a known-bad action or a uses: sha that is not 40 lowercase hex.

The publish action pin aef6c9b6... names a commit that does not exist in
pypa/gh-action-pypi-publish, so the publish job fails with "manifest unknown".
The gate has no network, so it checks only the
text of the workflow files under .github/workflows/. Standard library only.
Run with --self-test to check the rule itself.
"""

import re
import sys
from pathlib import Path

BAD_PUBLISH_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"uses:\s*([\w./-]+)@([^\s#]+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")
WORKFLOWS = Path(".github/workflows")


def pin_problems(text: str, name: str) -> list[str]:
    """Return one message per bad pin line in text, naming the file and line number."""
    problems: list[str] = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PUBLISH_PIN in line:
            problems.append(f"{name}:{number}: pins the nonexistent {BAD_PUBLISH_PIN}")
            continue
        match = USES.search(line)
        if match and not FULL_SHA.fullmatch(match.group(2)):
            problems.append(f"{name}:{number}: {match.group(1)} is not pinned to a 40-hex sha")
    return problems


def self_test() -> None:
    """Check the rule on a bad pin, a short sha and a correct file."""
    bad = f"      - uses: {BAD_PUBLISH_PIN} # v1.14.3\n"
    assert pin_problems(bad, "bad.yml") == [f"bad.yml:1: pins the nonexistent {BAD_PUBLISH_PIN}"]
    short = "      - uses: actions/checkout@11bd719 # v4\n"
    assert pin_problems(short, "short.yml") == [
        "short.yml:1: actions/checkout is not pinned to a 40-hex sha"
    ]
    good = (
        "      - uses: pypa/gh-action-pypi-publish"
        "@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
        "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n"
    )
    assert pin_problems(good, "good.yml") == []
    print("check_action_pins: self-test passed")


def main() -> None:
    """Scan the workflow files, or run the self-test with --self-test."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    found: list[str] = []
    for path in sorted(WORKFLOWS.glob("*.yml")):
        found.extend(pin_problems(path.read_text(encoding="utf-8"), str(path)))
    if found:
        raise SystemExit("bad action pin in a workflow:\n" + "\n".join(found))
    print("check_action_pins: all action pins are full shas and none is the bad publish pin")


if __name__ == "__main__":
    main()
