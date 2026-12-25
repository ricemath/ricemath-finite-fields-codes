#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Four threads return the same bits as one thread; the import keeps a disabled GIL disabled."""

import subprocess
import sys
import unittest
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_rows
from test_threads import outcome

same = unittest.TestCase().assertEqual
THREADS = 4
CHECK = (
    "import sys\n"
    "before = getattr(sys, '_is_gil_enabled', None)\n"
    "if before is None or before():\n"
    "    print('skip')\n"
    "    raise SystemExit(0)\n"
    "import pyrmathfinitefieldscodes\n"
    "print('kept' if not sys._is_gil_enabled() else 'enabled')\n"
)


def test_four_threads_equal_one_thread() -> None:
    """Given 4 threads on the replay rows, then each result has the bits of the one-thread run."""
    rows, _ = read_rows()
    single = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        parallel = list(pool.map(outcome, rows))
    same(parallel, single)


def test_import_keeps_the_gil_disabled() -> None:
    """Given the GIL is disabled before the import, then it is still disabled after it."""
    # Run with -X gil=0 so that a free-threaded build starts with the GIL off; other builds skip.
    done = subprocess.run(  # noqa: S603
        [sys.executable, "-X", "gil=0", "-c", CHECK],
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    same(done.returncode, 0)
    assert done.stdout.strip() in ("skip", "kept"), done.stdout + done.stderr
