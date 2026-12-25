"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O and P and at least one of S and X, each with a test file, and
the fixture `values.tsv <module>`. Each function of the spec (except those in `no_rows`) has
rows `<module>::<name>` in the fixture file, and each fixture function is in the spec of its
module. Each `pub fn` of a function module (also a method in an `impl`) is in the `functions`
list of the spec of that module, and the signatures name each function. A spec has status
`implemented` exactly when all its functions exist (a part is an error), and then its test
files exist.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = ["field", "poly", "ext", "irreducible", "sqfree", "factor", "hamming", "reed_muller",
           "weights", "bounds", "reed_solomon", "rs_decode", "bch", "bch_decode", "ntt", "rs_gf2m"]
KEYS = ["name", "module", "status", "row", "functions", "no_rows", "signatures", "summary",
        "fixture", "formula", "range_note", "citations", "validation", "types"]
READ = {"direct", "via", "none"}


def names(field: str) -> list[str]:
    """Return the names of a `[a, b]` list value."""
    return [f.strip() for f in field.strip().strip("[]").split(",") if f.strip()]


def fixture_functions() -> set[str]:
    """Return the `module::name` values of the column `function` of values.tsv."""
    path = ROOT / "tests" / "fixtures" / "values.tsv"
    lines = [ln for ln in path.read_text(encoding="utf-8").splitlines()
             if not ln.startswith("#")]
    return {ln.split("\t", 1)[0] for ln in lines[1:]}


def module_functions(errors: list[str]) -> dict[str, set[str]]:
    """Return the `pub fn` names of each function module."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    out = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            out[mod] = set()
            continue
        text = path.read_text(encoding="utf-8")
        code = "\n".join(ln for ln in text.splitlines() if not ln.lstrip().startswith("//"))
        out[mod] = set(re.findall(r"\bpub (?:const )?fn (\w+)", code))
    return out


def check_text(where: str, text: str, errors: list[str]) -> None:
    """Check the citations and the routes of a spec text."""
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    via_reads = re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)
    if len(via_reads) != len(re.findall(r"^\s+via:", text, re.MULTILINE)):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if ("O" not in routes or "P" not in routes or not {"S", "X"} & set(routes)
            or len(tests) != len(routes) or len(set(routes)) != len(routes)):
        errors.append(f"{where}: needs the routes O and P and S or X, each once with a test")


def _check_status(where: str, top: dict[str, str], have: set[str], text: str,
                  errors: list[str]) -> None:
    """Check implementation status, test paths and coverage of public functions."""
    mod, status = top["module"], top["status"]
    listed = names(top["functions"])
    exist = [f in have for f in listed]
    if status not in {"planned", "implemented"}:
        errors.append(f"{where}: status must be planned or implemented")
    elif any(exist) and not all(exist):
        errors.append(f"{where}: only some of {listed} exist in src/{mod}.rs")
    elif all(exist) != (status == "implemented"):
        errors.append(f"{where}: status {status}, but the functions in src/{mod}.rs exist:"
                      f" {all(exist)}")
    elif status == "implemented":
        tests = set(re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE))
        errors.extend(f"{where}: test file {t} missing" for t in sorted(tests)
                      if not (ROOT / t).is_file())
    errors.extend(f"src/{mod}.rs: pub fn {f} is in no spec" for f in sorted(have - set(listed)))


def check_spec(spec: pathlib.Path, fns: dict[str, set[str]], fixture: set[str],
               errors: list[str]) -> list[str]:
    """Check one spec file; return its functions."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    where = str(spec.relative_to(ROOT))
    missing = [k for k in KEYS if k not in top]
    if missing:
        errors.append(f"{where}: missing keys {missing}")
        return []
    mod = top["module"]
    if spec.stem != top["name"] or mod != top["name"]:
        errors.append(f"{where}: file name, name and module must be equal")
    if mod not in MODULES:
        errors.append(f"{where}: module {mod} is not a function module")
        return []
    listed, no_rows = names(top["functions"]), names(top["no_rows"])
    if not listed or not set(no_rows) <= set(listed):
        errors.append(f"{where}: functions empty, or no_rows not a part of functions")
    if top["fixture"].split() != ["values.tsv", mod]:
        errors.append(f"{where}: fixture must be 'values.tsv {mod}'")
    for f in listed:
        if not re.search(rf"pub (?:const )?fn {f}[<(]", text):
            errors.append(f"{where}: signatures do not name pub fn {f}")
        if f not in no_rows and f"{mod}::{f}" not in fixture:
            errors.append(f"{where}: {mod}::{f} has no rows in values.tsv")
    errors.extend(f"{where}: fixture function {x} is not in functions" for x in sorted(fixture)
                  if x.split("::")[0] == mod and x.split("::")[1] not in listed)
    check_text(where, text, errors)
    _check_status(where, top, fns.get(mod, set()), text, errors)
    return listed


def main() -> int:
    """Run the check; return the exit code."""
    errors: list[str] = []
    fns = module_functions(errors)
    fixture = fixture_functions()
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    seen = set()
    total = 0
    for spec in specs:
        total += len(check_spec(spec, fns, fixture, errors))
        seen.add(spec.stem)
    errors += [f"module {m}: no spec/{m}.yaml" for m in MODULES if m not in seen]
    errors += [f"values.tsv: {x} belongs to no module" for x in sorted(fixture)
               if x.split("::")[0] not in MODULES]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        return 1
    done = sum(len(v) for v in fns.values())
    print(f"check_specs: {len(specs)} specs, {total} functions, {done} implemented,"
          " all consistent")
    return 0


if __name__ == "__main__":
    sys.exit(main())
