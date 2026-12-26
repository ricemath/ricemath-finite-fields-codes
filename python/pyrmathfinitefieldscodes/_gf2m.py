# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: PLR0913, PLR0917
"""Reed-Solomon codes over GF(2^m): field functions, table forms and the byte forms."""

import ctypes
from collections.abc import MutableSequence, Sequence
from itertools import starmap

from ._errors import check
from ._native import LIB, ErrorDetail

__all__ = [
    "gf2m_add",
    "gf2m_fill_tables",
    "gf2m_inv",
    "gf2m_mul",
    "gf2m_mul_tables",
    "gf2m_pow",
    "rs2m_decode",
    "rs2m_decode_bytes",
    "rs2m_encode",
    "rs2m_encode_bytes",
    "rs2m_generator",
    "rs2m_syndromes",
    "rs2m_syndromes_bytes",
]

_P = ctypes.POINTER
_S, _U32, _U64, _H, _B = (
    ctypes.c_size_t,
    ctypes.c_uint32,
    ctypes.c_uint64,
    ctypes.c_uint16,
    ctypes.c_uint8,
)
_D = _P(ErrorDetail)
_HEAD = [_S, _U32]
_CODE = [_S, _S, _S]  # n, k, first_root
_PROTOTYPES = {
    "gf2m_add": [*_HEAD, _H, _H, _P(_H), _D],
    "gf2m_mul": [*_HEAD, _H, _H, _P(_H), _D],
    "gf2m_pow": [*_HEAD, _H, _U64, _P(_H), _D],
    "gf2m_inv": [*_HEAD, _H, _P(_H), _D],
    "gf2m_fill_tables": [*_HEAD, _P(_H), _S, _P(_H), _S, _D],
    "gf2m_mul_tables": [*_HEAD, _P(_H), _S, _P(_H), _S, _H, _H, _P(_H), _D],
    "rs2m_generator": [*_HEAD, _S, _S, _P(_H), _S, _P(_S), _D],
    "rs2m_encode": _HEAD + _CODE + [_P(_H), _S, _P(_H), _S, _P(_H), _S, _D],
    "rs2m_syndromes": _HEAD + _CODE + [_P(_H), _S, _P(_H), _S, _D],
    "rs2m_decode": _HEAD + _CODE + [_P(_H), _S, _P(_S), _S, _P(_H), _S, _P(_H), _S, _P(_S), _D],
    "rs2m_encode_bytes": _HEAD + _CODE + [_P(_B), _S, _P(_B), _S, _P(_H), _S, _D],
    "rs2m_syndromes_bytes": _HEAD + _CODE + [_P(_B), _S, _P(_H), _S, _D],
    "rs2m_decode_bytes": _HEAD
    + _CODE
    + [_P(_B), _S, _P(_S), _S, _P(_B), _S, _P(_H), _S, _P(_S), _D],
}
for _name, _types in _PROTOTYPES.items():
    _function = getattr(LIB, "rm_finitefieldscodes_" + _name)
    _function.argtypes = _types
    _function.restype = ctypes.c_int32


def _int(value: int, kind: type) -> int:
    """Reject a value that ctypes would wrap or truncate."""
    bits = ctypes.sizeof(kind) * 8
    if not isinstance(value, int) or isinstance(value, bool) or not 0 <= value < 1 << bits:
        message = f"value must be an integer that fits {bits} bits"
        raise ValueError(message)
    return value


def _array(values: Sequence[int], kind: type) -> ctypes.Array:
    """Copy a checked list into a C array of at least one place."""
    array = (kind * max(1, len(values)))()  # type: ignore[operator]
    array[: len(values)] = [_int(v, kind) for v in values]
    return array


def _run(name: str, *args: object) -> None:
    """Call one export with a fresh diagnostic and raise its error."""
    detail = ErrorDetail()
    check(
        getattr(LIB, "rm_finitefieldscodes_" + name)(*args, ctypes.byref(detail)),
        detail,
    )


def _head(m: int, polynomial: int) -> list[int]:
    return [_int(m, _S), _int(polynomial, _U32)]


def _symbol(name: str, m: int, polynomial: int, *values: tuple[int, type]) -> int:
    out = _H()
    _run(
        name,
        *_head(m, polynomial),
        *starmap(_int, values),
        ctypes.byref(out),
    )
    return out.value


def gf2m_add(m: int, polynomial: int, a: int, b: int) -> int:
    """Return the sum of two symbols of GF(2^m)."""
    return _symbol("gf2m_add", m, polynomial, (a, _H), (b, _H))


def gf2m_mul(m: int, polynomial: int, a: int, b: int) -> int:
    """Return the product of two symbols of GF(2^m)."""
    return _symbol("gf2m_mul", m, polynomial, (a, _H), (b, _H))


def gf2m_pow(m: int, polynomial: int, a: int, e: int) -> int:
    """Return `a` to the power `e` in GF(2^m)."""
    return _symbol("gf2m_pow", m, polynomial, (a, _H), (e, _U64))


def gf2m_inv(m: int, polynomial: int, a: int) -> int:
    """Return the inverse of the non-zero symbol `a` of GF(2^m)."""
    return _symbol("gf2m_inv", m, polynomial, (a, _H))


def gf2m_fill_tables(
    m: int,
    polynomial: int,
    exp: MutableSequence[int],
    log: MutableSequence[int],
) -> None:
    """Fill the exponent table and the logarithm table of GF(2^m) in the lists."""
    e, g = (_H * max(1, len(exp)))(), (_H * max(1, len(log)))()
    _run("gf2m_fill_tables", *_head(m, polynomial), e, len(exp), g, len(log))
    exp[:], log[:] = list(e)[: len(exp)], list(g)[: len(log)]


