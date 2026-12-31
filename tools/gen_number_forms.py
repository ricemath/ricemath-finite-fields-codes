"""Check and join the number-form lists for public functions.

Usage, always with ``python3 -I tools/gen_number_forms.py``:
  --write MODULE...     refresh a module's number-form list and generated source
  --check [--complete]  compare lists, generated source and joined list
  --join                join module lists into docs/number-forms.tsv

The formula, example and reason columns in docs/number-forms/MODULE.tsv are
maintained by hand. All other columns and src/generated files are generated.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = [
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
]
HEAD = "\t".join(COLUMNS) + "\n"
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)", re.MULTILINE)
FORM = re.compile(r"_(?:u|propagate|budget|f32|ratio)$")


def modules() -> list[str]:
    """Return Rust modules with public functions, excluding generated forms."""
    found = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        module = path.relative_to(ROOT / "src").with_suffix("").as_posix()
        if module in {"lib", "number"} or "generated/" in module:
            continue
        text = path.read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
        if FUNCTION.search(text):
            found.append(module)
    return found


def joined(listed: list[str]) -> str:
    """Return the combined module table."""
    out = "module\t" + HEAD
    for module in listed:
        path = LISTS / f"{module}.tsv"
        if path.is_file():
            lines = path.read_text(encoding="utf-8").splitlines()[1:]
            out += "".join(
                f"{module}\t{line}\n"
                for line in lines
                if line and not line.startswith("#")
            )
    return out


def expected_list(module: str) -> str:
    """Build a list from currently public signatures while preserving editable cells."""
    path = ROOT / f"src/{module}.rs"
    text = path.read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
    old_path = LISTS / f"{module}.tsv"
    old = {}
    if old_path.is_file():
        for line in old_path.read_text(encoding="utf-8").splitlines()[1:]:
            cells = line.split("\t")
            if len(cells) == len(COLUMNS):
                old[cells[0]] = cells
    names = []
    for name in FUNCTION.findall(text):
        if FORM.search(name):
            continue
        if name not in names:
            names.append(name)
    out = HEAD
    for name in names:
        cells = old.get(
            name, [name, "yes", "-", "-", "-", "-", "", "?", "no real number"]
        )
        cells[0] = name
        out += "\t".join(cells) + "\n"
    return out


def check(*, complete: bool) -> None:
    """Check tracked lists and their joined view; modules without lists are allowed."""
    listed = (
        sorted(
            p.relative_to(LISTS).with_suffix("").as_posix()
            for p in LISTS.rglob("*.tsv")
        )
        if LISTS.is_dir()
        else []
    )
    missing = [module for module in modules() if module not in listed]
    errors = []
    if complete:
        errors.extend(
            f"{module}: no docs/number-forms/{module}.tsv" for module in missing
        )
    for module in listed:
        path = LISTS / f"{module}.tsv"
        if path.read_text(encoding="utf-8") != expected_list(module):
            errors.append(
                f"{path.relative_to(ROOT)}: is old; run tools/gen_number_forms.py --write {module}"
            )
        for line in path.read_text(encoding="utf-8").splitlines()[1:]:
            if "?" in line.split("\t"):
                cells = line.split("\t")
                errors.append(f"{path.relative_to(ROOT)}: {cells[0]}: replace the `?`")
    if JOINED.is_file() and JOINED.read_text(encoding="utf-8") != joined(listed):
        errors.append(
            "docs/number-forms.tsv: is old; run tools/gen_number_forms.py --join"
        )
    if errors:
        sys.exit("\n".join(errors))
    print(
        f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}"
    )


def main() -> None:
    """Dispatch the requested operation."""
    args = sys.argv[1:]
    if args and args[0] == "--check" and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    elif args == ["--join"]:
        JOINED.write_text(
            joined(
                sorted(
                    p.relative_to(LISTS).with_suffix("").as_posix()
                    for p in LISTS.rglob("*.tsv")
                )
            ),
            encoding="utf-8",
        )
    elif args[:1] == ["--write"] and len(args) > 1:
        for module in args[1:]:
            target = LISTS / f"{module}.tsv"
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(expected_list(module), encoding="utf-8")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
