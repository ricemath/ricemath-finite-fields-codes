/* Copyright (c) 2026 Kevin J. Rice. .Call wrappers over the C library (ricemath_finitefieldscodes.h).
   Each wrapper converts its R arguments, calls one library function, and returns an R value.
   When the library refuses its input, the wrapper returns a "ricemath_failure" list and the R
   function raises an R condition from it. The process never stops. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <errno.h>
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_finitefieldscodes.h"

typedef RmFinitefieldscodesErrorDetail Det;
typedef RmFinitefieldscodesFactor Factor;
typedef RmFinitefieldscodesBinaryDecoded Dec;
#define F(name) rm_finitefieldscodes_##name
#define MAXCAP ((size_t)1 << 22)
#define SYM(x) install(x)

/* ---- argument conversion ---- */

static uint64_t num_at(SEXP x, R_xlen_t i, uint64_t max)
{
    uint64_t v = 0;
    if (TYPEOF(x) == STRSXP) {
        const char *s = CHAR(STRING_ELT(x, i));
        char *end = NULL;
        if (s[0] < '0' || s[0] > '9') {
            error("a number is written with digits only");
        }
        errno = 0;
        v = (uint64_t)strtoull(s, &end, 10);
        if (*end != '\0' || errno != 0) {
            error("a number is written with digits only and fits in 64 bits");
        }
    } else if (TYPEOF(x) == INTSXP) {
        int w = INTEGER(x)[i];
        if (w == NA_INTEGER || w < 0) {
            error("a number must be a whole number, zero or more");
        }
        v = (uint64_t)w;
    } else if (TYPEOF(x) == REALSXP) {
        double w = REAL(x)[i];
        if (!R_FINITE(w) || w < 0.0 || w != floor(w) || w > 9007199254740992.0) {
            error("a number must be a whole number, zero or more, at most 2^53; use text for larger values");
        }
        v = (uint64_t)w;
    } else {
        error("a number must be numeric or text");
    }
    if (v > max) {
        error("a number is too large for its place");
    }
    return v;
}

static uint64_t sc(SEXP x, uint64_t max)
{
    if (XLENGTH(x) != 1) {
        error("a single number is expected");
    }
    return num_at(x, 0, max);
}

#define U32(x) ((uint32_t)sc((x), UINT32_MAX))
#define U64(x) ((uint64_t)sc((x), UINT64_MAX))
#define SZ(x) ((size_t)sc((x), (uint64_t)SIZE_MAX < UINT64_MAX ? (uint64_t)SIZE_MAX : UINT64_MAX))

static uint32_t *u32v(SEXP x, size_t *len)
{
    R_xlen_t n = XLENGTH(x);
    uint32_t *p = (uint32_t *)R_alloc((size_t)n + 1, sizeof(uint32_t));
    for (R_xlen_t i = 0; i < n; i++) {
        p[i] = (uint32_t)num_at(x, i, UINT32_MAX);
    }
    *len = (size_t)n;
    return p;
}

static uint64_t *u64v(SEXP x, size_t *len)
{
    R_xlen_t n = XLENGTH(x);
    uint64_t *p = (uint64_t *)R_alloc((size_t)n + 1, sizeof(uint64_t));
    for (R_xlen_t i = 0; i < n; i++) {
        p[i] = num_at(x, i, UINT64_MAX);
    }
    *len = (size_t)n;
    return p;
}

static size_t *szv(SEXP x, size_t *len)
{
    R_xlen_t n = XLENGTH(x);
    size_t *p = (size_t *)R_alloc((size_t)n + 1, sizeof(size_t));
    for (R_xlen_t i = 0; i < n; i++) {
        p[i] = (size_t)num_at(x, i, SIZE_MAX);
    }
    *len = (size_t)n;
    return p;
}

static int32_t *i32v(SEXP x, size_t *len)
{
    R_xlen_t n = XLENGTH(x);
    int32_t *p = (int32_t *)R_alloc((size_t)n + 1, sizeof(int32_t));
    if (TYPEOF(x) != INTSXP && TYPEOF(x) != REALSXP) {
        error("samples must be numeric");
    }
    for (R_xlen_t i = 0; i < n; i++) {
        double w = TYPEOF(x) == INTSXP ? (INTEGER(x)[i] == NA_INTEGER ? NA_REAL : (double)INTEGER(x)[i]) : REAL(x)[i];
        if (!R_FINITE(w) || w != floor(w) || w < -2147483648.0 || w > 2147483647.0) {
            error("samples must be whole numbers of 32 bits");
        }
        p[i] = (int32_t)w;
    }
    *len = (size_t)n;
    return p;
}

static size_t cap_of(size_t n)
{
    if (n > MAXCAP) {
        error("the size is too large for this wrapper");
    }
    return n;
}

static size_t cap_sum(size_t a, size_t b)
{
    return cap_of(a) + cap_of(b) + 2;
}

/* ---- result conversion ---- */

static SEXP mk_u64(uint64_t v)
{
    char buf[32];
    (void)snprintf(buf, sizeof buf, "%" PRIu64, v);
    return mkString(buf);
}

/* Decimal text of a 128-bit value given as two 64-bit halves, with a sign flag. */
static SEXP mk_wide(uint64_t lo, uint64_t hi, int negative)
{
    uint32_t limb[4];
    char tmp[48];
    char out[50];
    int n = 0;
    int pos = 0;
    limb[0] = (uint32_t)lo;
    limb[1] = (uint32_t)(lo >> 32);
    limb[2] = (uint32_t)hi;
    limb[3] = (uint32_t)(hi >> 32);
    for (;;) {
        uint64_t rem = 0;
        int nonzero = 0;
        for (int i = 3; i >= 0; i--) {
            uint64_t cur = (rem << 32) | limb[i];
            limb[i] = (uint32_t)(cur / 10U);
            rem = cur % 10U;
            nonzero |= limb[i] != 0U;
        }
        tmp[n++] = (char)('0' + (int)rem);
        if (!nonzero) {
            break;
        }
    }
    if (negative) {
        out[pos++] = '-';
    }
    while (n > 0) {
        out[pos++] = tmp[--n];
    }
    out[pos] = '\0';
    return mkString(out);
}

