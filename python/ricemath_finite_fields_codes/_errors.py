# Copyright (c) 2026 Kevin J. Rice
"""Per-call C diagnostics exposed as Python exceptions."""

from enum import IntEnum

from ._native import LIB, ErrorDetail

KINDS = [LIB.rm_finitefieldscodes_error_kind_name(i).decode().upper() for i in range(1, 10)]
ErrorKind = IntEnum("ErrorKind", KINDS)


class FiniteFieldsCodesError(Exception):
    """A native failure with its status, position and caller-owned detail."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        self.status, self.kind = status, ErrorKind(status & 255)
        self.kind_name = LIB.rm_finitefieldscodes_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


BASES = (ValueError,) * 2 + (ArithmeticError,) * 4 + (ValueError, RuntimeError, RuntimeError)
ERRORS = tuple(
    type(name, (FiniteFieldsCodesError, base), {"__doc__": f"Native {label} failure."})
    for kind, base in zip(ErrorKind, BASES, strict=True)
    for label in (kind.name.removesuffix("_ERROR").title().replace("_", ""),)
    for name in (label.replace("Overflow", "NumericOverflow") + "Error",)
)

globals().update({error.__name__: error for error in ERRORS})


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the exception corresponding to a nonzero C status."""
    if code:
        raise ERRORS[(code & 255) - 1](code, detail)
