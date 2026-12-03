#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""The Python example prints the documented block, which equals the C example block."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_finite_fields_codes as api

ROOT = Path(__file__).resolve().parents[2]
PYTHON_MARKER = "<!-- expected output of python/examples/example.py -->"
C_MARKER = "<!-- expected output of capi/examples/example.c -->"


def block(path: Path, marker: str) -> str:
    """Return the text block that follows a marker comment."""
    text = path.read_text()
    assert marker in text
    found = re.search(r"```text\n(.*?)```", text.split(marker, 1)[1], re.DOTALL)
    assert found is not None
    return found.group(1)


def test_example_output_equals_document_block() -> None:
    """Given the example, when run, then its output equals the block of docs/python.md."""
    expected = block(ROOT / "docs/python.md", PYTHON_MARKER)
    assert expected.strip()
    run = subprocess.run(
        [sys.executable, str(ROOT / "python/examples/example.py")],
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    assert run.returncode == 0, run.stderr
    assert run.stdout == expected


def test_document_block_equals_c_block() -> None:
    """Given both documents, then the Python block equals the C example block."""
    assert block(ROOT / "docs/python.md", PYTHON_MARKER) == block(ROOT / "docs/c-api.md", C_MARKER)


def test_api_table_names_every_function() -> None:
    """Given docs/python.md, then its API table names every name of __all__."""
    text = (ROOT / "docs/python.md").read_text()
    rows = set(re.findall(r"^\| `(\w+)` \| `rm_finitefieldscodes_(\w+)` \|", text, re.MULTILINE))
    assert {name for name, _ in rows} == set(api.__all__)
    assert all(name == c_name for name, c_name in rows)


def test_document_sections() -> None:
    """Given docs/python.md, then it has the required sections in order."""
    text = (ROOT / "docs/python.md").read_text()
    titles = re.findall(r"^## (.+)$", text, re.MULTILINE)
    assert titles == ["Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"]
