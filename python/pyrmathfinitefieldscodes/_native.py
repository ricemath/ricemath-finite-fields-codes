# Copyright (c) 2026 Kevin J. Rice
"""C layouts, complete export prototypes, and repository-local library loading."""

import ctypes
import importlib.util
import os
import re
import sys
from pathlib import Path

SCALARS = "uint32 uint64 int32 size_t int64 double char"
TYPES = {k: getattr(ctypes, "c_" + v) for k, v in zip("uvisjdc", SCALARS.split(), strict=True)}
TYPES.update({"c32": ctypes.c_char * 32, "c128": ctypes.c_char * 128, "u65": ctypes.c_uint32 * 65})
LAYOUTS = """D=ErrorDetail code:i set:u expected:v found:v index:v expected_value:d
 found_value:d field:c32 reason:c128
U=U128 lo:v hi:v;Q=QrGenerators g1:v g2:v;B=BinaryDecoded codeword:v message:v errors:u
I=I128 lo:v hi:j;F=Factor multiplicity:u len:s coeffs:u65"""
for declaration in LAYOUTS.strip().replace("\n ", " ").replace("\n", ";").split(";"):
    label, *fields = declaration.split()
    members = [(n, TYPES[k]) for field in fields for n, k in (field.split(":"),)]
    alias, label = label.split("=")
    TYPES[alias] = TYPES[label] = type(label, (ctypes.Structure,), {"_fields_": members})

ErrorDetail = TYPES["D"]
EXPORTS = """error_kind,error_kind_name|i;version|;is_prime|u*u;rs_generator|ussu*us*s
rs_encode,rs_syndromes|ussu*us*us;rs_decode|ussu*us*us*s;rs_decode_erasures|ussu*us*ss*us*s
squarefree_factorization,distinct_degree_factorization|u*us*Fs*s
equal_degree_factorization|u*uss*Fs*s;factor|u*us*Fs*s;weight_distribution|uss*us*vs
krawtchouk|uuuu*I;macwilliams|usu*vs*vs;poly_degree|*us*s*i
poly_add,poly_sub,poly_mul,poly_rem,poly_gcd|u*us*us*us*s;poly_monic,poly_derivative|u*us*us*s
poly_scale|u*usu*us*s;poly_div_rem|u*us*us*us*s*us*s;poly_eval|u*usu*u;poly_mul_mod|u*us*us*us*us*s
poly_pow_mod|u*usv*us*us*s;bch_generator|uuu*v;bch_dimension|uuu*u;bch_encode|uuuv*v
bch_syndromes|uuuv*us;qr_generators|u*Q;cyclic_encode|uvv*v;bch_decode|uuuv*B
sphere_volume,singleton_bound,hamming_bound,gilbert_varshamov_bound|uuu*U;plotkin_bound|uu*U
griesmer_length|uuv*v;hamming_encode|uv*v;hamming_syndrome|uv*u;hamming_decode|uv*B
extended_hamming_encode|uv*v;extended_hamming_decode|uv*B;is_irreducible|u*us*i;order_of_x|u*us*v
is_primitive|u*us*i;first_irreducible,first_primitive|us*us*s;count_irreducible|us*U
count_primitive|us*v;rm_dimension|uu*u;rm_generator|uu*vs*s;rm_encode|uuv*v;rm_decode|uuv*B
rm1_decode_ml|uv*B;rm1_decode_soft|u*is*B
ntt,intt|u*usu*us*s;convolve_mod,convolve_cyclic_mod|u*us*us*us*us*s;ntt_root|us*u"""
PROTOTYPES = tuple(
    (name, re.findall(r"\*?[a-zA-Z]", kinds) + detail)
    for line in EXPORTS.strip().replace("\n", ";").split(";")
    for names, kinds in (line.split("|"),)
    for name in names.split(",")
    for detail in (["*D"] if name not in ("version", "error_kind", "error_kind_name") else [],)
)


class LibraryNotFoundError(OSError):
    """The configured or repository-local shared library could not be loaded."""


def load() -> ctypes.CDLL:
    """Load and type every C export, reporting every library search location."""
    stem = "ricemath_finite_fields_codes_capi"
    names = {"darwin": f"lib{stem}.dylib", "win32": f"{stem}.dll"}
    filename = names.get(sys.platform, f"lib{stem}.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    fallback = here.parents[1] / "target/release" / filename
    configured = os.environ.get("RICEMATH_FINITE_FIELDS_CODES_LIB")
    spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    module_file = spec.origin if spec is not None and spec.origin else None
    if configured is not None:
        candidate = configured
    elif bundled.is_file():
        candidate = str(bundled)
    elif fallback.is_file() or module_file is None:
        candidate = str(fallback)
    else:
        candidate = module_file
    try:
        lib = ctypes.CDLL(candidate)
    except OSError as error:
        message = (
            f"RICEMATH_FINITE_FIELDS_CODES_LIB={configured!r}; "
            f"wheel library: {bundled}; repository library: {fallback}; "
            f"pyo3 module file: {module_file}"
        )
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
