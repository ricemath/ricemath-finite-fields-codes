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
    if (!(value >= 0 && value < limit)) { return 0; } *out = (uint64_t)value; return (double)*out == value;
}
/* All 64-bit values travel as raw bits, matching the fixture-results ABI. */
static uint64_t word(double value) { uint64_t bits = 0; memcpy(&bits, &value, sizeof(bits)); return bits; }
static double slot(uint64_t bits) { double value = 0; memcpy(&value, &bits, sizeof(value)); return value; }
static _Thread_local XLOPER12 cells[512];
static XLOPER12 *emit_values(int32_t code, const double *data, size_t n) {
    if (code != 0) { return finish(code, 0); }
    if (n == 1) { return finish(0, data[0]); }
    if (n > 512) { return finish(2, 0); }
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = data[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)n; return &result;
}
static int signed_cell(double value, int32_t *out) {
    if (!(value >= -2147483648.0 && value < 2147483648.0)) { return 0; } *out = (int32_t)value; return (double)*out == value;
}
static int store_cell(double number, void *data, size_t at, char kind) {
    uint64_t v = 0;
    if (kind == 'v') { ((uint64_t *)data)[at] = word(number); return 1; }
    if (kind == 's') { return signed_cell(number, &((int32_t *)data)[at]); }
    if (!integer(number, 4294967296.0, &v)) { return 0; }
    if (kind == 'e') { ((size_t *)data)[at] = (size_t)v; } else { ((uint32_t *)data)[at] = (uint32_t)v; }
    return 1;
}
static int slice(XLOPER12 *input, void *data, size_t *len, char kind) {
    XLOPER12 coerced = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || Excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
    int ok = coerced.xltype == xltypeMulti && coerced.val.array.rows >= 0 && coerced.val.array.columns >= 0;
    size_t count = ok ? (size_t)coerced.val.array.rows * (size_t)coerced.val.array.columns : 0;
    ok = ok && count <= 512 && (count == 0 || coerced.val.array.lparray != NULL);
    size_t kept = 0;
    for (size_t i = 0; ok && i < count; ++i) {
        const XLOPER12 *cell = &coerced.val.array.lparray[i];
        if (kind == 'e' && cell->xltype == xltypeNil) { continue; }  /* a blank cell is no erasure */
        ok = cell->xltype == xltypeNum && store_cell(cell->val.num, data, kept, kind);
        ++kept;
    }
    XLOPER12 *free_args[] = {&coerced};
    if (Excel12v(xlFree, NULL, 1, free_args) != xlretSuccess) { ok = 0; }
    *len = kept; return ok;
}
static XLOPER12 *run_u_u(int32_t (*function)(uint32_t, uint32_t *, RmFinitefieldscodesErrorDetail *), double a) {
    uint64_t av = 0; uint32_t out = {0}; if (!(integer(a, 4294967296.0, &av))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = (double)out; return emit_values(0, data, n); }
#define WRAP_u_u(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a); XLOPER12 *WINAPI xll_##name(double a) { return run_u_u(rm_finitefieldscodes_##name, a); }
static XLOPER12 *run_uuu_w(int32_t (*function)(uint32_t, uint32_t, uint32_t, uint64_t *, RmFinitefieldscodesErrorDetail *), double a, double b, double c) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; uint64_t out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (uint32_t)bv, (uint32_t)cv, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out); return emit_values(0, data, n); }
#define WRAP_uuu_w(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c); XLOPER12 *WINAPI xll_##name(double a, double b, double c) { return run_uuu_w(rm_finitefieldscodes_##name, a, b, c); }
static XLOPER12 *run_uuu_u(int32_t (*function)(uint32_t, uint32_t, uint32_t, uint32_t *, RmFinitefieldscodesErrorDetail *), double a, double b, double c) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; uint32_t out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (uint32_t)bv, (uint32_t)cv, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = (double)out; return emit_values(0, data, n); }
#define WRAP_uuu_u(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c); XLOPER12 *WINAPI xll_##name(double a, double b, double c) { return run_uuu_u(rm_finitefieldscodes_##name, a, b, c); }
static XLOPER12 *run_uuuw_w(int32_t (*function)(uint32_t, uint32_t, uint32_t, uint64_t, uint64_t *, RmFinitefieldscodesErrorDetail *), double a, double b, double c, double d) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; uint64_t out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (uint32_t)bv, (uint32_t)cv, word(d), &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out); return emit_values(0, data, n); }
#define WRAP_uuuw_w(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d); XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d) { return run_uuuw_w(rm_finitefieldscodes_##name, a, b, c, d); }
static XLOPER12 *run_uuuw_Acxc2(int32_t (*function)(uint32_t, uint32_t, uint32_t, uint64_t, uint32_t *, size_t, RmFinitefieldscodesErrorDetail *), double a, double b, double c, double d) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; uint32_t out[65] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv))) { return finish(1, 0); } written = (size_t)cv * 2;
    int32_t code = function((uint32_t)av, (uint32_t)bv, (uint32_t)cv, word(d), out, 65, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; for (size_t i = 0; i < written; ++i) { data[n++] = (double)out[i]; } return emit_values(0, data, n); }
