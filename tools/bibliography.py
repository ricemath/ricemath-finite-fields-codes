#!/usr/bin/env python3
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

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
BEGIN = "<!-- bibliography:begin -->"
END = "<!-- bibliography:end -->"
FN_RE = re.compile(r"^(\s*)pub (const )?(?:unsafe )?fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)\s*\{")


def slug(heading):
    """GitHub anchor of a heading."""
    s = re.sub(r"[^\w\- ]", "", heading.strip().lower())
    return s.replace(" ", "-")


def scan_src(root):
    """Public functions: {name: (file, line index, is_const_accessor)}."""
    found = {}
    for path in sorted((root / "src").glob("*.rs")):
        lines = path.read_text(encoding="utf-8").splitlines()
        owner = None
        for i, line in enumerate(lines):
            if line.startswith("#[cfg(test)]") or line.startswith("mod tests"):
                break
            m = IMPL_RE.match(line)
            if m:
                owner = m.group(1)
            elif line.startswith("}"):
                owner = None
            m = FN_RE.match(line)
            if m:
                indent, const, name = m.groups()
                if indent and owner is None:
                    continue
                key = f"{owner}::{name}" if indent else name
                found[key] = (path, i, bool(const))
    return found


def load(root):
    d = root / "docs"
    works = tomllib.loads((d / "bibliography/works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((d / "bibliography/functions.toml").read_text(encoding="utf-8"))
    gaps = {}
    for line in (d / "missing-citations.txt").read_text(encoding="utf-8").splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first = [x.strip() for x in (d / "bibliography/first-gaps.txt").read_text(encoding="utf-8").splitlines() if x.strip()]
    return works, funcs, gaps, first


def headings(root, module):
    p = root / "docs/methods" / f"{module}.md"
    if not p.exists():
        return None
    return {slug(m.group(1)) for m in re.finditer(r"^#{1,6}\s+(.+)$", p.read_text(encoding="utf-8"), re.M)}


def method_ok(root, entry):
    target = entry.get("method", "")
    m = re.fullmatch(r"docs/methods/(\w+)\.md#(.+)", target)
    if not m:
        return False
    heads = headings(root, m.group(1))
    return heads is not None and m.group(2) in heads


def label(work):
    names = [a.split(",")[0].strip() for a in work.get("authors", [])]
    who = names[0] if len(names) == 1 else " and ".join(names) if len(names) == 2 else (names[0] + " et al." if names else "unknown")
    return f"{who} {work.get('year', '')}".strip()


def lookup(funcs, name):
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::")[0] + "::*")
    return None


def complete(root, funcs, name, seen=()):
    e = lookup(funcs, name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(root, funcs, e.get("of", ""), seen + (name,))
    if kind in ("definition", "derived"):
        return method_ok(root, e)
    return any(r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
               for r in e.get("refs", []))


def read_words(ref):
    r = ref.get("read")
    if r == "direct":
        return "read directly"
    if r == "via":
        return f"read through {ref.get('via')}"
    return "not read"


def check(root, src, works, funcs, gaps, first):
    errs = []
    for name in gaps:
        if name not in first:
            errs.append(f"{name}: not in first-gaps.txt; the gap list may only shrink, so remove it from missing-citations.txt")
        if name not in src:
            errs.append(f"{name}: not found in src/; remove the line from missing-citations.txt")
    for name in first:
        if name not in src:
            errs.append(f"{name}: in first-gaps.txt but not found in src/; remove the line")
    for name, e in funcs.items():
        if name.endswith("::*"):
            if not any(k.startswith(name[:-1]) for k in src):
                errs.append(f"{name}: no function of that type in src/; remove the entry")
        elif name not in src:
            errs.append(f"{name}: not found in src/; remove the entry or fix the name")
        kind = e.get("kind")
        if kind not in KINDS:
            errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if e.get("of") not in funcs and e.get("of") not in src:
                errs.append(f"{name}: same-as needs of = an existing function")
            continue
        if not method_ok(root, e):
            errs.append(f"{name}: method heading is missing; write a section and set method = \"docs/methods/<module>.md#<heading>\"")
        for r in e.get("refs", []):
            if r.get("work") not in works:
                errs.append(f"{name}: ref names no work ({r.get('work')}); add it to works.toml")
            if r.get("read") not in READS:
                errs.append(f"{name}: read must be direct, via or none")
            if r.get("role") not in ROLES:
                errs.append(f"{name}: role must be one of {sorted(ROLES)}")
            if r.get("read") == "via" and r.get("via") not in works:
                errs.append(f"{name}: read via needs via = the key of a work that was read")
            if r.get("read") in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
                errs.append(f"{name}: a direct or via ref needs a locator (page, section or theorem)")
    for name in src:
        covered = lookup(funcs, name) is not None and (name in funcs or src[name][2])
        if not covered and name not in gaps:
            errs.append(f"{name}: public function has no entry; add it to functions.toml (and a method section), or to missing-citations.txt")
        if covered and name not in gaps and not complete(root, funcs, name):
            errs.append(f"{name}: not complete (needs a ref with locator and read direct or via, or a definition with a method section); add it to missing-citations.txt")
        if name in gaps and covered and complete(root, funcs, name):
            errs.append(f"{name}: is complete; remove it from missing-citations.txt")
    used_read = {r["work"] for e in funcs.values() for r in e.get("refs", []) if r.get("read") in ("direct", "via")}
    for spec in sorted((root / "spec").glob("*.yaml")):
        work = read = None
        blocks = []
        for line in spec.read_text(encoding="utf-8").splitlines() + ["  - source: end"]:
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
        for w, r in blocks:
            if w is not None and w not in works:
                errs.append(f"{spec.name}: citation work {w} is not in works.toml")
            elif w is not None and r != "none" and w not in used_read:
                errs.append(f"{spec.name}: citation of {w} says read: {r}, but the register has no direct or via ref; write read: none")
    return errs


def counts(src, funcs, gaps, root):
    total = len(src)
    covered = [n for n in src if lookup(funcs, n) is not None and (n in funcs or src[n][2])]
    done = [n for n in covered if complete(root, funcs, n)]
    return total, len(covered), len(done), len(gaps)


def bibtex(works):
    out = []
    for key in sorted(works):
        w = works[key]
        typ = {"paper": "article", "book": "book", "report": "techreport"}.get(w.get("kind"), "misc")
        out.append(f"@{typ}{{{key},")
        out.append("  author = {" + " and ".join(w.get("authors", [])) + "},")
        out.append("  title = {" + w.get("title", "") + "},")
        for k_toml, k_bib in (("container", "journal" if typ == "article" else "howpublished"), ("volume", "volume"),
                              ("issue", "number"), ("pages", "pages"), ("publisher", "publisher"),
                              ("edition", "edition"), ("doi", "doi"), ("url", "url")):
            if k_toml in w:
                out.append(f"  {k_bib} = {{{w[k_toml]}}},")
        out.append(f"  year = {{{w.get('year', '')}}}")
        out.append("}")
        out.append("")
    return "\n".join(out)


def citation_text(w):
    parts = [", ".join(w.get("authors", [])), f"({w.get('year', '')})", w.get("title", "")]
    for k in ("container", "volume", "issue", "pages", "publisher", "edition"):
        if k in w:
            parts.append(f"{k} {w[k]}" if k in ("volume", "issue", "pages", "edition") else str(w[k]))
    return "; ".join(p for p in parts if p)


def page(src, works, funcs, gaps, root):
    total, covered, done, ngap = counts(src, funcs, gaps, root)
    out = ["# Bibliography", "",
           "This page lists the works that the methods of the library come from, and the functions that use each one.",
           "A work that nobody read is marked \"not read\". Its functions stay in the list of gaps until a source is read or a full derivation is written.", "",
           f"Public functions: {total}. With an entry: {covered}. Complete: {done}. In the gap list: {ngap}.", ""]
    for key in sorted(works):
        w = works[key]
        out += [f"## {label(w)}", "", f"Key `{key}`. {citation_text(w)}. Checked: {w.get('checked', 'no')}.", ""]
        users = []
        for name in sorted(funcs):
            for r in funcs[name].get("refs", []):
                if r.get("work") == key:
                    users.append(f"- `{name}` ({r.get('role')}; locator {r.get('locator')}; {read_words(r)})")
        out += users if users else ["No function uses this work yet."]
        out.append("")
    out += ["## Functions in the gap list", ""]
    out += [f"- `{n}`: {gaps[n]}" for n in sorted(gaps)] or ["None."]
    return "\n".join(out) + "\n"


def sources_text(root, funcs, works, name):
    e = lookup(funcs, name)
    if e["kind"] == "same-as":
        return f"Same as `{e.get('of')}`."
    refs = [f"{label(works[r['work']])} ({read_words(r)})" for r in e.get("refs", []) if r.get("work") in works]
    ok = complete(root, funcs, name)
    head = ", ".join(refs) if refs else "no outside source needed"
    return f"{head}. Method: `{e.get('method')}`. " + ("Complete." if ok else "Still a gap: no source was read for it.")


def rewrite_rs(root, src, works, funcs):
    outputs = {}
    by_file = {}
    for name, (path, i, _) in src.items():
        by_file.setdefault(path, []).append((i, name))
    for path, items in by_file.items():
        lines = path.read_text(encoding="utf-8").splitlines()
        for i, name in sorted(items, reverse=True):
            j = i
            while j > 0 and lines[j - 1].lstrip().startswith("#["):
                j -= 1
            end = j
            start = end
            while start > 0 and lines[start - 1].lstrip().startswith("///"):
                start -= 1
            if start == end:
                continue
            indent = re.match(r"\s*", lines[end - 1]).group(0)
            doc = lines[start:end]
            for k, d in enumerate(doc):
                if d.strip() == "/// # References":
                    doc = doc[:k]
                    while doc and doc[-1].strip() == "///":
                        doc.pop()
                    break
            if lookup(funcs, name) is not None and (name in funcs or src[name][2]):
                e = lookup(funcs, name)
                doc = doc + [f"{indent}///", f"{indent}/// # References", f"{indent}/// - Method: `{e.get('method', '')}`."] if e["kind"] != "same-as" else doc + [f"{indent}///", f"{indent}/// # References", f"{indent}/// - Same as `{e.get('of')}`."]
                for r in e.get("refs", []):
                    if r.get("work") in works:
                        doc.append(f"{indent}/// - {r.get('role')}: {label(works[r['work']])}, locator {r.get('locator')}, {read_words(r)}.")
            lines[start:end] = doc
        outputs[path] = "\n".join(lines) + "\n"
    return outputs


def rewrite_functions_page(root, src, works, funcs):
    p = root / "docs/pages/functions.md"
    if not p.exists():
        return {}
    lines = p.read_text(encoding="utf-8").splitlines()
    i = 0
    out = []
    while i < len(lines):
        line = lines[i]
        m = re.match(r"^### (\S+)$", line)
        if line.startswith("**Sources:**"):
            if out and out[-1] == "":
                out.pop()
            i += 1
            continue
        out.append(line)
        i += 1
    lines = out
    result = []
    name = None
    k = 0
    while k < len(lines):
        line = lines[k]
        m = re.match(r"^### (\S+)$", line)
        if m:
            name = m.group(1)
        result.append(line)
        if line.startswith("**Method:**") and name in src and lookup(funcs, name) is not None:
            while k + 1 < len(lines) and lines[k + 1] != "":
                k += 1
                result.append(lines[k])
            result += ["", "**Sources:** " + sources_text(root, funcs, works, name)]
        k += 1
    return {p: "\n".join(result) + "\n"}


def rewrite_readme(root, src, funcs, gaps):
    p = root / "README.md"
    if not p.exists():
        return {}
    text = p.read_text(encoding="utf-8")
    if BEGIN not in text or END not in text:
        return {p: text}
    total, covered, done, ngap = counts(src, funcs, gaps, root)
    block = (f"{BEGIN}\nSources and methods: {done} of {total} public functions are complete in the "
             f"[bibliography](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/bibliography.md); {ngap} are still gaps.\n{END}")
    new = re.sub(re.escape(BEGIN) + ".*?" + re.escape(END), lambda _: block, text, flags=re.S)
    return {p: new}


def expected(root, src, works, funcs, gaps):
    files = {root / "docs/bibliography/works.bib": bibtex(works) + "\n",
             root / "docs/pages/bibliography.md": page(src, works, funcs, gaps, root)}
    files.update(rewrite_rs(root, src, works, funcs))
    files.update(rewrite_functions_page(root, src, works, funcs))
    files.update(rewrite_readme(root, src, funcs, gaps))
    return files


def main(argv):
    ap = argparse.ArgumentParser()
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    args = ap.parse_args(argv)
    root = Path(args.root)
    src = scan_src(root)
    works, funcs, gaps, first = load(root)
    errs = check(root, src, works, funcs, gaps, first)
    files = expected(root, src, works, funcs, gaps)
    if args.write:
        if errs:
            print("\n".join(errs), file=sys.stderr)
            return 1
        for path, text in files.items():
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
        return 0
    for path, text in files.items():
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            errs.append(f"{path.relative_to(root)}: differs from what --write gives; run: python3 -I tools/bibliography.py --write")
    if (root / "README.md").exists() and BEGIN not in (root / "README.md").read_text(encoding="utf-8"):
        errs.append(f"README.md: add the two marker lines {BEGIN} and {END}")
    if errs:
        print("bibliography check failed:\n" + "\n".join(errs), file=sys.stderr)
        return 1
    print("bibliography check: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
