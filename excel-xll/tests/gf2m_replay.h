/* Given the rows of tests/data/rs_gf2m.tsv, the GF(2^m) and Reed-Solomon UDFs give the listed result or an error. */
#define GFR_CAP 512u
typedef XLOPER12 *(WINAPI *GfFn4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *GfFn3)(double, double, double);
typedef XLOPER12 *(WINAPI *GfFn2)(double, double);
typedef XLOPER12 *(WINAPI *GfFn6)(double, double, double, double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *GfFn7)(double, double, double, double, double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *GfFnT)(double, double, XLOPER12 *, XLOPER12 *, double, double);
struct GfRange { XLOPER12 cells[GFR_CAP]; XLOPER12 array; };
static void gfr_range(struct GfRange *range, const uint32_t *values, size_t n) {
    for (size_t i = 0; i < n; ++i) { range->cells[i].xltype = xltypeNum; range->cells[i].val.num = (double)values[i]; }
    range->array.xltype = xltypeMulti; range->array.val.array.lparray = range->cells;
    range->array.val.array.rows = 1; range->array.val.array.columns = (int32_t)n;
}
static size_t gfr_list(const char *text, uint32_t *out) {
    size_t n = 0; if (strcmp(text, "-") == 0) { return 0; }
    for (const char *p = text; *p != '\0' && n < GFR_CAP; ) {
        char *end = NULL; out[n++] = (uint32_t)strtoul(p, &end, 10); p = *end == ',' ? end + 1 : end;
    }
    return n;
}
/* The result is the wanted list (after `skip` leading cells), or one number. */
static int gfr_same(const XLOPER12 *got, const uint32_t *want, size_t n, size_t skip) {
    if (got == NULL) { return 0; }
    if (got->xltype == xltypeNum) { return skip == 0 && n == 1 && got->val.num == (double)want[0]; }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns < 0 ||
        (size_t)got->val.array.columns != n + skip) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &got->val.array.lparray[skip + i];
        if (cell->xltype != xltypeNum || cell->val.num != (double)want[i]) { return 0; }
    }
    return 1;
}
static int gfr_error(const XLOPER12 *got) { return got != NULL && got->xltype == xltypeErr; }
static void *gfr_symbol(HMODULE library, const char *name) {
    char full[128]; (void)snprintf(full, sizeof(full), "xll_%s", name);
    FARPROC address = GetProcAddress(library, full); void *function = NULL;
    memcpy(&function, (const void *)&address, sizeof(function)); return function;
}
struct GfFns { GfFn4 add, mul, pow, generator; GfFn3 inv; GfFn2 fill; GfFnT mul_tables;
    GfFn6 encode, syndromes, encode_bytes, syndromes_bytes; GfFn7 decode, decode_bytes; };
