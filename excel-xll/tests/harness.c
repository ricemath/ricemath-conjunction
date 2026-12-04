/* Windows host double: no Excel installation or SDK is needed. */
#include "xll_abi.h"
#include "ricemath_conjunction.h"
#include <stdio.h>
#include <string.h>
#include <stdint.h>
static unsigned registered[30], failures, freed;
static const char *const names[] = {
#define UDF(name, id, shape, args, help) #id,
#include "udf_list.h"
#undef UDF
};
static const char *const procedures[] = {
#define UDF(name, id, shape, args, help) #name,
#include "udf_list.h"
#undef UDF
};
#define TEST_TYPE_PRINCIPAL "QBBB$"
#define TEST_TYPE_DISTANCE "QQ$"
#define TEST_TYPE_SMALL "QQB$"
#define TEST_TYPE_MAXIMUM "QQB$"
#define TEST_TYPE_PAIR "QQB$"
#define TEST_TYPE_DILUTION "QQBB$"
#define TEST_TYPE_SCALED "QQBB$"
#define TEST_TYPE_ONE "QB$"
#define TEST_TYPE_TWO "QBB$"
#define TEST_TYPE_THREE "QBBB$"
#define TEST_TYPE_FOUR "QBBBB$"
#define TEST_TYPE_APPROACH "QQQ$"
#define TEST_TYPE_FRAME "QQQ$"
#define TEST_TYPE_RELSTATE "QQQ$"
#define TEST_TYPE_MISS "QQQ$"
#define TEST_TYPE_RTN "QQ$"
#define TEST_TYPE_COV "QQQ$"
#define TEST_TYPE_PLANE "QQQQQ$"
#define TEST_TYPE_ENTRY "QQQQ$"
#define TEST_TYPE_DURATION "QQQQ$"
static const char *const types[] = {
#define UDF(name, id, shape, args, help) TEST_TYPE_##shape,
#include "udf_list.h"
#undef UDF
};
static void check(int ok) { if (!ok) { ++failures; } }
static int text_is(const XLOPER12 *v, const char *s) {
    XllSize n = strlen(s);
    if (v->xltype != xltypeStr || v->val.str == NULL || v->val.str[0] != n) { return 0; }
    for (XllSize i = 0; i < n; ++i) { if (v->val.str[i + 1] != (XCHAR)(unsigned char)s[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (fn == xlFree) { ++freed; return xlretSuccess; }
    if (fn == xlCoerce && count == 2 && args[1]->val.w == xltypeMulti) { *result = *args[0]; return xlretSuccess; }
    if (fn == xlfRegister && count == 10) {
        for (XllSize i = 0; i < sizeof names / sizeof names[0]; ++i) {
            char name[80]; char proc[80];
            (void)snprintf(name, sizeof name, "CONJUNCTION.%s", names[i]);
            (void)snprintf(proc, sizeof proc, "xll_%s", procedures[i]);
            if (text_is(args[3], name)) {
                check(text_is(args[1], proc) && text_is(args[2], types[i]));
                check(text_is(args[6], "ricemath conjunction") && args[9]->xltype == xltypeStr);
                ++registered[i]; result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
            }
        }
    }
    ++failures; return 1;
}
static int same_bits(double a, double b) {
    uint64_t x = 0; uint64_t y = 0; memcpy(&x, &a, sizeof x); memcpy(&y, &b, sizeof y); return x == y;
}
static void same(const XLOPER12 *v, const double *expected, XllSize n) {
    check(v != NULL);
    if (v == NULL) { return; }
    if (n == 1) { check(v->xltype == xltypeNum && same_bits(v->val.num, expected[0])); return; }
    check(v->xltype == xltypeMulti && v->val.array.rows == 1 && v->val.array.columns == (int)n);
    if (v->xltype != xltypeMulti || v->val.array.rows != 1 || v->val.array.columns != (int)n || v->val.array.lparray == NULL) { return; }
    for (XllSize i = 0; i < n; ++i) { const XLOPER12 *cell = &v->val.array.lparray[i]; check(cell->xltype == xltypeNum && same_bits(cell->val.num, expected[i])); }
}
static void num_error(const XLOPER12 *v) { check(v != NULL && v->xltype == xltypeErr && v->val.err == xlerrNum); }
/* The gate builds the harness as one translation unit. */
#include "replay.c" // NOLINT(bugprone-suspicious-include): The gate links the harness as one translation unit.
/* This implementation fragment shares the harness's static loader helpers. */
#define XLL_DOC_TESTS "docs.c"
#include XLL_DOC_TESTS
#undef XLL_DOC_TESTS
static void input_checks(XllModule dll) {
    typedef XLOPER12 *(*Rtn)(XLOPER12 *);
    Rtn rtn = NULL; XllProc address = xll_symbol(dll,"xll_rtn_frame");
    memcpy((void *)&rtn,(const void *)&address,sizeof rtn); check(rtn != NULL);
    if (rtn == NULL) { return; }
    rm_conjunction_state state = {{1,0,0},{0,1,0}}; rm_conjunction_frame frame = {0};
    check(rm_conjunction_rtn_frame(&state,&frame,NULL) == 0);
    double expected[9] = {0}; memcpy(expected,&frame,sizeof frame);
    const double values[] = {1,0,0,0,1,0}; XLOPER12 cells[6] = {0}; XLOPER12 input = operand(values,6,cells);
    input.val.array.rows = 2; input.val.array.columns = 3; same(rtn(&input),expected,9);
    input.val.array.rows = 6; input.val.array.columns = 1; same(rtn(&input),expected,9);
    input.val.array.rows = 5; num_error(rtn(&input)); input.val.array.rows = 6;
    input.val.array.lparray[0].xltype = xltypeErr; num_error(rtn(&input));
    input.val.array.lparray = NULL; num_error(rtn(&input));
    const XLOPER12 *error = rtn(NULL); check(error != NULL && error->xltype == xltypeErr && error->val.err == xlerrValue);
}
int main(int argc, char **argv) {
    typedef int (*Open)(void);
    typedef XLOPER12 *(*Principal)(double, double, double);
    typedef XLOPER12 *(*Distance)(XLOPER12 *);
    typedef XLOPER12 *(*Radius)(XLOPER12 *, double);
    XllWide path[1024];
    if (argc < 2 || xll_path(argv[1], path, 1024) == 0) { return 1; }
    XllModule dll = xll_library(path);
    if (dll == NULL) { (void)printf("XLL load failed: %lu\n", xll_last_error()); return 1; }
    Open open = NULL; Principal principal = NULL; Distance distance = NULL; Radius small = NULL; Radius maximum = NULL;
#define LOAD(var, name) do { XllProc proc = xll_symbol(dll, name); _Static_assert(sizeof(var) == sizeof(proc), "function pointer size"); memcpy((void *)&(var), (const void *)&proc, sizeof(var)); check((var) != NULL); } while (0)
    LOAD(open, "xlAutoOpen"); LOAD(principal, "xll_principal_2d"); LOAD(distance, "xll_mahalanobis_2d");
    LOAD(small, "xll_pc_small_radius"); LOAD(maximum, "xll_pc_max_small_radius");
    if (open == NULL || principal == NULL || distance == NULL || small == NULL || maximum == NULL) { return 1; }
    check(open() == 1);
    for (XllSize i = 0; i < sizeof names / sizeof names[0]; ++i) { check(registered[i] == 1); }
    rm_conjunction_principal2 p = {0}; rm_conjunction_pc_max m = {0}; double d = 0;
    rm_conjunction_encounter e = {2, 1, 4, 0.5, 3};
    XLOPER12 cells[5] = {0}; XLOPER12 input = {0};
    const double values[] = {e.xm, e.zm, e.sxx, e.sxz, e.szz};
    for (XllSize i = 0; i < 5; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    input.xltype = xltypeMulti; input.val.array.lparray = cells; input.val.array.rows = 1; input.val.array.columns = 5;
    check(rm_conjunction_principal_2d(4, 0.5, 3, &p, NULL) == 0);
    const double pv[] = {p.var_major, p.var_minor, p.angle}; same(principal(4, 0.5, 3), pv, 3); num_error(principal(-1, 0, 1));
    check(rm_conjunction_mahalanobis_2d(&e, &d, NULL) == 0); same(distance(&input), &d, 1);
    check(rm_conjunction_pc_small_radius(&e, 0.1, &d, NULL) == 0); same(small(&input, 0.1), &d, 1); num_error(small(&input, -1));
    check(rm_conjunction_pc_max_small_radius(&e, 0.1, &m, NULL) == 0);
    const double mv[] = {m.pc, m.k}; same(maximum(&input, 0.1), mv, 2); num_error(maximum(&input, -1));
    input.val.array.rows = 5; input.val.array.columns = 1; same(maximum(&input, 0.1), mv, 2);
    cells[2].val.num = -1; num_error(distance(&input));
    input.val.array.columns = 2; num_error(distance(&input));
    input.val.array.columns = 1; num_error(distance(&input));
    input_checks(dll);
    failures += docs_check(dll);
    check(argc > 2); if (argc > 2) { failures += replay(dll, argv[2]); }
    check(freed > 0); check(xll_unload(dll) != 0);
    (void)printf("XLL: 30 registrations, bit comparisons and invalid inputs; %u failures\n", failures);
    return failures == 0 ? 0 : 1;
}
