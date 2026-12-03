# Copyright (c) 2026 Kevin J. Rice
"""C layouts, complete export prototypes, and repository-local library loading."""

import ctypes
import os
import sys
from pathlib import Path

TYPES = {
    k: getattr(ctypes, "c_" + v)
    for k, v in zip(
        "uvisjdc",
        ["uint32", "uint64", "int32", "size_t", "int64", "double", "char"],
        strict=True,
    )
}
TYPES.update({"c32": ctypes.c_char * 32, "c128": ctypes.c_char * 128, "u65": ctypes.c_uint32 * 65})
for declaration in (
    """
ErrorDetail code:i set:u expected:v found:v index:v expected_value:d
 found_value:d field:c32 reason:c128
U128 lo:v hi:v;QrGenerators g1:v g2:v;BinaryDecoded codeword:v message:v errors:u
I128 lo:v hi:j;Factor multiplicity:u len:s coeffs:u65
""".strip()
    .replace("\n ", " ")
    .replace("\n", ";")
    .split(";")
):
    label, *fields = declaration.split()
    members = [(n, TYPES[k]) for field in fields for n, k in [field.split(":")]]
    TYPES[label] = type(label, (ctypes.Structure,), {"_fields_": members})
globals().update(TYPES)
# C declaration order, with fixed helpers first; pointer outputs and detail retain their C order.
PROTOTYPES = []
for line in (
    """
error_kind code:i;error_kind_name code:i;version ;is_prime n:u out:*u
rs_generator field:u n:s k:s alpha:u out:>u
rs_encode field:u n:s k:s alpha:u message:<u out:*u out_cap:s
rs_syndromes field:u n:s k:s alpha:u word:<u out:*u out_cap:s
rs_decode field:u n:s k:s alpha:u word:<u out:*u out_cap:s out_errors:*s
rs_decode_erasures field:u n:s k:s alpha:u word:<u erasures:<s out:*u out_cap:s out_errors:*s
squarefree_factorization field:u f:<u out:>Factor
distinct_degree_factorization field:u f:<u out:>Factor
equal_degree_factorization field:u f:<u d:s out:>Factor;factor field:u f:<u out:>Factor
weight_distribution field:u n:s k:s generator:<u out:*v out_cap:s
krawtchouk q:u n:u j:u x:u out:*I128;macwilliams q:u n:s k:u a:<v out:*v out_cap:s
poly_degree a:<u out:*s found:*i;poly_add field:u a:<u b:<u out:>u
poly_sub field:u a:<u b:<u out:>u;poly_mul field:u a:<u b:<u out:>u
poly_rem field:u a:<u b:<u out:>u;poly_gcd field:u a:<u b:<u out:>u;poly_monic field:u a:<u out:>u
poly_derivative field:u a:<u out:>u;poly_scale field:u a:<u c:u out:>u
poly_div_rem field:u a:<u b:<u q:>u r:>u;poly_eval field:u a:<u x:u out:*u
poly_mul_mod field:u a:<u b:<u m:<u out:>u;poly_pow_mod field:u a:<u e:v m:<u out:>u
bch_generator m:u prim:u t:u out:*v;bch_dimension m:u prim:u t:u out:*u
bch_encode m:u prim:u t:u message:v out:*v;bch_syndromes m:u prim:u t:u word:v out:*u out_cap:s
qr_generators n:u out:*QrGenerators;cyclic_encode n:u g:v message:v out:*v
bch_decode m:u prim:u t:u word:v out:*BinaryDecoded;sphere_volume q:u n:u r:u out:*U128
singleton_bound q:u n:u d:u out:*U128;hamming_bound q:u n:u d:u out:*U128
gilbert_varshamov_bound q:u n:u d:u out:*U128;plotkin_bound n:u d:u out:*U128
griesmer_length q:u k:u d:v out:*v;hamming_encode r:u message:v out:*v
hamming_syndrome r:u word:v out:*u;hamming_decode r:u word:v out:*BinaryDecoded
extended_hamming_encode r:u message:v out:*v;extended_hamming_decode r:u word:v out:*BinaryDecoded
is_irreducible field:u f:<u out:*i;order_of_x field:u f:<u out:*v;is_primitive field:u f:<u out:*i
first_irreducible field:u m:s out:>u;first_primitive field:u m:s out:>u
count_irreducible field:u m:s out:*U128;count_primitive field:u m:s out:*v
rm_dimension r:u m:u out:*u;rm_generator r:u m:u rows:>v;rm_encode r:u m:u message:v out:*v
rm_decode r:u m:u word:v out:*BinaryDecoded;rm1_decode_ml m:u word:v out:*BinaryDecoded
rm1_decode_soft m:u soft:<i out:*BinaryDecoded
""".strip()
    .replace("\n", ";")
    .split(";")
):
    name, *tokens = line.split()
    expanded = []
    for original in tokens:
        key, kind = original.split(":")
        if kind.startswith(("<", ">")):
            extra = f"{key}_len:s" if kind[0] == "<" else f"{key}_cap:s {key}_len:*s"
            token = f"{key}:*{kind[1:]} {extra}"
        expanded.append(token if kind.startswith(("<", ">")) else original)
    if name not in ("version", "error_kind", "error_kind_name"):
        expanded.append("detail:*ErrorDetail")
    PROTOTYPES.append((name, " ".join(expanded)))


class LibraryNotFoundError(OSError):
    """The configured or repository-local shared library could not be loaded."""


def load() -> ctypes.CDLL:
    """Load and type every C export, reporting both library search locations."""
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    filename = "libricemath_finite_fields_codes_capi" + suffix
    fallback = Path(__file__).resolve().parents[2] / "target/release" / filename
    configured = os.environ.get("RICEMATH_FINITE_FIELDS_CODES_LIB")
    try:
        lib = ctypes.CDLL(configured if configured is not None else str(fallback))
    except OSError as error:
        message = f"RICEMATH_FINITE_FIELDS_CODES_LIB={configured!r}; repository library: {fallback}"
        raise LibraryNotFoundError(message) from error
    for name, params in PROTOTYPES:
        function = getattr(lib, "rm_finitefieldscodes_" + name)
        function.argtypes = [
            ctypes.POINTER(TYPES[t[1:]]) if t.startswith("*") else TYPES[t]
            for token in params.split()
            for t in [token.split(":")[1]]
        ]
        text_result = name in ("version", "error_kind_name")
        function.restype = ctypes.c_char_p if text_result else ctypes.c_int32
    return lib


LIB = load()
