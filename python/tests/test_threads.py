#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Calls from 8 threads return the same bits and errors as serial calls."""

import time
import unittest
from concurrent.futures import ThreadPoolExecutor

import ricemath_finite_fields_codes as api
from test_replay import CALLS, NAMES, Row, arguments, buffer_result, read_rows, scalar_result

same = unittest.TestCase().assertEqual
THREADS = 8
REPEATS = 4
LIMIT_SECONDS = 20
# The C library has no state, each call makes its own detail struct and its own
# buffers, and ctypes releases the lock while a foreign function runs. Calls from
# threads therefore do not share data and must give the serial result.


def outcome(row: Row) -> tuple:
    """Run one fixture call and return its bits, or the class, status and name of its error."""
    name = NAMES[row.number]
    function, layout = CALLS[name]
    values = arguments(layout, row.args)
    parameters = function.__signature__.parameters
    buffers = {
        key: [0] * (64 if "factor" in name else 65 if key == "rows" else 129)
        for key in ("out", "q", "r", "rows")
        if key in parameters and key not in values
    }
    try:
        result = function(**(values | buffers))
    except api.FiniteFieldsCodesError as error:
        return ("error", type(error).__name__, error.status, error.name)
    if buffers:
        return ("value", buffer_result(name, result, values, buffers))
    return ("value", scalar_result(name, result))


def test_threads_equal_serial() -> None:
    """Given 8 threads that run every row 4 times, then each result equals the serial run."""
    rows, _ = read_rows()
    serial = [outcome(row) for row in rows]
    start = time.monotonic()
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        parallel = list(pool.map(outcome, rows * REPEATS))
    elapsed = time.monotonic() - start
    same(parallel, serial * REPEATS)
    unittest.TestCase().assertLess(elapsed, LIMIT_SECONDS)
    same({item[0] for item in serial}, {"error", "value"})