static SEXP mk_u128(RmFinitefieldscodesU128 v)
{
    return mk_wide(v.lo, v.hi, 0);
}

static SEXP mk_i128(RmFinitefieldscodesI128 v)
{
    if (v.hi >= 0) {
        return mk_wide(v.lo, (uint64_t)v.hi, 0);
    }
    uint64_t lo = ~v.lo + 1U;
    uint64_t hi = ~(uint64_t)v.hi + (lo == 0U ? 1U : 0U);
    return mk_wide(lo, hi, 1);
}

static SEXP mk_u32(uint32_t v)
{
    return ScalarReal((double)v);
}

static SEXP mk_u32v(const uint32_t *p, size_t n)
{
    SEXP r = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) {
        REAL(r)[i] = (double)p[i];
    }
    UNPROTECT(1);
    return r;
}

static SEXP mk_u64v(const uint64_t *p, size_t n)
{
    char buf[32];
    SEXP r = PROTECT(allocVector(STRSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) {
        (void)snprintf(buf, sizeof buf, "%" PRIu64, p[i]);
        SET_STRING_ELT(r, (R_xlen_t)i, mkChar(buf));
    }
    UNPROTECT(1);
    return r;
}

static SEXP list_of(const char *const *names, SEXP *vals, int n)
{
    SEXP r = PROTECT(allocVector(VECSXP, n));
    SEXP nm = PROTECT(allocVector(STRSXP, n));
    for (int i = 0; i < n; i++) {
        SET_VECTOR_ELT(r, i, vals[i]);
        SET_STRING_ELT(nm, i, mkChar(names[i]));
    }
    setAttrib(r, R_NamesSymbol, nm);
    UNPROTECT(2);
    return r;
}

static SEXP failure(int32_t rc, const Det *d)
{
    static const char *const names[] = {"status", "kind", "field", "reason"};
    SEXP v[4];
    SEXP r;
    char field[sizeof d->field + 1];
    char reason[sizeof d->reason + 1];
    memcpy(field, d->field, sizeof d->field);
    memcpy(reason, d->reason, sizeof d->reason);
    field[sizeof d->field] = '\0';
    reason[sizeof d->reason] = '\0';
    v[0] = PROTECT(ScalarInteger((int)rc));
    v[1] = PROTECT(mkString(F(error_kind_name)(rc)));
    v[2] = PROTECT(mkString(field));
    v[3] = PROTECT(mkString(reason));
    r = PROTECT(list_of(names, v, 4));
    setAttrib(r, R_ClassSymbol, mkString("ricemath_failure"));
    UNPROTECT(5);
    return r;
}

static SEXP mk_dec(const Dec *x)
{
    static const char *const names[] = {"codeword", "message", "errors"};
    SEXP v[3];
    SEXP r;
    v[0] = PROTECT(mk_u64(x->codeword));
    v[1] = PROTECT(mk_u64(x->message));
    v[2] = PROTECT(mk_u32(x->errors));
    r = list_of(names, v, 3);
    UNPROTECT(3);
    return r;
}

static SEXP mk_factors(const Factor *f, size_t n)
{
    static const char *const names[] = {"coeffs", "multiplicity"};
    SEXP r = PROTECT(allocVector(VECSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) {
        SEXP v[2];
        v[0] = PROTECT(mk_u32v(f[i].coeffs, f[i].len > 65 ? 65 : f[i].len));
        v[1] = PROTECT(mk_u32(f[i].multiplicity));
        SET_VECTOR_ELT(r, (R_xlen_t)i, list_of(names, v, 2));
        UNPROTECT(2);
    }
    UNPROTECT(1);
    return r;
}

#define DET Det d; memset(&d, 0, sizeof d)
#define CHECK(rc) do { int32_t rc_ = (rc); if (rc_ != 0) { return failure(rc_, &d); } } while (0)

/* ---- one scalar result ---- */

SEXP C_is_prime(SEXP n)
{
    DET; uint32_t out = 0;
    CHECK(F(is_prime)(U32(n), &out, &d));
    return ScalarLogical(out != 0);
}

SEXP C_krawtchouk(SEXP q, SEXP n, SEXP j, SEXP x)
{
    DET; RmFinitefieldscodesI128 out = {0, 0};
    CHECK(F(krawtchouk)(U32(q), U32(n), U32(j), U32(x), &out, &d));
    return mk_i128(out);
}

#define BOUND3(NAME) \
    SEXP C_##NAME(SEXP q, SEXP n, SEXP d_) \
    { DET; RmFinitefieldscodesU128 out = {0, 0}; \
      CHECK(F(NAME)(U32(q), U32(n), U32(d_), &out, &d)); return mk_u128(out); }
BOUND3(singleton_bound)
BOUND3(hamming_bound)
BOUND3(gilbert_varshamov_bound)

SEXP C_sphere_volume(SEXP q, SEXP n, SEXP r)
{
    DET; RmFinitefieldscodesU128 out = {0, 0};
    CHECK(F(sphere_volume)(U32(q), U32(n), U32(r), &out, &d));
    return mk_u128(out);
}

SEXP C_plotkin_bound(SEXP n, SEXP d_)
{
    DET; RmFinitefieldscodesU128 out = {0, 0};
    CHECK(F(plotkin_bound)(U32(n), U32(d_), &out, &d));
    return mk_u128(out);
}

SEXP C_griesmer_length(SEXP q, SEXP k, SEXP d_)
{
    DET; uint64_t out = 0;
    CHECK(F(griesmer_length)(U32(q), U32(k), U64(d_), &out, &d));
    return mk_u64(out);
}

SEXP C_count_irreducible(SEXP field, SEXP m)
{
    DET; RmFinitefieldscodesU128 out = {0, 0};
    CHECK(F(count_irreducible)(U32(field), SZ(m), &out, &d));
    return mk_u128(out);
}

SEXP C_count_primitive(SEXP field, SEXP m)
{
    DET; uint64_t out = 0;
    CHECK(F(count_primitive)(U32(field), SZ(m), &out, &d));
    return mk_u64(out);
}

SEXP C_bch_generator(SEXP m, SEXP prim, SEXP t)
{
    DET; uint64_t out = 0;
    CHECK(F(bch_generator)(U32(m), U32(prim), U32(t), &out, &d));
    return mk_u64(out);
}

SEXP C_bch_dimension(SEXP m, SEXP prim, SEXP t)
{
    DET; uint32_t out = 0;
    CHECK(F(bch_dimension)(U32(m), U32(prim), U32(t), &out, &d));
    return mk_u32(out);
}

SEXP C_bch_encode(SEXP m, SEXP prim, SEXP t, SEXP message)
{
    DET; uint64_t out = 0;
    CHECK(F(bch_encode)(U32(m), U32(prim), U32(t), U64(message), &out, &d));
    return mk_u64(out);
}

SEXP C_cyclic_encode(SEXP n, SEXP g, SEXP message)
{
    DET; uint64_t out = 0;
    CHECK(F(cyclic_encode)(U32(n), U64(g), U64(message), &out, &d));
    return mk_u64(out);
}

SEXP C_hamming_encode(SEXP r, SEXP message)
{
    DET; uint64_t out = 0;
    CHECK(F(hamming_encode)(U32(r), U64(message), &out, &d));
    return mk_u64(out);
}

SEXP C_extended_hamming_encode(SEXP r, SEXP message)
{
    DET; uint64_t out = 0;
    CHECK(F(extended_hamming_encode)(U32(r), U64(message), &out, &d));
    return mk_u64(out);
}

SEXP C_hamming_syndrome(SEXP r, SEXP word)
{
    DET; uint32_t out = 0;
    CHECK(F(hamming_syndrome)(U32(r), U64(word), &out, &d));
    return mk_u32(out);
}

SEXP C_rm_dimension(SEXP r, SEXP m)
{
    DET; uint32_t out = 0;
    CHECK(F(rm_dimension)(U32(r), U32(m), &out, &d));
    return mk_u32(out);
}

SEXP C_rm_encode(SEXP r, SEXP m, SEXP message)
{
    DET; uint64_t out = 0;
    CHECK(F(rm_encode)(U32(r), U32(m), U64(message), &out, &d));
    return mk_u64(out);
}

SEXP C_order_of_x(SEXP field, SEXP f)
{
    DET; uint64_t out = 0; size_t n;
    uint32_t *fv = u32v(f, &n);
    CHECK(F(order_of_x)(U32(field), fv, n, &out, &d));
    return mk_u64(out);
}

SEXP C_is_irreducible(SEXP field, SEXP f)
{
    DET; int32_t out = 0; size_t n;
    uint32_t *fv = u32v(f, &n);
    CHECK(F(is_irreducible)(U32(field), fv, n, &out, &d));
    return ScalarLogical(out != 0);
}

SEXP C_is_primitive(SEXP field, SEXP f)
{
    DET; int32_t out = 0; size_t n;
    uint32_t *fv = u32v(f, &n);
    CHECK(F(is_primitive)(U32(field), fv, n, &out, &d));
    return ScalarLogical(out != 0);
}

SEXP C_poly_degree(SEXP a)
{
    DET; size_t out = 0; int32_t found = 0; size_t n;
    uint32_t *av = u32v(a, &n);
    CHECK(F(poly_degree)(av, n, &out, &found, &d));
    return found != 0 ? ScalarReal((double)out) : ScalarReal(NA_REAL);
}

SEXP C_poly_eval(SEXP field, SEXP a, SEXP x)
{
    DET; uint32_t out = 0; size_t n;
    uint32_t *av = u32v(a, &n);
    CHECK(F(poly_eval)(U32(field), av, n, U32(x), &out, &d));
    return mk_u32(out);
}

/* ---- decoded words ---- */

#define DEC_R_W(NAME) \
    SEXP C_##NAME(SEXP r, SEXP word) \
    { DET; Dec out = {0, 0, 0}; CHECK(F(NAME)(U32(r), U64(word), &out, &d)); return mk_dec(&out); }
DEC_R_W(hamming_decode)
DEC_R_W(extended_hamming_decode)

SEXP C_rm_decode(SEXP r, SEXP m, SEXP word)
{
    DET; Dec out = {0, 0, 0};
    CHECK(F(rm_decode)(U32(r), U32(m), U64(word), &out, &d));
    return mk_dec(&out);
}

SEXP C_rm1_decode_ml(SEXP m, SEXP word)
{
    DET; Dec out = {0, 0, 0};
    CHECK(F(rm1_decode_ml)(U32(m), U64(word), &out, &d));
    return mk_dec(&out);
}

SEXP C_rm1_decode_soft(SEXP m, SEXP soft)
{
    DET; Dec out = {0, 0, 0}; size_t n;
    int32_t *sv = i32v(soft, &n);
    CHECK(F(rm1_decode_soft)(U32(m), sv, n, &out, &d));
    return mk_dec(&out);
}

SEXP C_bch_decode(SEXP m, SEXP prim, SEXP t, SEXP word)
{
    DET; Dec out = {0, 0, 0};
    CHECK(F(bch_decode)(U32(m), U32(prim), U32(t), U64(word), &out, &d));
    return mk_dec(&out);
}

SEXP C_qr_generators(SEXP n)
{
    static const char *const names[] = {"g1", "g2"};
    DET; RmFinitefieldscodesQrGenerators out = {0, 0};
    SEXP v[2];
    SEXP r;
    CHECK(F(qr_generators)(U32(n), &out, &d));
    v[0] = PROTECT(mk_u64(out.g1));
    v[1] = PROTECT(mk_u64(out.g2));
    r = list_of(names, v, 2);
    UNPROTECT(2);
    return r;
}

/* ---- lists of numbers ---- */

SEXP C_bch_syndromes(SEXP m, SEXP prim, SEXP t, SEXP word)
{
    DET; uint32_t tt = U32(t);
    size_t cap = cap_of((size_t)tt * 2U);
    uint32_t *out = (uint32_t *)R_alloc(cap + 1, sizeof(uint32_t));
    CHECK(F(bch_syndromes)(U32(m), U32(prim), tt, U64(word), out, cap, &d));
    return mk_u32v(out, cap);
}

SEXP C_rm_generator(SEXP r, SEXP m)
{
    DET; size_t len = 0;
    size_t cap = 65;
    uint64_t *rows = (uint64_t *)R_alloc(cap, sizeof(uint64_t));
    CHECK(F(rm_generator)(U32(r), U32(m), rows, cap, &len, &d));
    return mk_u64v(rows, len > cap ? cap : len);
}

SEXP C_poly_unary(SEXP which, SEXP field, SEXP a)
{
    DET; size_t n; size_t len = 0;
    uint32_t *av = u32v(a, &n);
    size_t cap = cap_sum(n, 0);
    uint32_t *out = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    uint32_t fld = U32(field);
    int w = asInteger(which);
    if (w == 0) {
        CHECK(F(poly_monic)(fld, av, n, out, cap, &len, &d));
    } else {
        CHECK(F(poly_derivative)(fld, av, n, out, cap, &len, &d));
    }
    return mk_u32v(out, len > cap ? cap : len);
}

SEXP C_poly_scale(SEXP field, SEXP a, SEXP c)
{
    DET; size_t n; size_t len = 0;
    uint32_t *av = u32v(a, &n);
    size_t cap = cap_sum(n, 0);
    uint32_t *out = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    CHECK(F(poly_scale)(U32(field), av, n, U32(c), out, cap, &len, &d));
    return mk_u32v(out, len > cap ? cap : len);
}

typedef int32_t (*Bin)(uint32_t, const uint32_t *, size_t, const uint32_t *, size_t, uint32_t *, size_t,
                       size_t *, Det *);

static SEXP poly_binary(Bin fn, SEXP field, SEXP a, SEXP b)
{
    DET; size_t na; size_t nb; size_t len = 0;
    uint32_t *av = u32v(a, &na);
    uint32_t *bv = u32v(b, &nb);
    size_t cap = cap_sum(na, nb);
    uint32_t *out = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    CHECK(fn(U32(field), av, na, bv, nb, out, cap, &len, &d));
    return mk_u32v(out, len > cap ? cap : len);
}

#define POLY2(NAME) SEXP C_##NAME(SEXP field, SEXP a, SEXP b) { return poly_binary(F(NAME), field, a, b); }
POLY2(poly_add)
POLY2(poly_sub)
POLY2(poly_mul)
POLY2(poly_rem)
POLY2(poly_gcd)

SEXP C_poly_div_rem(SEXP field, SEXP a, SEXP b)
{
    static const char *const names[] = {"q", "r"};
    DET; size_t na; size_t nb; size_t ql = 0; size_t rl = 0;
    uint32_t *av = u32v(a, &na);
    uint32_t *bv = u32v(b, &nb);
    size_t cap = cap_sum(na, nb);
    uint32_t *q = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    uint32_t *r = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    SEXP v[2];
    SEXP res;
    CHECK(F(poly_div_rem)(U32(field), av, na, bv, nb, q, cap, &ql, r, cap, &rl, &d));
    v[0] = PROTECT(mk_u32v(q, ql > cap ? cap : ql));
    v[1] = PROTECT(mk_u32v(r, rl > cap ? cap : rl));
    res = list_of(names, v, 2);
    UNPROTECT(2);
    return res;
}

SEXP C_poly_mul_mod(SEXP field, SEXP a, SEXP b, SEXP m)
{
    DET; size_t na; size_t nb; size_t nm; size_t len = 0;
    uint32_t *av = u32v(a, &na);
    uint32_t *bv = u32v(b, &nb);
    uint32_t *mv = u32v(m, &nm);
    size_t cap = cap_sum(nm, 0);
    uint32_t *out = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    CHECK(F(poly_mul_mod)(U32(field), av, na, bv, nb, mv, nm, out, cap, &len, &d));
    return mk_u32v(out, len > cap ? cap : len);
}

SEXP C_poly_pow_mod(SEXP field, SEXP a, SEXP e, SEXP m)
{
    DET; size_t na; size_t nm; size_t len = 0;
    uint32_t *av = u32v(a, &na);
    uint32_t *mv = u32v(m, &nm);
    size_t cap = cap_sum(nm, 0);
    uint32_t *out = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    CHECK(F(poly_pow_mod)(U32(field), av, na, U64(e), mv, nm, out, cap, &len, &d));
    return mk_u32v(out, len > cap ? cap : len);
}

/* ---- number-theoretic transform ---- */

static SEXP ntt_pair(int inverse, SEXP field, SEXP data, SEXP root)
{
    DET; size_t n; size_t len = 0;
    uint32_t *dv = u32v(data, &n);
    size_t cap = cap_sum(n, 0);
    uint32_t *out = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    uint32_t fld = U32(field);
    uint32_t rt = U32(root);
    if (inverse) {
        CHECK(F(intt)(fld, dv, n, rt, out, cap, &len, &d));
    } else {
        CHECK(F(ntt)(fld, dv, n, rt, out, cap, &len, &d));
    }
    return mk_u32v(out, len > cap ? cap : len);
}

SEXP C_ntt(SEXP field, SEXP data, SEXP root) { return ntt_pair(0, field, data, root); }

SEXP C_intt(SEXP field, SEXP data, SEXP root) { return ntt_pair(1, field, data, root); }

SEXP C_convolve_mod(SEXP field, SEXP a, SEXP b)
{
    DET; size_t na; size_t nb; size_t len = 0;
    uint32_t *av = u32v(a, &na);
    uint32_t *bv = u32v(b, &nb);
    size_t need = cap_sum(na, nb);
    size_t cap = 1;
    while (cap < need) {
        cap <<= 1;
    }
    uint32_t *out = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    uint32_t *scratch = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    CHECK(F(convolve_mod)(U32(field), av, na, bv, nb, out, cap, scratch, cap, &len, &d));
    return mk_u32v(out, len > cap ? cap : len);
}

SEXP C_ntt_root(SEXP field, SEXP n)
{
    DET; uint32_t out = 0;
    CHECK(F(ntt_root)(U32(field), SZ(n), &out, &d));
    return mk_u32(out);
}

SEXP C_convolve_cyclic_mod(SEXP field, SEXP a, SEXP b)
{
    DET; size_t na; size_t nb; size_t len = 0;
    uint32_t *av = u32v(a, &na);
    uint32_t *bv = u32v(b, &nb);
    size_t cap = na > 0 ? na : 1;
    uint32_t *out = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    uint32_t *scratch = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    CHECK(F(convolve_cyclic_mod)(U32(field), av, na, bv, nb, out, cap, scratch, cap, &len, &d));
    return mk_u32v(out, len > cap ? cap : len);
}

SEXP C_first_irreducible(SEXP field, SEXP m)
{
    DET; size_t len = 0;
    size_t cap = cap_sum(SZ(m), 1);
    uint32_t *out = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    CHECK(F(first_irreducible)(U32(field), SZ(m), out, cap, &len, &d));
    return mk_u32v(out, len > cap ? cap : len);
}

SEXP C_first_primitive(SEXP field, SEXP m)
{
    DET; size_t len = 0;
    size_t cap = cap_sum(SZ(m), 1);
    uint32_t *out = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    CHECK(F(first_primitive)(U32(field), SZ(m), out, cap, &len, &d));
    return mk_u32v(out, len > cap ? cap : len);
}

/* ---- Reed-Solomon ---- */

SEXP C_rs_generator(SEXP field, SEXP n, SEXP k, SEXP alpha)
{
    DET; size_t len = 0;
    size_t cap = cap_sum(SZ(n), 0);
    uint32_t *out = (uint32_t *)R_alloc(cap, sizeof(uint32_t));
    CHECK(F(rs_generator)(U32(field), SZ(n), SZ(k), U32(alpha), out, cap, &len, &d));
    return mk_u32v(out, len > cap ? cap : len);
}

SEXP C_rs_encode(SEXP field, SEXP n, SEXP k, SEXP alpha, SEXP message)
{
    DET; size_t ml;
    uint32_t *mv = u32v(message, &ml);
    size_t cap = cap_of(SZ(n));
    uint32_t *out = (uint32_t *)R_alloc(cap + 1, sizeof(uint32_t));
    CHECK(F(rs_encode)(U32(field), SZ(n), SZ(k), U32(alpha), mv, ml, out, cap, &d));
    return mk_u32v(out, cap);
}

SEXP C_rs_syndromes(SEXP field, SEXP n, SEXP k, SEXP alpha, SEXP word)
{
    DET; size_t wl;
    uint32_t *wv = u32v(word, &wl);
    size_t cap = cap_of(SZ(n));
    size_t nn = SZ(n);
    size_t kk = SZ(k);
    uint32_t *out = (uint32_t *)R_alloc(cap + 1, sizeof(uint32_t));
    CHECK(F(rs_syndromes)(U32(field), nn, kk, U32(alpha), wv, wl, out, cap, &d));
    return mk_u32v(out, kk <= nn ? nn - kk : 0);
}

static SEXP rs_result(const uint32_t *out, size_t cap, size_t errors)
{
    static const char *const names[] = {"out", "errors"};
    SEXP v[2];
    SEXP r;
    v[0] = PROTECT(mk_u32v(out, cap));
    v[1] = PROTECT(ScalarReal((double)errors));
    r = list_of(names, v, 2);
    UNPROTECT(2);
    return r;
}

SEXP C_rs_decode(SEXP field, SEXP n, SEXP k, SEXP alpha, SEXP word)
{
    DET; size_t wl; size_t errors = 0;
    uint32_t *wv = u32v(word, &wl);
    size_t cap = cap_of(SZ(n));
    uint32_t *out = (uint32_t *)R_alloc(cap + 1, sizeof(uint32_t));
    CHECK(F(rs_decode)(U32(field), SZ(n), SZ(k), U32(alpha), wv, wl, out, cap, &errors, &d));
    return rs_result(out, cap, errors);
}

SEXP C_rs_decode_erasures(SEXP field, SEXP n, SEXP k, SEXP alpha, SEXP word, SEXP erasures)
{
    DET; size_t wl; size_t el; size_t errors = 0;
    uint32_t *wv = u32v(word, &wl);
    size_t *ev = szv(erasures, &el);
    size_t cap = cap_of(SZ(n));
    uint32_t *out = (uint32_t *)R_alloc(cap + 1, sizeof(uint32_t));
    CHECK(F(rs_decode_erasures)(U32(field), SZ(n), SZ(k), U32(alpha), wv, wl, ev, el, out, cap, &errors, &d));
    return rs_result(out, cap, errors);
}

/* ---- factorization ---- */

typedef int32_t (*Fac)(uint32_t, const uint32_t *, size_t, Factor *, size_t, size_t *, Det *);

static SEXP factor_run(Fac fn, SEXP field, SEXP f)
{
    DET; size_t n; size_t len = 0;
    uint32_t *fv = u32v(f, &n);
    Factor *out = (Factor *)R_alloc(64, sizeof(Factor));
    CHECK(fn(U32(field), fv, n, out, 64, &len, &d));
    return mk_factors(out, len > 64 ? 64 : len);
}

#define FAC1(NAME) SEXP C_##NAME(SEXP field, SEXP f) { return factor_run(F(NAME), field, f); }
FAC1(squarefree_factorization)
FAC1(distinct_degree_factorization)
FAC1(factor)

SEXP C_equal_degree_factorization(SEXP field, SEXP f, SEXP deg)
{
    DET; size_t n; size_t len = 0;
    uint32_t *fv = u32v(f, &n);
    Factor *out = (Factor *)R_alloc(64, sizeof(Factor));
    CHECK(F(equal_degree_factorization)(U32(field), fv, n, SZ(deg), out, 64, &len, &d));
    return mk_factors(out, len > 64 ? 64 : len);
}

/* ---- weights ---- */

SEXP C_weight_distribution(SEXP field, SEXP n, SEXP k, SEXP generator)
{
    DET; size_t gl;
    uint32_t *gv = u32v(generator, &gl);
    size_t cap = cap_sum(SZ(n), 0);
    uint64_t *out = (uint64_t *)R_alloc(cap, sizeof(uint64_t));
    CHECK(F(weight_distribution)(U32(field), SZ(n), SZ(k), gv, gl, out, cap, &d));
    return mk_u64v(out, SZ(n) + 1);
}

SEXP C_macwilliams(SEXP q, SEXP n, SEXP k, SEXP a)
{
    DET; size_t al;
    uint64_t *av = u64v(a, &al);
    size_t cap = cap_sum(SZ(n), 0);
    uint64_t *out = (uint64_t *)R_alloc(cap, sizeof(uint64_t));
    CHECK(F(macwilliams)(U32(q), SZ(n), U32(k), av, al, out, cap, &d));
    return mk_u64v(out, SZ(n) + 1);
}

/* ---- GF(2^m) and Reed-Solomon over GF(2^m) ---- */

static uint16_t *u16v(SEXP x, size_t *len, uint64_t max)
{
    R_xlen_t n = XLENGTH(x);
    uint16_t *p = (uint16_t *)R_alloc((size_t)n + 1, sizeof(uint16_t));
    for (R_xlen_t i = 0; i < n; i++) {
        p[i] = (uint16_t)num_at(x, i, max);
    }
    *len = (size_t)n;
    return p;
}

static SEXP mk_u16v(const uint16_t *p, size_t n)
{
    SEXP r = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) {
        REAL(r)[i] = (double)p[i];
    }
    UNPROTECT(1);
    return r;
}

static SEXP mk_u8v(const uint8_t *p, size_t n)
{
    SEXP r = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) {
        REAL(r)[i] = (double)p[i];
    }
    UNPROTECT(1);
    return r;
}

