# Copyright (c) 2026 Kevin J. Rice
"""Check the ctypes package against exact results from the Rust core."""

import importlib


def test_package_exists() -> None:
    """Given the package path, importing provides the primality function."""
    package = importlib.import_module("ricemath_finite_fields_codes")
    assert package.is_prime(7)
