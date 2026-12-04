/* Fixture replay: Given native results, each registered UDF preserves result bits or errors. */
#include <stdlib.h>
#include <inttypes.h>
static size_t hex_slots(char *text, double *out) {
    size_t n = 0; char *next = NULL;
    if (strcmp(text, "-") == 0) { return 0; }
    for (char *token = strtok_r(text, ",", &next); token != NULL; token = strtok_r(NULL, ",", &next)) {
        if (n == 512) { return 513; }
        char *end = NULL; uint64_t bits = strtoull(token, &end, 16);
        if (*end != '\0' || strlen(token) != 16) { return 513; }
        memcpy(&out[n], &bits, sizeof(bits)); ++n;
    }
    return n;
}
static int same_result(const XLOPER12 *got, const double *want, size_t n, int code) {
    if (got == NULL) { return 0; }
    if (code != 0) { int kind = code & 255; return got->xltype == xltypeErr &&
        got->val.err == (kind == 1 || kind == 4 ? xlerrNum : xlerrValue); }
    if (got->xltype == xltypeNum) { return n == 1 && memcmp(&got->val.num, want, sizeof(double)) == 0; }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 ||
        got->val.array.columns < 0 || (size_t)got->val.array.columns != n) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &got->val.array.lparray[i];
        if (cell->xltype != xltypeNum || memcmp(&cell->val.num, &want[i], sizeof(double)) != 0) { return 0; }
    }
    return 1;
}
static XLOPER12 *call_u_u(FARPROC address, const double *slots, size_t len) {
    if (len < 1 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0]);
}
static XLOPER12 *call_uuu_w(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2]);
}
static XLOPER12 *call_uuu_u(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2]);
}
static XLOPER12 *call_uuuw_w(FARPROC address, const double *slots, size_t len) {
    if (len < 4 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double, double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3]);
}
static XLOPER12 *call_uuuw_Acxc2(FARPROC address, const double *slots, size_t len) {
    if (len < 4 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double, double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3]);
}
static XLOPER12 *call_u_q(FARPROC address, const double *slots, size_t len) {
    if (len < 1 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0]);
}
static XLOPER12 *call_uww_w(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2]);
}
static XLOPER12 *call_uuuw_b(FARPROC address, const double *slots, size_t len) {
    if (len < 4 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double, double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3]);
}
static XLOPER12 *call_uuu_h(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2]);
}
static XLOPER12 *call_uu_h(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1]);
}
static XLOPER12 *call_uuw_w(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2]);
}
static XLOPER12 *call_uw_w(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1]);
}
static XLOPER12 *call_uw_u(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1]);
}
static XLOPER12 *call_uw_b(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1]);
}
static XLOPER12 *call_up_i(FARPROC address, const double *slots, size_t len) {
    if (len < 1 || len > 512) { return NULL; } XLOPER12 bcells[512] = {0}; XLOPER12 barray = {0}; for (size_t i = 0; i < len - 1; ++i) { bcells[i].xltype = xltypeNum; bcells[i].val.num = slots[1 + i]; } barray.xltype = xltypeMulti; barray.val.array.lparray = bcells; barray.val.array.rows = 1; barray.val.array.columns = (int32_t)(len - 1);
    XLOPER12 *(WINAPI *function)(double, XLOPER12 *) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], &barray);
}
static XLOPER12 *call_up_w(FARPROC address, const double *slots, size_t len) {
    if (len < 1 || len > 512) { return NULL; } XLOPER12 bcells[512] = {0}; XLOPER12 barray = {0}; for (size_t i = 0; i < len - 1; ++i) { bcells[i].xltype = xltypeNum; bcells[i].val.num = slots[1 + i]; } barray.xltype = xltypeMulti; barray.val.array.lparray = bcells; barray.val.array.rows = 1; barray.val.array.columns = (int32_t)(len - 1);
    XLOPER12 *(WINAPI *function)(double, XLOPER12 *) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], &barray);
}
static XLOPER12 *call_uz_P(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1]);
}
static XLOPER12 *call_uz_h(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1]);
}
static XLOPER12 *call_uz_w(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1]);
}
static XLOPER12 *call_uu_u(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1]);
}
static XLOPER12 *call_uu_W(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1]);
}
static XLOPER12 *call_uuw_b(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2]);
}
static XLOPER12 *call_us_b(FARPROC address, const double *slots, size_t len) {
    if (len < 1 || len > 512) { return NULL; } XLOPER12 bcells[512] = {0}; XLOPER12 barray = {0}; for (size_t i = 0; i < len - 1; ++i) { bcells[i].xltype = xltypeNum; bcells[i].val.num = slots[1 + i]; } barray.xltype = xltypeMulti; barray.val.array.lparray = bcells; barray.val.array.rows = 1; barray.val.array.columns = (int32_t)(len - 1);
    XLOPER12 *(WINAPI *function)(double, XLOPER12 *) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], &barray);
}
static XLOPER12 *call_uzzu_P(FARPROC address, const double *slots, size_t len) {
    if (len < 4 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double, double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3]);
}
static XLOPER12 *call_uzzup_Ab(FARPROC address, const double *slots, size_t len) {
    if (len < 4 || len > 512) { return NULL; } XLOPER12 ecells[512] = {0}; XLOPER12 earray = {0}; for (size_t i = 0; i < len - 4; ++i) { ecells[i].xltype = xltypeNum; ecells[i].val.num = slots[4 + i]; } earray.xltype = xltypeMulti; earray.val.array.lparray = ecells; earray.val.array.rows = 1; earray.val.array.columns = (int32_t)(len - 4);
    XLOPER12 *(WINAPI *function)(double, double, double, double, XLOPER12 *) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3], &earray);
}
static XLOPER12 *call_uzzup_Abmc(FARPROC address, const double *slots, size_t len) {
    if (len < 4 || len > 512) { return NULL; } XLOPER12 ecells[512] = {0}; XLOPER12 earray = {0}; for (size_t i = 0; i < len - 4; ++i) { ecells[i].xltype = xltypeNum; ecells[i].val.num = slots[4 + i]; } earray.xltype = xltypeMulti; earray.val.array.lparray = ecells; earray.val.array.rows = 1; earray.val.array.columns = (int32_t)(len - 4);
    XLOPER12 *(WINAPI *function)(double, double, double, double, XLOPER12 *) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3], &earray);
}
static XLOPER12 *call_uzzup_D(FARPROC address, const double *slots, size_t len) {
    if (len < 4 || len > 512) { return NULL; } XLOPER12 ecells[512] = {0}; XLOPER12 earray = {0}; for (size_t i = 0; i < len - 4; ++i) { ecells[i].xltype = xltypeNum; ecells[i].val.num = slots[4 + i]; } earray.xltype = xltypeMulti; earray.val.array.lparray = ecells; earray.val.array.rows = 1; earray.val.array.columns = (int32_t)(len - 4);
    XLOPER12 *(WINAPI *function)(double, double, double, double, XLOPER12 *) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3], &earray);
}
static XLOPER12 *call_uzzupe_D(FARPROC address, const double *slots, size_t len) {
    if (len < 5 || len > 512) { return NULL; } if (len < 5 || !(slots[4] >= 0 && slots[4] <= (double)(len - 5))) { return NULL; } size_t word_len = (size_t)slots[4]; XLOPER12 ecells[512] = {0}; XLOPER12 earray = {0}; for (size_t i = 0; i < word_len; ++i) { ecells[i].xltype = xltypeNum; ecells[i].val.num = slots[5 + i]; } earray.xltype = xltypeMulti; earray.val.array.lparray = ecells; earray.val.array.rows = 1; earray.val.array.columns = (int32_t)(word_len); XLOPER12 fcells[512] = {0}; XLOPER12 farray = {0}; for (size_t i = 0; i < len - (5 + word_len); ++i) { fcells[i].xltype = xltypeNum; fcells[i].val.num = slots[5 + word_len + i]; } farray.xltype = xltypeMulti; farray.val.array.lparray = fcells; farray.val.array.rows = 1; farray.val.array.columns = (int32_t)(len - (5 + word_len));
    XLOPER12 *(WINAPI *function)(double, double, double, double, XLOPER12 *, XLOPER12 *) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3], &earray, &farray);
}
static XLOPER12 *call_up_F(FARPROC address, const double *slots, size_t len) {
    if (len < 1 || len > 512) { return NULL; } XLOPER12 bcells[512] = {0}; XLOPER12 barray = {0}; for (size_t i = 0; i < len - 1; ++i) { bcells[i].xltype = xltypeNum; bcells[i].val.num = slots[1 + i]; } barray.xltype = xltypeMulti; barray.val.array.lparray = bcells; barray.val.array.rows = 1; barray.val.array.columns = (int32_t)(len - 1);
    XLOPER12 *(WINAPI *function)(double, XLOPER12 *) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], &barray);
}
static XLOPER12 *call_upz_F(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } XLOPER12 bcells[512] = {0}; XLOPER12 barray = {0}; for (size_t i = 0; i < len - 1; ++i) { bcells[i].xltype = xltypeNum; bcells[i].val.num = slots[1 + i]; } barray.xltype = xltypeMulti; barray.val.array.lparray = bcells; barray.val.array.rows = 1; barray.val.array.columns = (int32_t)(len - 1);
    XLOPER12 *(WINAPI *function)(double, XLOPER12 *, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], &barray, slots[1]);
}
static XLOPER12 *call_uzzp_Vbp1(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; } XLOPER12 dcells[512] = {0}; XLOPER12 darray = {0}; for (size_t i = 0; i < len - 3; ++i) { dcells[i].xltype = xltypeNum; dcells[i].val.num = slots[3 + i]; } darray.xltype = xltypeMulti; darray.val.array.lparray = dcells; darray.val.array.rows = 1; darray.val.array.columns = (int32_t)(len - 3);
    XLOPER12 *(WINAPI *function)(double, double, double, XLOPER12 *) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], &darray);
}
static XLOPER12 *call_uuuu_j(FARPROC address, const double *slots, size_t len) {
    if (len < 4 || len > 512) { return NULL; } 
    XLOPER12 *(WINAPI *function)(double, double, double, double) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3]);
}
static XLOPER12 *call_uzuv_Vbp1(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; } XLOPER12 dcells[512] = {0}; XLOPER12 darray = {0}; for (size_t i = 0; i < len - 3; ++i) { dcells[i].xltype = xltypeNum; dcells[i].val.num = slots[3 + i]; } darray.xltype = xltypeMulti; darray.val.array.lparray = dcells; darray.val.array.rows = 1; darray.val.array.columns = (int32_t)(len - 3);
    XLOPER12 *(WINAPI *function)(double, double, double, XLOPER12 *) = NULL; memcpy(&function, &address, sizeof(function));
    if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], &darray);
}
static const char *const expected_exports[] = {
    "is_prime",
    "rs_generator",
    "rs_encode",
    "rs_syndromes",
    "rs_decode",
    "rs_decode_erasures",
    "squarefree_factorization",
    "distinct_degree_factorization",
    "equal_degree_factorization",
    "factor",
    "weight_distribution",
    "krawtchouk",
    "macwilliams",
    "poly_degree",
    "poly_add",
    "poly_sub",
    "poly_mul",
    "poly_rem",
    "poly_gcd",
    "poly_monic",
    "poly_derivative",
    "poly_scale",
    "poly_div_rem",
    "poly_eval",
    "poly_mul_mod",
    "poly_pow_mod",
    "bch_generator",
    "bch_dimension",
    "bch_encode",
    "bch_syndromes",
    "qr_generators",
    "cyclic_encode",
    "bch_decode",
    "sphere_volume",
    "singleton_bound",
    "hamming_bound",
    "gilbert_varshamov_bound",
    "plotkin_bound",
    "griesmer_length",
    "hamming_encode",
    "hamming_syndrome",
    "hamming_decode",
    "extended_hamming_encode",
    "extended_hamming_decode",
    "is_irreducible",
    "order_of_x",
    "is_primitive",
    "first_irreducible",
    "first_primitive",
    "count_irreducible",
    "count_primitive",
    "rm_dimension",
    "rm_generator",
    "rm_encode",
    "rm_decode",
    "rm1_decode_ml",
    "rm1_decode_soft",
};
static XLOPER12 *invoke(HMODULE library, const char *name, const double *slots, size_t len) {
#define UDF(fn, id, shape, ...) if (strcmp(name, #fn) == 0) { return call_##shape(GetProcAddress(library, "xll_" #fn), slots, len); }
#include "udf_list.h"
#undef UDF
    return NULL;
}
static unsigned replay(HMODULE library, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { printf("XLL replay: missing results file %s\n", path); return 1; }
    unsigned bad = 0; unsigned rows_read = 0; unsigned replayed = 0; unsigned skipped = 0; unsigned end = 0;
    unsigned seen_results[57] = {0};
    for (size_t i = 0; i < 57; ++i) {
        if (i >= 13 && i <= 25) { continue; }
        char symbol_name[128]; (void)snprintf(symbol_name, sizeof(symbol_name), "xll_%s", expected_exports[i]);
        if (GetProcAddress(library, symbol_name) == NULL) { printf("Missing UDF rm_finitefieldscodes_%s\n", expected_exports[i]); ++bad; }
    }
    char line[32768];
    while (fgets(line, sizeof(line), file) != NULL) {
        if (sscanf(line, "END %u", &end) == 1) { break; }
        char *next = NULL; char *cols[7] = {0}; size_t count = 0;
        for (char *s = strtok_r(line, "\t\r\n", &next); s != NULL && count < 7; s = strtok_r(NULL, "\t\r\n", &next)) { cols[count++] = s; }
        if (count != 7 || strcmp(cols[0], "R") != 0) { ++bad; continue; }
        ++rows_read; unsigned id = 0; int status = 0;
        if (sscanf(cols[1], "%u", &id) != 1 || id >= 57 || sscanf(cols[5], "%d", &status) != 1) { ++bad; continue; }
        if (id >= 13 && id <= 25) { ++skipped; continue; }
        double args[512] = {0}; double want[512] = {0}; size_t na = hex_slots(cols[3], args); size_t nw = hex_slots(cols[4], want);
        if (na > 512 || nw > 512) { ++bad; continue; }
        XLOPER12 *got = invoke(library, expected_exports[id], args, na); ++replayed;
        if (!same_result(got, want, nw, status)) { if (bad < 10) { printf("XLL difference: %s [%s], status %d\n", expected_exports[id], cols[2], status); } ++bad; }
        else if (status == 0) { ++seen_results[id]; }
    }
    for (size_t i = 0; i < 57; ++i) { if ((i < 13 || i > 25) && seen_results[i] == 0) { printf("No valid replay: %s\n", expected_exports[i]); ++bad; } }
    if (end != rows_read || rows_read == 0 || ferror(file) != 0) { ++bad; }
    if (fclose(file) != 0) { ++bad; }
    printf("XLL replay: %u rows, %u replayed, %u unregistered, %u differences\n", rows_read, replayed, skipped, bad);
    return bad;
}