#define WRAP_uuuw_Acxc2(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d); XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d) { return run_uuuw_Acxc2(rm_finitefieldscodes_##name, a, b, c, d); }
static XLOPER12 *run_u_q(int32_t (*function)(uint32_t, RmFinitefieldscodesQrGenerators *, RmFinitefieldscodesErrorDetail *), double a) {
    uint64_t av = 0; RmFinitefieldscodesQrGenerators out = {0}; if (!(integer(a, 4294967296.0, &av))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out.g1); data[n++] = slot(out.g2); return emit_values(0, data, n); }
#define WRAP_u_q(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a); XLOPER12 *WINAPI xll_##name(double a) { return run_u_q(rm_finitefieldscodes_##name, a); }
static XLOPER12 *run_uww_w(int32_t (*function)(uint32_t, uint64_t, uint64_t, uint64_t *, RmFinitefieldscodesErrorDetail *), double a, double b, double c) {
    uint64_t av = 0; uint64_t out = {0}; if (!(integer(a, 4294967296.0, &av))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, word(b), word(c), &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out); return emit_values(0, data, n); }
#define WRAP_uww_w(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c); XLOPER12 *WINAPI xll_##name(double a, double b, double c) { return run_uww_w(rm_finitefieldscodes_##name, a, b, c); }
static XLOPER12 *run_uuuw_b(int32_t (*function)(uint32_t, uint32_t, uint32_t, uint64_t, RmFinitefieldscodesBinaryDecoded *, RmFinitefieldscodesErrorDetail *), double a, double b, double c, double d) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; RmFinitefieldscodesBinaryDecoded out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (uint32_t)bv, (uint32_t)cv, word(d), &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out.codeword); data[n++] = slot(out.message); data[n++] = (double)out.errors; return emit_values(0, data, n); }
#define WRAP_uuuw_b(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d); XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d) { return run_uuuw_b(rm_finitefieldscodes_##name, a, b, c, d); }
static XLOPER12 *run_uuu_h(int32_t (*function)(uint32_t, uint32_t, uint32_t, RmFinitefieldscodesU128 *, RmFinitefieldscodesErrorDetail *), double a, double b, double c) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; RmFinitefieldscodesU128 out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (uint32_t)bv, (uint32_t)cv, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out.hi); data[n++] = slot(out.lo); return emit_values(0, data, n); }
#define WRAP_uuu_h(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c); XLOPER12 *WINAPI xll_##name(double a, double b, double c) { return run_uuu_h(rm_finitefieldscodes_##name, a, b, c); }
static XLOPER12 *run_uu_h(int32_t (*function)(uint32_t, uint32_t, RmFinitefieldscodesU128 *, RmFinitefieldscodesErrorDetail *), double a, double b) {
    uint64_t av = 0; uint64_t bv = 0; RmFinitefieldscodesU128 out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (uint32_t)bv, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out.hi); data[n++] = slot(out.lo); return emit_values(0, data, n); }
