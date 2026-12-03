# Copyright (c) 2026 Kevin J. Rice
"""Exact finite-field polynomials, binary BCH codes and code bounds via ctypes."""

from . import _errors, _functions
from ._functions import __all__ as __all__
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

globals().update({name: getattr(_functions, name) for name in __all__})
globals().update({error.__name__: error for error in _errors.ERRORS})
FiniteFieldsCodesError, ErrorKind = _errors.FiniteFieldsCodesError, _errors.ErrorKind
BinaryDecoded, QrGenerators = _functions.BinaryDecoded, _functions.QrGenerators
__version__ = LIB.rm_finitefieldscodes_version().decode()
