/* Fixture replay: Given native results, each registered UDF preserves result bits or errors. */
#include <stdlib.h>
#include <inttypes.h>
static size_t hex_slots(char *text, double *out) {
    size_t n = 0; char *next = NULL;
    if (strcmp(text, "-") == 0) { return 0; }
    for (const char *token = strtok_r(text, ",", &next); token != NULL; token = strtok_r(NULL, ",", &next)) {
        if (n == 512) { return 513; }
        char *end = NULL; uint64_t bits = strtoull(token, &end, 16);
        if (*end != '\0' || strlen(token) != 16) { return 513; }
        memcpy(&out[n], &bits, sizeof(bits)); ++n;
    }
    return n;
}
static uint64_t result_bits(double x) { uint64_t bits = 0; memcpy(&bits, &x, sizeof(bits)); return bits; }
static int same_result(const XLOPER12 *got, const double *want, size_t n, int code) {
    if (got == NULL) { return 0; }
    if (code != 0) { int kind = code & 255; return got->xltype == xltypeErr &&
        got->val.err == (kind == 1 || kind == 4 ? xlerrNum : xlerrValue); }
    if (got->xltype == xltypeNum) { return n == 1 && result_bits(got->val.num) == result_bits(want[0]); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 ||
        got->val.array.columns < 0 || (size_t)got->val.array.columns != n) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &got->val.array.lparray[i];
        if (cell->xltype != xltypeNum || result_bits(cell->val.num) != result_bits(want[i])) { return 0; }
    }
    return 1;
}
static XLOPER12 *call_u(FARPROC address, const double *slots, size_t len) {
    if (len < 1 || len > 512) { return NULL; }  XLOPER12 *(WINAPI *function)(double) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0]); }
static XLOPER12 *call_uuu(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; }  XLOPER12 *(WINAPI *function)(double, double, double) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2]); }
static XLOPER12 *call_uuuw(FARPROC address, const double *slots, size_t len) {
    if (len < 4 || len > 512) { return NULL; }  XLOPER12 *(WINAPI *function)(double, double, double, double) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3]); }
static XLOPER12 *call_uww(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; }  XLOPER12 *(WINAPI *function)(double, double, double) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2]); }
static XLOPER12 *call_uu(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; }  XLOPER12 *(WINAPI *function)(double, double) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1]); }
static XLOPER12 *call_uuw(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; }  XLOPER12 *(WINAPI *function)(double, double, double) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2]); }
static XLOPER12 *call_uw(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; }  XLOPER12 *(WINAPI *function)(double, double) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1]); }
static XLOPER12 *call_up(FARPROC address, const double *slots, size_t len) {
    if (len < 1 || len > 512) { return NULL; } static XLOPER12 bcells[512] = {0}; static XLOPER12 barray = {0}; for (size_t i = 0; i < len - 1; ++i) { bcells[i].xltype = xltypeNum; bcells[i].val.num = slots[1 + i]; } barray.xltype = xltypeMulti; barray.val.array.lparray = bcells; barray.val.array.rows = 1; barray.val.array.columns = (int32_t)(len - 1); XLOPER12 *(WINAPI *function)(double, XLOPER12 *) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], &barray); }
static XLOPER12 *call_uz(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; }  XLOPER12 *(WINAPI *function)(double, double) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1]); }
static XLOPER12 *call_us(FARPROC address, const double *slots, size_t len) {
    if (len < 1 || len > 512) { return NULL; } static XLOPER12 bcells[512] = {0}; static XLOPER12 barray = {0}; for (size_t i = 0; i < len - 1; ++i) { bcells[i].xltype = xltypeNum; bcells[i].val.num = slots[1 + i]; } barray.xltype = xltypeMulti; barray.val.array.lparray = bcells; barray.val.array.rows = 1; barray.val.array.columns = (int32_t)(len - 1); XLOPER12 *(WINAPI *function)(double, XLOPER12 *) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], &barray); }
static XLOPER12 *call_uzzu(FARPROC address, const double *slots, size_t len) {
    if (len < 4 || len > 512) { return NULL; }  XLOPER12 *(WINAPI *function)(double, double, double, double) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3]); }
