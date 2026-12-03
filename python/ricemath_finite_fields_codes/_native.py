"""C layouts, complete export prototypes, and repository-local library loading."""
import ctypes
import os
import sys
from pathlib import Path

TYPES = dict(zip("uvisjdc", (ctypes.c_uint32, ctypes.c_uint64, ctypes.c_int32,
                           ctypes.c_size_t, ctypes.c_int64, ctypes.c_double, ctypes.c_char), strict=True))
ErrorDetail = type("ErrorDetail", (ctypes.Structure,), {"_fields_": [("code", TYPES["i"]), ("set", TYPES["u"]), ("expected", TYPES["v"]), ("found", TYPES["v"]), ("index", TYPES["v"]), ("expected_value", TYPES["d"]), ("found_value", TYPES["d"]), ("field", TYPES["c"] * 32), ("reason", TYPES["c"] * 128)]})
U128 = type("U128", (ctypes.Structure,), {"_fields_": [("lo", TYPES["v"]), ("hi", TYPES["v"])]})
QrGenerators = type("QrGenerators", (ctypes.Structure,), {"_fields_": [("g1", TYPES["v"]), ("g2", TYPES["v"])]})
BinaryDecoded = type("BinaryDecoded", (ctypes.Structure,), {"_fields_": [("codeword", TYPES["v"]), ("message", TYPES["v"]), ("errors", TYPES["u"])]})
I128 = type("I128", (ctypes.Structure,), {"_fields_": [("lo", TYPES["v"]), ("hi", TYPES["j"])]})
Factor = type("Factor", (ctypes.Structure,), {"_fields_": [("multiplicity", TYPES["u"]), ("len", TYPES["s"]), ("coeffs", TYPES["u"] * 65)]})
TYPES.update({t.__name__: t for t in (ErrorDetail, U128, I128, QrGenerators, BinaryDecoded, Factor)})
# C declaration order, with fixed helpers first; pointer outputs and detail retain their C order.
PROTOTYPES = (
    ("error_kind", "code:i", "i"),
    ("error_kind_name", "code:i", "text"),
    ("version", "", "text"),
    ("is_prime", "n:u out:*u detail:*ErrorDetail", "i"),
    ("rs_generator", "field:u n:s k:s alpha:u out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("rs_encode", "field:u n:s k:s alpha:u message:*u message_len:s out:*u out_cap:s detail:*ErrorDetail", "i"),
    ("rs_syndromes", "field:u n:s k:s alpha:u word:*u word_len:s out:*u out_cap:s detail:*ErrorDetail", "i"),
    ("rs_decode", "field:u n:s k:s alpha:u word:*u word_len:s out:*u out_cap:s out_errors:*s detail:*ErrorDetail", "i"),
    ("rs_decode_erasures", "field:u n:s k:s alpha:u word:*u word_len:s erasures:*s erasures_len:s out:*u out_cap:s out_errors:*s detail:*ErrorDetail", "i"),
    ("squarefree_factorization", "field:u f:*u f_len:s out:*Factor out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("distinct_degree_factorization", "field:u f:*u f_len:s out:*Factor out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("equal_degree_factorization", "field:u f:*u f_len:s d:s out:*Factor out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("factor", "field:u f:*u f_len:s out:*Factor out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("weight_distribution", "field:u n:s k:s generator:*u generator_len:s out:*v out_cap:s detail:*ErrorDetail", "i"),
    ("krawtchouk", "q:u n:u j:u x:u out:*I128 detail:*ErrorDetail", "i"),
    ("macwilliams", "q:u n:s k:u a:*v a_len:s out:*v out_cap:s detail:*ErrorDetail", "i"),
    ("poly_degree", "a:*u a_len:s out:*s found:*i detail:*ErrorDetail", "i"),
    ("poly_add", "field:u a:*u a_len:s b:*u b_len:s out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("poly_sub", "field:u a:*u a_len:s b:*u b_len:s out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("poly_mul", "field:u a:*u a_len:s b:*u b_len:s out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("poly_rem", "field:u a:*u a_len:s b:*u b_len:s out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("poly_gcd", "field:u a:*u a_len:s b:*u b_len:s out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("poly_monic", "field:u a:*u a_len:s out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("poly_derivative", "field:u a:*u a_len:s out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("poly_scale", "field:u a:*u a_len:s c:u out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("poly_div_rem", "field:u a:*u a_len:s b:*u b_len:s q:*u q_cap:s q_len:*s r:*u r_cap:s r_len:*s detail:*ErrorDetail", "i"),
    ("poly_eval", "field:u a:*u a_len:s x:u out:*u detail:*ErrorDetail", "i"),
    ("poly_mul_mod", "field:u a:*u a_len:s b:*u b_len:s m:*u m_len:s out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("poly_pow_mod", "field:u a:*u a_len:s e:v m:*u m_len:s out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("bch_generator", "m:u prim:u t:u out:*v detail:*ErrorDetail", "i"),
    ("bch_dimension", "m:u prim:u t:u out:*u detail:*ErrorDetail", "i"),
    ("bch_encode", "m:u prim:u t:u message:v out:*v detail:*ErrorDetail", "i"),
    ("bch_syndromes", "m:u prim:u t:u word:v out:*u out_cap:s detail:*ErrorDetail", "i"),
    ("qr_generators", "n:u out:*QrGenerators detail:*ErrorDetail", "i"),
    ("cyclic_encode", "n:u g:v message:v out:*v detail:*ErrorDetail", "i"),
    ("bch_decode", "m:u prim:u t:u word:v out:*BinaryDecoded detail:*ErrorDetail", "i"),
    ("sphere_volume", "q:u n:u r:u out:*U128 detail:*ErrorDetail", "i"),
    ("singleton_bound", "q:u n:u d:u out:*U128 detail:*ErrorDetail", "i"),
    ("hamming_bound", "q:u n:u d:u out:*U128 detail:*ErrorDetail", "i"),
    ("gilbert_varshamov_bound", "q:u n:u d:u out:*U128 detail:*ErrorDetail", "i"),
    ("plotkin_bound", "n:u d:u out:*U128 detail:*ErrorDetail", "i"),
    ("griesmer_length", "q:u k:u d:v out:*v detail:*ErrorDetail", "i"),
    ("hamming_encode", "r:u message:v out:*v detail:*ErrorDetail", "i"),
    ("hamming_syndrome", "r:u word:v out:*u detail:*ErrorDetail", "i"),
    ("hamming_decode", "r:u word:v out:*BinaryDecoded detail:*ErrorDetail", "i"),
    ("extended_hamming_encode", "r:u message:v out:*v detail:*ErrorDetail", "i"),
    ("extended_hamming_decode", "r:u word:v out:*BinaryDecoded detail:*ErrorDetail", "i"),
    ("is_irreducible", "field:u f:*u f_len:s out:*i detail:*ErrorDetail", "i"),
    ("order_of_x", "field:u f:*u f_len:s out:*v detail:*ErrorDetail", "i"),
    ("is_primitive", "field:u f:*u f_len:s out:*i detail:*ErrorDetail", "i"),
    ("first_irreducible", "field:u m:s out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("first_primitive", "field:u m:s out:*u out_cap:s out_len:*s detail:*ErrorDetail", "i"),
    ("count_irreducible", "field:u m:s out:*U128 detail:*ErrorDetail", "i"),
    ("count_primitive", "field:u m:s out:*v detail:*ErrorDetail", "i"),
    ("rm_dimension", "r:u m:u out:*u detail:*ErrorDetail", "i"),
    ("rm_generator", "r:u m:u rows:*v rows_cap:s rows_len:*s detail:*ErrorDetail", "i"),
    ("rm_encode", "r:u m:u message:v out:*v detail:*ErrorDetail", "i"),
    ("rm_decode", "r:u m:u word:v out:*BinaryDecoded detail:*ErrorDetail", "i"),
    ("rm1_decode_ml", "m:u word:v out:*BinaryDecoded detail:*ErrorDetail", "i"),
    ("rm1_decode_soft", "m:u soft:*i soft_len:s out:*BinaryDecoded detail:*ErrorDetail", "i"),
)

class LibraryNotFoundError(OSError):
    """The configured or repository-local shared library could not be loaded."""


def load() -> ctypes.CDLL:
    """Load and type every C export, reporting both library search locations."""
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    fallback = Path(__file__).resolve().parents[2] / "target/release" / (
        "libricemath_finite_fields_codes_capi" + suffix)
    configured = os.environ.get("RICEMATH_FINITE_FIELDS_CODES_LIB")
    try:
        lib = ctypes.CDLL(configured if configured is not None else str(fallback))
    except OSError as error:
        message = f"RICEMATH_FINITE_FIELDS_CODES_LIB={configured!r}; repository library: {fallback}"
        raise LibraryNotFoundError(message) from error
    for name, params, result in PROTOTYPES:
        function = getattr(lib, "rm_finitefieldscodes_" + name)
        function.argtypes = [ctypes.POINTER(TYPES[t[1:]]) if t.startswith("*") else TYPES[t]
                             for token in params.split() for t in [token.split(":")[1]]]
        function.restype = ctypes.c_char_p if result == "text" else ctypes.c_int32
    return lib

LIB = load()