static int gfr_load(HMODULE library, struct GfFns *f) {
    void *p[13]; const char *const names[13] = {"gf2m_add", "gf2m_mul", "gf2m_pow", "rs2m_generator", "gf2m_inv",
        "gf2m_fill_tables", "gf2m_mul_tables", "rs2m_encode", "rs2m_syndromes", "rs2m_encode_bytes",
        "rs2m_syndromes_bytes", "rs2m_decode", "rs2m_decode_bytes"};
    for (size_t i = 0; i < 13; ++i) { p[i] = gfr_symbol(library, names[i]); if (p[i] == NULL) { printf("Missing UDF %s\n", names[i]); return 0; } }
    memcpy(&f->add, &p[0], sizeof(p[0])); memcpy(&f->mul, &p[1], sizeof(p[0])); memcpy(&f->pow, &p[2], sizeof(p[0]));
    memcpy(&f->generator, &p[3], sizeof(p[0])); memcpy(&f->inv, &p[4], sizeof(p[0])); memcpy(&f->fill, &p[5], sizeof(p[0]));
    memcpy(&f->mul_tables, &p[6], sizeof(p[0])); memcpy(&f->encode, &p[7], sizeof(p[0])); memcpy(&f->syndromes, &p[8], sizeof(p[0]));
    memcpy(&f->encode_bytes, &p[9], sizeof(p[0])); memcpy(&f->syndromes_bytes, &p[10], sizeof(p[0]));
    memcpy(&f->decode, &p[11], sizeof(p[0])); memcpy(&f->decode_bytes, &p[12], sizeof(p[0]));
    return 1;
}
/* One row; returns the number of differences. */
static unsigned gfr_row(const struct GfFns *f, char **c) {
    static struct GfRange a_range, b_range; static uint32_t a[GFR_CAP], b[GFR_CAP], want[GFR_CAP];
    double m = strtod(c[1], NULL), poly = strtod(c[2], NULL), fr = strtod(c[3], NULL), n = strtod(c[4], NULL), k = strtod(c[5], NULL);
    const char *kind = c[0]; int bytes = m == 8; unsigned bad = 0;
    if (strcmp(kind, "mul") == 0 || strcmp(kind, "inv") == 0 || strcmp(kind, "pow") == 0) {
        double x = strtod(c[6], NULL), y = strcmp(c[7], "-") == 0 ? 0 : strtod(c[7], NULL); want[0] = (uint32_t)strtoul(c[8], NULL, 10);
        uint64_t bits = (uint64_t)y; double raw = 0; memcpy(&raw, &bits, sizeof(raw));
        const XLOPER12 *got = kind[0] == 'm' ? f->mul(m, poly, x, y) : kind[0] == 'i' ? f->inv(m, poly, x) : f->pow(m, poly, x, raw);
        if (!gfr_same(got, want, 1, 0)) { ++bad; }
        if (kind[0] == 'm' && !gfr_same(f->add(m, poly, x, y), (const uint32_t[]){(uint32_t)x ^ (uint32_t)y}, 1, 0)) { ++bad; }
        return bad;
    }
    if (strcmp(kind, "prim") == 0) { return 0; }
    size_t na = gfr_list(c[6], a), nb = gfr_list(c[7], b), nw = gfr_list(c[8], want);
    gfr_range(&a_range, a, na); gfr_range(&b_range, b, nb);
    if (strcmp(kind, "gen") == 0) { return gfr_same(f->generator(m, poly, n - k, fr), want, nw, 0) ? 0 : 1; }
    if (strcmp(kind, "enc") == 0) {
        bad += gfr_same(f->encode(m, poly, n, k, fr, &a_range.array), want, nw, 0) ? 0 : 1;
        if (bytes) { bad += gfr_same(f->encode_bytes(m, poly, n, k, fr, &a_range.array), want, nw, 0) ? 0 : 1; }
        return bad;
    }
    if (strcmp(kind, "syn") == 0) {
        bad += gfr_same(f->syndromes(m, poly, n, k, fr, &a_range.array), want, nw, 0) ? 0 : 1;
        if (bytes) { bad += gfr_same(f->syndromes_bytes(m, poly, n, k, fr, &a_range.array), want, nw, 0) ? 0 : 1; }
        return bad;
    }
    /* dec: an empty erasure list is one blank cell. */
    if (nb == 0) { b_range.cells[0].xltype = xltypeNil; b_range.array.val.array.columns = 1; }
    if (strcmp(c[8], "FAIL") == 0) {
        bad += gfr_error(f->decode(m, poly, n, k, fr, &a_range.array, &b_range.array)) ? 0 : 1;
        if (bytes) { bad += gfr_error(f->decode_bytes(m, poly, n, k, fr, &a_range.array, &b_range.array)) ? 0 : 1; }
        return bad;
    }
    bad += gfr_same(f->decode(m, poly, n, k, fr, &a_range.array, &b_range.array), want, nw, 1) ? 0 : 1;
    if (bytes) { bad += gfr_same(f->decode_bytes(m, poly, n, k, fr, &a_range.array, &b_range.array), want, nw, 1) ? 0 : 1; }
    return bad;
}
/* Given an invalid input, each UDF gives an error cell. */
static unsigned gfr_invalid(const struct GfFns *f) {
    static struct GfRange r; const uint32_t one[] = {1, 2, 3}; gfr_range(&r, one, 3); unsigned bad = 0;
    bad += gfr_error(f->add(99, 7, 1, 1)) ? 0 : 1; bad += gfr_error(f->mul(2, 7, 1.5, 1)) ? 0 : 1;
    bad += gfr_error(f->pow(2, 7, 70000, 0)) ? 0 : 1; bad += gfr_error(f->inv(2, 7, 0)) ? 0 : 1;
    bad += gfr_error(f->fill(99, 7)) ? 0 : 1; bad += gfr_error(f->mul_tables(2, 7, &r.array, &r.array, 1, 1)) ? 0 : 1;
    bad += gfr_error(f->generator(99, 7, 2, 0)) ? 0 : 1; bad += gfr_error(f->encode(99, 7, 3, 1, 0, &r.array)) ? 0 : 1;
    bad += gfr_error(f->syndromes(99, 7, 3, 1, 0, &r.array)) ? 0 : 1; bad += gfr_error(f->decode(99, 7, 3, 1, 0, &r.array, &r.array)) ? 0 : 1;
    bad += gfr_error(f->encode_bytes(99, 7, 3, 1, 0, &r.array)) ? 0 : 1; bad += gfr_error(f->syndromes_bytes(99, 7, 3, 1, 0, &r.array)) ? 0 : 1;
    bad += gfr_error(f->decode_bytes(99, 7, 3, 1, 0, &r.array, &r.array)) ? 0 : 1;
    return bad;
}
/* Given the tables of gf2m_fill_tables, gf2m_mul_tables equals gf2m_mul. */
static unsigned gfr_tables(const struct GfFns *f) {
    static struct GfRange e, l; uint32_t t[GFR_CAP] = {0}; unsigned bad = 0;
    const XLOPER12 *got = f->fill(8, 285);
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.columns != 512) { return 1; }
    for (size_t i = 0; i < 512; ++i) { t[i] = (uint32_t)got->val.array.lparray[i].val.num; }
    gfr_range(&e, t, 256); gfr_range(&l, t + 256, 256);
    for (double x = 0; x < 256; x += 37) { for (double y = 0; y < 256; y += 29) {
        uint32_t want = 0; const XLOPER12 *p = f->mul(8, 285, x, y); if (p == NULL || p->xltype != xltypeNum) { return 1; } want = (uint32_t)p->val.num;
        bad += gfr_same(f->mul_tables(8, 285, &e.array, &l.array, x, y), &want, 1, 0) ? 0 : 1; } }
    return bad;
}
static unsigned gf2m_replay(HMODULE library, const char *path) {
    struct GfFns f; if (!gfr_load(library, &f)) { return 1; }
    FILE *file = fopen(path, "r"); if (file == NULL) { printf("XLL gf2m replay: missing %s\n", path); return 1; }
    static char line[32768]; unsigned bad = gfr_invalid(&f) + gfr_tables(&f), row_count = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (line[0] == '#' || strncmp(line, "kind", 4) == 0) { continue; }
        char *c[9] = {0}; char *next = NULL; size_t count = 0;
        for (char *s = strtok_r(line, "\t\r\n", &next); s != NULL && count < 9; s = strtok_r(NULL, "\t\r\n", &next)) { c[count++] = s; }
        if (count != 9) { ++bad; continue; }
        unsigned d = gfr_row(&f, c); ++row_count;
        if (d != 0 && bad < 10) { printf("XLL gf2m difference: %s m=%s poly=%s\n", c[0], c[1], c[2]); }
        bad += d;
    }
    if (fclose(file) != 0 || row_count == 0) { ++bad; }
    printf("XLL gf2m replay: %u row_count, %u differences\n", row_count, bad);
    return bad;
}
