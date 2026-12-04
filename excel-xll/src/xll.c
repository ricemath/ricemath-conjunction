#include "xll_abi.h"
#include "ricemath_conjunction.h"
#include <string.h>
#include <stddef.h>
#include <stdint.h>
static _Thread_local XLOPER12 result, cells[3];
static int excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
// NOLINT(misc-include-cleaner): Win64 symbols come from the standard and Windows umbrella headers.
    FARPROC proc = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    ExcelCallback callback = NULL;
    _Static_assert(sizeof callback == sizeof proc, "function pointer size");
    memcpy((void *)&callback, (const void *)&proc, sizeof callback);
    return callback == NULL ? -1 : callback(fn, count, args, out);
}
// NOLINT(misc-include-cleaner): Win64 symbols come from the standard and Windows umbrella headers.
static XLOPER12 *finish(int32_t status, const double *values, size_t count) {
    if (status != 0) {
        int32_t kind = status & 255;
        result.xltype = xltypeErr;
        result.val.err = kind == RM_CONJUNCTION_INVALID_INPUT || kind == RM_CONJUNCTION_NO_VALUE ? xlerrNum : xlerrValue;
    } else if (count == 1) { result.xltype = xltypeNum; result.val.num = values[0]; }
    else {
        for (size_t i = 0; i < count && i < 3; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
        result.xltype = xltypeMulti; result.val.array.lparray = cells;
        result.val.array.rows = 1; result.val.array.columns = (int32_t)count;
    }
    return &result;
}
static int32_t encounter(XLOPER12 *input, rm_conjunction_encounter *e) {
    XLOPER12 value = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel12v(xlCoerce, &value, 2, args) != xlretSuccess) { return RM_CONJUNCTION_UNKNOWN_ERROR; }
    double numbers[5] = {0}; int32_t status = RM_CONJUNCTION_INVALID_INPUT;
    if ((value.xltype & 0xfffU) == xltypeMulti && value.val.array.lparray != NULL &&
        ((value.val.array.rows == 1 && value.val.array.columns == 5) || (value.val.array.rows == 5 && value.val.array.columns == 1))) {
        status = 0;
        for (size_t i = 0; i < 5; ++i) {
            const XLOPER12 *cell = &value.val.array.lparray[i];
            if (cell->xltype != xltypeNum) { status = RM_CONJUNCTION_INVALID_INPUT; break; }
            numbers[i] = cell->val.num;
        }
    }
    XLOPER12 *release[] = {&value}; (void)excel12v(xlFree, NULL, 1, release);
    *e = (rm_conjunction_encounter){numbers[0], numbers[1], numbers[2], numbers[3], numbers[4]}; return status;
}
#define PRINCIPAL(name) \
XLL_EXPORT XLOPER12 *xll_##name(double a, double b, double c); \
XLOPER12 *xll_##name(double a, double b, double c) { \
    rm_conjunction_principal2 p = {0}; int32_t s = rm_conjunction_##name(a,b,c,&p,NULL); \
    const double v[] = {p.var_major,p.var_minor,p.angle}; return finish(s,v,3); }
#define DISTANCE(name) \
XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *input); \
XLOPER12 *xll_##name(XLOPER12 *input) { \
    rm_conjunction_encounter e = {0}; double v = 0; int32_t s = encounter(input,&e); \
    if (s == 0) { s = rm_conjunction_##name(&e,&v,NULL); } return finish(s,&v,1); }
#define SMALL(name) \
XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *input, double r); \
XLOPER12 *xll_##name(XLOPER12 *input, double r) { \
    rm_conjunction_encounter e = {0}; double v = 0; int32_t s = encounter(input,&e); \
    if (s == 0) { s = rm_conjunction_##name(&e,r,&v,NULL); } return finish(s,&v,1); }
#define MAXIMUM(name) \
XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *input, double r); \
XLOPER12 *xll_##name(XLOPER12 *input, double r) { \
    rm_conjunction_encounter e = {0}; rm_conjunction_pc_max p = {0}; int32_t s = encounter(input,&e); \
    if (s == 0) { s = rm_conjunction_##name(&e,r,&p,NULL); } const double v[] = {p.pc,p.k}; return finish(s,v,2); }
#define UDF(name, id, shape, args, help) shape(name)
#include "udf_list.h"
#undef UDF
static XLOPER12 text(const char *s, XCHAR *buffer) {
// NOLINT(misc-include-cleaner): Win64 symbols come from the standard and Windows umbrella headers.
    size_t n = strlen(s); if (n > 255) { n = 255; }
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)s[i]; }
    buffer[0] = (XCHAR)n; XLOPER12 value = {0}; value.xltype = xltypeStr; value.val.str = buffer; return value;
}
#define TYPE_PRINCIPAL "QBBB$"
#define TYPE_DISTANCE "QQ$"
#define TYPE_SMALL "QQB$"
#define TYPE_MAXIMUM "QQB$"
static const struct { const char *proc, *type, *name, *args, *help; } registrations[] = {
#define UDF(name, id, shape, args, help) {"xll_" #name, TYPE_##shape, "CONJUNCTION." #id, args, help},
#include "udf_list.h"
#undef UDF
};
int xlAutoOpen(void) {
    XLOPER12 module = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof registrations / sizeof registrations[0]; ++i) {
        XCHAR buffers[8][256]; XLOPER12 operands[10] = {0}; XLOPER12 response = {0}; XLOPER12 *args[10];
        const char *strings[] = {registrations[i].proc, registrations[i].type, registrations[i].name, registrations[i].args,
                                "ricemath conjunction", "", "", registrations[i].help};
        operands[0] = module;
        for (size_t j = 0; j < 4; ++j) { operands[j + 1] = text(strings[j], buffers[j]); }
        operands[5].xltype = xltypeNum; operands[5].val.num = 1;
        for (size_t j = 4; j < 8; ++j) { operands[j + 2] = text(strings[j], buffers[j]); }
        for (size_t j = 0; j < 10; ++j) { args[j] = &operands[j]; }
        if (excel12v(xlfRegister, &response, 10, args) != xlretSuccess || response.xltype != xltypeNum) { ok = 0; }
    }
    XLOPER12 *release[] = {&module}; (void)excel12v(xlFree, NULL, 1, release); return ok;
}
int xlAutoClose(void) { return 1; }
XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action != NULL && ((action->xltype == xltypeInt && action->val.w == 1) ||
        (action->xltype == xltypeNum && action->val.num == 1))) { result = text("ricemath conjunction", name); return &result; }
    return finish(RM_CONJUNCTION_UNKNOWN_ERROR, NULL, 0);
}
