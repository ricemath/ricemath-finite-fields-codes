# Copyright (c) 2026 Kevin J. Rice. R functions over the C library; each one calls one routine.

# Turn the failure list of a routine into an R condition; pass any other result on.
.finish <- function(x, call = sys.call(-1L)) {
  if (inherits(x, "ricemath_failure")) {
    msg <- paste0(x$kind, if (nzchar(x$field)) paste0(" (", x$field, ")") else "",
                  if (nzchar(x$reason)) paste0(": ", x$reason) else "")
    stop(structure(class = c("ricemath_error", "error", "condition"),
                   list(message = msg, call = call, status = x$status, kind = x$kind,
                        field = x$field, reason = x$reason)))
  }
  x
}

#' Version of the C library
#' @return A text.
#' @export
library_version <- function() .Call(C_version)

#' Name of the error kind of a status code
#' @param code A status code.
#' @return A text.
#' @export
error_kind_name <- function(code) .Call(C_error_kind_name, as.integer(code))

#' @export
is_prime <- function(n) .finish(.Call(C_is_prime, n))
#' @export
poly_degree <- function(a) .finish(.Call(C_poly_degree, a))
#' @export
poly_add <- function(field, a, b) .finish(.Call(C_poly_add, field, a, b))
#' @export
poly_sub <- function(field, a, b) .finish(.Call(C_poly_sub, field, a, b))
#' @export
poly_scale <- function(field, a, c) .finish(.Call(C_poly_scale, field, a, c))
#' @export
poly_mul <- function(field, a, b) .finish(.Call(C_poly_mul, field, a, b))
#' @export
poly_div_rem <- function(field, a, b) .finish(.Call(C_poly_div_rem, field, a, b))
#' @export
poly_rem <- function(field, a, b) .finish(.Call(C_poly_rem, field, a, b))
#' @export
poly_monic <- function(field, a) .finish(.Call(C_poly_unary, 0L, field, a))
#' @export
poly_gcd <- function(field, a, b) .finish(.Call(C_poly_gcd, field, a, b))
#' @export
poly_eval <- function(field, a, x) .finish(.Call(C_poly_eval, field, a, x))
#' @export
poly_derivative <- function(field, a) .finish(.Call(C_poly_unary, 1L, field, a))
#' @export
poly_mul_mod <- function(field, a, b, m) .finish(.Call(C_poly_mul_mod, field, a, b, m))
#' @export
ntt <- function(field, data, root) .finish(.Call(C_ntt, field, data, root))
#' @export
intt <- function(field, data, root) .finish(.Call(C_intt, field, data, root))
#' @export
convolve_mod <- function(field, a, b) .finish(.Call(C_convolve_mod, field, a, b))
#' @export
ntt_root <- function(field, n) .finish(.Call(C_ntt_root, field, n))
#' @export
convolve_cyclic_mod <- function(field, a, b) .finish(.Call(C_convolve_cyclic_mod, field, a, b))
#' @export
poly_pow_mod <- function(field, a, e, m) .finish(.Call(C_poly_pow_mod, field, a, e, m))
#' @export
is_irreducible <- function(field, f) .finish(.Call(C_is_irreducible, field, f))
#' @export
is_primitive <- function(field, f) .finish(.Call(C_is_primitive, field, f))
#' @export
order_of_x <- function(field, f) .finish(.Call(C_order_of_x, field, f))
#' @export
first_irreducible <- function(field, m) .finish(.Call(C_first_irreducible, field, m))
#' @export
first_primitive <- function(field, m) .finish(.Call(C_first_primitive, field, m))
#' @export
count_irreducible <- function(field, m) .finish(.Call(C_count_irreducible, field, m))
#' @export
count_primitive <- function(field, m) .finish(.Call(C_count_primitive, field, m))
#' @export
squarefree_factorization <- function(field, f) .finish(.Call(C_squarefree_factorization, field, f))
#' @export
distinct_degree_factorization <- function(field, f) .finish(.Call(C_distinct_degree_factorization, field, f))
#' @export
equal_degree_factorization <- function(field, f, d) .finish(.Call(C_equal_degree_factorization, field, f, d))
#' @export
poly_factor <- function(field, f) .finish(.Call(C_factor, field, f))
#' @export
rs_generator <- function(field, n, k, alpha) .finish(.Call(C_rs_generator, field, n, k, alpha))
#' @export
rs_encode <- function(field, n, k, alpha, message) .finish(.Call(C_rs_encode, field, n, k, alpha, message))
#' @export
rs_syndromes <- function(field, n, k, alpha, word) .finish(.Call(C_rs_syndromes, field, n, k, alpha, word))
#' @export
rs_decode <- function(field, n, k, alpha, word) .finish(.Call(C_rs_decode, field, n, k, alpha, word))
#' @export
rs_decode_erasures <- function(field, n, k, alpha, word, erasures) {
  .finish(.Call(C_rs_decode_erasures, field, n, k, alpha, word, erasures))
}
#' @export
weight_distribution <- function(field, n, k, generator) .finish(.Call(C_weight_distribution, field, n, k, generator))
#' @export
krawtchouk <- function(q, n, j, x) .finish(.Call(C_krawtchouk, q, n, j, x))
#' @export
macwilliams <- function(q, n, k, a) .finish(.Call(C_macwilliams, q, n, k, a))
#' @export
bch_generator <- function(m, prim, t) .finish(.Call(C_bch_generator, m, prim, t))
#' @export
bch_dimension <- function(m, prim, t) .finish(.Call(C_bch_dimension, m, prim, t))
#' @export
bch_encode <- function(m, prim, t, message) .finish(.Call(C_bch_encode, m, prim, t, message))
#' @export
bch_syndromes <- function(m, prim, t, word) .finish(.Call(C_bch_syndromes, m, prim, t, word))
#' @export
bch_decode <- function(m, prim, t, word) .finish(.Call(C_bch_decode, m, prim, t, word))
#' @export
qr_generators <- function(n) .finish(.Call(C_qr_generators, n))
#' @export
cyclic_encode <- function(n, g, message) .finish(.Call(C_cyclic_encode, n, g, message))
#' @export
sphere_volume <- function(q, n, r) .finish(.Call(C_sphere_volume, q, n, r))
#' @export
singleton_bound <- function(q, n, d) .finish(.Call(C_singleton_bound, q, n, d))
#' @export
hamming_bound <- function(q, n, d) .finish(.Call(C_hamming_bound, q, n, d))
#' @export
gilbert_varshamov_bound <- function(q, n, d) .finish(.Call(C_gilbert_varshamov_bound, q, n, d))
#' @export
plotkin_bound <- function(n, d) .finish(.Call(C_plotkin_bound, n, d))
#' @export
griesmer_length <- function(q, k, d) .finish(.Call(C_griesmer_length, q, k, d))
#' @export
hamming_encode <- function(r, message) .finish(.Call(C_hamming_encode, r, message))
#' @export
hamming_syndrome <- function(r, word) .finish(.Call(C_hamming_syndrome, r, word))
#' @export
hamming_decode <- function(r, word) .finish(.Call(C_hamming_decode, r, word))
#' @export
extended_hamming_encode <- function(r, message) .finish(.Call(C_extended_hamming_encode, r, message))
#' @export
extended_hamming_decode <- function(r, word) .finish(.Call(C_extended_hamming_decode, r, word))
#' @export
rm_dimension <- function(r, m) .finish(.Call(C_rm_dimension, r, m))
#' @export
rm_generator <- function(r, m) .finish(.Call(C_rm_generator, r, m))
#' @export
rm_encode <- function(r, m, message) .finish(.Call(C_rm_encode, r, m, message))
#' @export
rm_decode <- function(r, m, word) .finish(.Call(C_rm_decode, r, m, word))
#' @export
rm1_decode_ml <- function(m, word) .finish(.Call(C_rm1_decode_ml, m, word))
#' @export
rm1_decode_soft <- function(m, soft) .finish(.Call(C_rm1_decode_soft, m, soft))
#' @export
gf2m_add <- function(m, poly, a, b) .finish(.Call(C_gf2m_add, m, poly, a, b))
#' @export
gf2m_mul <- function(m, poly, a, b) .finish(.Call(C_gf2m_mul, m, poly, a, b))
#' @export
gf2m_pow <- function(m, poly, a, e) .finish(.Call(C_gf2m_pow, m, poly, a, e))
#' @export
gf2m_inv <- function(m, poly, a) .finish(.Call(C_gf2m_inv, m, poly, a))
#' @export
gf2m_fill_tables <- function(m, poly) .finish(.Call(C_gf2m_fill_tables, m, poly))
#' @export
gf2m_mul_tables <- function(m, poly, exp, log, a, b) .finish(.Call(C_gf2m_mul_tables, m, poly, exp, log, a, b))
#' @export
rs2m_generator <- function(m, poly, parity, first_root) .finish(.Call(C_rs2m_generator, m, poly, parity, first_root))
#' @export
rs2m_encode <- function(m, poly, n, k, first_root, message) .finish(.Call(C_rs2m_encode, m, poly, n, k, first_root, message))
#' @export
rs2m_syndromes <- function(m, poly, n, k, first_root, word) .finish(.Call(C_rs2m_syndromes, m, poly, n, k, first_root, word))
#' @export
rs2m_encode_bytes <- function(m, poly, n, k, first_root, message) .finish(.Call(C_rs2m_encode_bytes, m, poly, n, k, first_root, message))
#' @export
rs2m_syndromes_bytes <- function(m, poly, n, k, first_root, word) .finish(.Call(C_rs2m_syndromes_bytes, m, poly, n, k, first_root, word))
#' @export
rs2m_decode <- function(m, poly, n, k, first_root, word, erasures = numeric(0)) .finish(.Call(C_rs2m_decode, m, poly, n, k, first_root, word, erasures))
#' @export
rs2m_decode_bytes <- function(m, poly, n, k, first_root, word, erasures = numeric(0)) .finish(.Call(C_rs2m_decode_bytes, m, poly, n, k, first_root, word, erasures))
