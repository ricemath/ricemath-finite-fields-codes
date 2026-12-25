"""Check that user-facing text has no internal work words.

Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "FFCODES-" followed by three more words in capitals joined by "-";
  - "Row " or "task " before a word in capitals that starts with "FFCODES-".

Read: README.md, CHANGELOG.md, */README.md (not cobol/), docs/*.md, docs/pages/,
docs/guide/, docs/validation/, the citation fields of spec/ and the doc comments of src/.
Use --self-test to test the checker.
"""

import re
import sys
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry has a reason.
# No such file is exempt at present: every scanned file is clean.
EXEMPT: dict[str, str] = {}

CITE_KEYS = ("source", "via", "read", "locator", "note")

RULES = [
    ("plan row", re.compile(r"\bplan rows?\b")),
    ("task name", re.compile(r"\bFFCODES-(?:[A-Z0-9]+-){2}[A-Z0-9]+\b")),
    ("row or task before FFCODES- name", re.compile(r"\b(?:[Rr]ow|[Tt]ask) `?FFCODES-")),
]


def check_line(path: str, num: int, text: str, out: list[str]) -> None:
    """Append a message to out for each rule that text breaks."""
    for label, rx in RULES:
        if rx.search(text):
            out.append(f"{path}:{num}: {label}: {text.strip()}")


def md_lines(path: Path) -> Iterator[tuple[int, str]]:
    """Yield (number, text) for lines outside fenced code blocks."""
    fenced = False
    for num, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if text.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield num, text


def page_files(root: Path) -> list[Path]:
    """Return the files that a user page can show, under root."""
    files = [root / "README.md", root / "CHANGELOG.md"]
    files += sorted(root.glob("*/README.md"))
    files += sorted(root.glob("docs/*.md"))
    for d in ("docs/pages", "docs/guide", "docs/validation"):
        files += sorted((root / d).rglob("*.md")) if (root / d).is_dir() else []
    out = []
    for f in files:
        if not f.is_file() or f.relative_to(root).parts[0] == "cobol":
            continue
        rel = f.relative_to(root).as_posix()
        if any(rel.startswith(e) for e in EXEMPT):
            continue
        out.append(f)
    return out


def check_repo(root: Path = ROOT) -> list[str]:
    """Return every problem found under root, one message per line."""
    problems: list[str] = []
    for f in page_files(root):
        for num, text in md_lines(f):
            check_line(f.relative_to(root).as_posix(), num, text, problems)
    keys = "|".join(CITE_KEYS)
    for f in sorted((root / "spec").glob("*.yaml")):
        for num, text in enumerate(f.read_text(encoding="utf-8").splitlines(), 1):
            m = re.match(rf"\s*(?:- )?({keys}):\s*(.*)", text)
            if m:
                check_line(f.relative_to(root).as_posix(), num, m.group(2), problems)
    for f in sorted((root / "src").rglob("*.rs")):
        for num, text in enumerate(f.read_text(encoding="utf-8").splitlines(), 1):
            if re.match(r"\s*//[/!]", text):
                check_line(f.relative_to(root).as_posix(), num, text, problems)
    return problems


def self_test() -> int:
    """Run the rule self-test; return 0 when every case holds."""
    cases = [
        ("the plan row for it", True),
        ("see the plan rows", True),
        ("FFCODES-REED-SOLOMON-OVER-GF-2-M-RS is a name", True),
        ("Row `FFCODES-PYTHON-1` writes this", True),
        ("task FFCODES-DOCS-X", True),
        ("RM-ERROR-DETAIL and RM-FACTOR are COBOL names", False),
        ("The specification is in spec/bch.yaml", False),
        ("plan_ask is an internal name", False),
    ]
    bad = []
    for text, want in cases:
        out: list[str] = []
        check_line("t", 1, text, out)
        if bool(out) != want:
            bad.append(text)
    if bad:
        print("self-test FAILED:", bad)
        return 1
    print("self-test OK")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or the repository check; return the exit status."""
    if "--self-test" in argv:
        return self_test()
    problems = check_repo()
    for p in problems:
        print(p)
    if problems:
        print(f"check_user_text: {len(problems)} problem(s)")
        return 1
    print("check_user_text: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