static XLOPER12 *call_uzzup(FARPROC address, const double *slots, size_t len) {
    if (len < 4 || len > 512) { return NULL; } static XLOPER12 ecells[512] = {0}; static XLOPER12 earray = {0}; for (size_t i = 0; i < len - 4; ++i) { ecells[i].xltype = xltypeNum; ecells[i].val.num = slots[4 + i]; } earray.xltype = xltypeMulti; earray.val.array.lparray = ecells; earray.val.array.rows = 1; earray.val.array.columns = (int32_t)(len - 4); XLOPER12 *(WINAPI *function)(double, double, double, double, XLOPER12 *) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3], &earray); }
static XLOPER12 *call_uzzupe(FARPROC address, const double *slots, size_t len) {
    if (len < 5 || len > 512) { return NULL; } if (!(slots[4] >= 0 && slots[4] <= (double)(len - 5))) { return NULL; } size_t word_len = (size_t)slots[4]; static XLOPER12 ecells[512] = {0}; static XLOPER12 earray = {0}; for (size_t i = 0; i < word_len; ++i) { ecells[i].xltype = xltypeNum; ecells[i].val.num = slots[5 + i]; } earray.xltype = xltypeMulti; earray.val.array.lparray = ecells; earray.val.array.rows = 1; earray.val.array.columns = (int32_t)(word_len); static XLOPER12 fcells[512] = {0}; static XLOPER12 farray = {0}; for (size_t i = 0; i < len - (5 + word_len); ++i) { fcells[i].xltype = xltypeNum; fcells[i].val.num = slots[5 + word_len + i]; } farray.xltype = xltypeMulti; farray.val.array.lparray = fcells; farray.val.array.rows = 1; farray.val.array.columns = (int32_t)(len - (5 + word_len)); XLOPER12 *(WINAPI *function)(double, double, double, double, XLOPER12 *, XLOPER12 *) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3], &earray, &farray); }
static XLOPER12 *call_upz(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } static XLOPER12 bcells[512] = {0}; static XLOPER12 barray = {0}; for (size_t i = 0; i < len - 2; ++i) { bcells[i].xltype = xltypeNum; bcells[i].val.num = slots[2 + i]; } barray.xltype = xltypeMulti; barray.val.array.lparray = bcells; barray.val.array.rows = 1; barray.val.array.columns = (int32_t)(len - 2); XLOPER12 *(WINAPI *function)(double, XLOPER12 *, double) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], &barray, slots[1]); }
static XLOPER12 *call_uzzp(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; } static XLOPER12 dcells[512] = {0}; static XLOPER12 darray = {0}; for (size_t i = 0; i < len - 3; ++i) { dcells[i].xltype = xltypeNum; dcells[i].val.num = slots[3 + i]; } darray.xltype = xltypeMulti; darray.val.array.lparray = dcells; darray.val.array.rows = 1; darray.val.array.columns = (int32_t)(len - 3); XLOPER12 *(WINAPI *function)(double, double, double, XLOPER12 *) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], &darray); }
static XLOPER12 *call_uuuu(FARPROC address, const double *slots, size_t len) {
    if (len < 4 || len > 512) { return NULL; }  XLOPER12 *(WINAPI *function)(double, double, double, double) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], slots[3]); }
static XLOPER12 *call_uzuv(FARPROC address, const double *slots, size_t len) {
    if (len < 3 || len > 512) { return NULL; } static XLOPER12 dcells[512] = {0}; static XLOPER12 darray = {0}; for (size_t i = 0; i < len - 3; ++i) { dcells[i].xltype = xltypeNum; dcells[i].val.num = slots[3 + i]; } darray.xltype = xltypeMulti; darray.val.array.lparray = dcells; darray.val.array.rows = 1; darray.val.array.columns = (int32_t)(len - 3); XLOPER12 *(WINAPI *function)(double, double, double, XLOPER12 *) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1], slots[2], &darray); }