#define WRAP_uu_h(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); XLOPER12 *WINAPI xll_##name(double a, double b) { return run_uu_h(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_uuw_w(int32_t (*function)(uint32_t, uint32_t, uint64_t, uint64_t *, RmFinitefieldscodesErrorDetail *), double a, double b, double c) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (uint32_t)bv, word(c), &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out); return emit_values(0, data, n); }
#define WRAP_uuw_w(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c); XLOPER12 *WINAPI xll_##name(double a, double b, double c) { return run_uuw_w(rm_finitefieldscodes_##name, a, b, c); }
static XLOPER12 *run_uw_w(int32_t (*function)(uint32_t, uint64_t, uint64_t *, RmFinitefieldscodesErrorDetail *), double a, double b) {
    uint64_t av = 0; uint64_t out = {0}; if (!(integer(a, 4294967296.0, &av))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, word(b), &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out); return emit_values(0, data, n); }
#define WRAP_uw_w(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); XLOPER12 *WINAPI xll_##name(double a, double b) { return run_uw_w(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_uw_u(int32_t (*function)(uint32_t, uint64_t, uint32_t *, RmFinitefieldscodesErrorDetail *), double a, double b) {
    uint64_t av = 0; uint32_t out = {0}; if (!(integer(a, 4294967296.0, &av))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, word(b), &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = (double)out; return emit_values(0, data, n); }
#define WRAP_uw_u(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); XLOPER12 *WINAPI xll_##name(double a, double b) { return run_uw_u(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_uw_b(int32_t (*function)(uint32_t, uint64_t, RmFinitefieldscodesBinaryDecoded *, RmFinitefieldscodesErrorDetail *), double a, double b) {
    uint64_t av = 0; RmFinitefieldscodesBinaryDecoded out = {0}; if (!(integer(a, 4294967296.0, &av))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, word(b), &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out.codeword); data[n++] = slot(out.message); data[n++] = (double)out.errors; return emit_values(0, data, n); }
#define WRAP_uw_b(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); XLOPER12 *WINAPI xll_##name(double a, double b) { return run_uw_b(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_up_i(int32_t (*function)(uint32_t, const uint32_t *, size_t, int32_t *, RmFinitefieldscodesErrorDetail *), double a, XLOPER12 *b) {
    uint64_t av = 0; uint32_t bv[512] = {0}; size_t bn = 0; int32_t out = {0}; if (!(integer(a, 4294967296.0, &av) && slice(b, bv, &bn, 'p'))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, bv, bn, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = (double)out; return emit_values(0, data, n); }
#define WRAP_up_i(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *b); XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *b) { return run_up_i(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_up_w(int32_t (*function)(uint32_t, const uint32_t *, size_t, uint64_t *, RmFinitefieldscodesErrorDetail *), double a, XLOPER12 *b) {
    uint64_t av = 0; uint32_t bv[512] = {0}; size_t bn = 0; uint64_t out = {0}; if (!(integer(a, 4294967296.0, &av) && slice(b, bv, &bn, 'p'))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, bv, bn, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out); return emit_values(0, data, n); }
#define WRAP_up_w(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *b); XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *b) { return run_up_w(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_uz_P(int32_t (*function)(uint32_t, size_t, uint32_t *, size_t, size_t *, RmFinitefieldscodesErrorDetail *), double a, double b) {
    uint64_t av = 0; uint64_t bv = 0; uint32_t out[65] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (size_t)bv, out, 65, &written, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; for (size_t i = 0; i < written; ++i) { data[n++] = (double)out[i]; } return emit_values(0, data, n); }
#define WRAP_uz_P(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); XLOPER12 *WINAPI xll_##name(double a, double b) { return run_uz_P(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_uz_h(int32_t (*function)(uint32_t, size_t, RmFinitefieldscodesU128 *, RmFinitefieldscodesErrorDetail *), double a, double b) {
    uint64_t av = 0; uint64_t bv = 0; RmFinitefieldscodesU128 out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (size_t)bv, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out.hi); data[n++] = slot(out.lo); return emit_values(0, data, n); }
