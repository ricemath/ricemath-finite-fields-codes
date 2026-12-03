# Copyright (c) 2026 Kevin J. Rice
"""C layouts, complete export prototypes, and repository-local library loading."""

import ctypes
import os
import sys
from pathlib import Path

TYPES = {
    k: getattr(ctypes, "c_" + v)
    for k, v in zip(
        "uvisjdc", ["uint32", "uint64", "int32", "size_t", "int64", "double", "char"], strict=True,
    )
}
for declaration in (
    (
        "ErrorDetail code:i set:u expected:v found:v index:v expected_value:d "
        "found_value:d field:c:32 reason:c:128"
    ),
    "U128 lo:v hi:v",
    "QrGenerators g1:v g2:v",
    "BinaryDecoded codeword:v message:v errors:u",
    "I128 lo:v hi:j",
    "Factor multiplicity:u len:s coeffs:u:65",
):
    label, *fields = declaration.split()
    TYPES[label] = type(
        label,
        (ctypes.Structure,),
        {
            "_fields_": [
                (
                    parts[0],
                    TYPES[parts[1]] * int(parts[2])
                    if len(parts) == len(("name", "kind", "count"))
                    else TYPES[parts[1]],
                )
                for field in fields
                for parts in [field.split(":")]
            ],
        },
    )
globals().update(TYPES)
# C declaration order, with fixed helpers first; pointer outputs and detail retain their C order.
LAYOUTS = dict(
    pair.split("=", 1)
    for pair in """
A=a:*u a_len:s
B=b:*u b_len:s
M=m:*u m_len:s
O=out:*u out_cap:s out_len:*s
F=f:*u f_len:s
W=word:*u word_len:s
""".strip().splitlines()
)
PROTOTYPES = tuple(
    (name, " ".join(LAYOUTS.get(t, t) for t in encoded.split()) + detail, result)
    for line in """
error_kind|code:i|i;error_kind_name|code:i|text;version||text;is_prime|n:u out:*u|i
rs_generator|field:u n:s k:s alpha:u O|i
rs_encode|field:u n:s k:s alpha:u message:*u message_len:s out:*u out_cap:s|i
rs_syndromes|field:u n:s k:s alpha:u W out:*u out_cap:s|i
rs_decode|field:u n:s k:s alpha:u W out:*u out_cap:s out_errors:*s|i
rs_decode_erasures|field:u n:s k:s alpha:u W erasures:*s erasures_len:s out:*u out_cap:s out_errors:*s|i
squarefree_factorization|field:u F out:*Factor out_cap:s out_len:*s|i
distinct_degree_factorization|field:u F out:*Factor out_cap:s out_len:*s|i
equal_degree_factorization|field:u F d:s out:*Factor out_cap:s out_len:*s|i
factor|field:u F out:*Factor out_cap:s out_len:*s|i
weight_distribution|field:u n:s k:s generator:*u generator_len:s out:*v out_cap:s|i
krawtchouk|q:u n:u j:u x:u out:*I128|i;macwilliams|q:u n:s k:u a:*v a_len:s out:*v out_cap:s|i
poly_degree|A out:*s found:*i|i;poly_add|field:u A B O|i;poly_sub|field:u A B O|i
poly_mul|field:u A B O|i;poly_rem|field:u A B O|i;poly_gcd|field:u A B O|i
poly_monic|field:u A O|i;poly_derivative|field:u A O|i;poly_scale|field:u A c:u O|i
poly_div_rem|field:u A B q:*u q_cap:s q_len:*s r:*u r_cap:s r_len:*s|i
poly_eval|field:u A x:u out:*u|i;poly_mul_mod|field:u A B M O|i;poly_pow_mod|field:u A e:v M O|i
bch_generator|m:u prim:u t:u out:*v|i;bch_dimension|m:u prim:u t:u out:*u|i
bch_encode|m:u prim:u t:u message:v out:*v|i
bch_syndromes|m:u prim:u t:u word:v out:*u out_cap:s|i;qr_generators|n:u out:*QrGenerators|i
cyclic_encode|n:u g:v message:v out:*v|i;bch_decode|m:u prim:u t:u word:v out:*BinaryDecoded|i
sphere_volume|q:u n:u r:u out:*U128|i;singleton_bound|q:u n:u d:u out:*U128|i
hamming_bound|q:u n:u d:u out:*U128|i;gilbert_varshamov_bound|q:u n:u d:u out:*U128|i
plotkin_bound|n:u d:u out:*U128|i;griesmer_length|q:u k:u d:v out:*v|i
hamming_encode|r:u message:v out:*v|i;hamming_syndrome|r:u word:v out:*u|i
hamming_decode|r:u word:v out:*BinaryDecoded|i;extended_hamming_encode|r:u message:v out:*v|i
extended_hamming_decode|r:u word:v out:*BinaryDecoded|i;is_irreducible|field:u F out:*i|i
order_of_x|field:u F out:*v|i;is_primitive|field:u F out:*i|i;first_irreducible|field:u m:s O|i
first_primitive|field:u m:s O|i;count_irreducible|field:u m:s out:*U128|i
count_primitive|field:u m:s out:*v|i;rm_dimension|r:u m:u out:*u|i
rm_generator|r:u m:u rows:*v rows_cap:s rows_len:*s|i;rm_encode|r:u m:u message:v out:*v|i
rm_decode|r:u m:u word:v out:*BinaryDecoded|i;rm1_decode_ml|m:u word:v out:*BinaryDecoded|i
rm1_decode_soft|m:u soft:*i soft_len:s out:*BinaryDecoded|i
""".strip()
    .replace("\n", ";")
    .split(";")
    for name, encoded, result in [line.split("|")]
    for detail in [
        " detail:*ErrorDetail" if name not in ("version", "error_kind", "error_kind_name") else "",
    ]
)


class LibraryNotFoundError(OSError):
    """The configured or repository-local shared library could not be loaded."""


def load() -> ctypes.CDLL:
    """Load and type every C export, reporting both library search locations."""
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    fallback = (
        Path(__file__).resolve().parents[2]
        / "target/release"
        / ("libricemath_finite_fields_codes_capi" + suffix)
    )
    configured = os.environ.get("RICEMATH_FINITE_FIELDS_CODES_LIB")
    try:
        lib = ctypes.CDLL(configured if configured is not None else str(fallback))
    except OSError as error:
        message = f"RICEMATH_FINITE_FIELDS_CODES_LIB={configured!r}; repository library: {fallback}"
        raise LibraryNotFoundError(message) from error
    for name, params, result in PROTOTYPES:
        function = getattr(lib, "rm_finitefieldscodes_" + name)
        function.argtypes = [
            ctypes.POINTER(TYPES[t[1:]]) if t.startswith("*") else TYPES[t]
            for token in params.split()
            for t in [token.split(":")[1]]
        ]
        function.restype = ctypes.c_char_p if result == "text" else ctypes.c_int32
    return lib


LIB = load()
