/* Native Excel entry points over the checked C boundary. */
#include "xll_abi.h"
#include "ricemath_finitefieldscodes.h"
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>

static XllCallback callback;
static _Thread_local XLOPER12 result;
static int Excel12v(int function, XLOPER12 *out, int count, XLOPER12 **args) {
    if (callback == NULL) { return 1; }
    return callback(function, count, args, out);
}
static XLOPER12 *finish(int32_t code, double value) {
    int32_t kind = code & 255;
    result.xltype = code == 0 ? xltypeNum : xltypeErr;
    if (code == 0) { result.val.num = value; }
    else { result.val.err = kind == RM_FINITEFIELDSCODES_INVALID_INPUT ||
        kind == RM_FINITEFIELDSCODES_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
static int integer(double value, double limit, uint64_t *out) {
    if (!(value >= 0 && value < limit)) { return 0; }
    *out = (uint64_t)value; return (double)*out == value;
}
static int triple(double a, double b, double c, uint32_t *m, uint32_t *prim, uint32_t *t) {
    uint64_t x = 0; uint64_t y = 0; uint64_t z = 0;
    if (!integer(a, 4294967296.0, &x) || !integer(b, 4294967296.0, &y) ||
        !integer(c, 4294967296.0, &z)) { return 0; }
    *m = (uint32_t)x; *prim = (uint32_t)y; *t = (uint32_t)z; return 1;
}
static XLOPER12 *run_prime(double a) {
    uint64_t n = 0; uint32_t out = 0;
    if (!integer(a, 4294967296.0, &n)) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_is_prime((uint32_t)n, &out, NULL);
    return finish(code, (double)out);
}
typedef uint32_t BchResult_bch32;
typedef uint64_t BchResult_bch64;
#define BCH_RUN(shape) \
static XLOPER12 *run_##shape(int32_t (*function)(uint32_t, uint32_t, uint32_t, BchResult_##shape *, RmFinitefieldscodesErrorDetail *), double a, double b, double c) { \
    uint32_t m = 0; uint32_t prim = 0; uint32_t t = 0; BchResult_##shape out = 0; \
    if (!triple(a, b, c, &m, &prim, &t)) { return finish(1, 0); } \
    int32_t code = function(m, prim, t, &out, NULL); return finish(code, (double)out); \
}
BCH_RUN(bch32)
BCH_RUN(bch64)
static XLOPER12 *run_encode(double a, double b, double c, double d) {
    uint32_t m = 0; uint32_t prim = 0; uint32_t t = 0; uint64_t message = 0; uint64_t out = 0;
    if (!triple(a, b, c, &m, &prim, &t) || !integer(d, 18446744073709551616.0, &message)) { return finish(1, 0); }
    int32_t code = rm_finitefieldscodes_bch_encode(m, prim, t, message, &out, NULL);
    return finish(code, (double)out);
}
#define WRAP_prime(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a); \
    XLOPER12 *WINAPI xll_##name(double a) { return run_prime(a); }
#define WRAP_bch32(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c); \
    XLOPER12 *WINAPI xll_##name(double a, double b, double c) { return run_bch32(rm_finitefieldscodes_##name, a, b, c); }
#define WRAP_bch64(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c); \
    XLOPER12 *WINAPI xll_##name(double a, double b, double c) { return run_bch64(rm_finitefieldscodes_##name, a, b, c); }
#define WRAP_encode(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d); \
    XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d) { return run_encode(a, b, c, d); }
#define UDF(name, id, shape, help, params, h1, h2, h3, h4) WRAP_##shape(name)
#include "udf_list.h"
#undef UDF
static int register_row(XLOPER12 *module, const char *const *texts, int arity) {
    XLOPER12 values[14] = {0}; XLOPER12 *args[14] = {0}; XLOPER12 registered = {0};
    XCHAR strings[13][256] = {{0}};
    args[0] = module;
    for (size_t i = 0; i < 13; ++i) {
        size_t len = strlen(texts[i]);
        if (len > 255) { return 0; }
        strings[i][0] = (XCHAR)len;
        for (size_t j = 0; j < len; ++j) { strings[i][j + 1] = (XCHAR)(unsigned char)texts[i][j]; }
        values[i + 1].xltype = xltypeStr; values[i + 1].val.str = strings[i]; args[i + 1] = &values[i + 1];
    }
    args[5]->xltype = xltypeNum; args[5]->val.num = 1;
    return Excel12v(xlfRegister, &registered, 10 + arity, args) == xlretSuccess && registered.xltype != xltypeErr;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (address == NULL) { return 0; }
    _Static_assert(sizeof(callback) == sizeof(address), "Windows function pointers");
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    XLOPER12 module = {0}; int ok = 1;
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
#define UDF(name, id, shape, help, params, h1, h2, h3, h4) { \
    const char *const texts[] = {("xll_" #name), XLL_TYPE_##shape, ("FFCODES." #id), params, "", "ricemath ffcodes", "", "", help, h1, h2, h3, h4}; \
    if (!register_row(&module, texts, XLL_ARITY_##shape)) { ok = 0; } \
}
#include "udf_list.h"
#undef UDF
    XLOPER12 *args[] = {&module};
    if (Excel12v(xlFree, NULL, 1, args) != xlretSuccess) { ok = 0; }
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR name[] = {16, 'r','i','c','e','m','a','t','h',' ','f','f','c','o','d','e','s'};
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return finish(9, 0); }
    result.xltype = xltypeStr; result.val.str = name; return &result;
}