#define WRAP_uz_h(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); XLOPER12 *WINAPI xll_##name(double a, double b) { return run_uz_h(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_uz_w(int32_t (*function)(uint32_t, size_t, uint64_t *, RmFinitefieldscodesErrorDetail *), double a, double b) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (size_t)bv, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out); return emit_values(0, data, n); }
#define WRAP_uz_w(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); XLOPER12 *WINAPI xll_##name(double a, double b) { return run_uz_w(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_uu_u(int32_t (*function)(uint32_t, uint32_t, uint32_t *, RmFinitefieldscodesErrorDetail *), double a, double b) {
    uint64_t av = 0; uint64_t bv = 0; uint32_t out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (uint32_t)bv, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = (double)out; return emit_values(0, data, n); }
#define WRAP_uu_u(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); XLOPER12 *WINAPI xll_##name(double a, double b) { return run_uu_u(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_uu_W(int32_t (*function)(uint32_t, uint32_t, uint64_t *, size_t, size_t *, RmFinitefieldscodesErrorDetail *), double a, double b) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t out[65] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (uint32_t)bv, out, 65, &written, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; for (size_t i = 0; i < written; ++i) { data[n++] = slot(out[i]); } return emit_values(0, data, n); }
#define WRAP_uu_W(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); XLOPER12 *WINAPI xll_##name(double a, double b) { return run_uu_W(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_uuw_b(int32_t (*function)(uint32_t, uint32_t, uint64_t, RmFinitefieldscodesBinaryDecoded *, RmFinitefieldscodesErrorDetail *), double a, double b, double c) {
    uint64_t av = 0; uint64_t bv = 0; RmFinitefieldscodesBinaryDecoded out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (uint32_t)bv, word(c), &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out.codeword); data[n++] = slot(out.message); data[n++] = (double)out.errors; return emit_values(0, data, n); }
#define WRAP_uuw_b(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c); XLOPER12 *WINAPI xll_##name(double a, double b, double c) { return run_uuw_b(rm_finitefieldscodes_##name, a, b, c); }
static XLOPER12 *run_us_b(int32_t (*function)(uint32_t, const int32_t *, size_t, RmFinitefieldscodesBinaryDecoded *, RmFinitefieldscodesErrorDetail *), double a, XLOPER12 *b) {
    uint64_t av = 0; int32_t bv[512] = {0}; size_t bn = 0; RmFinitefieldscodesBinaryDecoded out = {0}; if (!(integer(a, 4294967296.0, &av) && slice(b, bv, &bn, 's'))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, bv, bn, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot(out.codeword); data[n++] = slot(out.message); data[n++] = (double)out.errors; return emit_values(0, data, n); }
#define WRAP_us_b(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *b); XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *b) { return run_us_b(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_uzzu_P(int32_t (*function)(uint32_t, size_t, size_t, uint32_t, uint32_t *, size_t, size_t *, RmFinitefieldscodesErrorDetail *), double a, double b, double c, double d) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; uint64_t dv = 0; uint32_t out[65] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv) && integer(d, 4294967296.0, &dv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (size_t)bv, (size_t)cv, (uint32_t)dv, out, 65, &written, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; for (size_t i = 0; i < written; ++i) { data[n++] = (double)out[i]; } return emit_values(0, data, n); }
#define WRAP_uzzu_P(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d); XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d) { return run_uzzu_P(rm_finitefieldscodes_##name, a, b, c, d); }
static XLOPER12 *run_uzzup_Ab(int32_t (*function)(uint32_t, size_t, size_t, uint32_t, const uint32_t *, size_t, uint32_t *, size_t, RmFinitefieldscodesErrorDetail *), double a, double b, double c, double d, XLOPER12 *e) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; uint64_t dv = 0; uint32_t ev[512] = {0}; size_t en = 0; uint32_t out[65] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv) && integer(d, 4294967296.0, &dv) && slice(e, ev, &en, 'p'))) { return finish(1, 0); } written = (size_t)bv;
    int32_t code = function((uint32_t)av, (size_t)bv, (size_t)cv, (uint32_t)dv, ev, en, out, 65, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; for (size_t i = 0; i < written; ++i) { data[n++] = (double)out[i]; } return emit_values(0, data, n); }
