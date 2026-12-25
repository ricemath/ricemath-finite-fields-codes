/* UDFs for GF(2^m) and Reed-Solomon over GF(2^m): the C functions gf2m_* and rs2m_*.
   Symbols are plain numbers below 2^16 (below 2^8 for the byte forms); lists are row-major cells.
   An invalid input gives #NUM!, other C errors give #VALUE!, as for the other UDFs. */
#define WRAP_g(name)
#define GF_DECL(signature) __declspec(dllexport) XLOPER12 *WINAPI signature; XLOPER12 *WINAPI signature
#define GF_CAP 512u
static int gf_field(double m, double poly, size_t *mv, uint32_t *pv) {
    uint64_t a = 0; uint64_t b = 0;
    if (!(integer(m, 4294967296.0, &a) && integer(poly, 4294967296.0, &b))) { return 0; }
    *mv = (size_t)a; *pv = (uint32_t)b; return 1;
}
static int gf_symbol(double value, uint16_t *out) {
    uint64_t v = 0; if (!integer(value, 65536.0, &v)) { return 0; } *out = (uint16_t)v; return 1;
}
static int gf_size(double value, size_t *out) {
    uint64_t v = 0; if (!integer(value, 4294967296.0, &v)) { return 0; } *out = (size_t)v; return 1;
}
/* A list of symbols below `limit`: 16-bit cells, or bytes when `bytes` is not NULL. */
static int gf_list(XLOPER12 *input, uint16_t *symbols, uint8_t *bytes, size_t *len, uint32_t limit) {
    uint32_t cells_in[GF_CAP] = {0}; size_t n = 0;
    if (!slice(input, cells_in, &n, 'p')) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        if (cells_in[i] >= limit) { return 0; }
        if (bytes != NULL) { bytes[i] = (uint8_t)cells_in[i]; } else { symbols[i] = (uint16_t)cells_in[i]; }
    }
    *len = n; return 1;
}
static XLOPER12 *gf_emit16(const uint16_t *values, size_t n, size_t skip) {
    double data[GF_CAP + 1] = {0}; size_t count = 0;
    if (skip == 1) { data[count++] = (double)values[0]; values += 1; n -= 1; }
    for (size_t i = 0; i < n && count < GF_CAP; ++i) { data[count++] = (double)values[i]; }
    return emit_values(0, data, count);
}
GF_DECL(xll_gf2m_add(double m, double poly, double a, double b)) {
    size_t mv = 0; uint32_t pv = 0; uint16_t av = 0; uint16_t bv = 0; uint16_t out = 0;
    if (!(gf_field(m, poly, &mv, &pv) && gf_symbol(a, &av) && gf_symbol(b, &bv))) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_gf2m_add(mv, pv, av, bv, &out, NULL); return finish(code, (double)out);
}
GF_DECL(xll_gf2m_mul(double m, double poly, double a, double b)) {
    size_t mv = 0; uint32_t pv = 0; uint16_t av = 0; uint16_t bv = 0; uint16_t out = 0;
    if (!(gf_field(m, poly, &mv, &pv) && gf_symbol(a, &av) && gf_symbol(b, &bv))) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_gf2m_mul(mv, pv, av, bv, &out, NULL); return finish(code, (double)out);
}
GF_DECL(xll_gf2m_pow(double m, double poly, double a, double e)) {
    size_t mv = 0; uint32_t pv = 0; uint16_t av = 0; uint16_t out = 0;
    if (!(gf_field(m, poly, &mv, &pv) && gf_symbol(a, &av))) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_gf2m_pow(mv, pv, av, word(e), &out, NULL); return finish(code, (double)out);
}
GF_DECL(xll_gf2m_inv(double m, double poly, double a)) {
    size_t mv = 0; uint32_t pv = 0; uint16_t av = 0; uint16_t out = 0;
    if (!(gf_field(m, poly, &mv, &pv) && gf_symbol(a, &av))) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_gf2m_inv(mv, pv, av, &out, NULL); return finish(code, (double)out);
}
/* The exponent table, then the logarithm table, 2^m entries each; m up to 8 fits. */
GF_DECL(xll_gf2m_fill_tables(double m, double poly)) {
    size_t mv = 0; uint32_t pv = 0; uint16_t exp_table[256] = {0}; uint16_t log_table[256] = {0};
    if (!gf_field(m, poly, &mv, &pv)) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_gf2m_fill_tables(mv, pv, exp_table, 256, log_table, 256, NULL);
    if (code != 0) { return finish(code, 0); }
    double data[GF_CAP] = {0}; size_t size = (size_t)1 << mv, count = 0;
    for (size_t i = 0; i < size; ++i) { data[count++] = (double)exp_table[i]; }
    for (size_t i = 0; i < size; ++i) { data[count++] = (double)log_table[i]; }
    return emit_values(0, data, count);
}
GF_DECL(xll_gf2m_mul_tables(double m, double poly, XLOPER12 *exp_cells, XLOPER12 *log_cells, double a, double b)) {
    size_t mv = 0; uint32_t pv = 0; uint16_t exp_table[GF_CAP] = {0}; uint16_t log_table[GF_CAP] = {0};
    size_t exp_len = 0; size_t log_len = 0; uint16_t av = 0; uint16_t bv = 0; uint16_t out = 0;
    if (!(gf_field(m, poly, &mv, &pv) && gf_list(exp_cells, exp_table, NULL, &exp_len, 65536) &&
          gf_list(log_cells, log_table, NULL, &log_len, 65536) && gf_symbol(a, &av) && gf_symbol(b, &bv))) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_gf2m_mul_tables(mv, pv, exp_table, exp_len, log_table, log_len, av, bv, &out, NULL);
    return finish(code, (double)out);
}
GF_DECL(xll_rs2m_generator(double m, double poly, double parity, double first_root)) {
    size_t mv = 0; uint32_t pv = 0; size_t parity_v = 0; size_t root = 0; uint16_t out[GF_CAP] = {0}; size_t written = 0;
    if (!(gf_field(m, poly, &mv, &pv) && gf_size(parity, &parity_v) && gf_size(first_root, &root))) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_rs2m_generator(mv, pv, parity_v, root, out, GF_CAP, &written, NULL);
    if (code != 0) { return finish(code, 0); }
    return gf_emit16(out, written < GF_CAP ? written : GF_CAP, 0);
}
GF_DECL(xll_rs2m_encode(double m, double poly, double n, double k, double first_root, XLOPER12 *message)) {
    size_t mv = 0; uint32_t pv = 0; size_t nv = 0; size_t kv = 0; size_t root = 0; uint16_t in[GF_CAP] = {0}; size_t in_len = 0;
    uint16_t out[GF_CAP] = {0}; uint16_t scratch[2 * GF_CAP + 1] = {0};
    if (!(gf_field(m, poly, &mv, &pv) && gf_size(n, &nv) && gf_size(k, &kv) && gf_size(first_root, &root) &&
          gf_list(message, in, NULL, &in_len, 65536))) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_rs2m_encode(mv, pv, nv, kv, root, in, in_len, out, GF_CAP, scratch, 2 * GF_CAP + 1, NULL);
    if (code != 0) { return finish(code, 0); }
    return gf_emit16(out, nv < GF_CAP ? nv : GF_CAP, 0);
}
GF_DECL(xll_rs2m_syndromes(double m, double poly, double n, double k, double first_root, XLOPER12 *word_cells)) {
    size_t mv = 0; uint32_t pv = 0; size_t nv = 0; size_t kv = 0; size_t root = 0; uint16_t in[GF_CAP] = {0}; size_t in_len = 0;
    uint16_t out[GF_CAP] = {0};
    if (!(gf_field(m, poly, &mv, &pv) && gf_size(n, &nv) && gf_size(k, &kv) && gf_size(first_root, &root) &&
          gf_list(word_cells, in, NULL, &in_len, 65536))) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_rs2m_syndromes(mv, pv, nv, kv, root, in, in_len, out, GF_CAP, NULL);
    if (code != 0) { return finish(code, 0); }
    return gf_emit16(out, nv > kv && nv - kv < GF_CAP ? nv - kv : 0, 0);
}
/* The first cell is the count of corrected symbols, then the n symbols of the codeword. */
GF_DECL(xll_rs2m_decode(double m, double poly, double n, double k, double first_root, XLOPER12 *word_cells, XLOPER12 *erasure_cells)) {
    size_t mv = 0; uint32_t pv = 0; size_t nv = 0; size_t kv = 0; size_t root = 0; uint16_t in[GF_CAP] = {0}; size_t in_len = 0;
    size_t erasures[GF_CAP] = {0}; size_t erasure_len = 0; uint16_t out[GF_CAP + 1] = {0}; uint16_t scratch[8 * (GF_CAP + 1)] = {0}; size_t errors = 0;
    if (!(gf_field(m, poly, &mv, &pv) && gf_size(n, &nv) && gf_size(k, &kv) && gf_size(first_root, &root) &&
          gf_list(word_cells, in, NULL, &in_len, 65536) && slice(erasure_cells, erasures, &erasure_len, 'e'))) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_rs2m_decode(mv, pv, nv, kv, root, in, in_len, erasures, erasure_len, out + 1, GF_CAP, scratch, 8 * (GF_CAP + 1), &errors, NULL);
    if (code != 0) { return finish(code, 0); }
    out[0] = (uint16_t)(errors < 65535 ? errors : 65535);
    return gf_emit16(out, 1 + (nv < GF_CAP ? nv : GF_CAP), 0);
}
GF_DECL(xll_rs2m_encode_bytes(double m, double poly, double n, double k, double first_root, XLOPER12 *message)) {
    size_t mv = 0; uint32_t pv = 0; size_t nv = 0; size_t kv = 0; size_t root = 0; uint8_t in[GF_CAP] = {0}; size_t in_len = 0;
    uint8_t out[GF_CAP] = {0}; uint16_t scratch[2 * GF_CAP + 1] = {0};
    if (!(gf_field(m, poly, &mv, &pv) && gf_size(n, &nv) && gf_size(k, &kv) && gf_size(first_root, &root) &&
          gf_list(message, NULL, in, &in_len, 256))) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_rs2m_encode_bytes(mv, pv, nv, kv, root, in, in_len, out, GF_CAP, scratch, 2 * GF_CAP + 1, NULL);
    if (code != 0) { return finish(code, 0); }
    double data[GF_CAP] = {0}; size_t count = 0;
    for (size_t i = 0; i < nv && i < GF_CAP; ++i) { data[count++] = (double)out[i]; }
    return emit_values(0, data, count);
}
GF_DECL(xll_rs2m_syndromes_bytes(double m, double poly, double n, double k, double first_root, XLOPER12 *word_cells)) {
    size_t mv = 0; uint32_t pv = 0; size_t nv = 0; size_t kv = 0; size_t root = 0; uint8_t in[GF_CAP] = {0}; size_t in_len = 0;
    uint16_t out[GF_CAP] = {0};
    if (!(gf_field(m, poly, &mv, &pv) && gf_size(n, &nv) && gf_size(k, &kv) && gf_size(first_root, &root) &&
          gf_list(word_cells, NULL, in, &in_len, 256))) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_rs2m_syndromes_bytes(mv, pv, nv, kv, root, in, in_len, out, GF_CAP, NULL);
    if (code != 0) { return finish(code, 0); }
    return gf_emit16(out, nv > kv && nv - kv < GF_CAP ? nv - kv : 0, 0);
}
GF_DECL(xll_rs2m_decode_bytes(double m, double poly, double n, double k, double first_root, XLOPER12 *word_cells, XLOPER12 *erasure_cells)) {
    size_t mv = 0; uint32_t pv = 0; size_t nv = 0; size_t kv = 0; size_t root = 0; uint8_t in[GF_CAP] = {0}; size_t in_len = 0;
    size_t erasures[GF_CAP] = {0}; size_t erasure_len = 0; uint8_t out[GF_CAP] = {0}; uint16_t scratch[8 * (GF_CAP + 1)] = {0}; size_t errors = 0;
    if (!(gf_field(m, poly, &mv, &pv) && gf_size(n, &nv) && gf_size(k, &kv) && gf_size(first_root, &root) &&
          gf_list(word_cells, NULL, in, &in_len, 256) && slice(erasure_cells, erasures, &erasure_len, 'e'))) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_rs2m_decode_bytes(mv, pv, nv, kv, root, in, in_len, erasures, erasure_len, out, GF_CAP, scratch, 8 * (GF_CAP + 1), &errors, NULL);
    if (code != 0) { return finish(code, 0); }
    double data[GF_CAP + 1] = {0}; size_t count = 0; data[count++] = (double)errors;
    for (size_t i = 0; i < nv && i < GF_CAP; ++i) { data[count++] = (double)out[i]; }
    return emit_values(0, data, count);
}
