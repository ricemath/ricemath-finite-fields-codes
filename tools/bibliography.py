"""Bibliography register: check it, or write the files that come from it.

Usage: python3 -I tools/bibliography.py (--check | --write) [--root DIR]

Inputs (under docs/): bibliography/works.toml, bibliography/functions.toml,
missing-citations.txt, bibliography/first-gaps.txt, methods/<module>.md.
Outputs of --write: bibliography/works.bib, pages/bibliography.md, the "# References" part of
the rustdoc of each public function, a "Sources" line per function in pages/functions.md and the
counts block of README.md (between the two bibliography marker lines).
Standard library only.
"""

import argparse
import re
import sys
import tomllib
from pathlib import Path
from typing import Any

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
BEGIN = "<!-- bibliography:begin -->"
END = "<!-- bibliography:end -->"
SITE = "https://github.com/ricemath/ricemath-finite-fields-codes/blob/main"
FN_RE = re.compile(r"^(\s*)pub (const )?(?:unsafe )?fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)\s*\{")

Table = dict[str, Any]
Src = dict[str, tuple[Path, int, bool]]


def slug(heading: str) -> str:
    """Return the GitHub anchor of a heading."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def scan_src(root: Path) -> Src:
    """Return the public functions: name -> (file, line index, is a const accessor)."""
    found: Src = {}
    for path in sorted((root / "src").glob("*.rs")):
        lines = path.read_text(encoding="utf-8").splitlines()
        owner = None
        for i, line in enumerate(lines):
            if line.startswith(("#[cfg(test)]", "mod tests")):
                break
            m = IMPL_RE.match(line)
            if m:
                owner = m.group(1)
            elif line.startswith("}"):
                owner = None
            f = FN_RE.match(line)
            if f:
                indent, const, name = f.groups()
                if indent and owner is None:
                    continue
                found[f"{owner}::{name}" if indent else name] = (path, i, bool(const))
    return found


def load(root: Path) -> tuple[Table, Table, dict[str, str], list[str]]:
    """Read works, functions, the gap list and the first gap list."""
    d = root / "docs"
    works = tomllib.loads((d / "bibliography/works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((d / "bibliography/functions.toml").read_text(encoding="utf-8"))
    gaps = {}
    for line in (d / "missing-citations.txt").read_text(encoding="utf-8").splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first_text = (d / "bibliography/first-gaps.txt").read_text(encoding="utf-8")
    first = [x.strip() for x in first_text.splitlines() if x.strip()]
    return works, funcs, gaps, first


def headings(root: Path, module: str) -> set[str] | None:
    """Return the anchors of docs/methods/<module>.md, or None when it is missing."""
    p = root / "docs/methods" / f"{module}.md"
    if not p.exists():
        return None
    text = p.read_text(encoding="utf-8")
    return {slug(m.group(1)) for m in re.finditer(r"^#{1,6}\s+(.+)$", text, re.MULTILINE)}


def method_ok(root: Path, entry: Table) -> bool:
    """Say whether the method key of an entry names an existing heading."""
    m = re.fullmatch(r"docs/methods/(\w+)\.md#(.+)", entry.get("method", ""))
    if not m:
        return False
    heads = headings(root, m.group(1))
    return heads is not None and m.group(2) in heads


def label(work: Table) -> str:
    """Return a short label such as "Lidl and Niederreiter 1997"."""
    names = [a.split(",")[0].strip() for a in work.get("authors", [])]
    if len(names) == 1:
        who = names[0]
    elif len(names) == 2:
        who = " and ".join(names)
    else:
        who = names[0] + " et al." if names else "unknown"
    return f"{who} {work.get('year', '')}".strip()


def lookup(funcs: Table, name: str) -> Table | None:
    """Return the entry of a function, or the entry of its type accessors."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::", maxsplit=1)[0] + "::*")
    return None


def has_entry(funcs: Table, src: Src, name: str) -> bool:
    """Say whether a function has its own entry or is covered by a type accessor entry."""
    return lookup(funcs, name) is not None and (name in funcs or src[name][2])


def complete(root: Path, funcs: Table, name: str, seen: tuple[str, ...] = ()) -> bool:
    """Say whether a function is complete in the sense of the README."""
    e = lookup(funcs, name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(root, funcs, e.get("of", ""), (*seen, name))
    if kind in ("definition", "derived"):
        return method_ok(root, e)
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
        for r in e.get("refs", [])
    )


def read_words(ref: Table) -> str:
    """Say in plain words what was read."""
    r = ref.get("read")
    if r == "direct":
        return "read directly"
    if r == "via":
        return f"read through {ref.get('via')}"
    return "not read"


