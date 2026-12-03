# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture call with identical transport bits and error fields."""

import os
import struct
import unittest
from pathlib import Path

import pytest
import ricemath_finite_fields_codes as api

same = unittest.TestCase().assertEqual


def test_fixture_rows_replay() -> None:
    """Given native rows, when replayed, then every result and diagnostic agrees."""
    pytest.fail("fixture replay helpers are not implemented")


def test_every_function_covered() -> None:
    """Given native rows, when counted, then all functions and END are covered."""
    pytest.fail("fixture coverage helpers are not implemented")