static const char *const expected_exports[] = {
        "is_prime", "rs_generator", "rs_encode", "rs_syndromes", "rs_decode", "rs_decode_erasures", "squarefree_factorization", "distinct_degree_factorization", "equal_degree_factorization", "factor", "weight_distribution", "krawtchouk", "macwilliams", "poly_degree", "poly_add", "poly_sub", "poly_mul", "poly_rem", "poly_gcd", "poly_monic", "poly_derivative", "poly_scale", "poly_div_rem", "poly_eval", "poly_mul_mod", "poly_pow_mod", "bch_generator", "bch_dimension", "bch_encode", "bch_syndromes", "qr_generators", "cyclic_encode", "bch_decode", "sphere_volume", "singleton_bound", "hamming_bound", "gilbert_varshamov_bound", "plotkin_bound", "griesmer_length", "hamming_encode", "hamming_syndrome", "hamming_decode", "extended_hamming_encode", "extended_hamming_decode", "is_irreducible", "order_of_x", "is_primitive", "first_irreducible", "first_primitive", "count_irreducible", "count_primitive", "rm_dimension", "rm_generator", "rm_encode", "rm_decode", "rm1_decode_ml", "rm1_decode_soft",
};
struct ReplayRoute { const char *name; XLOPER12 *(*call)(FARPROC, const double *, size_t); };
static const struct ReplayRoute replay_routes[] = {
#define UDF(fn, id, shape, inputs, type, ...) {#fn, call_##inputs},
#include "udf_list.h"
#undef UDF
};
static XLOPER12 *invoke(HMODULE library, const char *name, const double *slots, size_t len) {
    for (size_t i = 0; i < sizeof(replay_routes) / sizeof(replay_routes[0]); ++i) {
        if (strcmp(name, replay_routes[i].name) == 0) { char symbol_name[128]; (void)snprintf(symbol_name, sizeof(symbol_name), "xll_%s", name); return replay_routes[i].call(GetProcAddress(library, symbol_name), slots, len); }
    } return NULL;
}
struct ReplayState { unsigned bad, rows_read, replayed, skipped; unsigned seen_results[57]; };
static void replay_row(HMODULE library, char *line, struct ReplayState *state) {
    char *next = NULL; char *cols[7] = {0}; size_t count = 0;
    for (char *s = strtok_r(line, "\t\r\n", &next); s != NULL && count < 7; s = strtok_r(NULL, "\t\r\n", &next)) { cols[count++] = s; }
    if (count != 7 || strcmp(cols[0], "R") != 0) { ++state->bad; return; }
    ++state->rows_read; unsigned id = 0; int status = 0;
    id = (unsigned)strtoul(cols[1], NULL, 10); status = (int)strtol(cols[5], NULL, 10); if (id >= 57) { ++state->bad; return; }
    if (id >= 13 && id <= 25) { ++state->skipped; return; }
    double args[512] = {0}; double want[512] = {0}; size_t na = hex_slots(cols[3], args); size_t nw = hex_slots(cols[4], want);
    if (na > 512 || nw > 512) { ++state->bad; return; }
    const XLOPER12 *got = invoke(library, expected_exports[id], args, na); ++state->replayed;
    if (!same_result(got, want, nw, status)) { if (state->bad < 10) { printf("XLL difference: %s [%s], status %d\n", expected_exports[id], cols[2], status); } ++state->bad; }
    else if (status == 0) { ++state->seen_results[id]; }
}
static unsigned replay(HMODULE library, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { printf("XLL replay: missing results file %s\n", path); return 1; }
    struct ReplayState state = {0}; unsigned end = 0;
    for (size_t i = 0; i < 57; ++i) {
        if (i >= 13 && i <= 25) { continue; }
        char symbol_name[128]; (void)snprintf(symbol_name, sizeof(symbol_name), "xll_%s", expected_exports[i]);
        if (GetProcAddress(library, symbol_name) == NULL) { printf("Missing UDF rm_finitefieldscodes_%s\n", expected_exports[i]); ++state.bad; }
    }
    char line[32768];
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (unsigned)strtoul(line + 4, NULL, 10); break; }
        replay_row(library, line, &state);
    }
    for (size_t i = 0; i < 57; ++i) { if ((i < 13 || i > 25) && state.seen_results[i] == 0) { printf("No valid replay: %s\n", expected_exports[i]); ++state.bad; } }
    if (end != state.rows_read || state.rows_read == 0 || ferror(file) != 0) { ++state.bad; }
    if (fclose(file) != 0) { ++state.bad; }
    printf("XLL replay: %u rows, %u state.replayed, %u unregistered, %u differences\n", state.rows_read, state.replayed, state.skipped, state.bad);
    return state.bad;
}