#define WRAP_uzzup_Ab(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, XLOPER12 *e); XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, XLOPER12 *e) { return run_uzzup_Ab(rm_finitefieldscodes_##name, a, b, c, d, e); }
static XLOPER12 *run_uzzup_Abmc(int32_t (*function)(uint32_t, size_t, size_t, uint32_t, const uint32_t *, size_t, uint32_t *, size_t, RmFinitefieldscodesErrorDetail *), double a, double b, double c, double d, XLOPER12 *e) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; uint64_t dv = 0; uint32_t ev[512] = {0}; size_t en = 0; uint32_t out[65] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv) && integer(d, 4294967296.0, &dv) && slice(e, ev, &en, 'p'))) { return finish(1, 0); } written = bv >= cv ? (size_t)(bv - cv) : 0;
    int32_t code = function((uint32_t)av, (size_t)bv, (size_t)cv, (uint32_t)dv, ev, en, out, 65, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; for (size_t i = 0; i < written; ++i) { data[n++] = (double)out[i]; } return emit_values(0, data, n); }
#define WRAP_uzzup_Abmc(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, XLOPER12 *e); XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, XLOPER12 *e) { return run_uzzup_Abmc(rm_finitefieldscodes_##name, a, b, c, d, e); }
static XLOPER12 *run_uzzup_D(int32_t (*function)(uint32_t, size_t, size_t, uint32_t, const uint32_t *, size_t, uint32_t *, size_t, size_t *, RmFinitefieldscodesErrorDetail *), double a, double b, double c, double d, XLOPER12 *e) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; uint64_t dv = 0; uint32_t ev[512] = {0}; size_t en = 0; uint32_t out[65] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv) && integer(d, 4294967296.0, &dv) && slice(e, ev, &en, 'p'))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (size_t)bv, (size_t)cv, (uint32_t)dv, ev, en, out, 65, &written, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = (double)written; for (size_t i = 0; i < (size_t)bv; ++i) { data[n++] = (double)out[i]; } return emit_values(0, data, n); }
#define WRAP_uzzup_D(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, XLOPER12 *e); XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, XLOPER12 *e) { return run_uzzup_D(rm_finitefieldscodes_##name, a, b, c, d, e); }
static XLOPER12 *run_uzzupe_D(int32_t (*function)(uint32_t, size_t, size_t, uint32_t, const uint32_t *, size_t, const size_t *, size_t, uint32_t *, size_t, size_t *, RmFinitefieldscodesErrorDetail *), double a, double b, double c, double d, XLOPER12 *e, XLOPER12 *f) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; uint64_t dv = 0; uint32_t ev[512] = {0}; size_t en = 0; size_t fv[512] = {0}; size_t fn = 0; uint32_t out[65] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv) && integer(d, 4294967296.0, &dv) && slice(e, ev, &en, 'p') && slice(f, fv, &fn, 'e'))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (size_t)bv, (size_t)cv, (uint32_t)dv, ev, en, fv, fn, out, 65, &written, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = (double)written; for (size_t i = 0; i < (size_t)bv; ++i) { data[n++] = (double)out[i]; } return emit_values(0, data, n); }
#define WRAP_uzzupe_D(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, XLOPER12 *e, XLOPER12 *f); XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, XLOPER12 *e, XLOPER12 *f) { return run_uzzupe_D(rm_finitefieldscodes_##name, a, b, c, d, e, f); }
static XLOPER12 *run_up_F(int32_t (*function)(uint32_t, const uint32_t *, size_t, RmFinitefieldscodesFactor *, size_t, size_t *, RmFinitefieldscodesErrorDetail *), double a, XLOPER12 *b) {
    uint64_t av = 0; uint32_t bv[512] = {0}; size_t bn = 0; RmFinitefieldscodesFactor out[65] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && slice(b, bv, &bn, 'p'))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, bv, bn, out, 65, &written, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; for (size_t i = 0; i < written; ++i) { data[n++] = (double)out[i].multiplicity; data[n++] = (double)out[i].len; for (size_t j = 0; j < out[i].len; ++j) { data[n++] = (double)out[i].coeffs[j]; } } return emit_values(0, data, n); }
