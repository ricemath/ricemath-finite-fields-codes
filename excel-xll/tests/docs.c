/* Given the XLL document, exported UDF calls must equal its example and table. */
static const char docs_marker[] = "<!-- expected output of the XLL harness example -->";
static const char *const docs_formulas[] = {
    "=FFCODES.IS_PRIME(97)", "=FFCODES.BCH_DIMENSION(4,19,1)",
    "=FFCODES.RM_DIMENSION(1,3)", "=FFCODES.IS_PRIME(-1)"
};

static unsigned docs_example(HMODULE library, char output[4][256]) {
    const double prime_args[] = {97};
    const double bch_args[] = {4, 19, 1};
    const double rm_args[] = {1, 3};
    const double error_args[] = {-1};
    const char *const names[] = {"is_prime", "bch_dimension", "rm_dimension", "is_prime"};
    const double *const args[] = {prime_args, bch_args, rm_args, error_args};
    const size_t lengths[] = {1, 3, 2, 1};
    for (size_t i = 0; i < 4; ++i) {
        const XLOPER12 *value = invoke(library, names[i], args[i], lengths[i]);
        if (value == NULL) { return 1; }
        int written = 0;
        if (i == 3 && value->xltype == xltypeErr && value->val.err == xlerrNum) {
            written = snprintf(output[i], 256, "%s | #NUM!\n", docs_formulas[i]);
        } else if (i < 3 && value->xltype == xltypeNum) {
            written = snprintf(output[i], 256, "%s | %.12g\n", docs_formulas[i], value->val.num);
        } else { return 1; }
        if (written < 0 || written >= 256) { return 1; }
        fputs(output[i], stdout);
    }
    return 0;
}

/* Given a changed example line, comparison reports the first differing line. */
static unsigned docs_compare(const char *block, const char output[4][256]) {
    for (size_t i = 0; i < 4; ++i) {
        const char *line = output[i];
        size_t length = strlen(line);
        if (strncmp(block, line, length) != 0) {
            size_t found = strcspn(block, "\n");
            if (found > 255) { found = 255; }
            printf("XLL document example line %u differs:\nexpected: %sfound: %.*s\n",
                   (unsigned)i + 1, line, (int)found, block);
            return 1;
        }
        block += length;
    }
    if (strncmp(block, "```\n", 4) != 0) {
        puts("XLL document example line 5 differs: expected closing fence");
        return 1;
    }
    return 0;
}

static unsigned docs_functions(const char *document) {
    unsigned bad = 0;
    size_t count = sizeof(rows) / sizeof(rows[0]);
    for (size_t i = 0; i < count; ++i) {
        char prefix[128];
        (void)snprintf(prefix, sizeof(prefix), "\n| `%s` |", rows[i].name);
        const char *found = strstr(document, prefix);
        if (found == NULL || strstr(found + strlen(prefix), prefix) != NULL) {
            printf("XLL document: expected one function row for %s\n", rows[i].name);
            ++bad;
        }
    }
    size_t listed = 0;
    const char *next = document;
    while ((next = strstr(next, "\n| `FFCODES.")) != NULL) { ++listed; ++next; }
    if (listed != count) { puts("XLL document: function table count differs"); ++bad; }
    return bad;
}

static unsigned docs_sections(const char *document) {
    const char *const required[] = {
        "## Status", "64-bit Excel for Windows only", "not signed", "not published",
        "## Which route", "## Functions", "## Errors", "#NUM!", "#VALUE!",
        "## Build", "## Install and unblock", "Owner steps", "never signed", "D55",
        "Properties", "Unblock", "SmartScreen", "## The declarations",
        "no Microsoft SDK file", "## Lint and tests", "## Example"
    };
    unsigned bad = 0;
    for (size_t i = 0; i < sizeof(required) / sizeof(required[0]); ++i) {
        if (strstr(document, required[i]) == NULL) {
            printf("XLL document: missing %s\n", required[i]); ++bad;
        }
    }
    if (strstr(document, "TODO") != NULL) { puts("XLL document: unfinished text"); ++bad; }
    return bad;
}

static unsigned docs_check(HMODULE library) {
    char output[4][256] = {{0}};
    if (docs_example(library, output) != 0) { puts("XLL document: example call failed"); return 1; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { puts("XLL document: missing docs/excel-xll.md"); return 1; }
    static char document[65536];
    size_t length = fread(document, 1, sizeof(document) - 1, file);
    int read_error = ferror(file);
    int close_error = fclose(file);
    if (read_error != 0 || close_error != 0 || length == sizeof(document) - 1) {
        puts("XLL document: unreadable or too large"); return 1;
    }
    document[length] = '\0';
    unsigned bad = docs_functions(document) + docs_sections(document);
    const char *marker = strstr(document, docs_marker);
    if (marker == NULL || strstr(marker + strlen(docs_marker), docs_marker) != NULL) {
        puts("XLL document: expected one example marker"); return bad + 1;
    }
    const char *block = marker + strlen(docs_marker);
    if (strncmp(block, "\n```text\n", 9) != 0) {
        puts("XLL document: missing text fence after example marker"); return bad + 1;
    }
    bad += docs_compare(block + 9, (const char (*)[256])output);
    printf("XLL document: %u failures\n", bad);
    return bad;
}
