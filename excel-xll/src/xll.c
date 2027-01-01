#include "xll_abi.h"
#include "ricemath_conjunction.h"
#include <string.h>
#include <stdint.h>
#include <stdlib.h>
static _Thread_local XLOPER12 result, cells[9];
static int excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    XllProc proc = xll_symbol(xll_host(), "MdCallBack12");
    ExcelCallback callback = NULL;
    _Static_assert(sizeof callback == sizeof proc, "function pointer size");
    memcpy((void *)&callback, (const void *)&proc, sizeof callback);
    return callback == NULL ? -1 : callback(fn, count, args, out);
}
static XLOPER12 *finish(int32_t status, const double *values, XllSize count) {
    if (status != 0) {
        int32_t kind = status & 255;
        result.xltype = xltypeErr;
        result.val.err = kind == RM_CONJUNCTION_INVALID_INPUT || kind == RM_CONJUNCTION_NO_VALUE ? xlerrNum : xlerrValue;
    } else if (count == 1) { result.xltype = xltypeNum; result.val.num = values[0]; }
    else {
        for (XllSize i = 0; i < count && i < 9; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
        result.xltype = xltypeMulti; result.val.array.lparray = cells;
        result.val.array.rows = 1; result.val.array.columns = (int32_t)count;
    }
    return &result;
}
static int32_t numbers(XLOPER12 *input, void *out, XllSize count) {
    XLOPER12 value = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel12v(xlCoerce, &value, 2, args) != xlretSuccess) { return RM_CONJUNCTION_UNKNOWN_ERROR; }
    double values[36] = {0}; int32_t status = RM_CONJUNCTION_INVALID_INPUT;
    if ((value.xltype & 0xfffU) == xltypeMulti && value.val.array.lparray != NULL &&
        value.val.array.rows > 0 && value.val.array.columns > 0 &&
        (uint64_t)value.val.array.rows * (uint64_t)value.val.array.columns == count) {
        status = 0;
        for (XllSize i = 0; i < count; ++i) {
            const XLOPER12 *cell = &value.val.array.lparray[i];
            if (cell->xltype != xltypeNum) { status = RM_CONJUNCTION_INVALID_INPUT; break; }
            values[i] = cell->val.num;
        }
    }
    XLOPER12 *release[] = {&value}; (void)excel12v(xlFree, NULL, 1, release);
    memcpy(out, values, count * sizeof(double)); return status;
}
static int32_t encounter(XLOPER12 *input, rm_conjunction_encounter *e) { return numbers(input,e,5); }
static int32_t draws(XLOPER12 *input, double **out, uint64_t *count) {
    XLOPER12 value = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel12v(xlCoerce, &value, 2, args) != xlretSuccess) { return RM_CONJUNCTION_UNKNOWN_ERROR; }
    int32_t status = RM_CONJUNCTION_INVALID_INPUT;
    if ((value.xltype & 0xfffU) == xltypeMulti && value.val.array.lparray != NULL &&
        value.val.array.rows > 0 && value.val.array.columns > 0) {
        *count = (uint64_t)value.val.array.rows * (uint64_t)value.val.array.columns;
        if (*count % 6 == 0 && *count <= SIZE_MAX / sizeof(double)) {
            *out = malloc((XllSize)*count * sizeof(double));
            status = *out == NULL ? RM_CONJUNCTION_UNKNOWN_ERROR : 0;
            for (uint64_t i = 0; status == 0 && i < *count; ++i) {
                const XLOPER12 *cell = &value.val.array.lparray[i];
                if (cell->xltype != xltypeNum) { status = RM_CONJUNCTION_INVALID_INPUT; }
                else { (*out)[i] = cell->val.num; }
            }
        }
    }
    XLOPER12 *release[] = {&value}; (void)excel12v(xlFree, NULL, 1, release);
    return status;
}
#define MONTE(name) \
XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *state, XLOPER12 *cov, double r, XLOPER12 *normals, double alpha); \
XLOPER12 *xll_##name(XLOPER12 *state, XLOPER12 *cov, double r, XLOPER12 *normals, double alpha) { \
    rm_conjunction_state relative = {0}; double covariance[36] = {0}; double *normal = NULL; uint64_t count = 0; \
    rm_conjunction_monte_carlo out = {0}; int32_t s = numbers(state,&relative,6); \
    if (s == 0) { s = numbers(cov,covariance,36); } \
    if (s == 0) { s = draws(normals,&normal,&count); } \
    if (s == 0) { s = rm_conjunction_##name(&relative,covariance,r,normal,count,alpha,&out,NULL); } \
    free(normal); const double v[] = {(double)out.hits,(double)out.samples,out.pc,out.lo,out.hi}; return finish(s,v,5); }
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
/* All records consist solely of contiguous doubles in C declaration order. */
#define RECORD(type, count) _Static_assert(sizeof(rm_conjunction_##type) == (count) * sizeof(double), "record layout")
RECORD(state,6); RECORD(cov3,6); RECORD(frame,9); RECORD(vec3,3); RECORD(encounter,5);
RECORD(pair,2); RECORD(pc_max,2); RECORD(approach,3);
#define OUTPUT(type, count) rm_conjunction_##type p = {0}; double v[count] = {0}
#define RETURN_RECORD(count) memcpy(v,&p,sizeof p); return finish(s,v,count)
#define SCALAR(name, signature, ...) \
XLL_EXPORT XLOPER12 *xll_##name signature; \
XLOPER12 *xll_##name signature { double v = 0; int32_t s = rm_conjunction_##name(__VA_ARGS__,&v,NULL); return finish(s,&v,1); }
#define ONE(name) SCALAR(name,(double a),a)
#define TWO(name) SCALAR(name,(double a,double b),a,b)
#define THREE(name) SCALAR(name,(double a,double b,double c),a,b,c)
#define FOUR(name) SCALAR(name,(double a,double b,double c,double d),a,b,c,d)
#define ENCOUNTER_RESULT(name,type,count,signature,...) \
XLL_EXPORT XLOPER12 *xll_##name signature; \
XLOPER12 *xll_##name signature { rm_conjunction_encounter e = {0}; OUTPUT(type,count); int32_t s = encounter(input,&e); \
    if (s == 0) { s = rm_conjunction_##name(&e,__VA_ARGS__,&p,NULL); } RETURN_RECORD(count); }
#define PAIR(name) ENCOUNTER_RESULT(name,pair,2,(XLOPER12 *input,double r),r)
#define DILUTION(name) ENCOUNTER_RESULT(name,pair,2,(XLOPER12 *input,double r,double k),r,k)
#define SCALED(name) \
XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *input,double r,double k); \
XLOPER12 *xll_##name(XLOPER12 *input,double r,double k) { \
    rm_conjunction_encounter e = {0}; double v = 0; int32_t s = encounter(input,&e); \
    if (s == 0) { s = rm_conjunction_##name(&e,r,k,&v,NULL); } return finish(s,&v,1); }
#define READ(input,obj,n) if (s == 0) { s = numbers((input),&(obj),(n)); }
#define STATES(name,type,count) \
XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a,XLOPER12 *b); \
XLOPER12 *xll_##name(XLOPER12 *a,XLOPER12 *b) { \
    rm_conjunction_state s1 = {0}; rm_conjunction_state s2 = {0}; OUTPUT(type,count); int32_t s = 0; READ(a,s1,6); READ(b,s2,6); \
    if (s == 0) { s = rm_conjunction_##name(&s1,&s2,&p,NULL); } RETURN_RECORD(count); }
#define APPROACH(name) STATES(name,approach,3)
#define FRAME(name) STATES(name,frame,9)
#define RELSTATE(name) STATES(name,state,6)
#define MISS(name) STATES(name,vec3,3)
#define RTN(name) \
XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a); \
XLOPER12 *xll_##name(XLOPER12 *a) { \
    rm_conjunction_state state = {0}; OUTPUT(frame,9); int32_t s = numbers(a,&state,6); \
    if (s == 0) { s = rm_conjunction_##name(&state,&p,NULL); } RETURN_RECORD(9); }
#define COV(name) \
XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a,XLOPER12 *b); \
XLOPER12 *xll_##name(XLOPER12 *a,XLOPER12 *b) { \
    rm_conjunction_state state = {0}; rm_conjunction_cov3 c = {0}; OUTPUT(cov3,6); int32_t s = 0; READ(a,state,6); READ(b,c,6); \
    if (s == 0) { s = rm_conjunction_##name(&state,&c,&p,NULL); } RETURN_RECORD(6); }
#define PLANE(name) \
XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a,XLOPER12 *b,XLOPER12 *c,XLOPER12 *d); \
XLOPER12 *xll_##name(XLOPER12 *a,XLOPER12 *b,XLOPER12 *c,XLOPER12 *d) { \
    rm_conjunction_state s1 = {0}; rm_conjunction_state s2 = {0}; rm_conjunction_cov3 c1 = {0}; rm_conjunction_cov3 c2 = {0}; OUTPUT(encounter,5); int32_t s = 0; \
    READ(a,s1,6); READ(b,s2,6); READ(c,c1,6); READ(d,c2,6); \
    if (s == 0) { s = rm_conjunction_##name(&s1,&s2,&c1,&c2,&p,NULL); } RETURN_RECORD(5); }
#define ELLIPSOID(name,type,count) \
XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a,XLOPER12 *b,XLOPER12 *c); \
XLOPER12 *xll_##name(XLOPER12 *a,XLOPER12 *b,XLOPER12 *c) { \
    rm_conjunction_vec3 dr = {0}; rm_conjunction_vec3 dv = {0}; rm_conjunction_vec3 axes = {0}; type p = {0}; double v[count] = {0}; int32_t s = 0; \
    READ(a,dr,3); READ(b,dv,3); READ(c,axes,3); \
    if (s == 0) { s = rm_conjunction_##name(&dr,&dv,&axes,&p,NULL); } RETURN_RECORD(count); }
#define DIST3(name) \
XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a,XLOPER12 *b,XLOPER12 *c,XLOPER12 *d); \
XLOPER12 *xll_##name(XLOPER12 *a,XLOPER12 *b,XLOPER12 *c,XLOPER12 *d) { \
    rm_conjunction_vec3 r1 = {0}; rm_conjunction_vec3 r2 = {0}; rm_conjunction_cov3 c1 = {0}; rm_conjunction_cov3 c2 = {0}; double v = 0; int32_t s = 0; \
    READ(a,r1,3); READ(b,r2,3); READ(c,c1,6); READ(d,c2,6); \
    if (s == 0) { s = rm_conjunction_##name(&r1,&r2,&c1,&c2,&v,NULL); } return finish(s,&v,1); }
#define DIST3C(name) \
XLL_EXPORT XLOPER12 *xll_##name(XLOPER12 *a,XLOPER12 *b); \
XLOPER12 *xll_##name(XLOPER12 *a,XLOPER12 *b) { \
    rm_conjunction_vec3 r = {0}; rm_conjunction_cov3 c = {0}; double v = 0; int32_t s = 0; \
    READ(a,r,3); READ(b,c,6); \
    if (s == 0) { s = rm_conjunction_##name(&r,&c,&v,NULL); } return finish(s,&v,1); }
#define ENTRY(name) ELLIPSOID(name,rm_conjunction_pair,2)
#define DURATION(name) ELLIPSOID(name,double,1)
static XLOPER12 text(const char *s, XCHAR *buffer) {
    XllSize n = strlen(s); if (n > 255) { n = 255; }
    for (XllSize i = 0; i < n; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)s[i]; }
    buffer[0] = (XCHAR)n; XLOPER12 value = {0}; value.xltype = xltypeStr; value.val.str = buffer; return value;
}
XLL_EXPORT XLOPER12 *xll_version(void);
XLOPER12 *xll_version(void) {
    static _Thread_local XCHAR version[256];
    result = text(rm_conjunction_version(), version); return &result;
}
#include "xll_u.h"
#define UDF(name, id, shape, args, help) shape(name)
#include "udf_list.h"
#undef UDF
#define UDFU(base, id, shape, args, help, labels) shape(base, labels)
#include "udf_list_u.h"
#undef UDFU
#define TYPE_PRINCIPAL "QBBB$"
#define TYPE_DISTANCE "QQ$"
#define TYPE_SMALL "QQB$"
#define TYPE_MAXIMUM "QQB$"
#define TYPE_PAIR "QQB$"
#define TYPE_DILUTION "QQBB$"
#define TYPE_SCALED "QQBB$"
#define TYPE_ONE "QB$"
#define TYPE_TWO "QBB$"
#define TYPE_THREE "QBBB$"
#define TYPE_FOUR "QBBBB$"
#define TYPE_APPROACH "QQQ$"
#define TYPE_FRAME "QQQ$"
#define TYPE_RELSTATE "QQQ$"
#define TYPE_MISS "QQQ$"
#define TYPE_RTN "QQ$"
#define TYPE_COV "QQQ$"
#define TYPE_PLANE "QQQQQ$"
#define TYPE_ENTRY "QQQQ$"
#define TYPE_DURATION "QQQQ$"
#define TYPE_MONTE "QQQBQB$"
#define TYPE_DIST3 "QQQQQ$"
#define TYPE_DIST3C "QQQ$"
static const struct { const char *proc, *type, *name, *args, *help; } registrations[] = {
    {"xll_version", "Q$", "CONJUNCTION.VERSION", "", "Return the C library version as text."},
#define UDF(name, id, shape, args, help) {"xll_" #name, TYPE_##shape, "CONJUNCTION." #id, args, help},
#include "udf_list.h"
#undef UDF
#define UDFU(base, id, shape, args, help, labels) {"xll_" #base "_u", TYPE_##shape, "CONJUNCTION." #id "_U", args, help},
#include "udf_list_u.h"
#undef UDFU
};
int xlAutoOpen(void) {
    XLOPER12 module = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (XllSize i = 0; i < sizeof registrations / sizeof registrations[0]; ++i) {
        XCHAR buffers[8][256]; XLOPER12 operands[10] = {0}; XLOPER12 response = {0}; XLOPER12 *args[10];
        const char *strings[] = {registrations[i].proc, registrations[i].type, registrations[i].name, registrations[i].args,
                                "ricemath conjunction", "", "", registrations[i].help};
        operands[0] = module;
        for (XllSize j = 0; j < 4; ++j) { operands[j + 1] = text(strings[j], buffers[j]); }
        operands[5].xltype = xltypeNum; operands[5].val.num = 1;
        for (XllSize j = 4; j < 8; ++j) { operands[j + 2] = text(strings[j], buffers[j]); }
        for (XllSize j = 0; j < 10; ++j) { args[j] = &operands[j]; }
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
