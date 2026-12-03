/* C99 ABI checks and exact values copied mechanically from repository fixtures. */
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks;
static int failed;
static void check(int condition, const char *name, const char *context)
{
    ++checks;
    if (!condition) { printf("FAIL: %s: %s\n", context, name); failed = 1; }
}
/* One check macro covers scalar values and layouts of every exported type. */
#define CHECK(condition) check((condition), #condition, __func__)

static void success(int32_t code, const RmFinitefieldscodesErrorDetail *detail)
{
    CHECK(code == RM_FINITEFIELDSCODES_OK);
    CHECK(detail->code == 0 && detail->set == 0);
    CHECK(detail->expected == 0 && detail->found == 0 && detail->index == 0);
    CHECK(detail->expected_value == 0.0 && detail->found_value == 0.0);
    CHECK(detail->field[0] == '\0' && detail->reason[0] == '\0');
}

static void layouts(void)
{
    CHECK(sizeof(RmFinitefieldscodesErrorDetail) == 208);
    CHECK(offsetof(RmFinitefieldscodesErrorDetail, code) == 0);
    CHECK(offsetof(RmFinitefieldscodesErrorDetail, set) == 4);
    CHECK(offsetof(RmFinitefieldscodesErrorDetail, expected) == 8);
    CHECK(offsetof(RmFinitefieldscodesErrorDetail, found) == 16);
    CHECK(offsetof(RmFinitefieldscodesErrorDetail, index) == 24);
    CHECK(offsetof(RmFinitefieldscodesErrorDetail, expected_value) == 32);
    CHECK(offsetof(RmFinitefieldscodesErrorDetail, found_value) == 40);
    CHECK(offsetof(RmFinitefieldscodesErrorDetail, field) == 48);
    CHECK(offsetof(RmFinitefieldscodesErrorDetail, reason) == 80);
    CHECK(sizeof(RmFinitefieldscodesU128) == 16);
    CHECK(offsetof(RmFinitefieldscodesU128, lo) == 0);
    CHECK(offsetof(RmFinitefieldscodesU128, hi) == 8);
    CHECK(sizeof(RmFinitefieldscodesI128) == 16);
    CHECK(offsetof(RmFinitefieldscodesI128, lo) == 0);
    CHECK(offsetof(RmFinitefieldscodesI128, hi) == 8);
    CHECK(sizeof(RmFinitefieldscodesQrGenerators) == 16);
    CHECK(offsetof(RmFinitefieldscodesQrGenerators, g1) == 0);
    CHECK(offsetof(RmFinitefieldscodesQrGenerators, g2) == 8);
    CHECK(sizeof(RmFinitefieldscodesBinaryDecoded) == 24);
    CHECK(offsetof(RmFinitefieldscodesBinaryDecoded, codeword) == 0);
    CHECK(offsetof(RmFinitefieldscodesBinaryDecoded, message) == 8);
    CHECK(offsetof(RmFinitefieldscodesBinaryDecoded, errors) == 16);
    CHECK(sizeof(RmFinitefieldscodesFactor) == 280);
    CHECK(offsetof(RmFinitefieldscodesFactor, multiplicity) == 0);
    CHECK(offsetof(RmFinitefieldscodesFactor, len) == 8);
    CHECK(offsetof(RmFinitefieldscodesFactor, coeffs) == 16);
}

static void values_field_0(void)
{
    /* tests/fixtures/values.tsv: field::is_prime, prime check. */ { RmFinitefieldscodesErrorDetail detail; uint32_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_is_prime(2, &out, &detail), &detail);
        CHECK(out == 1); }
}

