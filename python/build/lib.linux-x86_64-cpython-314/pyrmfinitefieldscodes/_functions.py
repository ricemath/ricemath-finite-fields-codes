# Copyright (c) 2026 Kevin J. Rice
"""Table-driven adapters preserving Rust signatures and caller buffers."""

import ctypes
from collections.abc import Callable
from dataclasses import make_dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, PROTOTYPES, TYPES, ErrorDetail

for name in ("BinaryDecoded", "QrGenerators"):
    globals()[name] = make_dataclass(name, [(n, int) for n, _ in TYPES[name]._fields_], frozen=True)
Factor = make_dataclass(
    "Factor",
    [("multiplicity", int), ("len", int), ("coeffs", tuple[int, ...])],
    frozen=True,
)
CALLS = """is_prime:n;poly_degree:a;poly_add:field a b out;poly_sub:field a b out
poly_mul:field a b out;poly_rem:field a b out;poly_gcd:field a b out;poly_monic:field a out
poly_derivative:field a out;poly_scale:field a c out;poly_div_rem:field a b q r;poly_eval:field a x
poly_mul_mod:field a b m out;poly_pow_mod:field a e m out;bch_generator:m prim t
bch_dimension:m prim t;bch_encode:m prim t message;bch_syndromes:m prim t word out;qr_generators:n
cyclic_encode:n g message;bch_decode:m prim t word;sphere_volume:q n r;singleton_bound:q n d
hamming_bound:q n d;gilbert_varshamov_bound:q n d;plotkin_bound:n d;griesmer_length:q k d
hamming_encode:r message;hamming_syndrome:r word;hamming_decode:r word
extended_hamming_encode:r message;extended_hamming_decode:r word
is_irreducible:field f;order_of_x:field f;is_primitive:field f
first_irreducible:field m out;first_primitive:field m out;count_irreducible:field m
count_primitive:field m;rm_dimension:r m;rm_generator:r m rows;rm_encode:r m message
rm_decode:r m word;rm1_decode_ml:m word;rm1_decode_soft:m soft
rs_generator:field n k alpha out;rs_encode:field n k alpha message out
rs_syndromes:field n k alpha word out;rs_decode:field n k alpha word out
rs_decode_erasures:field n k alpha word erasures out;squarefree_factorization:field f out
distinct_degree_factorization:field f out;equal_degree_factorization:field f d out
factor:field f out;weight_distribution:field n k generator out;krawtchouk:q n j x
macwilliams:q n k a out"""
FUNCTIONS = dict(line.split(":") for line in CALLS.strip().replace("\n", ";").split(";"))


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
        return globals()[type(result).__name__](*(getattr(result, f) for f, _ in result._fields_))
    return (
        bool(result.value)
        if name in ("is_prime", "is_irreducible", "is_primitive")
        else result.value
    )


def factory(name: str, parameters: str) -> Callable:
    """Build a typed native call with independent buffers and diagnostic storage."""
    signature = Signature(Parameter(n, Parameter.POSITIONAL_OR_KEYWORD) for n in parameters.split())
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
            output = key in ("out", "q", "r", "rows")
            array = (TYPES[kind[1:]] * max(1, len(value)))()
            if not output:
                array[: len(value)] = [integer(x, kind[1:]) for x in value]
            native.extend((array, len(value)))
            if output:
                storage[key], buffers[key] = array, value
                if name.startswith("poly_"):
                    storage[key + "_len"] = ctypes.c_size_t()
                    native.append(ctypes.byref(storage[key + "_len"]))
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


__all__ = list(FUNCTIONS)
globals().update({name: factory(name, params) for name, params in FUNCTIONS.items()})
