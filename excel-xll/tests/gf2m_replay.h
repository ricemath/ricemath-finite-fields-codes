/* Given the rows of tests/data/rs_gf2m.tsv, the GF(2^m) and Reed-Solomon UDFs give the listed result or an error. */
#define GFR_CAP 512u
typedef XLOPER12 *(WINAPI *GfFn4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *GfFn3)(double, double, double);
typedef XLOPER12 *(WINAPI *GfFn2)(double, double);
typedef XLOPER12 *(WINAPI *GfFn6)(double, double, double, double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *GfFn7)(double, double, double, double, double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *GfFnT)(double, double, XLOPER12 *, XLOPER12 *, double, double);
struct GfRange { XLOPER12 cells[GFR_CAP]; XLOPER12 array; };
struct GfFns {
    GfFn4 add; GfFn4 mul; GfFn4 pow; GfFn4 generator; GfFn3 inv; GfFn2 fill; GfFnT mul_tables;
    GfFn6 encode; GfFn6 syndromes; GfFn6 encode_bytes; GfFn6 syndromes_bytes; GfFn7 decode; GfFn7 decode_bytes;
};
struct GfCode { double m; double poly; double n; double k; double first_root; };
static void gfr_range(struct GfRange *range, const uint32_t *values, size_t n) {
    for (size_t i = 0; i < n; ++i) { range->cells[i].xltype = xltypeNum; range->cells[i].val.num = (double)values[i]; }
    range->array.xltype = xltypeMulti; range->array.val.array.lparray = range->cells;
    range->array.val.array.rows = 1; range->array.val.array.columns = (int32_t)n;
}
static size_t gfr_list(const char *text, uint32_t *out) {
    size_t n = 0;
    if (strcmp(text, "-") == 0) { return 0; }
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
static unsigned gfr_miss(int same) { return same ? 0U : 1U; }
static unsigned gfr_fail(const XLOPER12 *got) { return got != NULL && got->xltype == xltypeErr ? 0U : 1U; }
static FARPROC gfr_address(HMODULE library, const char *name) {
    char full[128];
    (void)snprintf(full, sizeof(full), "xll_%s", name);
    FARPROC address = GetProcAddress(library, full);
    if (address == NULL) { printf("Missing UDF %s\n", name); }
    return address;
}
#define GFR_LOADER(type) static type gfr_load_##type(HMODULE library, const char *name) { \
    FARPROC address = gfr_address(library, name); type function = NULL; \
    memcpy((void *)&function, (const void *)&address, sizeof(function)); return function; }
