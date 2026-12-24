#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Original interoperability declarations for 64-bit Windows only. No SDK headers. */
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
#define XLL_EXPORT __declspec(dllexport)
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t boolean;
        int32_t integer;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The largest reference union occupies 24 bytes on Win64. The 4-byte tag follows;
 * 8-byte union alignment rounds the complete object from 28 to 32 bytes. */
_Static_assert(sizeof(void *) == 8, "Win64 pointer size");
_Static_assert(sizeof(XCHAR) == 2, "UTF-16 code unit");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel tag offset");
_Static_assert(sizeof(XLOPER12) == 32, "Excel operand size");
enum { xltypeNum = 0x0001, xltypeStr = 0x0002, xltypeBool = 0x0004,
       xltypeErr = 0x0010, xltypeMulti = 0x0040, xltypeMissing = 0x0080,
       xltypeNil = 0x0100, xltypeInt = 0x0800, xlbitXLFree = 0x1000,
       xlbitDLLFree = 0x4000, xlerrValue = 15, xlerrNum = 36, xlerrNA = 42,
       xlretSuccess = 0, xlSpecial = 0x4000, xlFree = xlSpecial,
       xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *XllCallback)(int, int, XLOPER12 **, XLOPER12 *);
XLL_EXPORT int WINAPI xlAutoOpen(void);
XLL_EXPORT int WINAPI xlAutoClose(void);
XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
#endif