static SEXP rs2m_result(SEXP out, size_t errors)
{
    static const char *const names[] = {"out", "errors"};
    SEXP v[2];
    SEXP r;
    v[0] = PROTECT(out);
    v[1] = PROTECT(ScalarReal((double)errors));
    r = list_of(names, v, 2);
    UNPROTECT(2);
    return r;
}

#define U16(x) ((uint16_t)sc((x), UINT16_MAX))

SEXP C_gf2m_add(SEXP m, SEXP poly, SEXP a, SEXP b)
{
    DET; uint16_t out = 0;
    CHECK(F(gf2m_add)(SZ(m), U32(poly), U16(a), U16(b), &out, &d));
    return ScalarReal((double)out);
}

SEXP C_gf2m_mul(SEXP m, SEXP poly, SEXP a, SEXP b)
{
    DET; uint16_t out = 0;
    CHECK(F(gf2m_mul)(SZ(m), U32(poly), U16(a), U16(b), &out, &d));
    return ScalarReal((double)out);
}

SEXP C_gf2m_pow(SEXP m, SEXP poly, SEXP a, SEXP e)
{
    DET; uint16_t out = 0;
    CHECK(F(gf2m_pow)(SZ(m), U32(poly), U16(a), U64(e), &out, &d));
    return ScalarReal((double)out);
}