GFR_LOADER(GfFn4)
GFR_LOADER(GfFn3)
GFR_LOADER(GfFn2)
GFR_LOADER(GfFn6)
GFR_LOADER(GfFn7)
GFR_LOADER(GfFnT)
static int gfr_load(HMODULE library, struct GfFns *f) {
    f->add = gfr_load_GfFn4(library, "gf2m_add"); f->mul = gfr_load_GfFn4(library, "gf2m_mul");
    f->pow = gfr_load_GfFn4(library, "gf2m_pow"); f->generator = gfr_load_GfFn4(library, "rs2m_generator");
    f->inv = gfr_load_GfFn3(library, "gf2m_inv"); f->fill = gfr_load_GfFn2(library, "gf2m_fill_tables");
    f->mul_tables = gfr_load_GfFnT(library, "gf2m_mul_tables");
    f->encode = gfr_load_GfFn6(library, "rs2m_encode"); f->syndromes = gfr_load_GfFn6(library, "rs2m_syndromes");
    f->encode_bytes = gfr_load_GfFn6(library, "rs2m_encode_bytes");
    f->syndromes_bytes = gfr_load_GfFn6(library, "rs2m_syndromes_bytes");
    f->decode = gfr_load_GfFn7(library, "rs2m_decode"); f->decode_bytes = gfr_load_GfFn7(library, "rs2m_decode_bytes");
    return f->add != NULL && f->mul != NULL && f->pow != NULL && f->generator != NULL && f->inv != NULL &&
        f->fill != NULL && f->mul_tables != NULL && f->encode != NULL && f->syndromes != NULL &&
        f->encode_bytes != NULL && f->syndromes_bytes != NULL && f->decode != NULL && f->decode_bytes != NULL;
}
static double gfr_raw(double value) {
    uint64_t bits = (uint64_t)value; double raw = 0;
    memcpy(&raw, &bits, sizeof(raw)); return raw;
}
/* mul, inv and pow rows (columns: kind m poly first_root n k a b out). */
static unsigned gfr_field_row(const struct GfFns *f, char **c) {
    double m = strtod(c[1], NULL);
    double poly = strtod(c[2], NULL);
    double x = strtod(c[6], NULL);
    double y = strcmp(c[7], "-") == 0 ? 0 : strtod(c[7], NULL);
    const uint32_t want[1] = {(uint32_t)strtoul(c[8], NULL, 10)};
    unsigned bad = 0;
    if (strcmp(c[0], "mul") == 0) {
        const uint32_t sum[1] = {(uint32_t)x ^ (uint32_t)y};
        bad += gfr_miss(gfr_same(f->mul(m, poly, x, y), want, 1, 0));
        bad += gfr_miss(gfr_same(f->add(m, poly, x, y), sum, 1, 0));
    } else if (strcmp(c[0], "inv") == 0) {
        bad += gfr_miss(gfr_same(f->inv(m, poly, x), want, 1, 0));
    } else {
        bad += gfr_miss(gfr_same(f->pow(m, poly, x, gfr_raw(y)), want, 1, 0));
    }
    return bad;
}
/* gen, enc and syn rows; the byte forms run when m is 8. */
static unsigned gfr_code_row(const struct GfFns *f, char **c) {
    static struct GfRange word;
    static uint32_t cells[GFR_CAP];
    static uint32_t want[GFR_CAP];
    struct GfCode p = {strtod(c[1], NULL), strtod(c[2], NULL), strtod(c[4], NULL), strtod(c[5], NULL), strtod(c[3], NULL)};
    size_t nw = gfr_list(c[8], want);
    gfr_range(&word, cells, gfr_list(c[6], cells));
    unsigned bad = 0;
    if (strcmp(c[0], "gen") == 0) { return gfr_miss(gfr_same(f->generator(p.m, p.poly, p.n - p.k, p.first_root), want, nw, 0)); }
    int is_enc = strcmp(c[0], "enc") == 0;
    GfFn6 plain = is_enc ? f->encode : f->syndromes;
    GfFn6 bytes = is_enc ? f->encode_bytes : f->syndromes_bytes;
    bad += gfr_miss(gfr_same(plain(p.m, p.poly, p.n, p.k, p.first_root, &word.array), want, nw, 0));
    if (p.m == 8) { bad += gfr_miss(gfr_same(bytes(p.m, p.poly, p.n, p.k, p.first_root, &word.array), want, nw, 0)); }
    return bad;
}
/* dec rows: the list of erasures is c[7]; a blank cell stands for none; FAIL is an error cell. */
static unsigned gfr_decode_row(const struct GfFns *f, char **c) {
    static struct GfRange word;
    static struct GfRange erasures;
    static uint32_t cells[GFR_CAP];
    static uint32_t gaps[GFR_CAP];
    static uint32_t want[GFR_CAP];
    struct GfCode p = {strtod(c[1], NULL), strtod(c[2], NULL), strtod(c[4], NULL), strtod(c[5], NULL), strtod(c[3], NULL)};
    size_t nw = gfr_list(c[8], want);
    size_t ne = gfr_list(c[7], gaps);
    gfr_range(&word, cells, gfr_list(c[6], cells));
    gfr_range(&erasures, gaps, ne);
    if (ne == 0) { erasures.cells[0].xltype = xltypeNil; erasures.array.val.array.columns = 1; }
    const XLOPER12 *plain = f->decode(p.m, p.poly, p.n, p.k, p.first_root, &word.array, &erasures.array);
    const XLOPER12 *bytes = p.m == 8 ? f->decode_bytes(p.m, p.poly, p.n, p.k, p.first_root, &word.array, &erasures.array) : NULL;
    if (strcmp(c[8], "FAIL") == 0) { return gfr_fail(plain) + (p.m == 8 ? gfr_fail(bytes) : 0U); }
    return gfr_miss(gfr_same(plain, want, nw, 1)) + (p.m == 8 ? gfr_miss(gfr_same(bytes, want, nw, 1)) : 0U);
}
static unsigned gfr_row(const struct GfFns *f, char **c) {
    const char *kind = c[0];
    if (strcmp(kind, "mul") == 0 || strcmp(kind, "inv") == 0 || strcmp(kind, "pow") == 0) { return gfr_field_row(f, c); }
    if (strcmp(kind, "dec") == 0) { return gfr_decode_row(f, c); }
    if (strcmp(kind, "prim") == 0) { return 0; }
    return gfr_code_row(f, c);
}
/* Given an invalid input, each UDF gives an error cell. */
static unsigned gfr_invalid(const struct GfFns *f) {
    static struct GfRange r;
    const uint32_t three[] = {1, 2, 3};
    gfr_range(&r, three, 3);
    unsigned bad = 0;
    bad += gfr_fail(f->add(99, 7, 1, 1)); bad += gfr_fail(f->mul(2, 7, 1.5, 1));
    bad += gfr_fail(f->pow(2, 7, 70000, 0)); bad += gfr_fail(f->inv(2, 7, 0));
    bad += gfr_fail(f->fill(99, 7)); bad += gfr_fail(f->mul_tables(2, 7, &r.array, &r.array, 1, 1));
    bad += gfr_fail(f->generator(99, 7, 2, 0)); bad += gfr_fail(f->encode(99, 7, 3, 1, 0, &r.array));
    bad += gfr_fail(f->syndromes(99, 7, 3, 1, 0, &r.array)); bad += gfr_fail(f->decode(99, 7, 3, 1, 0, &r.array, &r.array));
    bad += gfr_fail(f->encode_bytes(99, 7, 3, 1, 0, &r.array)); bad += gfr_fail(f->syndromes_bytes(99, 7, 3, 1, 0, &r.array));
    bad += gfr_fail(f->decode_bytes(99, 7, 3, 1, 0, &r.array, &r.array));
    return bad;
}
/* Given the tables of gf2m_fill_tables, gf2m_mul_tables equals gf2m_mul. */
static unsigned gfr_tables(const struct GfFns *f) {
    static struct GfRange exp_range;
    static struct GfRange log_range;
    uint32_t table[GFR_CAP] = {0};
    unsigned bad = 0;
    const XLOPER12 *got = f->fill(8, 285);
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.columns != 512) { return 1; }
    for (size_t i = 0; i < 512; ++i) { table[i] = (uint32_t)got->val.array.lparray[i].val.num; }
    gfr_range(&exp_range, table, 256);
    gfr_range(&log_range, table + 256, 256);
    for (unsigned x = 0; x < 256; x += 37) {
        for (unsigned y = 0; y < 256; y += 29) {
            const XLOPER12 *product = f->mul(8, 285, (double)x, (double)y);
            if (product == NULL || product->xltype != xltypeNum) { return 1; }
            const uint32_t want[1] = {(uint32_t)product->val.num};
            bad += gfr_miss(gfr_same(f->mul_tables(8, 285, &exp_range.array, &log_range.array, (double)x, (double)y), want, 1, 0));
        }
    }
    return bad;
}
static unsigned gf2m_replay(HMODULE library, const char *path) {
    struct GfFns f;
    if (!gfr_load(library, &f)) { return 1; }
    FILE *file = fopen(path, "r");
    if (file == NULL) { printf("XLL gf2m replay: missing %s\n", path); return 1; }
    static char line[32768];
    unsigned bad = gfr_invalid(&f) + gfr_tables(&f);
    unsigned row_count = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (line[0] == '#' || strncmp(line, "kind", 4) == 0) { continue; }
        char *c[9] = {0};
        char *next = NULL;
        size_t count = 0;
        for (char *s = strtok_r(line, "\t\r\n", &next); s != NULL && count < 9; s = strtok_r(NULL, "\t\r\n", &next)) { c[count++] = s; }
        if (count != 9) { ++bad; continue; }
        unsigned d = gfr_row(&f, c);
        ++row_count;
        if (d != 0 && bad < 10) { printf("XLL gf2m difference: %s m=%s poly=%s\n", c[0], c[1], c[2]); }
        bad += d;
    }
    if (fclose(file) != 0 || row_count == 0) { ++bad; }
    printf("XLL gf2m replay: %u rows, %u differences\n", row_count, bad);
    return bad;
}
