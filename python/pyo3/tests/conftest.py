# Copyright (c) 2026 Kevin J. Rice
"""Put the python/ folder on the import path, so the ctypes package imports from the checkout."""

import sys
from pathlib import Path

PYTHON = str(Path(__file__).resolve().parents[2])
if PYTHON not in sys.path:
    sys.path.insert(0, PYTHON)
