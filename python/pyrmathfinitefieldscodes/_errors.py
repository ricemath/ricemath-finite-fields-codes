# Copyright (c) 2026 Kevin J. Rice
"""Per-call C diagnostics exposed as Python exceptions."""

from enum import IntEnum
from typing import Any

from ._native import LIB


# Vulture reports the members, the attributes and the names below as unused. They are public API:
# users and tests reach them by name (ErrorKind[...], .kind, .position, check), so they stay.
class ErrorKind(IntEnum):  # noqa: vulture
    """The nine native error kinds; the values are the C status codes."""

    INVALID_INPUT = 1  # noqa: vulture
    BUFFER_TOO_SMALL = 2  # noqa: vulture
    NO_INVERSE = 3  # noqa: vulture
    NO_VALUE = 4  # noqa: vulture
    OVERFLOW = 5  # noqa: vulture
    DECODING_FAILURE = 6  # noqa: vulture
    NULL_POINTER = 7  # noqa: vulture
    PANIC = 8  # noqa: vulture
    UNKNOWN_ERROR = 9  # noqa: vulture


class FiniteFieldsCodesError(Exception):
    """A native failure with its status, position and caller-owned detail."""

    status: int
    kind: ErrorKind  # noqa: vulture
    kind_name: str
    name: str
    reason: str
    position: int | None  # noqa: vulture

    def __init__(self, status: int, detail: Any) -> None:
        # detail is the ctypes ErrorDetail structure built from the C layout; its fields
        # (field, reason, set, expected, ...) are named only at run time, so it stays Any.
        self.status, self.kind = status, ErrorKind(status & 255)  # noqa: vulture
        self.kind_name = LIB.rm_finitefieldscodes_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None  # noqa: vulture
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(FiniteFieldsCodesError, ValueError):
    """Native InvalidInput failure."""


class BufferTooSmallError(FiniteFieldsCodesError, ValueError):
    """Native BufferTooSmall failure."""


class NoInverseError(FiniteFieldsCodesError, ArithmeticError):
    """Native NoInverse failure."""


class NoValueError(FiniteFieldsCodesError, ArithmeticError):
    """Native NoValue failure."""


class NumericOverflowError(FiniteFieldsCodesError, ArithmeticError):
    """Native Overflow failure."""


class DecodingFailureError(FiniteFieldsCodesError, ArithmeticError):
    """Native DecodingFailure failure."""


class NullPointerError(FiniteFieldsCodesError, ValueError):
    """Native NullPointer failure."""


class PanicError(FiniteFieldsCodesError, RuntimeError):
    """Native Panic failure."""


class UnknownError(FiniteFieldsCodesError, RuntimeError):
    """Native Unknown failure."""


ERRORS: tuple[type[FiniteFieldsCodesError], ...] = (
    InvalidInputError,
    BufferTooSmallError,
    NoInverseError,
    NoValueError,
    NumericOverflowError,
    DecodingFailureError,
    NullPointerError,
    PanicError,
    UnknownError,
)


def check(code: int, detail: Any) -> None:  # noqa: vulture
    """Raise the exception corresponding to a nonzero C status."""
    if code:
        raise ERRORS[(code & 255) - 1](code, detail)
