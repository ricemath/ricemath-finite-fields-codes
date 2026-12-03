# Copyright (c) 2026 Kevin J. Rice
"""Exact finite-field polynomials, binary BCH codes and code bounds via ctypes."""

from . import _errors, _functions
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__all__ = [
    "is_prime",
    "poly_degree",
    "poly_add",
    "poly_sub",
    "poly_mul",
    "poly_rem",
    "poly_gcd",
    "poly_monic",
    "poly_derivative",
    "poly_scale",
    "poly_div_rem",
    "poly_eval",
    "poly_mul_mod",
    "poly_pow_mod",
    "bch_generator",
    "bch_dimension",
    "bch_encode",
    "bch_syndromes",
    "qr_generators",
    "cyclic_encode",
    "bch_decode",
    "sphere_volume",
    "singleton_bound",
    "hamming_bound",
    "gilbert_varshamov_bound",
    "plotkin_bound",
    "griesmer_length",
]
globals().update({name: getattr(_functions, name) for name in __all__})
globals().update({error.__name__: error for error in _errors.ERRORS})
FiniteFieldsCodesError, ErrorKind = _errors.FiniteFieldsCodesError, _errors.ErrorKind
BinaryDecoded, QrGenerators = _functions.BinaryDecoded, _functions.QrGenerators
__version__ = LIB.rm_finitefieldscodes_version().decode()
