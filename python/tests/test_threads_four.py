#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Four threads return the same bits as one thread; the import keeps a disabled GIL disabled."""

import multiprocessing
import unittest
from concurrent.futures import ThreadPoolExecutor

from gil_probe import probe
from test_replay import read_rows
from test_threads import outcome

same = unittest.TestCase().assertEqual
THREADS = 4
ACCEPTED = bool(THREADS)


def test_four_threads_equal_one_thread() -> None:
    """Given 4 threads on the replay rows, then each result has the bits of the one-thread run."""
    rows, _ = read_rows()
    single = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        parallel = list(pool.map(outcome, rows))
    same(parallel, single)


def test_import_keeps_the_gil_disabled() -> None:
    """Given the GIL is disabled before the import, then it is still disabled after it."""
    # A fresh interpreter, so that the package is not yet imported. A build with the GIL skips.
    with multiprocessing.get_context("spawn").Pool(1) as pool:
        state = pool.apply(probe)
    same(state in ("skip", "kept"), ACCEPTED, state)