SEXP C_gf2m_inv(SEXP m, SEXP poly, SEXP a)
{
    DET; uint16_t out = 0;
    CHECK(F(gf2m_inv)(SZ(m), U32(poly), U16(a), &out, &d));
    return ScalarReal((double)out);
}

SEXP C_gf2m_fill_tables(SEXP m, SEXP poly)
{
    static const char *const names[] = {"exp", "log"};
    DET; size_t mm = SZ(m);
    size_t cap = mm >= 1 && mm <= 16 ? ((size_t)1 << mm) : 0;
    uint16_t *e = (uint16_t *)R_alloc(cap + 1, sizeof(uint16_t));
    uint16_t *l = (uint16_t *)R_alloc(cap + 1, sizeof(uint16_t));
    SEXP v[2];
    SEXP r;
    CHECK(F(gf2m_fill_tables)(mm, U32(poly), e, cap, l, cap, &d));
    v[0] = PROTECT(mk_u16v(e, cap));
    v[1] = PROTECT(mk_u16v(l, cap));
    r = list_of(names, v, 2);
    UNPROTECT(2);
    return r;
}

SEXP C_gf2m_mul_tables(SEXP m, SEXP poly, SEXP exp, SEXP log, SEXP a, SEXP b)
{
    DET; size_t el; size_t ll; uint16_t out = 0;
    uint16_t *ev = u16v(exp, &el, UINT16_MAX);
    uint16_t *lv = u16v(log, &ll, UINT16_MAX);
    CHECK(F(gf2m_mul_tables)(SZ(m), U32(poly), ev, el, lv, ll, U16(a), U16(b), &out, &d));
    return ScalarReal((double)out);
}

