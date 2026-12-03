# Copyright (c) 2026 Kevin J. Rice
"""Exact finite-field polynomials, binary BCH codes and code bounds via ctypes."""

from . import _errors, _functions
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__all__ = [
    "bch_decode",
    "bch_dimension",
    "bch_encode",
    "bch_generator",
    "bch_syndromes",
    "cyclic_encode",
    "gilbert_varshamov_bound",
    "griesmer_length",
    "hamming_bound",
    "is_prime",
    "plotkin_bound",
    "poly_add",
    "poly_degree",
    "poly_derivative",
    "poly_div_rem",
    "poly_eval",
    "poly_gcd",
    "poly_monic",
    "poly_mul",
    "poly_mul_mod",
    "poly_pow_mod",
    "poly_rem",
    "poly_scale",
    "poly_sub",
    "qr_generators",
    "singleton_bound",
    "sphere_volume",
]


(
    bch_decode,
    bch_dimension,
    bch_encode,
    bch_generator,
    bch_syndromes,
    cyclic_encode,
    gilbert_varshamov_bound,
    griesmer_length,
    hamming_bound,
    is_prime,
    plotkin_bound,
    poly_add,
    poly_degree,
    poly_derivative,
    poly_div_rem,
    poly_eval,
    poly_gcd,
    poly_monic,
    poly_mul,
    poly_mul_mod,
    poly_pow_mod,
    poly_rem,
    poly_scale,
    poly_sub,
    qr_generators,
    singleton_bound,
    sphere_volume,
) = (getattr(_functions, name) for name in __all__)
globals().update({error.__name__: error for error in _errors.ERRORS})
FiniteFieldsCodesError, ErrorKind = _errors.FiniteFieldsCodesError, _errors.ErrorKind
BinaryDecoded, QrGenerators = _functions.BinaryDecoded, _functions.QrGenerators
__version__ = LIB.rm_finitefieldscodes_version().decode()
