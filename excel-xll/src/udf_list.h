/* Shared replay implementation: the fixed gate builds the harness as one translation unit. */
#ifdef XLL_REPLAY_IMPLEMENTATION
#undef XLL_REPLAY_IMPLEMENTATION
/* Fixture replay: Given native results, each registered UDF preserves result bits or errors. */
#include <stdlib.h>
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
    return 1; }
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
static XLOPER12 *call_uup(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } static XLOPER12 ncells[512] = {0}; static XLOPER12 narray = {0}; for (size_t i = 0; i < len - 2; ++i) { ncells[i].xltype = xltypeNum; ncells[i].val.num = slots[2 + i]; } narray.xltype = xltypeMulti; narray.val.array.lparray = ncells; narray.val.array.rows = 1; narray.val.array.columns = (int32_t)(len - 2); XLOPER12 *(WINAPI *function)(double, double, XLOPER12 *) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], slots[1], &narray); }
static XLOPER12 *call_upp(FARPROC address, const double *slots, size_t len) {
    if (len < 2 || len > 512) { return NULL; } if (!(slots[1] >= 0 && slots[1] <= (double)(len - 2))) { return NULL; } size_t a_len = (size_t)slots[1]; static XLOPER12 acells[512] = {0}; static XLOPER12 aarray = {0}; for (size_t i = 0; i < a_len; ++i) { acells[i].xltype = xltypeNum; acells[i].val.num = slots[2 + i]; } aarray.xltype = xltypeMulti; aarray.val.array.lparray = acells; aarray.val.array.rows = 1; aarray.val.array.columns = (int32_t)a_len; static XLOPER12 gcells[512] = {0}; static XLOPER12 garray = {0}; for (size_t i = 0; i < len - (2 + a_len); ++i) { gcells[i].xltype = xltypeNum; gcells[i].val.num = slots[2 + a_len + i]; } garray.xltype = xltypeMulti; garray.val.array.lparray = gcells; garray.val.array.rows = 1; garray.val.array.columns = (int32_t)(len - (2 + a_len)); XLOPER12 *(WINAPI *function)(double, XLOPER12 *, XLOPER12 *) = NULL; memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return NULL; } return function(slots[0], &aarray, &garray); }
static XLOPER12 *call_g(FARPROC address, const double *slots, size_t len) { (void)address; (void)slots; (void)len; return NULL; }
static const char *const expected_exports[] = {
        "is_prime", "rs_generator", "rs_encode", "rs_syndromes", "rs_decode", "rs_decode_erasures", "squarefree_factorization", "distinct_degree_factorization", "equal_degree_factorization", "factor", "weight_distribution", "krawtchouk", "macwilliams", "poly_degree", "poly_add", "poly_sub", "poly_mul", "poly_rem", "poly_gcd", "poly_monic", "poly_derivative", "poly_scale", "poly_div_rem", "poly_eval", "poly_mul_mod", "poly_pow_mod", "bch_generator", "bch_dimension", "bch_encode", "bch_syndromes", "qr_generators", "cyclic_encode", "bch_decode", "sphere_volume", "singleton_bound", "hamming_bound", "gilbert_varshamov_bound", "plotkin_bound", "griesmer_length", "hamming_encode", "hamming_syndrome", "hamming_decode", "extended_hamming_encode", "extended_hamming_decode", "is_irreducible", "order_of_x", "is_primitive", "first_irreducible", "first_primitive", "count_irreducible", "count_primitive", "rm_dimension", "rm_generator", "rm_encode", "rm_decode", "rm1_decode_ml", "rm1_decode_soft", "ntt", "intt", "convolve_mod", "ntt_root", "convolve_cyclic_mod",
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
struct ReplayState { unsigned bad, rows_read, replayed, skipped; unsigned seen_results[62]; };
static void replay_row(HMODULE library, char *line, struct ReplayState *state) {
    char *next = NULL; char *cols[7] = {0}; size_t count = 0;
    for (char *s = strtok_r(line, "\t\r\n", &next); s != NULL && count < 7; s = strtok_r(NULL, "\t\r\n", &next)) { cols[count++] = s; }
    if (count != 7 || strcmp(cols[0], "R") != 0) { ++state->bad; return; }
    ++state->rows_read; unsigned id = 0; int status = 0;
    id = (unsigned)strtoul(cols[1], NULL, 10); status = (int)strtol(cols[5], NULL, 10); if (id >= 62) { ++state->bad; return; }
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
    for (size_t i = 0; i < 62; ++i) {
        if (i >= 13 && i <= 25) { continue; }
        char symbol_name[128]; (void)snprintf(symbol_name, sizeof(symbol_name), "xll_%s", expected_exports[i]);
        if (GetProcAddress(library, symbol_name) == NULL) { printf("Missing UDF rm_finitefieldscodes_%s\n", expected_exports[i]); ++state.bad; }
    }
    char line[32768];
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (unsigned)strtoul(line + 4, NULL, 10); break; }
        replay_row(library, line, &state);
    }
    for (size_t i = 0; i < 62; ++i) { if ((i < 13 || i > 25) && state.seen_results[i] == 0) { printf("No valid replay: %s\n", expected_exports[i]); ++state.bad; } }
    if (end != state.rows_read || state.rows_read == 0 || ferror(file) != 0) { ++state.bad; }
    if (fclose(file) != 0) { ++state.bad; }
    printf("XLL replay: %u rows, %u replayed, %u unregistered, %u differences\n", state.rows_read, state.replayed, state.skipped, state.bad);
    return state.bad;
}