SEXP C_rs2m_generator(SEXP m, SEXP poly, SEXP parity, SEXP first_root)
{
    DET; size_t len = 0;
    size_t cap = cap_of(SZ(parity)) + 1;
    uint16_t *out = (uint16_t *)R_alloc(cap + 1, sizeof(uint16_t));
    CHECK(F(rs2m_generator)(SZ(m), U32(poly), SZ(parity), SZ(first_root), out, cap, &len, &d));
    return mk_u16v(out, len > cap ? cap : len);
}

SEXP C_rs2m_encode(SEXP m, SEXP poly, SEXP n, SEXP k, SEXP first_root, SEXP message)
{
    DET; size_t ml;
    uint16_t *mv = u16v(message, &ml, UINT16_MAX);
    size_t cap = cap_of(SZ(n));
    size_t scap = cap_sum(SZ(n) > SZ(k) ? SZ(n) - SZ(k) : 0, SZ(n) > SZ(k) ? SZ(n) - SZ(k) : 0) + 4;
    uint16_t *out = (uint16_t *)R_alloc(cap + 1, sizeof(uint16_t));
    uint16_t *scratch = (uint16_t *)R_alloc(scap, sizeof(uint16_t));
    memset(scratch, 0, scap * sizeof(uint16_t)); /* the library is replayed with a zeroed scratch */
    CHECK(F(rs2m_encode)(SZ(m), U32(poly), SZ(n), SZ(k), SZ(first_root), mv, ml, out, cap, scratch, scap, &d));
    return mk_u16v(out, cap);
}

