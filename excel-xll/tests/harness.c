/* Registration and UDF contracts, exercised by a Windows console host. */
#include "xll_abi.h"
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <wchar.h>

static unsigned registrations, failures;
static unsigned seen[44];
static void check(int condition) { if (!condition) { ++failures; } }
static int equals(const XLOPER12 *value, const char *text) {
    size_t len = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL ||
        (size_t)value->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) {
        if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; }
    }
    return 1;
}
struct Registration { const char *procedure; const char *type; const char *name;
    const char *params; const char *help; const char *arg_help[6]; int arity; };
static const struct Registration rows[] = {
#define UDF(name, id, shape, inputs, type, help, params, h1, h2, h3, h4, h5, h6) \
    {("xll_" #name), type, ("FFCODES." #id), params, help, {h1, h2, h3, h4, h5, h6}, (int)(sizeof(type) - 3)},
#include "udf_list.h"
#undef UDF
};
static void registration(int count, XLOPER12 **args) {
    check(equals(args[0], "test")); check(equals(args[6], "ricemath ffcodes"));
    check(args[5]->xltype == xltypeNum && args[5]->val.num == 1);
    unsigned matches = 0;
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        const struct Registration *row = &rows[i];
        if (!equals(args[1], row->procedure)) { continue; }
        ++matches; check(seen[i] == 0); ++seen[i];
        check(equals(args[2], row->type)); check(equals(args[3], row->name));
        check(equals(args[4], row->params)); check(equals(args[9], row->help));
        check(count == 10 + row->arity);
        for (int j = 0; j < row->arity && 10 + j < count; ++j) {
            check(equals(args[10 + j], row->arg_help[j]));
        }
    }
    check(matches == 1);
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR name[] = {4, 't', 'e', 's', 't'};
    if (function == xlGetName && count == 0 && out != NULL) {
        out->xltype = xltypeStr; out->val.str = name; return xlretSuccess;
    }
    if (function == xlFree && count == 1) { return xlretSuccess; }
    if (function == xlCoerce && count == 2 && args != NULL && out != NULL) {
        *out = *args[0]; return xlretSuccess;
    }
    if (function != xlfRegister || args == NULL || out == NULL || count < 11) { return 1; }
    registration(count, args);
    ++registrations; out->xltype = xltypeNum; out->val.num = (double)registrations;
    return xlretSuccess;
}
static FARPROC symbol(HMODULE library, const char *name) {
    FARPROC address = GetProcAddress(library, name); check(address != NULL); return address;
}
static double raw_slot(uint64_t bits) { double value = 0; memcpy(&value, &bits, sizeof(value)); return value; }
static void result(const XLOPER12 *value, double expected) {
    check(value != NULL && value->xltype == xltypeNum && value->val.num == expected);
}
static void invalid(const XLOPER12 *value) {
    check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum);
}
/* Given a rectangular range, row-major coercion matches the C polynomial; malformed cells fail. */
static void slice_cases(HMODULE library) {
    XLOPER12 *(WINAPI *function)(double, XLOPER12 *) = NULL; FARPROC address = symbol(library, "xll_is_irreducible");
    memcpy((void *)&function, (const void *)&address, sizeof(function)); if (function == NULL) { return; }
    XLOPER12 cells[4] = {0}; const uint32_t coefficients[] = {1, 1, 1, 0}; int32_t expected = 0;
    for (size_t i = 0; i < 4; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = (double)coefficients[i]; }
    XLOPER12 array = {0}; array.xltype = xltypeMulti; array.val.array.lparray = cells; array.val.array.rows = 2; array.val.array.columns = 2;
    check(rm_finitefieldscodes_is_irreducible(2, coefficients, 4, &expected, NULL) == 0); result(function(2, &array), (double)expected);
    invalid(function(1.5, &array)); invalid(function(2, NULL)); cells[0].val.num = 0.5; invalid(function(2, &array));
    XLOPER12 bad_cell = {.xltype = xltypeErr}; array.val.array.lparray = &bad_cell; array.val.array.rows = 1; array.val.array.columns = 1; invalid(function(2, &array)); array.val.array.rows = -1; invalid(function(2, &array));
}
#define XLL_REPLAY_IMPLEMENTATION
#include "udf_list.h"
/* The gate compiles a single harness translation unit. */
#define XLL_DOCS_SOURCE "docs.c"
#include XLL_DOCS_SOURCE
#undef XLL_DOCS_SOURCE
int main(int argc, char **argv) {
    if (argc < 3) { return 2; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { return 2; }
    int (WINAPI *open_addin)(void) = NULL;
    FARPROC address = symbol(library, "xlAutoOpen");
    memcpy((void *)&open_addin, (const void *)&address, sizeof(open_addin));
    if (open_addin == NULL || open_addin() != 1) { return 2; }
    check(registrations == 44);
    slice_cases(library); failures += replay(library, argv[2]);
    failures += docs_check(library);
    for (size_t i = 0; i < 44; ++i) { check(seen[i] == 1); }
    XLOPER12 *(WINAPI *prime)(double) = NULL;
    address = symbol(library, "xll_is_prime"); memcpy((void *)&prime, (const void *)&address, sizeof(prime));
    if (prime == NULL) { return 2; }
    uint32_t small = 0;
    check(rm_finitefieldscodes_is_prime(17, &small, NULL) == 0); result(prime(17), (double)small);
    invalid(prime(-1)); invalid(prime(1.5)); invalid(prime(4294967296.0));
    result(prime(0), 0); result(prime(1), 0);
    XLOPER12 *(WINAPI *bch)(double, double, double) = NULL;
    uint64_t large = 0;
    address = symbol(library, "xll_bch_generator"); memcpy((void *)&bch, (const void *)&address, sizeof(bch));
    if (bch == NULL) { return 2; }
    check(rm_finitefieldscodes_bch_generator(4, 19, 1, &large, NULL) == 0);
    result(bch(4, 19, 1), raw_slot(large)); invalid(bch(1, 19, 1)); invalid(bch(4, 19, -1));
    address = symbol(library, "xll_bch_dimension"); memcpy((void *)&bch, (const void *)&address, sizeof(bch));
    if (bch == NULL) { return 2; }
    check(rm_finitefieldscodes_bch_dimension(4, 19, 1, &small, NULL) == 0);
    result(bch(4, 19, 1), (double)small); invalid(bch(1, 19, 1));
    XLOPER12 *(WINAPI *encode)(double, double, double, double) = NULL;
    address = symbol(library, "xll_bch_encode"); memcpy((void *)&encode, (const void *)&address, sizeof(encode));
    if (encode == NULL) { return 2; }
    check(rm_finitefieldscodes_bch_encode(4, 19, 1, 5, &large, NULL) == 0);
    result(encode(4, 19, 1, raw_slot(5)), raw_slot(large)); invalid(encode(1, 19, 1, 5));
    invalid(encode(4, 19, 1, raw_slot(UINT64_MAX)));
    int (WINAPI *close_addin)(void) = NULL;
    address = symbol(library, "xlAutoClose"); memcpy((void *)&close_addin, (const void *)&address, sizeof(close_addin));
    if (close_addin == NULL) { return 2; }
    check(close_addin() == 1);
    check(FreeLibrary(library) != 0);
    printf("XLL: %u registrations, %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
