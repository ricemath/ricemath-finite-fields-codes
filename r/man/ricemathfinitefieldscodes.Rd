\name{ricemathfinitefieldscodes}
\alias{ricemathfinitefieldscodes}
\alias{library_version}
\alias{error_kind_name}
\alias{is_prime}
\alias{poly_degree}
\alias{poly_add}
\alias{poly_sub}
\alias{poly_scale}
\alias{poly_mul}
\alias{poly_div_rem}
\alias{poly_rem}
\alias{poly_monic}
\alias{poly_gcd}
\alias{poly_eval}
\alias{poly_derivative}
\alias{poly_mul_mod}
\alias{poly_pow_mod}
\alias{ntt}
\alias{intt}
\alias{convolve_mod}
\alias{ntt_root}
\alias{convolve_cyclic_mod}
\alias{is_irreducible}
\alias{is_primitive}
\alias{order_of_x}
\alias{first_irreducible}
\alias{first_primitive}
\alias{count_irreducible}
\alias{count_primitive}
\alias{squarefree_factorization}
\alias{distinct_degree_factorization}
\alias{equal_degree_factorization}
\alias{poly_factor}
\alias{rs_generator}
\alias{rs_encode}
\alias{gf2m_add}
\alias{gf2m_mul}
\alias{gf2m_pow}
\alias{gf2m_inv}
\alias{gf2m_fill_tables}
\alias{gf2m_mul_tables}
\alias{rs2m_generator}
\alias{rs2m_encode}
\alias{rs2m_syndromes}
\alias{rs2m_decode}
\alias{rs2m_encode_bytes}
\alias{rs2m_syndromes_bytes}
\alias{rs2m_decode_bytes}
\alias{rs_syndromes}
\alias{rs_decode}
\alias{rs_decode_erasures}
\alias{weight_distribution}
\alias{krawtchouk}
\alias{macwilliams}
\alias{bch_generator}
\alias{bch_dimension}
\alias{bch_encode}
\alias{bch_syndromes}
\alias{bch_decode}
\alias{qr_generators}
\alias{cyclic_encode}
\alias{sphere_volume}
\alias{singleton_bound}
\alias{hamming_bound}
\alias{gilbert_varshamov_bound}
\alias{plotkin_bound}
\alias{griesmer_length}
\alias{hamming_encode}
\alias{hamming_syndrome}
\alias{hamming_decode}
\alias{extended_hamming_encode}
\alias{extended_hamming_decode}
\alias{rm_dimension}
\alias{rm_generator}
\alias{rm_encode}
\alias{rm_decode}
\alias{rm1_decode_ml}
\alias{rm1_decode_soft}
\title{Finite fields and error-correcting codes}
\description{
Functions over prime fields, polynomials, Reed-Solomon, BCH, Hamming and Reed-Muller and
quadratic-residue codes, weight distributions and code bounds. Each function calls the
C library of this project. Whole numbers of 64 bits and more are text of decimal digits.
}
\usage{
is_prime(n)
poly_add(field, a, b)
rs_encode(field, n, k, alpha, message)
rs2m_encode(m, poly, n, k, first_root, message)
hamming_encode(r, message)
library_version()
}
\arguments{
\item{n, field, a, b, k, alpha, message, r}{Whole numbers, or lists of whole numbers.
A list of coefficients has the lowest power first. A number above 2^53 is written as text.}
}
\value{
A number, a text of digits, a logical, a list of numbers or a named list. When the library
refuses its input, the function stops with a condition of class \code{ricemath_error}. The
condition has the fields \code{status}, \code{kind}, \code{field} and \code{reason}.
}
\examples{
is_prime(97)
poly_mul(7, c(1, 2), c(3, 4))
}
