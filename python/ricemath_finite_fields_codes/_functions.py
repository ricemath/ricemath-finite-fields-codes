# Copyright (c) 2026 Kevin J. Rice
"""Table-driven adapters preserving Rust signatures and caller buffers."""

import ctypes
from collections.abc import Callable
from dataclasses import make_dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, PROTOTYPES, TYPES, ErrorDetail

BinaryDecoded = make_dataclass(
    "BinaryDecoded",
    [(n, int) for n in ("codeword", "message", "errors")],
    frozen=True,
)
QrGenerators = make_dataclass("QrGenerators", [("g1", int), ("g2", int)], frozen=True)
CALLS = """is_prime:n;poly_degree:a;poly_add:field a b out;poly_sub:field a b out
poly_mul:field a b out;poly_rem:field a b out;poly_gcd:field a b out;poly_monic:field a out
poly_derivative:field a out;poly_scale:field a c out;poly_div_rem:field a b q r;poly_eval:field a x
poly_mul_mod:field a b m out;poly_pow_mod:field a e m out;bch_generator:m prim t
bch_dimension:m prim t;bch_encode:m prim t message;bch_syndromes:m prim t word out;qr_generators:n
cyclic_encode:n g message;bch_decode:m prim t word;sphere_volume:q n r;singleton_bound:q n d
hamming_bound:q n d;gilbert_varshamov_bound:q n d;plotkin_bound:n d;griesmer_length:q k d
"""
FUNCTIONS: dict[str, str] = {
    name: params
    for line in CALLS.strip().replace("\n", ";").split(";")
    for name, params in (line.split(":"),)
}


def integer(value: int, kind: str) -> int:
    """Reject values that ctypes would silently truncate or wrap."""
    if not isinstance(value, int) or not 0 <= value < 1 << (ctypes.sizeof(TYPES[kind]) * 8):
        message = f"value must fit unsigned C type {kind}"
        raise ValueError(message)
    return value


def result_of(storage: dict, buffers: dict, name: str) -> object:
    """Convert scalar records and output counts after a successful call."""
    if buffers:
        lengths = [v.value for k, v in storage.items() if k.endswith("_len")]
        return tuple(lengths) if "q" in buffers else next(iter(lengths), None)
    if "found" in storage:
        return storage["out"].value if storage["found"].value else None
    result = storage["out"]
    if hasattr(result, "hi"):
        return (result.hi << 64) | result.lo
    if hasattr(result, "_fields_"):
        record = globals()[type(result).__name__]
        return record(*(getattr(result, field) for field, _ in result._fields_))
    return bool(result.value) if name == "is_prime" else result.value


def factory(name: str, parameters: str) -> Callable:
    """Build a typed native call with independent buffers and diagnostic storage."""
    params = [Parameter(n, Parameter.POSITIONAL_OR_KEYWORD) for n in parameters.split()]
    signature = Signature(params)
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
            array = (TYPES[kind[1:]] * max(1, len(value)))(*(integer(x, kind[1:]) for x in value))
            native.extend((array, len(value)))
            if key in ("out", "q", "r"):
                storage[key], buffers[key] = array, value
                if name.startswith("poly_"):
                    storage[key + "_len"] = ctypes.c_size_t()
                    native.append(ctypes.byref(storage[key + "_len"]))
        for key in ("out", "found")[: len(kinds) - len(native) - 1]:
            storage[key] = TYPES[kinds[len(native)][1:]]()
            native.append(ctypes.byref(storage[key]))
        native.append(ctypes.byref(storage["detail"]))
        check(getattr(LIB, "rm_finitefieldscodes_" + name)(*native), storage["detail"])
        for key, target in buffers.items():
            target[:] = list(storage[key])[: len(target)]
        return result_of(storage, buffers, name)

    function.__name__ = name
    function.__doc__ = f"Call {name}({', '.join(parameters.split())}); integers are exact."
    function.__signature__ = signature
    return function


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
) = (factory(name, FUNCTIONS[name]) for name in __all__)
