# Copyright (c) 2026 Kevin J. Rice
# /// script
# requires-python = ">=3.11"
# dependencies = ["pytest"]
# ///
"""python/README.md is the PyPI page: its examples run and its text is for Python users."""

import contextlib
import io
import re
import runpy
import tempfile
import tomllib
import unittest
from pathlib import Path

import pyrmathfinitefieldscodes as ff

same = unittest.TestCase().assertEqual
true = unittest.TestCase().assertTrue
MAX_DESCRIPTION = 120
PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
IMPORT = "import pyrmathfinitefieldscodes as ff\n"
PAIR = re.compile(r"```python\n((?:(?!```).)*)```\s*```text\n((?:(?!```).)*)```", re.DOTALL)
SECTIONS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]


def run_example(code: str) -> str:
    """Run an example block through runpy and return what it prints."""
    source = code if "import pyrmathfinitefieldscodes" in code else IMPORT + code
    with tempfile.TemporaryDirectory() as folder:
        script = Path(folder) / "example.py"
        script.write_text(source, encoding="utf-8")
        buffer = io.StringIO()
        with contextlib.redirect_stdout(buffer):
            runpy.run_path(str(script))
    return buffer.getvalue()


def test_every_example_prints_the_output_block() -> None:
    """Given the README, when each python block runs, then it prints the text block after it."""
    pairs = PAIR.findall(README)
    same(len(pairs), README.count("```python\n") - 1)  # the import line in Install has no output
    for code, expected in pairs:
        same(run_example(code), expected)
        true(expected.strip())


def test_sections_are_in_order() -> None:
    """Given the README, then the title is first and the sections follow in order."""
    same(README.splitlines()[0], "# pyrmathfinitefieldscodes")
    same(re.findall(r"^## (.+)$", README, re.MULTILINE), SECTIONS)
    true("pip install pyrmathfinitefieldscodes" in README)
    true(README.rstrip().endswith("<!-- user-page -->"))


def test_each_function_has_a_full_section() -> None:
    """Given the public functions, then each has a section with every part, in order."""
    labels = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"]
    for name in ff.__all__:
        found = re.search(
            rf"^### `{name}`\n(.*?)(?=^#{{1,3}} |\Z)",
            README,
            re.DOTALL | re.MULTILINE,
        )
        true(found, name)
        text = found.group(1) if found else ""
        positions = [text.find(f"- **{label}:**") for label in labels]
        true(all(p >= 0 for p in positions), name)
        same(positions, sorted(positions))
        true(f"`{name}(" in text, name)


def test_pyproject_names_the_readme_and_the_urls() -> None:
    """Given pyproject.toml, then the readme is the file and the URLs, keywords exist."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    same(project["readme"], "README.md")
    true(len(project["description"]) <= MAX_DESCRIPTION)
    same(
        {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} - set(project["urls"]),
        set(),
    )
    true(project["keywords"])
    true(not any(c.startswith("License ::") for c in project["classifiers"]))


def test_every_link_is_absolute() -> None:
    """Given the README, then each link target is https or a # link inside the page."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    true(links)
    same([link for link in links if not link.startswith(("https://", "#"))], [])
    anchors = {
        re.sub(r"[^a-z0-9_ -]", "", h.lower()).replace(" ", "-")
        for h in re.findall(r"^#+ (.+)$", README, re.MULTILINE)
    }
    same([link for link in links if link.startswith("#") and link[1:] not in anchors], [])


def test_readme_has_no_repository_work_text() -> None:
    """Given the README, then it holds no text about the work on the repository."""
    # Case matters: the class name `UnknownError` holds the letters of one banned word.
    banned = ("factory-progress", "dev-0", "owner", "Owner", "path/to/", "fixture", "PLAN.md")
    same([word for word in banned if word in README], [])
    true("https://justanyone.com" in README)