static void values_reed_solomon_0(void)
{
    /* tests/fixtures/values.tsv: reed_solomon::rs_generator, generator. */ { RmFinitefieldscodesErrorDetail detail; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {4, 2, 3, 6, 1}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_rs_generator(7, 6, 2, 3, out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 5); }
    /* tests/fixtures/values.tsv: reed_solomon::rs_encode, systematic encode. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t message[2] = {0, 0}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {0, 0, 0, 0, 0, 0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_rs_encode(7, 6, 2, 3, message, 2, out, 65, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); }
    /* tests/fixtures/values.tsv: reed_solomon::rs_syndromes, 0 errors. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t word[6] = {0, 0, 0, 0, 0, 0}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {0, 0, 0, 0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_rs_syndromes(7, 6, 2, 3, word, 6, out, 65, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); }
}

static void values_rs_decode_0(void)
{
    /* tests/fixtures/values.tsv: rs_decode::rs_decode, 0 errors. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t word[6] = {0, 0, 0, 0, 0, 0}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {0, 0, 0, 0, 0, 0}; size_t out_errors = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_rs_decode(7, 6, 2, 3, word, 6, out, 65, &out_errors, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_errors == 0); }
    /* tests/data/rs_erasures.tsv: rs_decode::rs_decode_erasures, p7-f1-False. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t word[6] = {5, 0, 6, 3, 6, 1}; const size_t erasures[1] = {5}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {5, 0, 6, 3, 1, 2}; size_t out_errors = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_rs_decode_erasures(7, 6, 2, 3, word, 6, erasures, 1, out, 65, &out_errors, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_errors == 2); }
}

static void values_sqfree_0(void)
{
    /* tests/fixtures/values.tsv: sqfree::squarefree_factorization, square-free parts. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t f[4] = {1, 1, 1, 1}; RmFinitefieldscodesFactor out[1] = {0}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_squarefree_factorization(2, f, 4, out, 1, &out_len, &detail), &detail);
        CHECK(out_len == 1); CHECK(out[0].multiplicity == 3 && out[0].len == 2); CHECK(out[0].coeffs[0] == 1); CHECK(out[0].coeffs[1] == 1); CHECK(out[0].coeffs[64] == 0); }
    /* tests/fixtures/values.tsv: sqfree::distinct_degree_factorization, distinct-degree parts. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t f[2] = {1, 1}; RmFinitefieldscodesFactor out[1] = {0}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_distinct_degree_factorization(2, f, 2, out, 1, &out_len, &detail), &detail);
        CHECK(out_len == 1); CHECK(out[0].multiplicity == 1 && out[0].len == 2); CHECK(out[0].coeffs[0] == 1); CHECK(out[0].coeffs[1] == 1); CHECK(out[0].coeffs[64] == 0); }
}

static void values_factor_0(void)
{
    /* tests/fixtures/values.tsv: factor::equal_degree_factorization, equal-degree split. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t f[7] = {1, 1, 1, 1, 1, 1, 1}; RmFinitefieldscodesFactor out[2] = {0}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_equal_degree_factorization(2, f, 7, 3, out, 2, &out_len, &detail), &detail);
        CHECK(out_len == 2); CHECK(out[0].multiplicity == 1 && out[0].len == 4); CHECK(out[0].coeffs[0] == 1); CHECK(out[0].coeffs[1] == 1); CHECK(out[0].coeffs[2] == 0); CHECK(out[0].coeffs[3] == 1); CHECK(out[1].multiplicity == 1 && out[1].len == 4); CHECK(out[1].coeffs[0] == 1); CHECK(out[1].coeffs[1] == 0); CHECK(out[1].coeffs[2] == 1); CHECK(out[1].coeffs[3] == 1); CHECK(out[0].coeffs[64] == 0); }
    /* tests/fixtures/values.tsv: factor::factor, full factorization. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t f[4] = {1, 1, 1, 1}; RmFinitefieldscodesFactor out[1] = {0}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_factor(2, f, 4, out, 1, &out_len, &detail), &detail);
        CHECK(out_len == 1); CHECK(out[0].multiplicity == 3 && out[0].len == 2); CHECK(out[0].coeffs[0] == 1); CHECK(out[0].coeffs[1] == 1); CHECK(out[0].coeffs[64] == 0); }
}

static void values_weights_0(void)
{
    /* tests/fixtures/values.tsv: weights::weight_distribution, [7,4] over GF(2). */ { RmFinitefieldscodesErrorDetail detail; const uint32_t generator[28] = {1, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1}; uint64_t out[65] = {0}; const uint64_t expected_out[65] = {1, 0, 1, 6, 5, 2, 1, 0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_weight_distribution(2, 7, 4, generator, 28, out, 65, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); }
    /* tests/fixtures/values.tsv: weights::krawtchouk, Krawtchouk value. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesI128 out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_krawtchouk(2, 7, 3, 3, &out, &detail), &detail);
        CHECK(out.lo == UINT64_C(18446744073709551613) && out.hi == -1); }
    /* tests/fixtures/values.tsv: weights::macwilliams, dual of [7,4] over GF(2). */ { RmFinitefieldscodesErrorDetail detail; const uint64_t a[8] = {1, 0, 1, 6, 5, 2, 1, 0}; uint64_t out[65] = {0}; const uint64_t expected_out[65] = {1, 0, 0, 2, 3, 2, 0, 0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_macwilliams(2, 7, 4, a, 8, out, 65, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); }
}

static void values_poly_0(void)
{
    /* tests/fixtures/values.tsv: poly::degree, degree. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {0}; size_t out = {0}; int32_t found = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_degree(a, 0, &out, &found, &detail), &detail);
        CHECK(found == 0); }
    /* tests/fixtures/values.tsv: poly::scale, scalar multiple. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {1}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {1}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_scale(2, a, 1, UINT64_C(3592852217), out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 1); }
    /* tests/fixtures/values.tsv: poly::div_rem, quotient and remainder. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {1}; const uint32_t b[1] = {1}; uint32_t q[65] = {0}; const uint32_t expected_q[65] = {1}; size_t q_len = {0}; uint32_t r[65] = {0}; const uint32_t expected_r[65] = {0}; size_t r_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_div_rem(2, a, 1, b, 1, q, 65, &q_len, r, 65, &r_len, &detail), &detail);
        CHECK(memcmp(q, expected_q, sizeof(q)) == 0); CHECK(q_len == 1); CHECK(memcmp(r, expected_r, sizeof(r)) == 0); CHECK(r_len == 0); }
    /* tests/fixtures/values.tsv: poly::eval, value. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {1}; uint32_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_eval(2, a, 1, 1121065205, &out, &detail), &detail);
        CHECK(out == 1); }
    /* tests/fixtures/values.tsv: poly::mul_mod, product modulo m. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {1}; const uint32_t b[1] = {1}; const uint32_t m[65] = {1, 1, 1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 0, 1, 0, 1, 1, 1, 0, 0, 1, 0, 1, 1, 1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 1, 1, 0, 1, 0, 1, 1, 1, 1, 0, 1, 1}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {1}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_mul_mod(2, a, 1, b, 1, m, 65, out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 1); }
    /* tests/fixtures/values.tsv: poly::pow_mod, power modulo m. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {1}; const uint32_t m[65] = {1, 1, 1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 0, 1, 0, 1, 1, 1, 0, 0, 1, 0, 1, 1, 1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 1, 1, 0, 1, 0, 1, 1, 1, 1, 0, 1, 1}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {1}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_pow_mod(2, a, 1, 0, m, 65, out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 1); }
    /* tests/fixtures/values.tsv: poly::add, sum. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {1}; const uint32_t b[1] = {1}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {0}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_add(2, a, 1, b, 1, out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 0); }
    /* tests/fixtures/values.tsv: poly::sub, difference. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {1}; const uint32_t b[1] = {1}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {0}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_sub(2, a, 1, b, 1, out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 0); }
}

static void values_poly_1(void)
{
    /* tests/fixtures/values.tsv: poly::mul, product. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {1}; const uint32_t b[1] = {1}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {1}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_mul(2, a, 1, b, 1, out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 1); }
    /* tests/fixtures/values.tsv: poly::rem, remainder. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {1}; const uint32_t b[1] = {1}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {0}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_rem(2, a, 1, b, 1, out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 0); }
    /* tests/fixtures/values.tsv: poly::gcd, monic gcd. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {1}; const uint32_t b[1] = {1}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {1}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_gcd(2, a, 1, b, 1, out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 1); }
    /* tests/fixtures/values.tsv: poly::monic, monic. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {1}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {1}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_monic(2, a, 1, out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 1); }
    /* tests/fixtures/values.tsv: poly::derivative, derivative. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t a[1] = {1}; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {0}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_poly_derivative(2, a, 1, out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 0); }
}

static void values_bch_0(void)
{
    /* tests/fixtures/values.tsv: bch::bch_generator, generator. */ { RmFinitefieldscodesErrorDetail detail; uint64_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_bch_generator(2, 7, 1, &out, &detail), &detail);
        CHECK(out == 7); }
    /* tests/fixtures/values.tsv: bch::bch_dimension, dimension. */ { RmFinitefieldscodesErrorDetail detail; uint32_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_bch_dimension(2, 7, 1, &out, &detail), &detail);
        CHECK(out == 1); }
    /* tests/fixtures/values.tsv: bch::bch_encode, systematic encode. */ { RmFinitefieldscodesErrorDetail detail; uint64_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_bch_encode(2, 7, 1, 1, &out, &detail), &detail);
        CHECK(out == 7); }
    /* tests/fixtures/values.tsv: bch::bch_syndromes, 0 errors. */ { RmFinitefieldscodesErrorDetail detail; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {0, 0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_bch_syndromes(2, 7, 1, 7, out, 65, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); }
    /* tests/data/qr_codes.tsv: bch::qr_generators, case1. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesQrGenerators out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_qr_generators(7, &out, &detail), &detail);
        CHECK(out.g1 == 11 && out.g2 == 13); }
    /* tests/data/qr_codes.tsv: bch::cyclic_encode, case2. */ { RmFinitefieldscodesErrorDetail detail; uint64_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_cyclic_encode(7, 11, 0, &out, &detail), &detail);
        CHECK(out == 0); }
}

