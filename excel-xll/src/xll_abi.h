/* Own interface declarations, restricted to 64-bit Windows. No Excel SDK text. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h> // IWYU pragma: export
#include <stdint.h> // IWYU pragma: export
#include <windows.h> // IWYU pragma: export
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
/* Keep platform types behind this header's loader interface. */
typedef size_t XllSize;
typedef wchar_t XllWide;
typedef FARPROC XllProc;
typedef HMODULE XllModule;
static inline XllProc xll_symbol(XllModule module, const char *name) { return GetProcAddress(module, name); }
static inline XllModule xll_host(void) { return GetModuleHandleW(NULL); }
static inline XllModule xll_library(const XllWide *path) { return LoadLibraryW(path); }
static inline int xll_path(const char *input, XllWide *out, int count) { return MultiByteToWideChar(CP_UTF8, 0, input, -1, out, count); }
static inline int xll_unload(XllModule module) { return FreeLibrary(module); }
static inline unsigned long xll_last_error(void) { return GetLastError(); }
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The largest union member occupies 24 bytes (reference data); xltype follows
 * at 24. Eight-byte alignment rounds 24 + 4 to 32, including tail padding. */
_Static_assert(sizeof(XCHAR) == 2, "UTF-16 code unit");
_Static_assert(sizeof(XLOPER12) == 32, "64-bit XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "64-bit type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeMissing = 128, xltypeNil = 256, xltypeInt = 2048, xlretSuccess = 0, xlerrValue = 15, xlerrNum = 36, xlerrNA = 42,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial + 2,
       xlGetName = xlSpecial + 9, xlfRegister = 149 };
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
#define XLL_EXPORT __declspec(dllexport)
XLL_EXPORT int WINAPI xlAutoOpen(void);
XLL_EXPORT int WINAPI xlAutoClose(void);
XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
#endif
