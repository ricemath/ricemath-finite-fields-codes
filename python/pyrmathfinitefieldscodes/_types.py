# Copyright (c) 2026 Kevin J. Rice
"""Result records and the public function table, shared by the ctypes layer and the pyo3 module."""

from dataclasses import dataclass


@dataclass(frozen=True)
class BinaryDecoded:
    """A binary decode result: the codeword, its message and the corrected error count."""

    codeword: int
    message: int
    errors: int


@dataclass(frozen=True)
class QrGenerators:
    """The two generator bit masks of a binary quadratic-residue code."""

    g1: int
    g2: int


@dataclass(frozen=True)
class Factor:
    """One monic factor with its multiplicity (or degree label) and padded coefficients."""

    multiplicity: int
    len: int
    coeffs: tuple[int, ...]


KIND_NAMES = [
    "INVALID_INPUT",
    "BUFFER_TOO_SMALL",
    "NO_INVERSE",
    "NO_VALUE",
    "OVERFLOW",
    "DECODING_FAILURE",
    "NULL_POINTER",
    "PANIC",
    "UNKNOWN_ERROR",
]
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
macwilliams:q n k a out
ntt:field data root out;intt:field data root out;convolve_mod:field a b out scratch
convolve_cyclic_mod:field a b out scratch;ntt_root:field n"""
FUNCTIONS: dict[str, str] = {
    line.split(":", 1)[0]: line.split(":", 1)[1]
    for line in CALLS.strip().replace("\n", ";").split(";")
}
