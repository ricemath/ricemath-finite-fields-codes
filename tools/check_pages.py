"""Check the user pages of the repository. Use --self-test to test the checker."""

import re
import sys
from pathlib import Path

B = "https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/"
U = B + "docs/pages/under-construction.md#"
LANGS = [
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R (under construction)", U + "r"),
    ("Perl", "docs/perl.md"),
    ("Java (under construction)", U + "java"),
    ("Ada (under construction)", U + "ada"),
    ("Kotlin (under construction)", U + "kotlin"),
    ("Fortran (under construction)", U + "fortran"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET (under construction)", U + "csharp"),
    ("Excel", "docs/excel.md"),
    ("PHP (under construction)", U + "php"),
    ("Swift (under construction)", U + "swift"),
    ("Visual Basic (under construction)", U + "vb"),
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
    "wasm/js/README.md",
    "go/README.md",
    "docs/*.md",
    "docs/pages/*.md",
]
PLAIN = "**In plain words:**"


def norm(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())


def root_functions(lib):
    names = []
    for block in re.findall(r"pub use [^;]*;", lib, re.DOTALL):
        inner = block[block.index("{") :] if "{" in block else block.split("::")[-1]
        names += re.findall(r"\b([a-z][a-z0-9_]*)\b", inner)
    return sorted(set(names))


def sections(text):
    """Map each ### header to its plain-words paragraph (None when absent)."""
    out = {}
    for m in re.finditer(
        r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", text, re.DOTALL | re.MULTILINE
    ):
        p = re.search(
            re.escape(PLAIN) + r"\s*(.+?)(?:\n\s*\n|\Z)", m.group(2), re.DOTALL
        )
        out[m.group(1).strip().strip("`")] = " ".join(p.group(1).split()) if p else None
    return out


def check_functions(text, roots):
    errs = []
    secs = sections(text)
    keys = {norm(k) for k in secs}
    for r in roots:
        if norm(r) not in keys:
            errs.append("no ### header for function " + r)
    for k, v in secs.items():
        if not v:
            errs.append("no In plain words paragraph for " + k)
    return errs


def strip_new(k):
    return k[3:] if k.startswith("new") and len(k) > 3 else k


def check_page(name, text, ref, special=False):
    errs = []
    if MARK not in text:
        return errs
    if LANGUAGES_LINE not in text:
        errs.append("Languages line missing")
    if FOOTER not in text:
        errs.append("footer missing")
    if not special and "## Release notes" not in text:
        errs.append("## Release notes missing")
    body = text.split("\n## Technical notes", 1)[0]
    for b in BANNED:
        if b in body:
            errs.append("banned text: " + b)
    if special:
        return [name + ": " + e for e in errs]
    refn = {norm(k): v for k, v in ref.items()}
    refs_all = set(refn)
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
    omit = {o if o in refs_all else strip_new(o) for o in omit}
    for k in sorted(refs_all - seen - omit):
        errs.append("function missing and not listed in Not in this language: " + k)
    return [name + ": " + e for e in errs]


def run(root):
    root = Path(root)
    ref_text = (root / "docs/pages/functions.md").read_text()
    roots = root_functions((root / "src/lib.rs").read_text())
    errs = ["functions.md: " + e for e in check_functions(ref_text, roots)]
    ref = sections(ref_text)
    files = []
    for pat in PAGES:
        files += sorted(root.glob(pat))
    for f in files:
        rel = str(f.relative_to(root))
        special = rel in ("docs/pages/functions.md", "docs/pages/under-construction.md")
        text = f.read_text()
        errs += check_page(rel, text, ref, special)
    return errs


def self_test():
    para = "Adds two numbers."
    ref = {"add": para, "mul": para}
    good = "\n".join(
        [
            LANGUAGES_LINE,
            "## Release notes",
            "### Add",
            PLAIN + " " + para + "\n",
            "Not in this language: mul\n",
            FOOTER,
        ]
    )
    assert check_page("p", good, ref) == []
    assert check_page("p", good.replace(MARK, ""), ref) == []
    assert check_page("p", good.replace(LANGUAGES_LINE, "x"), ref)
    assert check_page("p", good.replace("justanyone.com", "x"), ref)
    assert check_page("p", good.replace("## Release notes", ""), ref)
    assert check_page("p", good.replace("Not in this language: mul", ""), ref)
    assert check_page("p", good.replace(para, "Other."), ref)
    assert check_page("p", good + "\nthe fixture", ref)
    assert check_page("p", good + "\n## Technical notes\nthe fixture", ref) == []
    go = good.replace("### Add", "### NewAdd")
    assert check_page("p", go, ref) == []
    assert check_functions("### add\n" + PLAIN + " x\n", ["add", "mul"])
    assert check_functions("### add\nno words\n", ["add"])
    assert check_functions("### a_dd\n" + PLAIN + " x\n", ["aDd"]) == []
    lib = "pub use a::{b_c, D};\npub use e::f;\n"
    assert root_functions(lib) == ["b_c", "f"]
    print("check_pages self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    found = run(Path(__file__).resolve().parent.parent)
    for e in found:
        print("check_pages: " + e)
    sys.exit(1 if found else 0)
