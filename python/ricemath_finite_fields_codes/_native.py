# Copyright (c) 2026 Kevin J. Rice
"""C layouts, complete export prototypes, and repository-local library loading."""

import ctypes
import os
import sys
from pathlib import Path

TYPES = {
    k: getattr(ctypes, "c_" + v)
    for k, v in zip(
        "uvisjdc", ["uint32", "uint64", "int32", "size_t", "int64", "double", "char"], strict=True
    )
}
for declaration in (
    "ErrorDetail code:i set:u expected:v found:v index:v expected_value:d "
    "found_value:d field:c:32 reason:c:128",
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
LAYOUTS = ("detail:*ErrorDetail",)
PROTOTYPES = tuple(
    (name, params, result)
    for line in """
error_kind|code:i|i;error_kind_name|code:i|text;version||text;is_prime|n:u out:*u @0|i
rs_generator|field:u n:s k:s alpha:u out:*u out_cap:s out_len:*s @0|i
rs_encode|field:u n:s k:s alpha:u message:*u message_len:s out:*u out_cap:s @0|i
rs_syndromes|field:u n:s k:s alpha:u word:*u word_len:s out:*u out_cap:s @0|i
rs_decode|field:u n:s k:s alpha:u word:*u word_len:s out:*u out_cap:s out_errors:*s @0|i
rs_decode_erasures|field:u n:s k:s alpha:u word:*u word_len:s erasures:*s erasures_len:s out:*u out_cap:s out_errors:*s @0|i
squarefree_factorization|field:u f:*u f_len:s out:*Factor out_cap:s out_len:*s @0|i
distinct_degree_factorization|field:u f:*u f_len:s out:*Factor out_cap:s out_len:*s @0|i
equal_degree_factorization|field:u f:*u f_len:s d:s out:*Factor out_cap:s out_len:*s @0|i
factor|field:u f:*u f_len:s out:*Factor out_cap:s out_len:*s @0|i
weight_distribution|field:u n:s k:s generator:*u generator_len:s out:*v out_cap:s @0|i
krawtchouk|q:u n:u j:u x:u out:*I128 @0|i
macwilliams|q:u n:s k:u a:*v a_len:s out:*v out_cap:s @0|i
poly_degree|a:*u a_len:s out:*s found:*i @0|i
poly_add|field:u a:*u a_len:s b:*u b_len:s out:*u out_cap:s out_len:*s @0|i
poly_sub|field:u a:*u a_len:s b:*u b_len:s out:*u out_cap:s out_len:*s @0|i
poly_mul|field:u a:*u a_len:s b:*u b_len:s out:*u out_cap:s out_len:*s @0|i
poly_rem|field:u a:*u a_len:s b:*u b_len:s out:*u out_cap:s out_len:*s @0|i
poly_gcd|field:u a:*u a_len:s b:*u b_len:s out:*u out_cap:s out_len:*s @0|i
poly_monic|field:u a:*u a_len:s out:*u out_cap:s out_len:*s @0|i
poly_derivative|field:u a:*u a_len:s out:*u out_cap:s out_len:*s @0|i
poly_scale|field:u a:*u a_len:s c:u out:*u out_cap:s out_len:*s @0|i
poly_div_rem|field:u a:*u a_len:s b:*u b_len:s q:*u q_cap:s q_len:*s r:*u r_cap:s r_len:*s @0|i
poly_eval|field:u a:*u a_len:s x:u out:*u @0|i
poly_mul_mod|field:u a:*u a_len:s b:*u b_len:s m:*u m_len:s out:*u out_cap:s out_len:*s @0|i
poly_pow_mod|field:u a:*u a_len:s e:v m:*u m_len:s out:*u out_cap:s out_len:*s @0|i
bch_generator|m:u prim:u t:u out:*v @0|i;bch_dimension|m:u prim:u t:u out:*u @0|i
bch_encode|m:u prim:u t:u message:v out:*v @0|i
bch_syndromes|m:u prim:u t:u word:v out:*u out_cap:s @0|i;qr_generators|n:u out:*QrGenerators @0|i
cyclic_encode|n:u g:v message:v out:*v @0|i
bch_decode|m:u prim:u t:u word:v out:*BinaryDecoded @0|i;sphere_volume|q:u n:u r:u out:*U128 @0|i
singleton_bound|q:u n:u d:u out:*U128 @0|i;hamming_bound|q:u n:u d:u out:*U128 @0|i
gilbert_varshamov_bound|q:u n:u d:u out:*U128 @0|i;plotkin_bound|n:u d:u out:*U128 @0|i
griesmer_length|q:u k:u d:v out:*v @0|i;hamming_encode|r:u message:v out:*v @0|i
hamming_syndrome|r:u word:v out:*u @0|i;hamming_decode|r:u word:v out:*BinaryDecoded @0|i
extended_hamming_encode|r:u message:v out:*v @0|i
extended_hamming_decode|r:u word:v out:*BinaryDecoded @0|i
is_irreducible|field:u f:*u f_len:s out:*i @0|i;order_of_x|field:u f:*u f_len:s out:*v @0|i
is_primitive|field:u f:*u f_len:s out:*i @0|i
first_irreducible|field:u m:s out:*u out_cap:s out_len:*s @0|i
first_primitive|field:u m:s out:*u out_cap:s out_len:*s @0|i
count_irreducible|field:u m:s out:*U128 @0|i;count_primitive|field:u m:s out:*v @0|i
rm_dimension|r:u m:u out:*u @0|i;rm_generator|r:u m:u rows:*v rows_cap:s rows_len:*s @0|i
rm_encode|r:u m:u message:v out:*v @0|i;rm_decode|r:u m:u word:v out:*BinaryDecoded @0|i
rm1_decode_ml|m:u word:v out:*BinaryDecoded @0|i
rm1_decode_soft|m:u soft:*i soft_len:s out:*BinaryDecoded @0|i
""".strip()
    .replace("\n", ";")
    .split(";")
    for name, encoded, result in [line.split("|")]
    for params in [
        encoded if "@" not in encoded else encoded.split("@")[0] + LAYOUTS[int(encoded[-1])]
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
