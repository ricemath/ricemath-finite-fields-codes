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
QrGenerators = make_dataclass("QrGenerators", [(n, int) for n in ("g1", "g2")], frozen=True)
FUNCTIONS = dict(
    line.split(":")
    for line in """
is_prime:n
poly_degree:a
poly_add:field a b out
poly_sub:field a b out
poly_scale:field a c out
poly_mul:field a b out
poly_div_rem:field a b q r
poly_rem:field a b out
poly_monic:field a out
poly_gcd:field a b out
poly_eval:field a x
poly_derivative:field a out
poly_mul_mod:field a b m out
poly_pow_mod:field a e m out
bch_generator:m prim t
bch_dimension:m prim t
bch_encode:m prim t message
bch_syndromes:m prim t word out
qr_generators:n
cyclic_encode:n g message
bch_decode:m prim t word
sphere_volume:q n r
singleton_bound:q n d
hamming_bound:q n d
gilbert_varshamov_bound:q n d
plotkin_bound:n d
griesmer_length:q k d
""".strip().splitlines()
)


def integer(value: int, kind: str) -> int:
    """Reject values that ctypes would silently truncate or wrap."""
    if not isinstance(value, int) or not 0 <= value < 1 << (ctypes.sizeof(TYPES[kind]) * 8):
        message = f"value must fit unsigned C type {kind}"
        raise ValueError(message)
    return value


def result_of(storage: dict, buffers: dict, name: str) -> object:
    """Convert scalar records and output counts after a successful call."""
    if "q_len" in storage:
        return storage["q_len"].value, storage["r_len"].value
    if "out_len" in storage:
        return storage["out_len"].value
    if "found" in storage:
        return storage["out"].value if storage["found"].value else None
    if buffers:
        return None
    result = storage["out"]
    converters = {
        "U128": lambda: (result.hi << 64) | result.lo,
        "QrGenerators": lambda: QrGenerators(result.g1, result.g2),
        "BinaryDecoded": lambda: BinaryDecoded(result.codeword, result.message, result.errors),
    }
    return converters.get(
        type(result).__name__,
        lambda: bool(result.value) if name == "is_prime" else result.value,
    )()


def factory(name: str, parameters: str) -> Callable:
    """Build a typed native call with independent buffers and diagnostic storage."""
    signature = Signature(
        [Parameter(n, Parameter.POSITIONAL_OR_KEYWORD) for n in parameters.split()],
    )
    layout = next(params for n, params, _ in PROTOTYPES if n == name)

    def function(*args: int, **kwargs: int) -> object:
        values = signature.bind(*args, **kwargs).arguments
        storage, native, buffers = {}, [], {}
        for token in layout.split():
            key, kind = token.split(":")
            if key == "detail":
                storage[key] = ErrorDetail()
                native.append(ctypes.byref(storage[key]))
            elif kind.startswith("*"):
                ctype = TYPES[kind[1:]]
                if key in values:
                    data = values[key]
                    array = (ctype * max(1, len(data)))(*(integer(x, kind[1:]) for x in data))
                    storage[key] = array
                    native.append(array)
                    if key in ("out", "q", "r"):
                        buffers[key] = data
                else:
                    storage[key] = ctype()
                    native.append(ctypes.byref(storage[key]))
            elif key.endswith(("_len", "_cap")):
                native.append(len(values[key.rsplit("_", 1)[0]]))
            else:
                native.append(integer(values[key], kind))
        check(getattr(LIB, "rm_finitefieldscodes_" + name)(*native), storage["detail"])
        for key, target in buffers.items():
            target[:] = list(storage[key])[: len(target)]
        return result_of(storage, buffers, name)

    function.__name__ = name
    function.__doc__ = f"Call {name}({', '.join(parameters.split())}); integers are exact."
    function.__signature__ = signature
    return function


globals().update({name: factory(name, params) for name, params in FUNCTIONS.items()})
