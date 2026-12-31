#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the installed package, the assistant description is in it and equals the repo copy."""

import json
import unittest
from importlib.resources import files
from pathlib import Path

import pyrmathfinitefieldscodes as api

same = unittest.TestCase().assertEqual
within = unittest.TestCase().assertLessEqual
ROOT = Path(__file__).resolve().parents[2]


def test_package_has_assistant_json() -> None:
    """Given the package, when assistant.json is opened, then it equals the docs copy."""
    text = files("pyrmathfinitefieldscodes").joinpath("assistant.json").read_text(encoding="utf-8")
    source = ROOT / "docs/assistant/functions.json"
    if source.is_file():  # an installed wheel is tested without the repository
        same(text, source.read_text(encoding="utf-8"))
    names = [entry["function"] for entry in json.loads(text)["functions"]]
    same(names, sorted(names))
    within(set(names), set(api.__all__))