static void values_bch_decode_0(void)
{
    /* tests/fixtures/values.tsv: bch_decode::bch_decode, 0 errors. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesBinaryDecoded out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_bch_decode(2, 7, 1, 7, &out, &detail), &detail);
        CHECK(out.codeword == 7 && out.message == 1 && out.errors == 0); }
}

static void values_bounds_0(void)
{
    /* tests/fixtures/values.tsv: bounds::sphere_volume, volume. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesU128 out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_sphere_volume(2, 7, 1, &out, &detail), &detail);
        CHECK(out.lo == 8 && out.hi == 0); }
    /* tests/fixtures/values.tsv: bounds::plotkin_bound, binary Plotkin bound. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesU128 out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_plotkin_bound(7, 4, &out, &detail), &detail);
        CHECK(out.lo == 8 && out.hi == 0); }
    /* tests/fixtures/values.tsv: bounds::griesmer_length, Griesmer length. */ { RmFinitefieldscodesErrorDetail detail; uint64_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_griesmer_length(2, 4, 3, &out, &detail), &detail);
        CHECK(out == 7); }
    /* tests/fixtures/values.tsv: bounds::singleton_bound, bound. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesU128 out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_singleton_bound(2, 7, 3, &out, &detail), &detail);
        CHECK(out.lo == 32 && out.hi == 0); }
    /* tests/fixtures/values.tsv: bounds::hamming_bound, bound. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesU128 out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_hamming_bound(2, 7, 3, &out, &detail), &detail);
        CHECK(out.lo == 16 && out.hi == 0); }
    /* tests/fixtures/values.tsv: bounds::gilbert_varshamov_bound, bound. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesU128 out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_gilbert_varshamov_bound(2, 7, 3, &out, &detail), &detail);
        CHECK(out.lo == 5 && out.hi == 0); }
}

static void values_hamming_0(void)
{
    /* tests/fixtures/values.tsv: hamming::hamming_encode, encode. */ { RmFinitefieldscodesErrorDetail detail; uint64_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_hamming_encode(2, 0, &out, &detail), &detail);
        CHECK(out == 0); }
    /* tests/fixtures/values.tsv: hamming::hamming_syndrome, 0 flips. */ { RmFinitefieldscodesErrorDetail detail; uint32_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_hamming_syndrome(2, 0, &out, &detail), &detail);
        CHECK(out == 0); }
    /* tests/fixtures/values.tsv: hamming::hamming_decode, 1 flips. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesBinaryDecoded out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_hamming_decode(2, 4, &out, &detail), &detail);
        CHECK(out.codeword == 0 && out.message == 0 && out.errors == 1); }
    /* tests/fixtures/values.tsv: hamming::extended_hamming_encode, encode. */ { RmFinitefieldscodesErrorDetail detail; uint64_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_extended_hamming_encode(2, 0, &out, &detail), &detail);
        CHECK(out == 0); }
    /* tests/fixtures/values.tsv: hamming::extended_hamming_decode, 1 flips. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesBinaryDecoded out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_extended_hamming_decode(2, 4, &out, &detail), &detail);
        CHECK(out.codeword == 0 && out.message == 0 && out.errors == 1); }
}

static void values_irreducible_0(void)
{
    /* tests/fixtures/values.tsv: irreducible::is_irreducible, Rabin test. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t f[2] = {1, 1}; int32_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_is_irreducible(2, f, 2, &out, &detail), &detail);
        CHECK(out == 1); }
    /* tests/fixtures/values.tsv: irreducible::order_of_x, order of x. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t f[2] = {1, 1}; uint64_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_order_of_x(2, f, 2, &out, &detail), &detail);
        CHECK(out == 1); }
    /* tests/fixtures/values.tsv: irreducible::is_primitive, primitive test. */ { RmFinitefieldscodesErrorDetail detail; const uint32_t f[2] = {1, 1}; int32_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_is_primitive(2, f, 2, &out, &detail), &detail);
        CHECK(out == 1); }
    /* tests/fixtures/values.tsv: irreducible::first_irreducible, first monic irreducible. */ { RmFinitefieldscodesErrorDetail detail; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {0, 1}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_first_irreducible(2, 1, out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 2); }
    /* tests/fixtures/values.tsv: irreducible::first_primitive, first monic primitive. */ { RmFinitefieldscodesErrorDetail detail; uint32_t out[65] = {0}; const uint32_t expected_out[65] = {1, 1}; size_t out_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_first_primitive(2, 1, out, 65, &out_len, &detail), &detail);
        CHECK(memcmp(out, expected_out, sizeof(out)) == 0); CHECK(out_len == 2); }
    /* tests/data/poly_counts.tsv: irreducible::count_irreducible, p2_m1. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesU128 out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_count_irreducible(2, 1, &out, &detail), &detail);
        CHECK(out.lo == 2 && out.hi == 0); }
    /* tests/data/poly_counts.tsv: irreducible::count_primitive, p2_m1. */ { RmFinitefieldscodesErrorDetail detail; uint64_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_count_primitive(2, 1, &out, &detail), &detail);
        CHECK(out == 1); }
}

