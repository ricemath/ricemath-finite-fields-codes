#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Write python/pyo3/src/keep.rs from the C header, or check that the file is current (--check).

keep.rs holds one static with a pointer to every exported C function, so that the linker keeps the
exports in the pyo3 module file. The list is made from the header, never by hand.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_finitefieldscodes.h"
TARGET = ROOT / "python/pyo3/src/keep.rs"
CRATE = "ricemath_finite_fields_codes_capi"
DECLARATION = re.compile(r"^[A-Za-z_][\w \*]*?\b(rm_finitefieldscodes_\w+)\(", re.MULTILINE)


def names(header_text: str) -> list[str]:
    """Return the exported function names of the header, in order and without a repeat."""
    found = DECLARATION.findall(header_text)
    return list(dict.fromkeys(found))


def render(functions: list[str]) -> str:
    """Return the text of keep.rs for these function names."""
    lines = [
        "// Copyright (c) 2026 Kevin J. Rice",
        "// Made by tools/gen_keep.py from the C header. Do not edit by hand.",
        "//! A pointer to every exported C function, so that the linker keeps the exports.",
        "",
        "use core::sync::atomic::AtomicPtr;",
        f"use {CRATE} as capi;",
        "",
        "/// One pointer for each exported C function; the static is never read.",
        "#[used]",
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(functions)}] = [",
    ]
    lines += [f"    AtomicPtr::new(capi::{name} as *mut ())," for name in functions]
    lines += ["];", ""]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    """Write the file, or with --check compare it."""
    functions = names(HEADER.read_text(encoding="utf-8"))
    if not functions:
        sys.stderr.write("gen_keep: no export found in the header\n")
        return 1
    text = render(functions)
    if "--check" in argv:
        current = TARGET.read_text(encoding="utf-8") if TARGET.is_file() else ""
        if current != text:
            missing = [n for n in functions if f"capi::{n} as" not in current]
            what = missing or "none (text differs)"
            sys.stderr.write(f"gen_keep: {TARGET} is not current; missing: {what}\n")
            return 1
        return 0
    TARGET.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
