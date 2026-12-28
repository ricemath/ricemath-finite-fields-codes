"""Check the user pages of the repository. Use --self-test to test the checker."""

import re
import sys
from pathlib import Path

B = "https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/"
LANGS = [
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R", "r/README.md"),
    ("Perl", "docs/perl.md"),
    ("Java", "java/README.md"),
    ("Ada", "docs/ada.md"),
    ("Kotlin", "kotlin/README.md"),
    ("Fortran", "fortran/README.md"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET", "csharp/README.md"),
    ("Excel", "docs/excel.md"),
    ("PHP", "php/README.md"),
    ("Swift", "swift/README.md"),
    ("Visual Basic", "vb/README.md"),
    ("COBOL", "cobol/README.md"),
]
LANGUAGES_LINE = "**Languages:** " + " | ".join(
    f"[{n}]({u if u.startswith('http') else B + u})" for n, u in LANGS
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    "[MIT licence]("
    + B
    + "LICENSE-MIT) or the [Apache Licence 2.0]("
    + B
    + "LICENSE-APACHE), at your option.\n\n<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = [
    "README.md",
    "python/README.md",
    "java/README.md",
    "csharp/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "r/README.md",
    "cobol/README.md",
    "fortran/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
    "docs/*.md",
    "docs/pages/*.md",
]
PLAIN = "**In plain words:**"
PREP = "<!-- package: in preparation -->"


def norm(name: str) -> str:
    """Return the name in lower case with only letters and digits."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def root_functions(lib: str) -> list[str]:
    """Return the function names that the crate root re-exports."""
    names: list[str] = []
    for block in re.findall(r"pub use [^;]*;", lib, re.DOTALL):
        inner = block[block.index("{") :] if "{" in block else block.split("::")[-1]
        names += re.findall(r"\b([a-z][a-z0-9_]*)\b", inner)
    return sorted(set(names))


def sections(text: str) -> dict[str, str | None]:
    """Map each ### header to its plain-words paragraph (None when absent)."""
    out: dict[str, str | None] = {}
    pattern = r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)"
    for m in re.finditer(pattern, text, re.DOTALL | re.MULTILINE):
        p = re.search(re.escape(PLAIN) + r"\s*(.+?)(?:\n\s*\n|\Z)", m.group(2), re.DOTALL)
        out[m.group(1).strip().strip("`")] = " ".join(p.group(1).split()) if p else None
    return out


def check_functions(text: str, roots: list[str]) -> list[str]:
    """Check that each root function has a header and a plain-words paragraph."""
    secs = sections(text)
    keys = {norm(k) for k in secs}
    errs = ["no ### header for function " + r for r in roots if norm(r) not in keys]
    errs += ["no In plain words paragraph for " + k for k, v in secs.items() if not v]
    return errs


def strip_new(k: str) -> str:
    """Remove a New prefix (Go constructors)."""
    return k[3:] if k.startswith("new") and len(k) > 3 else k


def fixed_parts(text: str, *, special: bool) -> list[str]:
    """Check the Languages line, footer, release notes and banned text."""
    errs = []
    if LANGUAGES_LINE not in text:
        errs.append("Languages line missing")
    if FOOTER not in text:
        errs.append("footer missing")
    if not special and "## Release notes" not in text:
        errs.append("## Release notes missing")
    body = text.split("\n## Technical notes", 1)[0]
    errs += ["banned text: " + b for b in BANNED if b in body]
    return errs


def function_parts(body: str, ref: dict[str, str | None]) -> list[str]:
    """Check the plain words and the omitted functions of a language page."""
    errs = []
    refn = {norm(k): v for k, v in ref.items()}
    seen = set()
    for k, v in sections(body).items():
        n = norm(k)
        key = n if n in refn else strip_new(n)
        if key not in refn:
            continue
        seen.add(key)
        if v != refn[key]:
            errs.append("plain words differ for " + k)
    omit = set()
    for line in re.findall(r"^Not in this language:\s*(.+)$", body, re.MULTILINE):
        omit |= {norm(x) for x in re.split(r"[,;]| and ", line.replace("`", ""))}
    omit = {o if o in refn else strip_new(o) for o in omit}
    errs += [
        "function missing and not listed in Not in this language: " + k
        for k in sorted(set(refn) - seen - omit)
    ]
    return errs


def check_page(
    name: str, text: str, ref: dict[str, str | None], *, special: bool = False
) -> list[str]:
    """Return the faults of one page; a page without the user-page line has none."""
    if MARK not in text:
        return []
    errs = fixed_parts(text, special=special)
    if not special and PREP not in text:
        errs += function_parts(text.split("\n## Technical notes", 1)[0], ref)
    return [name + ": " + e for e in errs]


def run(root: Path) -> list[str]:
    """Check every page of the repository under root."""
    ref_text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    roots = root_functions((root / "src/lib.rs").read_text(encoding="utf-8"))
    errs = ["functions.md: " + e for e in check_functions(ref_text, roots)]
    ref = sections(ref_text)
    for pat in PAGES:
        for f in sorted(root.glob(pat)):
            rel = str(f.relative_to(root))
            special = rel in ("docs/pages/functions.md", "docs/pages/under-construction.md")
            errs += check_page(rel, f.read_text(encoding="utf-8"), ref, special=special)
    return errs


def self_test() -> None:
    """Test the checker on small pages; raise AssertionError on a fault."""
    para = "Adds two numbers."
    ref: dict[str, str | None] = {"add": para, "mul": para}
    lines = [LANGUAGES_LINE, "## Release notes", "### Add", PLAIN + " " + para + "\n"]
    good = "\n".join([*lines, "Not in this language: mul\n", FOOTER])
    assert not check_page("p", good, ref)
    assert not check_page("p", good.replace(MARK, ""), ref)
    assert check_page("p", good.replace(LANGUAGES_LINE, "x"), ref)
    assert check_page("p", good.replace("justanyone.com", "x"), ref)
    assert check_page("p", good.replace("## Release notes", ""), ref)
    assert check_page("p", good.replace("Not in this language: mul", ""), ref)
    assert check_page("p", good.replace(para, "Other."), ref)
    assert check_page("p", good + "\nthe fixture", ref)
    assert not check_page("p", good + "\n## Technical notes\nthe fixture", ref)
    assert not check_page("p", good.replace("### Add", "### NewAdd"), ref)
    prep = f"{LANGUAGES_LINE}\n{PREP}\n## Release notes\n{FOOTER}"
    assert not check_page("p", prep, ref)
    assert check_page("p", prep.replace(PREP, ""), ref)
    assert check_page("p", prep.replace(LANGUAGES_LINE, "x"), ref)
    assert check_functions("### add\n" + PLAIN + " x\n", ["add", "mul"])
    assert check_functions("### add\nno words\n", ["add"])
    assert not check_functions("### a_dd\n" + PLAIN + " x\n", ["aDd"])
    assert root_functions("pub use a::{b_c, D};\npub use e::f;\n") == ["b_c", "f"]
    print("check_pages self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    found = run(Path(__file__).resolve().parent.parent)
    for e in found:
        print("check_pages: " + e)
    sys.exit(1 if found else 0)