def gf2m_mul_tables(
    m: int,
    polynomial: int,
    exp: Sequence[int],
    log: Sequence[int],
    a: int,
    b: int,
) -> int:
    """Return the product of two symbols by the tables of `gf2m_fill_tables`."""
    out = _H()
    _run(
        "gf2m_mul_tables",
        *_head(m, polynomial),
        _array(exp, _H),
        len(exp),
        _array(log, _H),
        len(log),
        _int(a, _H),
        _int(b, _H),
        ctypes.byref(out),
    )
    return out.value


def rs2m_generator(
    m: int,
    polynomial: int,
    parity: int,
    first_root: int,
    out: MutableSequence[int],
) -> int:
    """Write the generator polynomial, lowest power first, to `out`; return the count."""
    buffer, length = (_H * max(1, len(out)))(), _S()
    _run(
        "rs2m_generator",
        *_head(m, polynomial),
        _int(parity, _S),
        _int(first_root, _S),
        buffer,
        len(out),
        ctypes.byref(length),
    )
    out[: length.value] = list(buffer)[: length.value]
    return length.value


def _scratch(n: int, k: int, factor: int, extra: int) -> ctypes.Array:
    """Return a work list that the C function needs for the code."""
    return (_H * (factor * max(_int(n, _S) - _int(k, _S), 0) + extra))()


def rs2m_encode(
    m: int,
    polynomial: int,
    n: int,
    k: int,
    first_root: int,
    message: Sequence[int],
    out: MutableSequence[int],
) -> int:
    """Encode `message` (parity first); write `n` symbols to `out` and return `n`."""
    buffer, work = (_H * max(1, len(out)))(), _scratch(n, k, 2, 1)
    _run(
        "rs2m_encode",
        *_head(m, polynomial),
        n,
        k,
        _int(first_root, _S),
        _array(message, _H),
        len(message),
        buffer,
        len(out),
        work,
        len(work),
    )
    out[:n] = list(buffer)[:n]
    return n


def rs2m_syndromes(
    m: int,
    polynomial: int,
    n: int,
    k: int,
    first_root: int,
    word: Sequence[int],
    out: MutableSequence[int],
) -> int:
    """Write the `n - k` syndromes of `word` to `out` and return that count."""
    count = max(_int(n, _S) - _int(k, _S), 0)
    buffer = (_H * max(1, len(out)))()
    _run(
        "rs2m_syndromes",
        *_head(m, polynomial),
        n,
        k,
        _int(first_root, _S),
        _array(word, _H),
        len(word),
        buffer,
        len(out),
    )
    out[:count] = list(buffer)[:count]
    return count


def rs2m_decode(
    m: int,
    polynomial: int,
    n: int,
    k: int,
    first_root: int,
    word: Sequence[int],
    erasures: Sequence[int],
    out: MutableSequence[int],
) -> int:
    """Correct `word`, write the `n` symbols to `out` and return the corrected count."""
    buffer, work, errors = (_H * max(1, len(out)))(), _scratch(n, k, 8, 8), _S()
    _run(
        "rs2m_decode",
        *_head(m, polynomial),
        n,
        k,
        _int(first_root, _S),
        _array(word, _H),
        len(word),
        _array(erasures, _S),
        len(erasures),
        buffer,
        len(out),
        work,
        len(work),
        ctypes.byref(errors),
    )
    out[:n] = list(buffer)[:n]
    return errors.value


def _bytes(value: bytes) -> ctypes.Array:
    """Copy a bytes value to a C array of at least one place."""
    if not isinstance(value, bytes | bytearray):
        message = "value must be bytes"
        raise TypeError(message)
    return (_B * max(1, len(value))).from_buffer_copy(value or b"\0")


def rs2m_encode_bytes(
    m: int,
    polynomial: int,
    n: int,
    k: int,
    first_root: int,
    message: bytes,
) -> bytes:
    """Encode the bytes `message` over GF(2^8); return the `n` bytes of the word."""
    out, work = (_B * max(1, _int(n, _S)))(), _scratch(n, k, 2, 1)
    _run(
        "rs2m_encode_bytes",
        *_head(m, polynomial),
        n,
        k,
        _int(first_root, _S),
        _bytes(message),
        len(message),
        out,
        n,
        work,
        len(work),
    )
    return bytes(out)[:n]


def rs2m_syndromes_bytes(
    m: int,
    polynomial: int,
    n: int,
    k: int,
    first_root: int,
    word: bytes,
) -> list[int]:
    """Return the `n - k` syndromes of the bytes `word` over GF(2^8)."""
    count = max(_int(n, _S) - _int(k, _S), 0)
    out = (_H * max(1, count))()
    _run(
        "rs2m_syndromes_bytes",
        *_head(m, polynomial),
        n,
        k,
        _int(first_root, _S),
        _bytes(word),
        len(word),
        out,
        count,
    )
    return list(out)[:count]


def rs2m_decode_bytes(
    m: int,
    polynomial: int,
    n: int,
    k: int,
    first_root: int,
    word: bytes,
    erasures: Sequence[int],
) -> tuple[bytes, int]:
    """Correct the bytes `word`; return the `n` corrected bytes and the corrected count."""
    out, work, errors = (_B * max(1, _int(n, _S)))(), _scratch(n, k, 8, 8), _S()
    _run(
        "rs2m_decode_bytes",
        *_head(m, polynomial),
        n,
        k,
        _int(first_root, _S),
        _bytes(word),
        len(word),
        _array(erasures, _S),
        len(erasures),
        out,
        n,
        work,
        len(work),
        ctypes.byref(errors),
    )
    return bytes(out)[:n], errors.value
