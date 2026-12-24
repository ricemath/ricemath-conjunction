/* Uncertain forms of the UDFs: one row for each output with value, std_dev and note.
 * Included by xll.c after finish() and numbers(). */
#include "ricemath_conjunction_uncertain.h"
#include <stdio.h>
static _Thread_local XLOPER12 u_cells[9];
static _Thread_local XCHAR u_notes[3][256];
typedef int32_t (*Propagate)(const double *, const double *, const double *, double *, double *, double *, int32_t *,
                             rm_conjunction_error_detail *);
/* A std_dev range: an empty cell, or an empty argument, counts as 0. */
static int32_t deviations(XLOPER12 *input, double *out, XllSize count) {
    for (XllSize i = 0; i < count; ++i) { out[i] = 0; }
    if (input == NULL || (input->xltype & 0xfffU) == xltypeMissing || (input->xltype & 0xfffU) == xltypeNil) { return 0; }
    XLOPER12 value = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (excel12v(xlCoerce, &value, 2, args) != xlretSuccess) { return RM_CONJUNCTION_UNKNOWN_ERROR; }
    int32_t status = RM_CONJUNCTION_INVALID_INPUT;
    if ((value.xltype & 0xfffU) == xltypeMulti && value.val.array.lparray != NULL && value.val.array.rows > 0 &&
        value.val.array.columns > 0) {
        const uint64_t total = (uint64_t)value.val.array.rows * (uint64_t)value.val.array.columns;
        const XLOPER12 *first = value.val.array.lparray;
        if (total == 1 && (first->xltype == xltypeNil || first->xltype == xltypeMissing)) { status = 0; }
        else if (total == count) {
            status = 0;
            for (XllSize i = 0; i < count; ++i) {
                const XLOPER12 *cell = &value.val.array.lparray[i];
                if (cell->xltype == xltypeNum) { out[i] = cell->val.num; }
                else if (cell->xltype != xltypeNil && cell->xltype != xltypeMissing) { status = RM_CONJUNCTION_INVALID_INPUT; break; }
            }
        }
    }
    XLOPER12 *release[] = {&value}; (void)excel12v(xlFree, NULL, 1, release);
    return status;
}
/* The text of the label at one-based position, from a comma separated list. */
static XllSize label_text(const char *labels, int32_t position, char *out, XllSize capacity) {
    XllSize n = 0; int32_t at = 1; out[0] = 0;
    for (const char *c = labels; *c != 0; ++c) {
        if (*c == ',') { ++at; continue; }
        if (at == position && n + 1 < capacity) { out[n++] = *c; out[n] = 0; }
    }
    return n;
}
static void note_cell(XLOPER12 *cell, XCHAR *buffer, int32_t note, const char *labels) {
    char label[64]; char message[200]; const int32_t kind = note & 255;
    (void)label_text(labels, note >> 8, label, sizeof label);
    message[0] = 0;
    if (kind == RM_CONJUNCTION_NOTE_NEAR_LIMIT) { (void)snprintf(message, sizeof message, "near_limit: input %s", label[0] != 0 ? label : "unknown"); }
    else if (kind == RM_CONJUNCTION_NOTE_UNAVAILABLE) {
        (void)snprintf(message, sizeof message, "unavailable: %s%s", label[0] != 0 ? "input " : "no single linear uncertainty", label);
    }
    *cell = text(message, buffer);
}
static XLOPER12 *propagate_u(int32_t status, Propagate fn, const double *value, const double *dev, XllSize nout, const char *labels) {
    double ov[3] = {0}; double os[3] = {0}; int32_t on[3] = {0};
    if (status == 0) { status = fn(value, dev, NULL, ov, os, NULL, on, NULL); }
    if (status != 0) {
        result.xltype = xltypeErr; result.val.err = (status & 255) == RM_CONJUNCTION_INVALID_INPUT || (status & 255) == RM_CONJUNCTION_NO_VALUE ||
            status == RM_CONJUNCTION_UNAVAILABLE ? xlerrNum : xlerrValue;
        return &result;
    }
    for (XllSize i = 0; i < nout; ++i) {
        XLOPER12 *row = &u_cells[3 * i];
        if ((on[i] & 255) == RM_CONJUNCTION_NOTE_UNAVAILABLE) {
            row[0].xltype = xltypeErr; row[0].val.err = xlerrNA; row[1] = row[0];
        } else {
            row[0].xltype = xltypeNum; row[0].val.num = ov[i]; row[1].xltype = xltypeNum; row[1].val.num = os[i];
        }
        note_cell(&row[2], u_notes[i], on[i], labels);
    }
    result.xltype = xltypeMulti; result.val.array.lparray = u_cells;
    result.val.array.rows = (int32_t)nout; result.val.array.columns = 3;
    return &result;
}
#define UE_BODY(name, labels, nout, extra_decl, extra_set) \
    double v[7] = {0}; double d[7] = {0}; int32_t s = numbers(e,v,5); \
    if (s == 0) { s = deviations(de,d,5); } extra_decl extra_set \
    return propagate_u(s, rm_conjunction_##name##_propagate, v, d, nout, labels)
#define UE(name, labels, nout) \
XLL_EXPORT XLOPER12 *xll_##name##_u(XLOPER12 *e, double r, XLOPER12 *de, double dr); \
XLOPER12 *xll_##name##_u(XLOPER12 *e, double r, XLOPER12 *de, double dr) { \
    UE_BODY(name, labels, nout, ;, v[5] = r; d[5] = dr;); }
#define UE1(name, labels) UE(name, labels, 1)
#define UE2(name, labels) UE(name, labels, 2)
#define UEK_(name, labels, nout) \
XLL_EXPORT XLOPER12 *xll_##name##_u(XLOPER12 *e, double r, double k, XLOPER12 *de, double dr, double dk); \
XLOPER12 *xll_##name##_u(XLOPER12 *e, double r, double k, XLOPER12 *de, double dr, double dk) { \
    UE_BODY(name, labels, nout, ;, v[5] = r; d[5] = dr; v[6] = k; d[6] = dk;); }
#define UEK(name, labels) UEK_(name, labels, 1)
#define UEK2(name, labels) UEK_(name, labels, 2)
#define UN(name, labels, nout, signature, count, ...) \
XLL_EXPORT XLOPER12 *xll_##name##_u signature; \
XLOPER12 *xll_##name##_u signature { \
    const double v[] = {__VA_ARGS__}; return propagate_u(0, rm_conjunction_##name##_propagate, v, v + (count), nout, labels); }
#define UN1(name, labels) UN(name, labels, 1, (double a, double da), 1, a, da)
#define UN2(name, labels) UN(name, labels, 1, (double a, double b, double da, double db), 2, a, b, da, db)
#define UN3(name, labels) UN(name, labels, 1, (double a, double b, double c, double da, double db, double dc), 3, a, b, c, da, db, dc)
#define UN4(name, labels) UN(name, labels, 1, (double a, double b, double c, double e, double da, double db, double dc, double de), 4, a, b, c, e, da, db, dc, de)
#define UPR(name, labels) UN(name, labels, 3, (double a, double b, double c, double da, double db, double dc), 3, a, b, c, da, db, dc)
#define TYPE_UE1 "QQBQB$"
#define TYPE_UE2 "QQBQB$"
#define TYPE_UEK "QQBBQBB$"
#define TYPE_UEK2 "QQBBQBB$"
#define TYPE_UPR "QBBBBBB$"
#define TYPE_UN1 "QBB$"
#define TYPE_UN2 "QBBBB$"
#define TYPE_UN3 "QBBBBBB$"
#define TYPE_UN4 "QBBBBBBBB$"