SEXP C_rs2m_syndromes(SEXP m, SEXP poly, SEXP n, SEXP k, SEXP first_root, SEXP word)
{
    DET; size_t wl;
    uint16_t *wv = u16v(word, &wl, UINT16_MAX);
    size_t cap = cap_of(SZ(n) > SZ(k) ? SZ(n) - SZ(k) : 0);
    uint16_t *out = (uint16_t *)R_alloc(cap + 1, sizeof(uint16_t));
    CHECK(F(rs2m_syndromes)(SZ(m), U32(poly), SZ(n), SZ(k), SZ(first_root), wv, wl, out, cap, &d));
    return mk_u16v(out, cap);
}

SEXP C_rs2m_decode(SEXP m, SEXP poly, SEXP n, SEXP k, SEXP first_root, SEXP word, SEXP erasures)
{
    DET; size_t wl; size_t el; size_t errors = 0;
    uint16_t *wv = u16v(word, &wl, UINT16_MAX);
    size_t *ev = szv(erasures, &el);
    size_t cap = cap_of(SZ(n));
    size_t par = SZ(n) > SZ(k) ? SZ(n) - SZ(k) : 0;
    size_t scap = 8 * (cap_of(par) + 1) + 4;
    uint16_t *out = (uint16_t *)R_alloc(cap + 1, sizeof(uint16_t));
    uint16_t *scratch = (uint16_t *)R_alloc(scap, sizeof(uint16_t));
    memset(scratch, 0, scap * sizeof(uint16_t)); /* the library is replayed with a zeroed scratch */
    CHECK(F(rs2m_decode)(SZ(m), U32(poly), SZ(n), SZ(k), SZ(first_root), wv, wl, ev, el, out, cap, scratch, scap, &errors, &d));
    return rs2m_result(mk_u16v(out, cap), errors);
}

