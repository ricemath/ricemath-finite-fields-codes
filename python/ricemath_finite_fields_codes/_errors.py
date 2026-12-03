# Copyright (c) 2026 Kevin J. Rice
"""Per-call C diagnostics exposed as Python exceptions."""

from enum import IntEnum

from ._native import LIB, ErrorDetail

ErrorKind = IntEnum(
    "ErrorKind",
    "INVALID_INPUT BUFFER_TOO_SMALL NO_INVERSE NO_VALUE OVERFLOW "
    "DECODING_FAILURE NULL_POINTER PANIC UNKNOWN_ERROR",
)


class FiniteFieldsCodesError(Exception):
    """A native failure with its status, position and caller-owned detail."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        self.status = status
        self.kind = ErrorKind(status & 255)
        self.kind_name = LIB.rm_finitefieldscodes_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


ERRORS = tuple(
    type(name, (FiniteFieldsCodesError, base), {"__doc__": f"Native {name} failure."})
    for name, base in zip(
        (
            "InvalidInputError",
            "BufferTooSmallError",
            "NoInverseError",
            "NoValueError",
            "NumericOverflowError",
            "DecodingFailureError",
            "NullPointerError",
            "PanicError",
            "UnknownError",
        ),
        (
            ValueError,
            ValueError,
            ArithmeticError,
            ArithmeticError,
            ArithmeticError,
            ArithmeticError,
            ValueError,
            RuntimeError,
            RuntimeError,
        ),
        strict=True,
    )
)
globals().update({error.__name__: error for error in ERRORS})


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the exception corresponding to a nonzero C status."""
    if code:
        raise ERRORS[(code & 255) - 1](code, detail)
