# Copyright (c) 2026 Kevin J. Rice
"""Exact finite fields, polynomial factors and error-correcting codes.

The functions come from the pyo3 module `_native_pyo3` when it is present and has every public
function; else they come from the ctypes layer over the C library.
"""

import importlib
from enum import IntEnum
from types import ModuleType

from . import _types
from ._types import FUNCTIONS

__all__: list[str] = list(FUNCTIONS)
BinaryDecoded, QrGenerators, Factor = (
    _types.BinaryDecoded,
    _types.QrGenerators,
    _types.Factor,
)


def _pyo3() -> ModuleType | None:
    """Return the complete pyo3 module, or None when it is absent or incomplete."""
    try:
        module = importlib.import_module(__name__ + "._native_pyo3")
    except ImportError:
        return None
    return module if all(hasattr(module, name) for name in __all__) else None


_backend = _pyo3()
if _backend is not None:
    BACKEND = "pyo3"
    globals().update({name: getattr(_backend, name) for name in __all__})
    globals().update({error.__name__: error for error in _backend.ERRORS})
    FiniteFieldsCodesError = _backend.FiniteFieldsCodesError
    ErrorKind = IntEnum("ErrorKind", _types.KIND_NAMES)
    __version__ = _backend.__version__
    try:
        from ._native import LibraryNotFoundError as LibraryNotFoundError
    except OSError as missing:
        LibraryNotFoundError = type(missing)
else:
    BACKEND = "ctypes"
    from . import _errors, _functions
    from ._native import LIB
    from ._native import LibraryNotFoundError as LibraryNotFoundError

    globals().update({name: getattr(_functions, name) for name in __all__})
    globals().update({error.__name__: error for error in _errors.ERRORS})
    FiniteFieldsCodesError, ErrorKind = (
        _errors.FiniteFieldsCodesError,
        _errors.ErrorKind,
    )
    __version__ = LIB.rm_finitefieldscodes_version().decode()

try:
    from . import _gf2m
except OSError:  # the pyo3 module is present but the C library file cannot be loaded
    _gf2m = None
else:
    globals().update({name: getattr(_gf2m, name) for name in _gf2m.__all__})
    __all__.extend(_gf2m.__all__)