def check_names(src: Src, funcs: Table, gaps: dict[str, str], first: list[str]) -> list[str]:
    """Check that every name of a list exists in src/ and that gaps are in first-gaps."""
    errs = []
    for name in gaps:
        if name not in first:
            errs.append(
                f"{name}: not in first-gaps.txt; the gap list may only shrink, "
                "so remove it from missing-citations.txt"
            )
        if name not in src:
            errs.append(f"{name}: not found in src/; remove the line from missing-citations.txt")
    errs.extend(
        f"{n}: in first-gaps.txt but not found in src/; remove the line"
        for n in first
        if n not in src
    )
    for name in funcs:
        if name.endswith("::*"):
            if not any(k.startswith(name[:-1]) for k in src):
                errs.append(f"{name}: no function of that type in src/; remove the entry")
        elif name not in src:
            errs.append(f"{name}: not found in src/; remove the entry or fix the name")
    return errs


def check_ref(name: str, ref: Table, works: Table) -> list[str]:
    """Check one ref of one entry."""
    errs = []
    if ref.get("work") not in works:
        errs.append(f"{name}: ref names no work ({ref.get('work')}); add it to works.toml")
    if ref.get("read") not in READS:
        errs.append(f"{name}: read must be direct, via or none")
    if ref.get("role") not in ROLES:
        errs.append(f"{name}: role must be one of {sorted(ROLES)}")
    if ref.get("read") == "via" and ref.get("via") not in works:
        errs.append(f"{name}: read via needs via = the key of a work that was read")
    if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
        errs.append(f"{name}: a direct or via ref needs a locator (page, section or theorem)")
    return errs


def check_entries(root: Path, src: Src, works: Table, funcs: Table) -> list[str]:
    """Check the form of each entry of functions.toml."""
    errs = []
    for name, e in funcs.items():
        kind = e.get("kind")
        if kind not in KINDS:
            errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if e.get("of") not in funcs and e.get("of") not in src:
                errs.append(f"{name}: same-as needs of = an existing function")
            continue
        if not method_ok(root, e):
            errs.append(
                f"{name}: method heading is missing; write a section and set "
                'method = "docs/methods/<module>.md#<heading>"'
            )
        for r in e.get("refs", []):
            errs.extend(check_ref(name, r, works))
    return errs


def check_coverage(root: Path, src: Src, funcs: Table, gaps: dict[str, str]) -> list[str]:
    """Check that each public function has an entry or a gap line, and the gap list is true."""
    errs = []
    for name in src:
        covered = has_entry(funcs, src, name)
        if not covered and name not in gaps:
            errs.append(
                f"{name}: public function has no entry; add it to functions.toml "
                "(and a method section), or to missing-citations.txt"
            )
        done = covered and complete(root, funcs, name)
        if covered and not done and name not in gaps:
            errs.append(
                f"{name}: not complete (needs a ref with locator and read direct or via, "
                "or a definition with a method section); add it to missing-citations.txt"
            )
        if done and name in gaps:
            errs.append(f"{name}: is complete; remove it from missing-citations.txt")
    return errs


def spec_blocks(text: str) -> list[tuple[str | None, str | None]]:
    """Return (work, read) of each citation block of a spec."""
    blocks: list[tuple[str | None, str | None]] = []
    work = read = None
    for line in (*text.splitlines(), "  - source: end"):
        if re.match(r"^\s+-\s+source:", line):
            if work is not None or read is not None:
                blocks.append((work, read))
            work = read = None
        m = re.match(r"^\s+work:\s*(\S+)", line)
        if m:
            work = m.group(1)
        m = re.match(r"^\s+read:\s*(\S+)", line)
        if m:
            read = m.group(1)
    return blocks


def check_specs(root: Path, works: Table, funcs: Table) -> list[str]:
    """Check that a spec citation does not say more than the register."""
    errs = []
    used_read = {
        r["work"]
        for e in funcs.values()
        for r in e.get("refs", [])
        if r.get("read") in ("direct", "via")
    }
    for spec in sorted((root / "spec").glob("*.yaml")):
        for w, r in spec_blocks(spec.read_text(encoding="utf-8")):
            if w is None:
                continue
            if w not in works:
                errs.append(f"{spec.name}: citation work {w} is not in works.toml")
            elif r != "none" and w not in used_read:
                errs.append(
                    f"{spec.name}: citation of {w} says read: {r}, but the register has no "
                    "direct or via ref; write read: none"
                )
    return errs


def check(root: Path, src: Src, reg: tuple[Table, Table, dict[str, str], list[str]]) -> list[str]:
    """Return every error of the register."""
    works, funcs, gaps, first = reg
    return [
        *check_names(src, funcs, gaps, first),
        *check_entries(root, src, works, funcs),
        *check_coverage(root, src, funcs, gaps),
        *check_specs(root, works, funcs),
    ]


