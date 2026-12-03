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
TYPES.update(
    {
        alias: TYPES[name]
        for name, alias in {
            "ErrorDetail": "D",
            "U128": "U",
            "I128": "I",
            "QrGenerators": "Q",
            "BinaryDecoded": "B",
            "Factor": "F",
        }.items()
    }
)
PROTOTYPES = tuple(
    (name, kinds.split() + detail)
    for line in """
error_kind|i;error_kind_name|i;version|;is_prime|u *u;rs_generator|u s s u *u s *s
rs_encode|u s s u *u s *u s;rs_syndromes|u s s u *u s *u s;rs_decode|u s s u *u s *u s *s
rs_decode_erasures|u s s u *u s *s s *u s *s;squarefree_factorization|u *u s *F s *s
distinct_degree_factorization|u *u s *F s *s;equal_degree_factorization|u *u s s *F s *s
factor|u *u s *F s *s;weight_distribution|u s s *u s *v s;krawtchouk|u u u u *I
macwilliams|u s u *v s *v s;poly_degree|*u s *s *i;poly_add|u *u s *u s *u s *s
poly_sub|u *u s *u s *u s *s;poly_mul|u *u s *u s *u s *s;poly_rem|u *u s *u s *u s *s
poly_gcd|u *u s *u s *u s *s;poly_monic|u *u s *u s *s;poly_derivative|u *u s *u s *s
poly_scale|u *u s u *u s *s;poly_div_rem|u *u s *u s *u s *s *u s *s;poly_eval|u *u s u *u
poly_mul_mod|u *u s *u s *u s *u s *s;poly_pow_mod|u *u s v *u s *u s *s;bch_generator|u u u *v
bch_dimension|u u u *u;bch_encode|u u u v *v;bch_syndromes|u u u v *u s;qr_generators|u *Q
cyclic_encode|u v v *v;bch_decode|u u u v *B;sphere_volume|u u u *U;singleton_bound|u u u *U
hamming_bound|u u u *U;gilbert_varshamov_bound|u u u *U;plotkin_bound|u u *U
griesmer_length|u u v *v;hamming_encode|u v *v;hamming_syndrome|u v *u;hamming_decode|u v *B
extended_hamming_encode|u v *v;extended_hamming_decode|u v *B;is_irreducible|u *u s *i
order_of_x|u *u s *v;is_primitive|u *u s *i;first_irreducible|u s *u s *s
first_primitive|u s *u s *s;count_irreducible|u s *U;count_primitive|u s *v;rm_dimension|u u *u
rm_generator|u u *v s *s;rm_encode|u u v *v;rm_decode|u u v *B;rm1_decode_ml|u v *B
rm1_decode_soft|u *i s *B
""".strip()
    .replace("\n", ";")
    .split(";")
    for name, kinds in [line.split("|")]
    for detail in [["*D"] if name not in ("version", "error_kind", "error_kind_name") else []]
)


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
            ctypes.POINTER(TYPES[t[1:]]) if t.startswith("*") else TYPES[t] for t in params
        ]
        text_result = name in ("version", "error_kind_name")
        function.restype = ctypes.c_char_p if text_result else ctypes.c_int32
    return lib


LIB = load()
