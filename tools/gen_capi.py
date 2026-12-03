"""Generate the C99 header of the C library from capi/src/lib.rs, or check that it is current."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "capi" / "src" / "lib.rs"
HEADER = ROOT / "capi" / "include" / "ricemath_finitefieldscodes.h"
HEADER_NAME = "capi/include/ricemath_finitefieldscodes.h"
GUARD = "RICEMATH_FINITEFIELDSCODES_H"
PREFIX = "rm_finitefieldscodes_"

SCALARS = {
    "i32": "int32_t",
    "u32": "uint32_t",
    "i64": "int64_t",
    "u64": "uint64_t",
    "usize": "size_t",
    "f64": "double",
    "f32": "float",
    "bool": "int32_t",
}
MACRO_PARAMS = re.compile(r"export!\(\$doc,\s*\$name,\s*\(([^)]*)\)")


class GenError(Exception):
    """A source item that the generator cannot turn into a declaration."""


def fail(message: str) -> None:
    """Raise a generator error with the message."""
    raise GenError(message)


def read_source() -> str:
    """Return the library source up to the test module."""
    text = SOURCE.read_text(encoding="utf-8")
    match = re.search(r"^#\[cfg\(test\)\]\nmod tests\b", text, re.MULTILINE)
    return text[: match.start()] if match else text


def ctype(rust: str, item: str, generic: str = "") -> str:
    """Map a Rust type to a C type; fail and name the item when it is unknown."""
    rust = rust.strip()
    if generic and rust == generic:
        return "double"
    if rust in SCALARS:
        return SCALARS[rust]
    if rust == "c_char":
        return "char"
    if rust.startswith("Rm"):
        return rust
    pointer = re.fullmatch(r"\*(mut|const) (.+)", rust)
    if pointer:
        base = ctype(pointer.group(2), item, generic)
        return f"{'const ' if pointer.group(1) == 'const' else ''}{base} *"
    return fail(f"unknown type `{rust}` in {item}") or ""


def declare(rust: str, name: str, item: str, generic: str = "") -> str:
    """Return a C declarator of a field or parameter."""
    array = re.fullmatch(r"\[(.+); (\d+)\]", rust.strip())
    if array:
        return f"{ctype(array.group(1), item, generic)} {name}[{array.group(2)}]"
    base = ctype(rust, item, generic)
    return f"{base}{name}" if base.endswith("*") else f"{base} {name}"


def one_line(text: str) -> str:
    """Return text safe inside a C comment."""
    return " ".join(text.replace("*/", "* /").split())


def abi_arms(src: str) -> dict[str, str]:
    """Return the C type of each kind of the abi macro."""
    body = re.search(r"macro_rules! abi \{(.*?)\n\}", src, re.DOTALL)
    if not body:
        fail("abi macro not found")
        return {}
    arms = {}
    for kind, rust in re.findall(r"\((\w+)\) => \{ (.+?) \};", body.group(1)):
        arms[kind] = ctype(rust, f"abi arm {kind}")
    return arms


def constants(src: str) -> list[str]:
    """Return the #define lines."""
    lines = []
    pattern = r"/// ([^\n]+)\npub const (RM_FINITEFIELDSCODES_\w+): (\w+) = (\d+);"
    for doc, name, kind, value in re.findall(pattern, src):
        if kind not in ("i32", "u32"):
            fail(f"unknown kind `{kind}` of {name}")
        suffix = "u" if kind == "u32" else ""
        lines.append(f"#define {name} {value}{suffix} /* {one_line(doc)} */")
    return lines


def structs(src: str) -> tuple[list[str], list[str]]:
    """Return the typedef lines and the struct names."""
    out, names = [], []
    pattern = (
        r"/// ([^\n]+)\n#\[repr\(C\)\]\n(?:#\[derive[^\n]*\n)?"
        r"pub struct (\w+)(<\w+>)? \{\n(.*?)\n\}"
    )
    for doc, name, generic, body in re.findall(pattern, src, re.DOTALL):
        fields = re.findall(r"    /// (.+)\n    pub (\w+): ([^\n]+),", body)
        if not fields or len(fields) != body.count("pub "):
            fail(f"struct {name} cannot be read")
        twins = [(name, "double")] + ([(f"{name}_f32", "float")] if generic else [])
        for tname, real in twins:
            names.append(tname)
            out.append(f"/* {one_line(doc)} */")
            out.append(f"typedef struct {tname} {{")
            for fdoc, fname, ftype in fields:
                decl = declare(ftype, fname, f"struct {name}", generic.strip("<>"))
                decl = decl.replace("double", real) if generic else decl
                out.append(f"    {decl}; /* {one_line(fdoc)} */")
            out.append(f"}} {tname};")
    return out, names