def counts(root: Path, src: Src, funcs: Table, gaps: dict[str, str]) -> tuple[int, int, int, int]:
    """Return (public functions, with entry, complete, in the gap list)."""
    covered = [n for n in src if has_entry(funcs, src, n)]
    done = [n for n in covered if complete(root, funcs, n)]
    return len(src), len(covered), len(done), len(gaps)


def bibtex(works: Table) -> str:
    """Return works.bib."""
    out = []
    for key in sorted(works):
        w = works[key]
        typ = {"paper": "article", "book": "book", "report": "techreport"}.get(
            w.get("kind"), "misc"
        )
        out.extend(
            (
                f"@{typ}{{{key},",
                "  author = {" + " and ".join(w.get("authors", [])) + "},",
                "  title = {" + w.get("title", "") + "},",
            )
        )
        container = "journal" if typ == "article" else "howpublished"
        for k_toml, k_bib in (
            ("container", container),
            ("volume", "volume"),
            ("issue", "number"),
            ("pages", "pages"),
            ("publisher", "publisher"),
            ("edition", "edition"),
            ("doi", "doi"),
            ("url", "url"),
        ):
            if k_toml in w:
                out.append(f"  {k_bib} = {{{w[k_toml]}}},")
        out.append(f"  year = {{{w.get('year', '')}}}")
        out.extend(("}", ""))
    return "\n".join(out) + "\n"


def citation_text(w: Table) -> str:
    """Return a one-line citation."""
    parts = [", ".join(w.get("authors", [])), f"({w.get('year', '')})", w.get("title", "")]
    parts.extend(
        str(w[k]) if k in {"container", "publisher"} else f"{k} {w[k]}"
        for k in ("container", "volume", "issue", "pages", "publisher", "edition")
        if k in w
    )
    return "; ".join(p for p in parts if p)


def page(root: Path, src: Src, works: Table, funcs: Table, gaps: dict[str, str]) -> str:
    """Return docs/pages/bibliography.md."""
    total, covered, done, ngap = counts(root, src, funcs, gaps)
    out = [
        "# Bibliography",
        "",
        (
            "This page lists the works that the methods of the library come from, "
            "and the functions that use each one."
        ),
        (
            'A work that nobody read is marked "not read". Its functions stay in the list of '
            "gaps until a source is read or a full derivation is written."
        ),
        "",
        (
            f"Public functions: {total}. With an entry: {covered}. Complete: {done}. "
            f"In the gap list: {ngap}."
        ),
        "",
    ]
    for key in sorted(works):
        w = works[key]
        out += [
            f"## {label(w)}",
            "",
            f"Key `{key}`. {citation_text(w)}. Checked: {w.get('checked', 'no')}.",
            "",
        ]
        users = [
            f"- `{n}` ({r.get('role')}; locator {r.get('locator')}; {read_words(r)})"
            for n in sorted(funcs)
            for r in funcs[n].get("refs", [])
            if r.get("work") == key
        ]
        out += users or ["No function uses this work yet."]
        out.append("")
    out += ["## Functions in the gap list", ""]
    out += [f"- `{n}`: {gaps[n]}" for n in sorted(gaps)] or ["None."]
    return "\n".join(out) + "\n"


def sources_text(root: Path, funcs: Table, works: Table, name: str) -> str:
    """Return the Sources line of one function for functions.md."""
    e = lookup(funcs, name) or {}
    if e.get("kind") == "same-as":
        return f"Same as `{e.get('of')}`."
    refs = [
        f"{label(works[r['work']])} ({read_words(r)})"
        for r in e.get("refs", [])
        if r.get("work") in works
    ]
    head = ", ".join(refs) if refs else "no outside source needed"
    tail = "Complete." if complete(root, funcs, name) else "Still a gap: no source was read for it."
    return f"{head}. Method: `{e.get('method')}`. {tail}"


def references_block(indent: str, e: Table, works: Table) -> list[str]:
    """Return the "# References" doc lines of one entry."""
    block = [f"{indent}///", f"{indent}/// # References"]
    if e["kind"] == "same-as":
        block.append(f"{indent}/// - Same as `{e.get('of')}`.")
    else:
        block.append(f"{indent}/// - Method: `{e.get('method', '')}`.")
    block.extend(
        f"{indent}/// - {r.get('role')}: `{label(works[r['work']])}`, "
        f"locator {r.get('locator')}, {read_words(r)}."
        for r in e.get("refs", [])
        if r.get("work") in works
    )
    return block


