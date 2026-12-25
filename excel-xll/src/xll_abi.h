/* Own Excel C API declarations, for 64-bit Windows only. No SDK files used. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t xbool;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The reference union occupies 24 bytes (including reference variants unused here).
   xltype follows at 24; eight-byte union alignment rounds 28 up to 32 bytes. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 ABI");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 tag offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeErr = 16,
       xltypeMulti = 64, xltypeNil = 256, xltypeInt = 2048, xlbitDLLFree = 16384,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial + 2,
       xlGetName = xlSpecial + 9, xlfRegister = 149 };
typedef int (WINAPI *XllCallback)(int, int, XLOPER12 **, XLOPER12 *);
#define XLL_TYPE_prime "QB$"
#define XLL_TYPE_bch32 "QBBB$"
#define XLL_TYPE_bch64 "QBBB$"
#define XLL_TYPE_encode "QBBBB$"
#define XLL_ARITY_prime 1
#define XLL_ARITY_bch32 3
#define XLL_ARITY_bch64 3
#define XLL_ARITY_encode 4
#endif
