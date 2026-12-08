# Copyright (c) 2026 Kevin J. Rice
# /// script
# requires-python = ">=3.11"
# dependencies = ["pytest"]
# ///
"""python/README.md is the PyPI page: its example runs and its text is for Python users."""

import re
import runpy
import tomllib
import unittest
from pathlib import Path

import pytest

same = unittest.TestCase().assertEqual
true = unittest.TestCase().assertTrue
MAX_DESCRIPTION = 120
PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")


def test_example_prints_the_output_block(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Given the README, when its first python block runs, then it prints the next block."""
    found = re.search(r"```python\n(.*?)```.*?```text\n(.*?)```", README, re.DOTALL)
    code, expected = found.groups() if found else ("", "")
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    runpy.run_path(str(script), run_name="__main__")
    same(capsys.readouterr().out, expected)
    true(expected.strip())


def test_sections_are_in_order() -> None:
    """Given the README, then the title is first and the sections follow in order."""
    same(README.splitlines()[0], "# pyrmathfinitefieldscodes")
    same(
        re.findall(r"^## (.+)$", README, re.MULTILINE),
        [
            "Install",
            "Example",
            "What you can calculate",
            "Errors and number types",
            "Accuracy",
            "Rust core",
            "Licence",
        ],
    )
    true("pip install pyrmathfinitefieldscodes" in README)


def test_pyproject_names_the_readme_and_the_urls() -> None:
    """Given pyproject.toml, then the readme is the file and the four URLs exist."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    same(project["readme"], "README.md")
    true(len(project["description"]) <= MAX_DESCRIPTION)
    same({"Homepage", "Documentation", "Repository", "Issues"} - set(project["urls"]), set())


def test_every_link_is_absolute() -> None:
    """Given the README, then each Markdown link target and bare link starts with https."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    links += re.findall(r"\b[a-z]+://[^\s)>]+", README)
    true(links)
    same([link for link in links if not link.startswith("https://")], [])


def test_readme_has_no_repository_work_text() -> None:
    """Given the README, then it holds no text about the work on the repository."""
    # Case matters: the class name `UnknownError` holds the letters of one banned word.
    banned = ("factory-progress", "dev-0", "owner", "Owner", "path/to/")
    same([word for word in banned if word in README], [])