SEXP C_rs2m_encode_bytes(SEXP m, SEXP poly, SEXP n, SEXP k, SEXP first_root, SEXP message)
{
    DET; size_t ml;
    uint16_t *tmp = u16v(message, &ml, UINT8_MAX);
    uint8_t *mv = (uint8_t *)R_alloc(ml + 1, 1);
    size_t cap = cap_of(SZ(n));
    size_t par = SZ(n) > SZ(k) ? SZ(n) - SZ(k) : 0;
    size_t scap = 2 * cap_of(par) + 5;
    uint8_t *out = (uint8_t *)R_alloc(cap + 1, 1);
    uint16_t *scratch = (uint16_t *)R_alloc(scap, sizeof(uint16_t));
    memset(scratch, 0, scap * sizeof(uint16_t)); /* the library is replayed with a zeroed scratch */
    for (size_t i = 0; i < ml; i++) {
        mv[i] = (uint8_t)tmp[i];
    }
    CHECK(F(rs2m_encode_bytes)(SZ(m), U32(poly), SZ(n), SZ(k), SZ(first_root), mv, ml, out, cap, scratch, scap, &d));
    return mk_u8v(out, cap);
}

SEXP C_rs2m_syndromes_bytes(SEXP m, SEXP poly, SEXP n, SEXP k, SEXP first_root, SEXP word)
{
    DET; size_t wl;
    uint16_t *tmp = u16v(word, &wl, UINT8_MAX);
    uint8_t *wv = (uint8_t *)R_alloc(wl + 1, 1);
    size_t cap = cap_of(SZ(n) > SZ(k) ? SZ(n) - SZ(k) : 0);
    uint16_t *out = (uint16_t *)R_alloc(cap + 1, sizeof(uint16_t));
    for (size_t i = 0; i < wl; i++) {
        wv[i] = (uint8_t)tmp[i];
    }
    CHECK(F(rs2m_syndromes_bytes)(SZ(m), U32(poly), SZ(n), SZ(k), SZ(first_root), wv, wl, out, cap, &d));
    return mk_u16v(out, cap);
}

