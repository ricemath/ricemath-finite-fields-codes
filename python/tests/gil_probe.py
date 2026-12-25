#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Runs in a fresh interpreter: the state of the GIL before and after the package import."""

import importlib
import sys


def probe() -> str:
    """Return skip, kept or enabled for the GIL before and after the import of the package."""
    check = getattr(sys, "_is_gil_enabled", None)
    if check is None or check():
        return "skip"
    importlib.import_module("pyrmathfinitefieldscodes")
    return "enabled" if check() else "kept"
