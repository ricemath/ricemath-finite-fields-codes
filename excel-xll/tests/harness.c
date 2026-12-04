/* Registration and UDF contracts, exercised by a Windows console host. */
#include "xll_abi.h"
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>
#include <string.h>

static unsigned registrations, failures;
static unsigned seen[4];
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
    check(equals(args[0], "test")); check(equals(args[6], "ricemath ffcodes"));
    unsigned row = 0;
#define UDF(name_, id, shape, help, params, h1, h2, h3, h4) \
    if (equals(args[1], "xll_" #name_)) { \
        check(seen[row] == 0); ++seen[row]; \
        check(equals(args[2], XLL_TYPE_##shape)); check(equals(args[3], "FFCODES." #id)); \
        check(equals(args[4], params)); check(equals(args[9], help)); \
        check(count == 10 + XLL_ARITY_##shape); \
        check(equals(args[10], h1)); \
        if (count >= 13) { check(equals(args[11], h2)); check(equals(args[12], h3)); } \
        if (count > 13) { check(equals(args[13], h4)); } \
    } \
    ++row;
#include "udf_list.h"
#undef UDF
    check(row == 4); ++registrations; out->xltype = xltypeNum; out->val.num = (double)registrations;
    return xlretSuccess;
}
static FARPROC symbol(HMODULE library, const char *name) {
    FARPROC address = GetProcAddress(library, name); check(address != NULL); return address;
}
static void result(const XLOPER12 *value, double expected) {
    check(value != NULL && value->xltype == xltypeNum && value->val.num == expected);
}
static void invalid(const XLOPER12 *value) {
    check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum);
}
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { return 2; }
    int (WINAPI *open_addin)(void) = NULL;
    FARPROC address = symbol(library, "xlAutoOpen");
    memcpy(&open_addin, &address, sizeof(open_addin));
    if (open_addin == NULL || open_addin() != 1) { return 2; }
    check(registrations == 4);
    for (size_t i = 0; i < 4; ++i) { check(seen[i] == 1); }
    XLOPER12 *(WINAPI *prime)(double) = NULL;
    address = symbol(library, "xll_is_prime"); memcpy(&prime, &address, sizeof(prime));
    if (prime == NULL) { return 2; }
    uint32_t small = 0;
    check(rm_finitefieldscodes_is_prime(17, &small, NULL) == 0); result(prime(17), (double)small);
    invalid(prime(-1)); invalid(prime(1.5)); invalid(prime(4294967296.0));
    result(prime(0), 0); result(prime(1), 0);
    XLOPER12 *(WINAPI *bch)(double, double, double) = NULL;
    uint64_t large = 0;
    address = symbol(library, "xll_bch_generator"); memcpy(&bch, &address, sizeof(bch));
    if (bch == NULL) { return 2; }
    check(rm_finitefieldscodes_bch_generator(4, 19, 1, &large, NULL) == 0);
    result(bch(4, 19, 1), (double)large); invalid(bch(1, 19, 1)); invalid(bch(4, 19, -1));
    address = symbol(library, "xll_bch_dimension"); memcpy(&bch, &address, sizeof(bch));
    if (bch == NULL) { return 2; }
    check(rm_finitefieldscodes_bch_dimension(4, 19, 1, &small, NULL) == 0);
    result(bch(4, 19, 1), (double)small); invalid(bch(1, 19, 1));
    XLOPER12 *(WINAPI *encode)(double, double, double, double) = NULL;
    address = symbol(library, "xll_bch_encode"); memcpy(&encode, &address, sizeof(encode));
    if (encode == NULL) { return 2; }
    check(rm_finitefieldscodes_bch_encode(4, 19, 1, 5, &large, NULL) == 0);
    result(encode(4, 19, 1, 5), (double)large); invalid(encode(1, 19, 1, 5));
    invalid(encode(4, 19, 1, -1)); invalid(encode(4, 19, 1, 18446744073709551616.0));
    check(FreeLibrary(library) != 0);
    printf("XLL: %u registrations, %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