#else
/* 64-bit integers use raw double bits; slices use row-major cells. */
UDF(is_prime, IS_PRIME, u_u, u, "QB$", "Test primality of an unsigned 32-bit integer; out is 0 or 1 (dimensionless).", "n", "n: unsigned integer, dimensionless.", "", "", "", "", "", "")
UDF(bch_generator, BCH_GENERATOR, uuu_w, uuu, "QBBB$", "BCH generator polynomial bit mask of the narrow-sense code over GF(2^m); out is a bit mask (dimensionless).", "m,prim,t", "m: unsigned integer, dimensionless.", "prim: unsigned integer, dimensionless.", "t: unsigned integer, dimensionless.", "", "", "", "")
UDF(bch_dimension, BCH_DIMENSION, uuu_u, uuu, "QBBB$", "BCH message length k of the narrow-sense code; out is a count (dimensionless).", "m,prim,t", "m: unsigned integer, dimensionless.", "prim: unsigned integer, dimensionless.", "t: unsigned integer, dimensionless.", "", "", "", "")
UDF(bch_encode, BCH_ENCODE, uuuw_w, uuuw, "QBBBB$", "Systematic BCH encoding of a message bit mask; out is a codeword bit mask (dimensionless).", "m,prim,t,message", "m: unsigned integer, dimensionless.", "prim: unsigned integer, dimensionless.", "t: unsigned integer, dimensionless.", "message: 64-bit integer as raw double bits, dimensionless.", "", "", "")
UDF(bch_syndromes, BCH_SYNDROMES, uuuw_Acxc2, uuuw, "QBBBB$", "The 2t syndromes of a received word; the first 2t entries of out are written (dimensionless).", "m,prim,t,word", "m: unsigned integer, dimensionless.", "prim: unsigned integer, dimensionless.", "t: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "", "")
UDF(qr_generators, QR_GENERATORS, u_q, u, "QB$", "Both generators of the binary quadratic-residue code of length n (bit masks).", "n", "n: unsigned integer, dimensionless.", "", "", "", "", "", "")
UDF(cyclic_encode, CYCLIC_ENCODE, uww_w, uww, "QBBB$", "Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless).", "n,g,message", "n: unsigned integer, dimensionless.", "g: 64-bit integer as raw double bits, dimensionless.", "message: 64-bit integer as raw double bits, dimensionless.", "", "", "", "")
UDF(bch_decode, BCH_DECODE, uuuw_b, uuuw, "QBBBB$", "Bounded-distance BCH decoding of a received word (bit masks and a count).", "m,prim,t,word", "m: unsigned integer, dimensionless.", "prim: unsigned integer, dimensionless.", "t: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "", "")
UDF(sphere_volume, SPHERE_VOLUME, uuu_h, uuu, "QBBB$", "Volume of a Hamming ball of radius r in the space of length n over q symbols (dimensionless count).", "q,n,r", "q: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "r: unsigned integer, dimensionless.", "", "", "", "")
UDF(singleton_bound, SINGLETON_BOUND, uuu_h, uuu, "QBBB$", "Singleton upper bound on the number of codewords (dimensionless count).", "q,n,d", "q: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "d: unsigned integer, dimensionless.", "", "", "", "")
UDF(hamming_bound, HAMMING_BOUND, uuu_h, uuu, "QBBB$", "Hamming upper bound on the number of codewords (dimensionless count).", "q,n,d", "q: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "d: unsigned integer, dimensionless.", "", "", "", "")
UDF(gilbert_varshamov_bound, GILBERT_VARSHAMOV_BOUND, uuu_h, uuu, "QBBB$", "Gilbert-Varshamov lower bound on the number of codewords (dimensionless count).", "q,n,d", "q: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "d: unsigned integer, dimensionless.", "", "", "", "")
UDF(plotkin_bound, PLOTKIN_BOUND, uu_h, uu, "QBB$", "Binary Plotkin upper bound on the number of codewords (dimensionless count).", "n,d", "n: unsigned integer, dimensionless.", "d: unsigned integer, dimensionless.", "", "", "", "", "")
UDF(griesmer_length, GRIESMER_LENGTH, uuw_w, uuw, "QBBB$", "Griesmer lower bound on the length of a linear code (dimensionless count).", "q,k,d", "q: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "d: 64-bit integer as raw double bits, dimensionless.", "", "", "", "")
UDF(hamming_encode, HAMMING_ENCODE, uw_w, uw, "QBB$", "Hamming codeword bit mask with parity at power-of-two positions.", "r,message", "r: unsigned integer, dimensionless.", "message: 64-bit integer as raw double bits, dimensionless.", "", "", "", "", "")
UDF(extended_hamming_encode, EXTENDED_HAMMING_ENCODE, uw_w, uw, "QBB$", "Extended Hamming codeword bit mask with overall parity.", "r,message", "r: unsigned integer, dimensionless.", "message: 64-bit integer as raw double bits, dimensionless.", "", "", "", "", "")
UDF(hamming_syndrome, HAMMING_SYNDROME, uw_u, uw, "QBB$", "Hamming syndrome as an unsigned integer.", "r,word", "r: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "", "", "", "")
UDF(hamming_decode, HAMMING_DECODE, uw_b, uw, "QBB$", "Hamming decoding with codeword, message and corrected bit count.", "r,word", "r: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "", "", "", "")
UDF(extended_hamming_decode, EXTENDED_HAMMING_DECODE, uw_b, uw, "QBB$", "Extended Hamming decoding, detecting double errors.", "r,word", "r: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "", "", "", "")
UDF(rm1_decode_ml, RM1_DECODE_ML, uw_b, uw, "QBB$", "First-order Reed-Muller maximum-likelihood decoding of a word bit mask.", "m,word", "m: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "", "", "", "")
UDF(is_irreducible, IS_IRREDUCIBLE, up_i, up, "QBQ$", "Test irreducibility; f is lowest-degree-first coefficients, out is 0 or 1.", "field,f", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "", "", "", "", "")
UDF(is_primitive, IS_PRIMITIVE, up_i, up, "QBQ$", "Test primitivity; f is lowest-degree-first coefficients, out is 0 or 1.", "field,f", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "", "", "", "", "")
UDF(order_of_x, ORDER_OF_X, up_w, up, "QBQ$", "Order of x modulo f over GF(field); f is lowest-degree-first coefficients.", "field,f", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "", "", "", "", "")
UDF(first_irreducible, FIRST_IRREDUCIBLE, uz_P, uz, "QBB$", "First monic irreducible of degree m; out holds coefficients, `out_len` the written count.", "field,m", "field: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "", "", "", "", "")
UDF(first_primitive, FIRST_PRIMITIVE, uz_P, uz, "QBB$", "First monic primitive of degree m; out holds coefficients, `out_len` the written count.", "field,m", "field: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "", "", "", "", "")
UDF(count_irreducible, COUNT_IRREDUCIBLE, uz_h, uz, "QBB$", "Number of monic irreducibles of degree m, as low and high 64-bit halves.", "field,m", "field: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "", "", "", "", "")
UDF(count_primitive, COUNT_PRIMITIVE, uz_w, uz, "QBB$", "Number of monic primitive polynomials of degree m.", "field,m", "field: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "", "", "", "", "")
UDF(rm_dimension, RM_DIMENSION, uu_u, uu, "QBB$", "Dimension of the binary Reed-Muller code RM(r,m), in bits.", "r,m", "r: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "", "", "", "", "")
UDF(rm_generator, RM_GENERATOR, uu_W, uu, "QBB$", "Reed-Muller generator bit masks; `rows_len` is the written count, unused rows are zero.", "r,m", "r: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "", "", "", "", "")
UDF(rm_encode, RM_ENCODE, uuw_w, uuw, "QBBB$", "Reed-Muller encoding of message bits into a codeword bit mask.", "r,m,message", "r: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "message: 64-bit integer as raw double bits, dimensionless.", "", "", "", "")
UDF(rm_decode, RM_DECODE, uuw_b, uuw, "QBBB$", "Reed-Muller majority decoding with codeword, message and differing bit count.", "r,m,word", "r: unsigned integer, dimensionless.", "m: unsigned integer, dimensionless.", "word: 64-bit integer as raw double bits, dimensionless.", "", "", "", "")
UDF(rm1_decode_soft, RM1_DECODE_SOFT, us_b, us, "QBQ$", "First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero.", "m,soft", "m: unsigned integer, dimensionless.", "soft: row-major integer cells, dimensionless.", "", "", "", "", "")
UDF(rs_generator, RS_GENERATOR, uzzu_P, uzzu, "QBBBB$", "RS generator coefficients, lowest first; `out_len` is their count.", "field,n,k,alpha", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "alpha: unsigned integer, dimensionless.", "", "", "")
UDF(rs_encode, RS_ENCODE, uzzup_Ab, uzzup, "QBBBBQ$", "`rs_encode`: writes symbols and zeros the remaining capacity.", "field,n,k,alpha,message", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "alpha: unsigned integer, dimensionless.", "message: row-major integer cells, dimensionless.", "", "")
UDF(rs_syndromes, RS_SYNDROMES, uzzup_Abmc, uzzup, "QBBBBQ$", "`rs_syndromes`: writes symbols and zeros the remaining capacity.", "field,n,k,alpha,word", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "alpha: unsigned integer, dimensionless.", "word: row-major integer cells, dimensionless.", "", "")
UDF(rs_decode, RS_DECODE, uzzup_D, uzzup, "QBBBBQ$", "`rs_decode`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols.", "field,n,k,alpha,word", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "alpha: unsigned integer, dimensionless.", "word: row-major integer cells, dimensionless.", "", "")
UDF(rs_decode_erasures, RS_DECODE_ERASURES, uzzupe_D, uzzupe, "QBBBBQQ$", "`rs_decode_erasures`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols.", "field,n,k,alpha,word,erasures", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "alpha: unsigned integer, dimensionless.", "word: row-major integer cells, dimensionless.", "erasures: row-major integer cells, dimensionless.", "")
UDF(squarefree_factorization, SQUAREFREE_FACTORIZATION, up_F, up, "QBQ$", "`squarefree_factorization`: writes padded factor entries; `out_len` counts entries.", "field,f", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "", "", "", "", "")
UDF(distinct_degree_factorization, DISTINCT_DEGREE_FACTORIZATION, up_F, up, "QBQ$", "`distinct_degree_factorization`: writes padded factor entries; `out_len` counts entries.", "field,f", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "", "", "", "", "")
UDF(factor, FACTOR, up_F, up, "QBQ$", "factor: writes padded factor entries; `out_len` counts entries.", "field,f", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "", "", "", "", "")
UDF(equal_degree_factorization, EQUAL_DEGREE_FACTORIZATION, upz_F, upz, "QBQB$", "`equal_degree_factorization`: writes padded factor entries; `out_len` counts entries.", "field,f,d", "field: unsigned integer, dimensionless.", "f: row-major integer cells, dimensionless.", "d: unsigned integer, dimensionless.", "", "", "", "")
UDF(weight_distribution, WEIGHT_DISTRIBUTION, uzzp_Vbp1, uzzp, "QBBBQ$", "Weight distribution; writes n+1 counts and zeros remaining capacity.", "field,n,k,generator", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "generator: row-major integer cells, dimensionless.", "", "", "")
UDF(krawtchouk, KRAWTCHOUK, uuuu_j, uuuu, "QBBBB$", "Krawtchouk value in signed high and unsigned low halves.", "q,n,j,x", "q: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "j: unsigned integer, dimensionless.", "x: unsigned integer, dimensionless.", "", "", "")
UDF(macwilliams, MACWILLIAMS, uzuv_Vbp1, uzuv, "QBBBQ$", "Dual weight distribution; writes n+1 counts and zeros remaining capacity.", "q,n,k,a", "q: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "k: unsigned integer, dimensionless.", "a: row-major integer cells, dimensionless.", "", "", "")
UDF(ntt, NTT, uup_N, uup, "QBBQ$", "Number-theoretic transform of data over GF(field) with a root of unity of order len(data); out holds the transform.", "field,root,data", "field: unsigned integer, dimensionless.", "root: unsigned integer, dimensionless.", "data: row-major integer cells, dimensionless.", "", "", "", "")
UDF(intt, INTT, uup_N, uup, "QBBQ$", "Inverse number-theoretic transform of data over GF(field); give the same root as for the forward transform.", "field,root,data", "field: unsigned integer, dimensionless.", "root: unsigned integer, dimensionless.", "data: row-major integer cells, dimensionless.", "", "", "", "")
UDF(convolve_mod, CONVOLVE_MOD, upp_N, upp, "QBQQ$", "Exact product of two polynomials over GF(field) by the transform; out holds len(a)+len(b)-1 coefficients.", "field,a,b", "field: unsigned integer, dimensionless.", "a: row-major integer cells, dimensionless.", "b: row-major integer cells, dimensionless.", "", "", "", "")
UDF(ntt_root, NTT_ROOT, uz_u, uz, "QBB$", "Root of unity of order n for the transform over GF(field); out is a field element.", "field,n", "field: unsigned integer, dimensionless.", "n: unsigned integer, dimensionless.", "", "", "", "", "")
UDF(convolve_cyclic_mod, CONVOLVE_CYCLIC_MOD, upp_N, upp, "QBQQ$", "Cyclic convolution of two equal-length power-of-two lists over GF(field); the powers that pass the end wrap round to the start.", "field,a,b", "field: unsigned integer, dimensionless.", "a: row-major integer cells, dimensionless.", "b: row-major integer cells, dimensionless.", "", "", "", "")
UDF(gf2m_add, GF2M_ADD, g, g, "QBBBB$", "Sum of two symbols of GF(2^m); out is a symbol.", "m,poly,a,b", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "a: symbol, unsigned integer below 2^16.", "b: symbol, unsigned integer below 2^16.", "", "", "")
UDF(gf2m_mul, GF2M_MUL, g, g, "QBBBB$", "Product of two symbols of GF(2^m); out is a symbol.", "m,poly,a,b", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "a: symbol, unsigned integer below 2^16.", "b: symbol, unsigned integer below 2^16.", "", "", "")
UDF(gf2m_pow, GF2M_POW, g, g, "QBBBB$", "Power a^e in GF(2^m); out is a symbol.", "m,poly,a,e", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "a: symbol, unsigned integer below 2^16.", "e: 64-bit exponent as raw double bits.", "", "", "")
UDF(gf2m_inv, GF2M_INV, g, g, "QBBB$", "Inverse of a non-zero symbol of GF(2^m); out is a symbol.", "m,poly,a", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "a: symbol, unsigned integer below 2^16.", "", "", "", "")
UDF(gf2m_fill_tables, GF2M_FILL_TABLES, g, g, "QBB$", "Exponent table then logarithm table of GF(2^m), 2^m entries each (m up to 8).", "m,poly", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "", "", "", "", "")
UDF(gf2m_mul_tables, GF2M_MUL_TABLES, g, g, "QBBQQBB$", "Product of two symbols by the tables of gf2m_fill_tables; out is a symbol.", "m,poly,exp,log,a,b", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "exp: row-major exponent table of gf2m_fill_tables.", "log: row-major logarithm table of gf2m_fill_tables.", "a: symbol, unsigned integer below 2^16.", "b: symbol, unsigned integer below 2^16.", "")
UDF(rs2m_generator, RS2M_GENERATOR, g, g, "QBBBB$", "Generator polynomial of a Reed-Solomon code over GF(2^m), lowest power first.", "m,poly,parity,first_root", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "parity: n-k, number of parity symbols.", "first_root: exponent of the first root of the generator.", "", "", "")
UDF(rs2m_encode, RS2M_ENCODE, g, g, "QBBBBBQ$", "Systematic Reed-Solomon encoding over GF(2^m); out is n symbols, parity first.", "m,poly,n,k,first_root,message", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "n: code length in symbols.", "k: message length in symbols.", "first_root: exponent of the first root of the generator.", "message: row-major symbols, k cells.", "")
UDF(rs2m_syndromes, RS2M_SYNDROMES, g, g, "QBBBBBQ$", "The n-k syndromes of a word over GF(2^m).", "m,poly,n,k,first_root,word", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "n: code length in symbols.", "k: message length in symbols.", "first_root: exponent of the first root of the generator.", "word: row-major symbols, n cells.", "")
UDF(rs2m_decode, RS2M_DECODE, g, g, "QBBBBBQQ$", "Reed-Solomon decoding over GF(2^m) with erasures; the first cell of out counts corrected symbols, then n symbols.", "m,poly,n,k,first_root,word,erasures", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "n: code length in symbols.", "k: message length in symbols.", "first_root: exponent of the first root of the generator.", "word: row-major symbols, n cells.", "erasures: row-major zero-based symbol positions; blank cells are ignored.")
UDF(rs2m_encode_bytes, RS2M_ENCODE_BYTES, g, g, "QBBBBBQ$", "Systematic Reed-Solomon encoding over GF(2^8) on bytes; out is n bytes, parity first.", "m,poly,n,k,first_root,message", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "n: code length in symbols.", "k: message length in symbols.", "first_root: exponent of the first root of the generator.", "message: row-major bytes, k cells (m = 8).", "")
UDF(rs2m_syndromes_bytes, RS2M_SYNDROMES_BYTES, g, g, "QBBBBBQ$", "The n-k syndromes of a byte word over GF(2^8).", "m,poly,n,k,first_root,word", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "n: code length in symbols.", "k: message length in symbols.", "first_root: exponent of the first root of the generator.", "word: row-major bytes, n cells (m = 8).", "")
UDF(rs2m_decode_bytes, RS2M_DECODE_BYTES, g, g, "QBBBBBQQ$", "Reed-Solomon decoding on bytes over GF(2^8) with erasures; the first cell of out counts corrected symbols, then n bytes.", "m,poly,n,k,first_root,word,erasures", "m: field degree, unsigned integer (2^m symbols).", "poly: field polynomial as bits, unsigned integer.", "n: code length in symbols.", "k: message length in symbols.", "first_root: exponent of the first root of the generator.", "word: row-major bytes, n cells (m = 8).", "erasures: row-major zero-based symbol positions; blank cells are ignored.")
#endif