def macro_templates(src: str) -> dict[str, str]:
    """Return the parameter text of each macro that wraps export!."""
    found = {}
    for name, body in re.findall(r"macro_rules! (\w+) \{(.*?)\n\}", src, re.DOTALL):
        match = MACRO_PARAMS.search(body)
        if name not in ("export", "abi") and match:
            found[name] = match.group(1)
    return found


def params_text(raw: str, abi: dict[str, str], item: str) -> list[str]:
    """Return the C parameters of a Rust parameter list text."""
    params = []
    for part in [p.strip() for p in raw.replace("\n", " ").split(",") if p.strip()]:
        name, _, kind = part.partition(":")
        kind = kind.strip()
        if kind not in abi:
            fail(f"unknown kind `{kind}` in {item}")
        ctext = abi[kind]
        gap = "" if ctext.endswith("*") else " "
        params.append(f"{ctext}{gap}{name.strip()}")
    return params


def functions(src: str, abi: dict[str, str]) -> list[tuple[str, str]]:
    """Return (name, declaration line) for every exported function."""
    found = []
    detail = "RmFinitefieldscodesErrorDetail *detail"
    pattern = r'export!\(\s*"((?:[^"\\]|\\.)*)",\s*(\w+),\s*\(([^)]*)\)'
    for doc, name, raw in re.findall(pattern, src):
        found.append((name, "int32_t", doc, [*params_text(raw, abi, name), detail]))
    for macro, raw in macro_templates(src).items():
        pat = rf'^{macro}!\(\s*"((?:[^"\\]|\\.)*)",\s*(\w+),'
        for doc, name in re.findall(pat, src, re.MULTILINE):
            found.append((name, "int32_t", doc, [*params_text(raw, abi, name), detail]))
    fixed = (
        r"/// ([^\n]+)\n(?:#\[must_use\]\n)?#\[unsafe\(no_mangle\)\]\n"
        r'pub extern "C" fn (\w+)\(([^)]*)\) -> ([^{]+?) \{'
    )
    for doc, name, raw, ret in re.findall(fixed, src):
        params = []
        for part in [p for p in raw.split(",") if p.strip()]:
            pname, _, ptype = part.partition(":")
            params.append(declare(ptype, pname.strip(), name))
        found.append((name, ctype(ret, name), doc, params))
    lines = []
    for name, ret, doc, params in found:
        if not name.startswith(PREFIX):
            fail(f"export {name} has no {PREFIX} prefix")
        args = ", ".join(params) or "void"
        sep = "" if ret.endswith("*") else " "
        lines.append((name, f"{ret}{sep}{name}({args}); /* {one_line(doc)} */"))
    return lines


def render() -> str:
    """Return the whole header text."""
    src = read_source()
    abi = abi_arms(src)
    defines = constants(src)
    typedefs, struct_names = structs(src)
    funcs = functions(src, abi)
    names = [n for n, _ in funcs] + struct_names
    for name in sorted(set(names)):
        if names.count(name) > 1:
            fail(f"two items have the name {name}")
    head = [
        "/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
        f"#ifndef {GUARD}",
        f"#define {GUARD}",
        "#include <stddef.h>",
        "#include <stdint.h>",
        "#ifdef __cplusplus",
        'extern "C" {',
        "#endif",
        "/* Code rule: every function returns int32_t. 0 is success. Otherwise the low byte is the",
        "   kind and (code >> 8) is the 1-based position of the parameter at fault, 0 when none.",
        "   Kinds: 1 invalid input, 2 buffer too small, 3 no inverse, 4 no value, 5 overflow,",
        "   6 decoding failure, 7 null pointer, 8 panic, 9 unknown error.",
        "   The detail struct is an optional caller-owned out parameter (NULL is allowed); unset",
        "   fields are zero. Error texts cross only through detail, never as a pointer result. */",
    ]
    tail = ["#ifdef __cplusplus", "}", "#endif", f"#endif /* {GUARD} */"]
    body = [*defines, *typedefs, *(line for _, line in funcs)]
    return "\n".join([*head, *body, *tail]) + "\n"


def main(argv: list[str]) -> int:
    """Run the generator; return the exit code."""
    if argv not in ([], ["--check"]):
        sys.stderr.write("usage: python3 -I tools/gen_capi.py [--check]\n")
        return 2
    try:
        text = render()
    except GenError as err:
        sys.stderr.write(f"error: {err}\n")
        return 1
    if argv:
        current = HEADER.read_text(encoding="utf-8") if HEADER.exists() else None
        if current != text:
            sys.stderr.write(f"not current: {HEADER_NAME}\n")
            return 1
        return 0
    HEADER.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