#define WRAP_up_F(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *b); XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *b) { return run_up_F(rm_finitefieldscodes_##name, a, b); }
static XLOPER12 *run_upz_F(int32_t (*function)(uint32_t, const uint32_t *, size_t, size_t, RmFinitefieldscodesFactor *, size_t, size_t *, RmFinitefieldscodesErrorDetail *), double a, XLOPER12 *b, double c) {
    uint64_t av = 0; uint32_t bv[512] = {0}; size_t bn = 0; uint64_t cv = 0; RmFinitefieldscodesFactor out[65] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && slice(b, bv, &bn, 'p') && integer(c, 4294967296.0, &cv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, bv, bn, (size_t)cv, out, 65, &written, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; for (size_t i = 0; i < written; ++i) { data[n++] = (double)out[i].multiplicity; data[n++] = (double)out[i].len; for (size_t j = 0; j < out[i].len; ++j) { data[n++] = (double)out[i].coeffs[j]; } } return emit_values(0, data, n); }
#define WRAP_upz_F(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *b, double c); XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *b, double c) { return run_upz_F(rm_finitefieldscodes_##name, a, b, c); }
static XLOPER12 *run_uzzp_Vbp1(int32_t (*function)(uint32_t, size_t, size_t, const uint32_t *, size_t, uint64_t *, size_t, RmFinitefieldscodesErrorDetail *), double a, double b, double c, XLOPER12 *d) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; uint32_t dv[512] = {0}; size_t dn = 0; uint64_t out[65] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv) && slice(d, dv, &dn, 'p'))) { return finish(1, 0); } written = (size_t)bv + 1;
    int32_t code = function((uint32_t)av, (size_t)bv, (size_t)cv, dv, dn, out, 65, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; for (size_t i = 0; i < written; ++i) { data[n++] = slot(out[i]); } return emit_values(0, data, n); }
#define WRAP_uzzp_Vbp1(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c, XLOPER12 *d); XLOPER12 *WINAPI xll_##name(double a, double b, double c, XLOPER12 *d) { return run_uzzp_Vbp1(rm_finitefieldscodes_##name, a, b, c, d); }
static XLOPER12 *run_uuuu_j(int32_t (*function)(uint32_t, uint32_t, uint32_t, uint32_t, RmFinitefieldscodesI128 *, RmFinitefieldscodesErrorDetail *), double a, double b, double c, double d) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; uint64_t dv = 0; RmFinitefieldscodesI128 out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv) && integer(d, 4294967296.0, &dv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (uint32_t)bv, (uint32_t)cv, (uint32_t)dv, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = slot((uint64_t)out.hi); data[n++] = slot(out.lo); return emit_values(0, data, n); }
#define WRAP_uuuu_j(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d); XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d) { return run_uuuu_j(rm_finitefieldscodes_##name, a, b, c, d); }
static XLOPER12 *run_uzuv_Vbp1(int32_t (*function)(uint32_t, size_t, uint32_t, const uint64_t *, size_t, uint64_t *, size_t, RmFinitefieldscodesErrorDetail *), double a, double b, double c, XLOPER12 *d) {
    uint64_t av = 0; uint64_t bv = 0; uint64_t cv = 0; uint64_t dv[512] = {0}; size_t dn = 0; uint64_t out[65] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && integer(c, 4294967296.0, &cv) && slice(d, dv, &dn, 'v'))) { return finish(1, 0); } written = (size_t)bv + 1;
    int32_t code = function((uint32_t)av, (size_t)bv, (uint32_t)cv, dv, dn, out, 65, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; for (size_t i = 0; i < written; ++i) { data[n++] = slot(out[i]); } return emit_values(0, data, n); }
