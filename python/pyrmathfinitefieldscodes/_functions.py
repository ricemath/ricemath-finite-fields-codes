# Copyright (c) 2026 Kevin J. Rice
"""Table-driven adapters preserving Rust signatures and caller buffers."""

import ctypes
from collections.abc import Callable
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, PROTOTYPES, TYPES, ErrorDetail
from ._types import FUNCTIONS, BinaryDecoded, Factor, QrGenerators

__all__ = list(FUNCTIONS)
# One trailing out_len after the buffers.
TRANSFORMS = ("ntt", "intt", "convolve_mod", "convolve_cyclic_mod")
_RECORDS = {"BinaryDecoded": BinaryDecoded, "QrGenerators": QrGenerators}


def integer(value: int, kind: str) -> int:
    """Reject values that ctypes would silently truncate or wrap."""
    bits = ctypes.sizeof(TYPES[kind]) * 8
    minimum = -(1 << (bits - 1)) if kind in ("i", "j") else 0
    if not isinstance(value, int) or not minimum <= value < (1 << bits) + minimum:
        message = f"value must fit C type {kind}"
        raise ValueError(message)
    return value


def result_of(storage: dict, buffers: dict, name: str) -> object:
    """Convert scalar records and output counts after a successful call."""
    if buffers:
        lengths = [v.value for k, v in storage.items() if k.endswith("_len")]
        return (
            tuple(lengths)
            if "q" in buffers
            else next(iter(lengths), storage["count"].value if "count" in storage else None)
        )
    if "found" in storage:
        return storage["out"].value if storage["found"].value else None
    if hasattr(result := storage["out"], "hi"):
        return (result.hi << 64) | result.lo
    if hasattr(result, "_fields_"):
        return _RECORDS[type(result).__name__](*(getattr(result, f) for f, _ in result._fields_))
    return (
        bool(result.value)
        if name in ("is_prime", "is_irreducible", "is_primitive")
        else result.value
    )


def factory(name: str, parameters: str) -> Callable:
    """Build a typed native call with independent buffers and diagnostic storage."""
    signature = Signature(
        [Parameter(n, Parameter.POSITIONAL_OR_KEYWORD) for n in parameters.split()],
    )
    kinds = dict(PROTOTYPES)[name]

    def function(*args: object, **kwargs: object) -> object:
        values = signature.bind(*args, **kwargs).arguments
        storage: dict = {"detail": ErrorDetail()}
        native, buffers = [], {}
        for key, value in values.items():
            kind = kinds[len(native)]
            if not kind.startswith("*"):
                native.append(integer(value, kind))
                continue
            output = key in ("out", "q", "r", "rows", "scratch")
            array = (TYPES[kind[1:]] * max(1, len(value)))()
            if not output:
                array[: len(value)] = [integer(x, kind[1:]) for x in value]
            native.extend((array, len(value)))
            if output:
                storage[key], buffers[key] = array, value
                if name.startswith("poly_"):
                    storage[key + "_len"] = ctypes.c_size_t()
                    native.append(ctypes.byref(storage[key + "_len"]))
        if name in TRANSFORMS:
            storage["out_len"] = ctypes.c_size_t()
            native.append(ctypes.byref(storage["out_len"]))
        outputs = ("count",) if buffers else ("out", "found")
        for key in outputs[: len(kinds) - len(native) - 1]:
            storage[key] = TYPES[kinds[len(native)][1:]]()
            native.append(ctypes.byref(storage[key]))
        native.append(ctypes.byref(storage["detail"]))
        check(getattr(LIB, "rm_finitefieldscodes_" + name)(*native), storage["detail"])
        for key, target in buffers.items():
            target[:] = [
                Factor(v.multiplicity, v.len, tuple(v.coeffs)) if hasattr(v, "coeffs") else v
                for v in list(storage[key])[: len(target)]
            ]
        return result_of(storage, buffers, name)

    function.__name__ = name
    function.__doc__ = f"Call {name}({', '.join(parameters.split())}); integers are exact."
    function.__signature__ = signature
    return function


globals().update({name: factory(name, params) for name, params in FUNCTIONS.items()})
