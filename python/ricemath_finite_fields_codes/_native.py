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
PROTOTYPES = tuple(
    (name, kinds.split())
    for line in """
error_kind,error_kind_name|i
version|
is_prime|u *u *ErrorDetail
rs_generator|u s s u *u s *s *ErrorDetail
rs_encode,rs_syndromes|u s s u *u s *u s *ErrorDetail
rs_decode|u s s u *u s *u s *s *ErrorDetail
rs_decode_erasures|u s s u *u s *s s *u s *s *ErrorDetail
squarefree_factorization,distinct_degree_factorization|u *u s *Factor s *s *ErrorDetail
equal_degree_factorization|u *u s s *Factor s *s *ErrorDetail
factor|u *u s *Factor s *s *ErrorDetail
weight_distribution|u s s *u s *v s *ErrorDetail
krawtchouk|u u u u *I128 *ErrorDetail
macwilliams|u s u *v s *v s *ErrorDetail
poly_degree|*u s *s *i *ErrorDetail
poly_add,poly_sub,poly_mul,poly_rem,poly_gcd|u *u s *u s *u s *s *ErrorDetail
poly_monic,poly_derivative|u *u s *u s *s *ErrorDetail
poly_scale|u *u s u *u s *s *ErrorDetail
poly_div_rem|u *u s *u s *u s *s *u s *s *ErrorDetail
poly_eval|u *u s u *u *ErrorDetail
poly_mul_mod|u *u s *u s *u s *u s *s *ErrorDetail
poly_pow_mod|u *u s v *u s *u s *s *ErrorDetail
bch_generator|u u u *v *ErrorDetail
bch_dimension|u u u *u *ErrorDetail
bch_encode|u u u v *v *ErrorDetail
bch_syndromes|u u u v *u s *ErrorDetail
qr_generators|u *QrGenerators *ErrorDetail
cyclic_encode|u v v *v *ErrorDetail
bch_decode|u u u v *BinaryDecoded *ErrorDetail
sphere_volume,singleton_bound,hamming_bound,gilbert_varshamov_bound|u u u *U128 *ErrorDetail
plotkin_bound|u u *U128 *ErrorDetail
griesmer_length|u u v *v *ErrorDetail
hamming_encode|u v *v *ErrorDetail
hamming_syndrome|u v *u *ErrorDetail
hamming_decode|u v *BinaryDecoded *ErrorDetail
extended_hamming_encode|u v *v *ErrorDetail
extended_hamming_decode|u v *BinaryDecoded *ErrorDetail
is_irreducible|u *u s *i *ErrorDetail
order_of_x|u *u s *v *ErrorDetail
is_primitive|u *u s *i *ErrorDetail
first_irreducible,first_primitive|u s *u s *s *ErrorDetail
count_irreducible|u s *U128 *ErrorDetail
count_primitive|u s *v *ErrorDetail
rm_dimension|u u *u *ErrorDetail
rm_generator|u u *v s *s *ErrorDetail
rm_encode|u u v *v *ErrorDetail
rm_decode|u u v *BinaryDecoded *ErrorDetail
rm1_decode_ml|u v *BinaryDecoded *ErrorDetail
rm1_decode_soft|u *i s *BinaryDecoded *ErrorDetail
""".strip().splitlines()
    for names, kinds in [line.split("|")]
    for name in names.split(",")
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
