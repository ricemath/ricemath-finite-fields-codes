# Copyright (c) 2026 Kevin J. Rice
"""Given the installed package, the assistant description is in it and equals the repository copy."""

import json
from importlib.resources import files
from pathlib import Path

import pyrmathfinitefieldscodes as api

ROOT = Path(__file__).resolve().parents[2]


def test_package_has_assistant_json() -> None:
    """Given the package, when assistant.json is opened, then it equals docs/assistant/functions.json."""
    text = files("pyrmathfinitefieldscodes").joinpath("assistant.json").read_text(encoding="utf-8")
    source = ROOT / "docs/assistant/functions.json"
    if source.is_file():  # an installed wheel is tested without the repository
        assert text == source.read_text(encoding="utf-8")
    names = [entry["function"] for entry in json.loads(text)["functions"]]
    assert names == sorted(names)
    assert set(names) <= set(api.__all__)