def new_doc(lines: list[str], start: int, end: int, e: Table | None, works: Table) -> list[str]:
    """Return the doc lines lines[start:end] with the References part set from the entry."""
    doc = lines[start:end]
    for k, d in enumerate(doc):
        if d.strip() == "/// # References":
            doc = doc[:k]
            while doc and doc[-1].strip() == "///":
                doc.pop()
            break
    if e is not None:
        indent = re.match(r"\s*", lines[end - 1]).group(0)  # type: ignore[union-attr]
        doc = doc + references_block(indent, e, works)
    return doc


def rewrite_rs(src: Src, works: Table, funcs: Table) -> dict[Path, str]:
    """Return the new text of each src file."""
    by_file: dict[Path, list[tuple[int, str]]] = {}
    for name, (path, i, _) in src.items():
        by_file.setdefault(path, []).append((i, name))
    outputs = {}
    for path, items in by_file.items():
        lines = path.read_text(encoding="utf-8").splitlines()
        for i, name in sorted(items, reverse=True):
            end = i
            while end > 0 and lines[end - 1].lstrip().startswith("#["):
                end -= 1
            start = end
            while start > 0 and lines[start - 1].lstrip().startswith("///"):
                start -= 1
            if start == end:
                continue
            e = lookup(funcs, name) if has_entry(funcs, src, name) else None
            lines[start:end] = new_doc(lines, start, end, e, works)
        outputs[path] = "\n".join(lines) + "\n"
    return outputs


def rewrite_functions_page(root: Path, src: Src, works: Table, funcs: Table) -> dict[Path, str]:
    """Return the new docs/pages/functions.md with one Sources line per function."""
    p = root / "docs/pages/functions.md"
    if not p.exists():
        return {}
    lines: list[str] = []
    for line in p.read_text(encoding="utf-8").splitlines():
        if line.startswith("**Sources:**"):
            if lines and lines[-1] == "":
                lines.pop()
            continue
        lines.append(line)
    result: list[str] = []
    name = ""
    k = 0
    while k < len(lines):
        m = re.match(r"^### (\S+)$", lines[k])
        if m:
            name = m.group(1)
        result.append(lines[k])
        if lines[k].startswith("**Method:**") and name in src and has_entry(funcs, src, name):
            while k + 1 < len(lines) and lines[k + 1] != "":
                k += 1
                result.append(lines[k])
            result += ["", "**Sources:** " + sources_text(root, funcs, works, name)]
        k += 1
    return {p: "\n".join(result) + "\n"}


def rewrite_readme(root: Path, src: Src, funcs: Table, gaps: dict[str, str]) -> dict[Path, str]:
    """Return the new README.md with the counts block."""
    p = root / "README.md"
    if not p.exists():
        return {}
    text = p.read_text(encoding="utf-8")
    if BEGIN not in text or END not in text:
        return {p: text}
    total, _, done, ngap = counts(root, src, funcs, gaps)
    block = (
        f"{BEGIN}\nSources and methods: {done} of {total} public functions are complete in the "
        f"[bibliography]({SITE}/docs/pages/bibliography.md); {ngap} are still gaps.\n{END}"
    )
    pattern = re.escape(BEGIN) + ".*?" + re.escape(END)
    return {p: re.sub(pattern, lambda _: block, text, flags=re.DOTALL)}


def expected(
    root: Path, src: Src, reg: tuple[Table, Table, dict[str, str], list[str]]
) -> dict[Path, str]:
    """Return the text each written file must have."""
    works, funcs, gaps, _ = reg
    files = {
        root / "docs/bibliography/works.bib": bibtex(works),
        root / "docs/pages/bibliography.md": page(root, src, works, funcs, gaps),
    }
    files.update(rewrite_rs(src, works, funcs))
    files.update(rewrite_functions_page(root, src, works, funcs))
    files.update(rewrite_readme(root, src, funcs, gaps))
    return files


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser()
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    args = ap.parse_args(argv)
    root = Path(args.root)
    src = scan_src(root)
    reg = load(root)
    errs = check(root, src, reg)
    files = expected(root, src, reg)
    if args.write:
        if errs:
            sys.stderr.write("\n".join(errs) + "\n")
            return 1
        for path, text in files.items():
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
        return 0
    errs.extend(
        f"{path.relative_to(root)}: differs from what --write gives; "
        "run: python3 -I tools/bibliography.py --write"
        for path, text in files.items()
        if not path.exists() or path.read_text(encoding="utf-8") != text
    )
    readme = root / "README.md"
    if readme.exists() and BEGIN not in readme.read_text(encoding="utf-8"):
        errs.append(f"README.md: add the two marker lines {BEGIN} and {END}")
    if errs:
        sys.stderr.write("bibliography check failed:\n" + "\n".join(errs) + "\n")
        return 1
    sys.stdout.write("bibliography check: ok\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
