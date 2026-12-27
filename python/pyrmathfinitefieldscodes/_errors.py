# Copyright (c) 2026 Kevin J. Rice
"""Per-call C diagnostics exposed as Python exceptions."""

from enum import IntEnum
from typing import Final

from ._native import LIB, ErrorDetail

KINDS: Final[list[str]] = [
    LIB.rm_finitefieldscodes_error_kind_name(i).decode().upper() for i in range(1, 10)
]


class ErrorKind(IntEnum):
    """The nine native error kinds; the value is the low byte of a C status.

    The names are the upper-case forms of the C kind names (`invalid_input` and so on).
    """

    INVALID_INPUT = 1
    BUFFER_TOO_SMALL = 2
    NO_INVERSE = 3
    NO_VALUE = 4
    OVERFLOW = 5
    DECODING_FAILURE = 6
    NULL_POINTER = 7
    PANIC = 8
    UNKNOWN_ERROR = 9


class FiniteFieldsCodesError(Exception):
    """A native failure with its status, position and caller-owned detail."""

    status: int
    kind: ErrorKind
    kind_name: str
    name: str
    reason: str
    position: int | None

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        self.status, self.kind = status, ErrorKind(status & 255)
        self.kind_name = LIB.rm_finitefieldscodes_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


BASES: Final[dict[ErrorKind, type[Exception]]] = {
    ErrorKind.INVALID_INPUT: ValueError,
    ErrorKind.BUFFER_TOO_SMALL: ValueError,
    ErrorKind.NO_INVERSE: ArithmeticError,
    ErrorKind.NO_VALUE: ArithmeticError,
    ErrorKind.OVERFLOW: ArithmeticError,
    ErrorKind.DECODING_FAILURE: ArithmeticError,
    ErrorKind.NULL_POINTER: ValueError,
    ErrorKind.PANIC: RuntimeError,
    ErrorKind.UNKNOWN_ERROR: RuntimeError,
}
ERRORS = tuple(
    type(name, (FiniteFieldsCodesError, base), {"__doc__": f"Native {label} failure."})
    for kind, base in BASES.items()
    for label in (kind.name.removesuffix("_ERROR").title().replace("_", ""),)
    for name in (label.replace("Overflow", "NumericOverflow") + "Error",)
)

globals().update({error.__name__: error for error in ERRORS})


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the exception corresponding to a nonzero C status."""
    if code:
        raise ERRORS[(code & 255) - 1](code, detail)