static void values_reed_muller_0(void)
{
    /* tests/fixtures/values.tsv: reed_muller::rm_dimension, dimension. */ { RmFinitefieldscodesErrorDetail detail; uint32_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_rm_dimension(0, 1, &out, &detail), &detail);
        CHECK(out == 1); }
    /* tests/fixtures/values.tsv: reed_muller::rm_generator, generator rows. */ { RmFinitefieldscodesErrorDetail detail; uint64_t rows[65] = {0}; const uint64_t expected_rows[65] = {3}; size_t rows_len = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_rm_generator(0, 1, rows, 65, &rows_len, &detail), &detail);
        CHECK(memcmp(rows, expected_rows, sizeof(rows)) == 0); CHECK(rows_len == 1); }
    /* tests/fixtures/values.tsv: reed_muller::rm_encode, encode. */ { RmFinitefieldscodesErrorDetail detail; uint64_t out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_rm_encode(0, 1, 0, &out, &detail), &detail);
        CHECK(out == 0); }
    /* tests/fixtures/values.tsv: reed_muller::rm_decode, 1 errors. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesBinaryDecoded out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_rm_decode(0, 3, 2, &out, &detail), &detail);
        CHECK(out.codeword == 0 && out.message == 0 && out.errors == 1); }
    /* tests/data/rm1_ml.tsv: reed_muller::rm1_decode_ml, codeword. */ { RmFinitefieldscodesErrorDetail detail; RmFinitefieldscodesBinaryDecoded out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_rm1_decode_ml(1, 1, &out, &detail), &detail);
        CHECK(out.codeword == 1 && out.message == 3 && out.errors == 0); }
    /* tests/data/rm1_ml.tsv: reed_muller::rm1_decode_soft, zeros. */ { RmFinitefieldscodesErrorDetail detail; const int32_t soft[2] = {0, 0}; RmFinitefieldscodesBinaryDecoded out = {0};
        memset(&detail, 0x5a, sizeof(detail)); success(rm_finitefieldscodes_rm1_decode_soft(1, soft, 2, &out, &detail), &detail);
        CHECK(out.codeword == 0 && out.message == 0 && out.errors == 0); }
}

