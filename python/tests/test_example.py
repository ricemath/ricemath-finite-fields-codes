#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""The Python example prints the documented block, which equals the C example block."""

import os
import re
import subprocess
import sys
import unittest
from pathlib import Path

import pyrmathfinitefieldscodes as api

same = unittest.TestCase().assertEqual
ROOT = Path(__file__).resolve().parents[2]
PYTHON_MARKER = "<!-- expected output of python/examples/example.py -->"
C_MARKER = "<!-- expected output of capi/examples/example.c -->"


def block(path: Path, marker: str) -> str:
    """Return the text block that follows a marker comment."""
    text = path.read_text()
    same(text.count(marker), 1)
    found = re.search(r"```text\n(.*?)```", text.split(marker, 1)[1], re.DOTALL)
    same(len(found.groups()) if found else 0, 1)
    return found.group(1) if found else ""


def test_example_output_equals_document_block() -> None:
    """Given the example, when run, then its output equals the block of docs/python.md."""
    expected = block(ROOT / "docs/python.md", PYTHON_MARKER)
    same(min(len(expected.strip()), 1), 1)
    child = subprocess.run(
        [
            sys.executable,
            "-c",
            "import os, runpy; runpy.run_path(os.environ['EXAMPLE'], run_name='__main__')",
        ],
        env=os.environ | {"EXAMPLE": str(ROOT / "python/examples/example.py")},
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    same((child.returncode, child.stderr), (0, ""))
    same(child.stdout, expected)


def test_document_block_equals_c_block() -> None:
    """Given both documents, then the Python block equals the C example block."""
    same(block(ROOT / "docs/python.md", PYTHON_MARKER), block(ROOT / "docs/c-api.md", C_MARKER))


def test_api_table_names_every_function() -> None:
    """Given docs/python.md, then its API table names every name of __all__."""
    text = (ROOT / "docs/python.md").read_text()
    rows = re.findall(r"^\| `(\w+)` \| `rm_finitefieldscodes_(\w+)` \|", text, re.MULTILINE)
    same(sorted(name for name, _ in rows), sorted(api.__all__))
    same([name for name, c_name in rows if name != c_name], [])


def test_document_sections() -> None:
    """Given docs/python.md, then it has the required sections in order."""
    text = (ROOT / "docs/python.md").read_text()
    titles = re.findall(r"^## (.+)$", text, re.MULTILINE)
    same(
        titles,
        ["Status", "Install", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"],
    )
