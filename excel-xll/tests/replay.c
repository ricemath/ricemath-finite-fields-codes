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