SEXP C_rs2m_decode_bytes(SEXP m, SEXP poly, SEXP n, SEXP k, SEXP first_root, SEXP word, SEXP erasures)
{
    DET; size_t wl; size_t el; size_t errors = 0;
    uint16_t *tmp = u16v(word, &wl, UINT8_MAX);
    uint8_t *wv = (uint8_t *)R_alloc(wl + 1, 1);
    size_t *ev = szv(erasures, &el);
    size_t cap = cap_of(SZ(n));
    size_t par = SZ(n) > SZ(k) ? SZ(n) - SZ(k) : 0;
    size_t scap = 8 * (cap_of(par) + 1) + 4;
    uint8_t *out = (uint8_t *)R_alloc(cap + 1, 1);
    uint16_t *scratch = (uint16_t *)R_alloc(scap, sizeof(uint16_t));
    memset(scratch, 0, scap * sizeof(uint16_t)); /* the library is replayed with a zeroed scratch */
    for (size_t i = 0; i < wl; i++) {
        wv[i] = (uint8_t)tmp[i];
    }
    CHECK(F(rs2m_decode_bytes)(SZ(m), U32(poly), SZ(n), SZ(k), SZ(first_root), wv, wl, ev, el, out, cap, scratch, scap, &errors, &d));
    return rs2m_result(mk_u8v(out, cap), errors);
}

/* ---- information ---- */

SEXP C_version(void)
{
    return mkString(F(version)());
}

SEXP C_error_kind_name(SEXP code)
{
    return mkString(F(error_kind_name)((int32_t)asInteger(code)));
}

#define CALLDEF(name, n) {#name, (DL_FUNC)&C_##name, n}
static const R_CallMethodDef calls[] = {
    CALLDEF(is_prime, 1), CALLDEF(krawtchouk, 4), CALLDEF(singleton_bound, 3), CALLDEF(hamming_bound, 3),
    CALLDEF(gilbert_varshamov_bound, 3), CALLDEF(sphere_volume, 3), CALLDEF(plotkin_bound, 2),
    CALLDEF(griesmer_length, 3), CALLDEF(count_irreducible, 2), CALLDEF(count_primitive, 2),
    CALLDEF(bch_generator, 3), CALLDEF(bch_dimension, 3), CALLDEF(bch_encode, 4), CALLDEF(cyclic_encode, 3),
    CALLDEF(hamming_encode, 2), CALLDEF(extended_hamming_encode, 2), CALLDEF(hamming_syndrome, 2),
    CALLDEF(rm_dimension, 2), CALLDEF(rm_encode, 3), CALLDEF(order_of_x, 2), CALLDEF(is_irreducible, 2),
    CALLDEF(is_primitive, 2), CALLDEF(poly_degree, 1), CALLDEF(poly_eval, 3), CALLDEF(hamming_decode, 2),
    CALLDEF(extended_hamming_decode, 2), CALLDEF(rm_decode, 3), CALLDEF(rm1_decode_ml, 2),
    CALLDEF(rm1_decode_soft, 2), CALLDEF(bch_decode, 4), CALLDEF(qr_generators, 1), CALLDEF(bch_syndromes, 4),
    CALLDEF(rm_generator, 2), CALLDEF(poly_unary, 3), CALLDEF(poly_scale, 3), CALLDEF(poly_add, 3),
    CALLDEF(poly_sub, 3), CALLDEF(poly_mul, 3), CALLDEF(poly_rem, 3), CALLDEF(poly_gcd, 3),
    CALLDEF(poly_div_rem, 3), CALLDEF(poly_mul_mod, 4), CALLDEF(poly_pow_mod, 4), CALLDEF(ntt, 3), CALLDEF(intt, 3),
    CALLDEF(convolve_mod, 3), CALLDEF(ntt_root, 2), CALLDEF(convolve_cyclic_mod, 3), CALLDEF(first_irreducible, 2),
    CALLDEF(first_primitive, 2), CALLDEF(rs_generator, 4), CALLDEF(rs_encode, 5), CALLDEF(rs_syndromes, 5),
    CALLDEF(rs_decode, 5), CALLDEF(rs_decode_erasures, 6), CALLDEF(squarefree_factorization, 2),
    CALLDEF(distinct_degree_factorization, 2), CALLDEF(factor, 2), CALLDEF(equal_degree_factorization, 3),
    CALLDEF(gf2m_add, 4), CALLDEF(gf2m_mul, 4), CALLDEF(gf2m_pow, 4), CALLDEF(gf2m_inv, 3),
    CALLDEF(gf2m_fill_tables, 2), CALLDEF(gf2m_mul_tables, 6), CALLDEF(rs2m_generator, 4),
    CALLDEF(rs2m_encode, 6), CALLDEF(rs2m_syndromes, 6), CALLDEF(rs2m_decode, 7),
    CALLDEF(rs2m_encode_bytes, 6), CALLDEF(rs2m_syndromes_bytes, 6), CALLDEF(rs2m_decode_bytes, 7),
    CALLDEF(weight_distribution, 4), CALLDEF(macwilliams, 4), CALLDEF(version, 0), CALLDEF(error_kind_name, 1),
    {NULL, NULL, 0}};

void R_init_ricemathfinitefieldscodes(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