#define WRAP_uzuv_Vbp1(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, double c, XLOPER12 *d); XLOPER12 *WINAPI xll_##name(double a, double b, double c, XLOPER12 *d) { return run_uzuv_Vbp1(rm_finitefieldscodes_##name, a, b, c, d); }
static XLOPER12 *run_uup_N(int32_t (*function)(uint32_t, const uint32_t *, size_t, uint32_t, uint32_t *, size_t, size_t *, RmFinitefieldscodesErrorDetail *), double a, double b, XLOPER12 *c) {
    uint64_t av = 0; uint64_t bv = 0; uint32_t cv[512] = {0}; size_t cn = 0; uint32_t out[512] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv) && slice(c, cv, &cn, 'p'))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, cv, cn, (uint32_t)bv, out, 512, &written, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; for (size_t i = 0; i < written && i < 512; ++i) { data[n++] = (double)out[i]; } return emit_values(0, data, n); }
#define WRAP_uup_N(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b, XLOPER12 *c); XLOPER12 *WINAPI xll_##name(double a, double b, XLOPER12 *c) { return run_uup_N(rm_finitefieldscodes_##name, a, b, c); }
static XLOPER12 *run_upp_N(int32_t (*function)(uint32_t, const uint32_t *, size_t, const uint32_t *, size_t, uint32_t *, size_t, uint32_t *, size_t, size_t *, RmFinitefieldscodesErrorDetail *), double a, XLOPER12 *b, XLOPER12 *c) {
    uint64_t av = 0; uint32_t bv[512] = {0}; size_t bn = 0; uint32_t cv[512] = {0}; size_t cn = 0; uint32_t out[512] = {0}; uint32_t scratch[512] = {0}; size_t written = 0; if (!(integer(a, 4294967296.0, &av) && slice(b, bv, &bn, 'p') && slice(c, cv, &cn, 'p'))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, bv, bn, cv, cn, out, 512, scratch, 512, &written, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; for (size_t i = 0; i < written && i < 512; ++i) { data[n++] = (double)out[i]; } return emit_values(0, data, n); }
#define WRAP_upp_N(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *b, XLOPER12 *c); XLOPER12 *WINAPI xll_##name(double a, XLOPER12 *b, XLOPER12 *c) { return run_upp_N(rm_finitefieldscodes_##name, a, b, c); }
static XLOPER12 *run_uz_u(int32_t (*function)(uint32_t, size_t, uint32_t *, RmFinitefieldscodesErrorDetail *), double a, double b) {
    uint64_t av = 0; uint64_t bv = 0; uint32_t out = {0}; if (!(integer(a, 4294967296.0, &av) && integer(b, 4294967296.0, &bv))) { return finish(1, 0); }
    int32_t code = function((uint32_t)av, (size_t)bv, &out, NULL); if (code != 0) { return finish(code, 0); } double data[512] = {0}; size_t n = 0; data[n++] = (double)out; return emit_values(0, data, n); }
#define WRAP_uz_u(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); XLOPER12 *WINAPI xll_##name(double a, double b) { return run_uz_u(rm_finitefieldscodes_##name, a, b); }
#include "gf2m_udf.h"
#define UDF(name, id, shape, inputs, type, help, params, ...) WRAP_##shape(name)
#include "udf_list.h"
#undef UDF
static int register_row(XLOPER12 *module, const char *const *texts, int arity) {
    XLOPER12 values[17] = {0}; XLOPER12 *args[17] = {0}; XLOPER12 registered = {0};
    XCHAR strings[16][256] = {{0}};
    args[0] = module;
    for (size_t i = 0; i < 16; ++i) {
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
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12"); if (address == NULL) { return 0; }
    _Static_assert(sizeof(callback) == sizeof(address), "Windows function pointers");
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    XLOPER12 module = {0}; int ok = 1;
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
#define UDF(name, id, shape, inputs, type, help, params, h1, h2, h3, h4, h5, h6, h7) { \
    const char *const texts[] = {("xll_" #name), type, ("FFCODES." #id), params, "", "ricemath ffcodes", "", "", help, h1, h2, h3, h4, h5, h6, h7}; \
    ok &= register_row(&module, texts, (int)(sizeof(type) - 3)); \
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