static void diagnostic(int32_t code, const RmFinitefieldscodesErrorDetail *detail,
                       int32_t expected, const char *field, const char *reason, uint32_t set)
{
    CHECK(code == expected && detail->code == expected);
    CHECK(strcmp(detail->field, field) == 0 && strcmp(detail->reason, reason) == 0);
    CHECK(detail->set == set);
    CHECK(detail->found == 0 && detail->index == 0);
    CHECK(detail->expected_value == 0.0 && detail->found_value == 0.0);
    CHECK(detail->expected == (set == RM_FINITEFIELDSCODES_DETAIL_EXPECTED ? 1u : 0u));
}

static void errors(void)
{
    RmFinitefieldscodesErrorDetail detail = {0};
    uint32_t out = 99;
    uint64_t word = 99;
    size_t count = 99;
    const uint32_t zero[1] = {0};
    const uint32_t one[1] = {1};
    RmFinitefieldscodesU128 big = {99, 98};
    RmFinitefieldscodesBinaryDecoded decoded = {99, 98, 97};
    RmFinitefieldscodesFactor factor = {99, 98, {97}};
    diagnostic(rm_finitefieldscodes_is_prime(2, NULL, &detail), &detail, 519, "out", "the pointer is null", 0);
    diagnostic(rm_finitefieldscodes_hamming_encode(1, 0, &word, &detail), &detail, 257, "r", "must be in 2..=6", 0);
    diagnostic(rm_finitefieldscodes_rm_dimension(0, 0, &out, &detail), &detail, 513, "m", "must be in 1..=6", 0);
    diagnostic(rm_finitefieldscodes_order_of_x(2, one, 1, &word, &detail), &detail, 513, "f", "degree must be at least 1", 0);
    diagnostic(rm_finitefieldscodes_bch_generator(0, 0, 0, &word, &detail), &detail, 257, "m", "must be in 2..=6", 0);
    diagnostic(rm_finitefieldscodes_sphere_volume(1, 7, 1, &big, &detail), &detail, 257, "q", "must be at least 2", 0);
    diagnostic(rm_finitefieldscodes_poly_rem(5, one, 1, zero, 1, &out, 1, &count, &detail), &detail, 1025, "b", "is the zero polynomial", 0);
    diagnostic(rm_finitefieldscodes_rs_generator(7, 0, 2, 3, &out, 1, &count, &detail), &detail, 513, "n", "must be in 2..=64", 0);
    diagnostic(rm_finitefieldscodes_rs_decode(7, 0, 2, 3, zero, 1, &out, 1, &count, &detail), &detail, 513, "n", "must be in 2..=64", 0);
    diagnostic(rm_finitefieldscodes_squarefree_factorization(2, zero, 1, &factor, 1, &count, &detail), &detail, 513, "f", "is the zero polynomial", 0);
    diagnostic(rm_finitefieldscodes_factor(2, zero, 1, &factor, 1, &count, &detail), &detail, 513, "f", "is the zero polynomial", 0);
    diagnostic(rm_finitefieldscodes_weight_distribution(2, 0, 1, zero, 1, &word, 1, &detail), &detail, 513, "n", "must be in 1..=64", 0);
    diagnostic(rm_finitefieldscodes_poly_add(5, one, 1, one, 1, &out, 0, &count, &detail), &detail, 1538, "out", "output buffer is too small", RM_FINITEFIELDSCODES_DETAIL_EXPECTED);
    diagnostic(rm_finitefieldscodes_poly_add(5, one, 1, one, 1, NULL, 1, &count, &detail), &detail, 1543, "out", "the pointer is null", 0);
    diagnostic(rm_finitefieldscodes_bch_decode(4, 19, 2, 16318, &decoded, &detail), &detail, 6, "", "no codeword within the correction radius", 0);
    CHECK(rm_finitefieldscodes_is_prime(2, NULL, NULL) == 519);
    CHECK(out == 99 && word == 99 && count == 99);
    CHECK(big.lo == 99 && big.hi == 98);
    CHECK(factor.multiplicity == 99 && factor.len == 98 && factor.coeffs[0] == 97);
    CHECK(decoded.codeword == 99 && decoded.message == 98 && decoded.errors == 97);
    CHECK(rm_finitefieldscodes_hamming_encode(1, 0, &word, NULL) == 257 && word == 99);
    CHECK(rm_finitefieldscodes_is_prime(2, &out, NULL) == 0 && out == 1);
}

static void fixed_functions(void)
{
    static const char *const names[] = {"ok", "invalid_input", "buffer_too_small", "no_inverse", "no_value", "overflow", "decoding_failure", "null_pointer", "panic", "unknown_error", "unknown"};
    size_t i;
    for (i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        int32_t code = 512 + (int32_t)i;
        CHECK(rm_finitefieldscodes_error_kind(code) == (int32_t)i);
        CHECK(strcmp(rm_finitefieldscodes_error_kind_name(code), names[i]) == 0);
    }
    CHECK(strcmp(rm_finitefieldscodes_version(), "0.1.0") == 0);
}

int main(void)
{
    layouts();
    errors();
    fixed_functions();
    values_field_0();
    values_reed_solomon_0();
    values_rs_decode_0();
    values_sqfree_0();
    values_factor_0();
    values_weights_0();
    values_poly_0();
    values_poly_1();
    values_bch_0();
    values_bch_decode_0();
    values_bounds_0();
    values_hamming_0();
    values_irreducible_0();
    values_reed_muller_0();
    printf("%u checks\n", checks);
    return failed;
}
