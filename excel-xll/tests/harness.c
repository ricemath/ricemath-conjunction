/* Windows host double: no Excel installation or SDK is needed. */
#include "xll_abi.h"
#include "ricemath_conjunction.h"
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <stdlib.h>
#include <float.h>
#include <math.h>
static unsigned registered[34], registered_u[18], registered_version, failures, freed;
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
#define TEST_TYPE_MONTE "QQQBQB$"
#define TEST_TYPE_DIST3 "QQQQQ$"
#define TEST_TYPE_DIST3C "QQQ$"
static const char *const types[] = {
#define UDF(name, id, shape, args, help) TEST_TYPE_##shape,
#include "udf_list.h"
#undef UDF
};
#define TEST_TYPE_UE1 "QQBQB$"
#define TEST_TYPE_UE2 "QQBQB$"
#define TEST_TYPE_UEK "QQBBQBB$"
#define TEST_TYPE_UEK2 "QQBBQBB$"
#define TEST_TYPE_UPR "QBBBBBB$"
#define TEST_TYPE_UN1 "QBB$"
#define TEST_TYPE_UN2 "QBBBB$"
#define TEST_TYPE_UN3 "QBBBBBB$"
#define TEST_TYPE_UN4 "QBBBBBBBB$"
static const struct { const char *name, *proc, *type, *shape; } uncertain_udfs[] = {
#define UDFU(base, id, shape, args, help, labels) {#id "_U", #base "_u", TEST_TYPE_##shape, #shape},
#include "udf_list_u.h"
#undef UDFU
};
static void check(int ok) { if (!ok) { ++failures; } }
static int text_is(const XLOPER12 *v, const char *s) {
    XllSize n = strlen(s);
    if (v->xltype != xltypeStr || v->val.str == NULL || v->val.str[0] != n) { return 0; }
    for (XllSize i = 0; i < n; ++i) { if (v->val.str[i + 1] != (XCHAR)(unsigned char)s[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
static int register_plain(XLOPER12 **args) {
    if (text_is(args[3], "CONJUNCTION.VERSION")) {
        check(text_is(args[1], "xll_version") && text_is(args[2], "Q$"));
        check(text_is(args[4], "") && text_is(args[6], "ricemath conjunction"));
        check(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
        ++registered_version; return 1;
    }
    for (XllSize i = 0; i < sizeof names / sizeof names[0]; ++i) {
        char name[80]; char proc[80];
        (void)snprintf(name, sizeof name, "CONJUNCTION.%s", names[i]);
        (void)snprintf(proc, sizeof proc, "xll_%s", procedures[i]);
        if (text_is(args[3], name)) {
            check(text_is(args[1], proc) && text_is(args[2], types[i]));
            check(text_is(args[6], "ricemath conjunction") && args[9]->xltype == xltypeStr);
            ++registered[i]; return 1;
        }
    }
    return 0;
}
static int register_uncertain(XLOPER12 **args) {
    for (XllSize i = 0; i < sizeof uncertain_udfs / sizeof uncertain_udfs[0]; ++i) {
        char name[80]; char proc[80];
        (void)snprintf(name, sizeof name, "CONJUNCTION.%s", uncertain_udfs[i].name);
        (void)snprintf(proc, sizeof proc, "xll_%s", uncertain_udfs[i].proc);
        if (text_is(args[3], name)) {
            check(text_is(args[1], proc) && text_is(args[2], uncertain_udfs[i].type));
            ++registered_u[i]; return 1;
        }
    }
    return 0;
}
int MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (fn == xlFree) { ++freed; return xlretSuccess; }
    if (fn == xlCoerce && count == 2 && args[1]->val.w == xltypeMulti) { *result = *args[0]; return xlretSuccess; }
    if (fn == xlfRegister && count == 10 && (register_plain(args) || register_uncertain(args))) {
        result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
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
/* Fixture replay helpers (formerly included from replay.c). */
static const char *const fixture_functions[] = {
    "closest_approach", "encounter_frame", "rtn_frame", "cov_rtn_to_inertial", "cov_inertial_to_rtn",
    "encounter_plane", "principal_2d", "mahalanobis_2d", "pc_small_radius", "normal_interval",
    "normal_centred", "pc_foster", "pc_chan", "pc_equal_area_square", "pc_max_small_radius",
    "apsis_gap", "encounter_duration", "pc_orientation_bounds", "pc_max_major_axis",
    "pc_max_orientation_scale", "pc_small_radius_scaled", "pc_dilution_scales", "normal_upper_tail",
    "normal_upper_quantile", "normal_quantile", "ellipsoid_entry_exit", "ellipsoid_duration",
    "encounter_plane_rtn", "relative_state_rtn", "miss_vector_rtn"
};
static XLOPER12 operand(const double *values, XllSize count, XLOPER12 *cells) {
    for (XllSize i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    XLOPER12 v = {0}; v.xltype = xltypeMulti; v.val.array.lparray = cells;
    v.val.array.rows = 1; v.val.array.columns = (int32_t)count; return v;
}
/* The native C call independently verifies the ABI packing as well as fixture bits. */
#define ADAPT(name, signature, outtype, n, setup, xargs, ...) \
static XLOPER12 *invoke_##name(XllProc address, const double *a, XllSize argc, double *native, int32_t *status) { \
    (void)argc; \
    typedef XLOPER12 *(*Call) signature; Call call = NULL; \
    _Static_assert(sizeof call == sizeof address, "function pointer size"); memcpy((void *)&call,(const void *)&address,sizeof call); \
    outtype out = {0}; setup \
    *status = rm_conjunction_##name(__VA_ARGS__,&out,NULL); memcpy(native,&out,(n)*sizeof(double)); return call xargs; }
#define ARG(type,obj,offset,count) rm_conjunction_##type obj = {0}; memcpy(&(obj),a+(offset),sizeof(obj)); \
    static XLOPER12 obj##_cells[count]; static XLOPER12 obj##_xl; obj##_xl = operand(a+(offset),count,obj##_cells);
#define SIMPLE1(name) ADAPT(name,(double),double,1,;, (a[0]),a[0])
#define SIMPLE2(name) ADAPT(name,(double,double),double,1,;, (a[0],a[1]),a[0],a[1])
#define SIMPLE3(name) ADAPT(name,(double,double,double),double,1,;, (a[0],a[1],a[2]),a[0],a[1],a[2])
#define SIMPLE4(name) ADAPT(name,(double,double,double,double),double,1,;, (a[0],a[1],a[2],a[3]),a[0],a[1],a[2],a[3])
#define TEST_ONE(name) SIMPLE1(name)
#define TEST_TWO(name) SIMPLE2(name)
#define TEST_THREE(name) SIMPLE3(name)
#define TEST_FOUR(name) SIMPLE4(name)
#define TEST_PRINCIPAL(name) ADAPT(name,(double,double,double),rm_conjunction_principal2,3,;,(a[0],a[1],a[2]),a[0],a[1],a[2])
#define TEST_DISTANCE(name) ADAPT(name,(XLOPER12 *),double,1,ARG(encounter,e,0,5),(&e_xl),&e)
#define ER(name,type,n) ADAPT(name,(XLOPER12 *,double),type,n,ARG(encounter,e,0,5),(&e_xl,a[5]),&e,a[5])
#define TEST_SMALL(name) ER(name,double,1)
#define TEST_MAXIMUM(name) ER(name,rm_conjunction_pc_max,2)
#define TEST_PAIR(name) ER(name,rm_conjunction_pair,2)
#define ERK(name,type,n) ADAPT(name,(XLOPER12 *,double,double),type,n,ARG(encounter,e,0,5),(&e_xl,a[5],a[6]),&e,a[5],a[6])
#define TEST_SCALED(name) ERK(name,double,1)
#define TEST_DILUTION(name) ERK(name,rm_conjunction_pair,2)
#define SS(name,type,n) ADAPT(name,(XLOPER12 *,XLOPER12 *),rm_conjunction_##type,n,ARG(state,s1,0,6) ARG(state,s2,6,6),(&s1_xl,&s2_xl),&s1,&s2)
#define TEST_APPROACH(name) SS(name,approach,3)
#define TEST_FRAME(name) SS(name,frame,9)
#define TEST_RELSTATE(name) SS(name,state,6)
#define TEST_MISS(name) SS(name,vec3,3)
#define TEST_RTN(name) ADAPT(name,(XLOPER12 *),rm_conjunction_frame,9,ARG(state,s,0,6),(&s_xl),&s)
#define TEST_COV(name) ADAPT(name,(XLOPER12 *,XLOPER12 *),rm_conjunction_cov3,6,ARG(state,s,0,6) ARG(cov3,c,6,6),(&s_xl,&c_xl),&s,&c)
#define TEST_PLANE(name) ADAPT(name,(XLOPER12 *,XLOPER12 *,XLOPER12 *,XLOPER12 *),rm_conjunction_encounter,5, \
    ARG(state,s1,0,6) ARG(state,s2,6,6) ARG(cov3,c1,12,6) ARG(cov3,c2,18,6),(&s1_xl,&s2_xl,&c1_xl,&c2_xl),&s1,&s2,&c1,&c2)
#define ELL(name,type,n) ADAPT(name,(XLOPER12 *,XLOPER12 *,XLOPER12 *),type,n, \
    ARG(vec3,dr,0,3) ARG(vec3,dv,3,3) ARG(vec3,axes,6,3),(&dr_xl,&dv_xl,&axes_xl),&dr,&dv,&axes)
#define TEST_DIST3(name) ADAPT(name,(XLOPER12 *,XLOPER12 *,XLOPER12 *,XLOPER12 *),double,1, \
    ARG(vec3,r1,0,3) ARG(vec3,r2,3,3) ARG(cov3,c1,6,6) ARG(cov3,c2,12,6),(&r1_xl,&r2_xl,&c1_xl,&c2_xl),&r1,&r2,&c1,&c2)
#define TEST_DIST3C(name) ADAPT(name,(XLOPER12 *,XLOPER12 *),double,1, \
    ARG(vec3,r,0,3) ARG(cov3,c,3,6),(&r_xl,&c_xl),&r,&c)
#define TEST_ENTRY(name) ELL(name,rm_conjunction_pair,2)
#define TEST_DURATION(name) ELL(name,double,1)
typedef XLOPER12 *(*MonteCall)(XLOPER12 *,XLOPER12 *,double,XLOPER12 *,double);
static XLOPER12 *invoke_pc_monte_carlo(XllProc address, const double *a, XllSize argc, double *native, int32_t *status) {
    MonteCall call = NULL; memcpy((void *)&call,(const void *)&address,sizeof call);
    rm_conjunction_state relative = {0}; memcpy(&relative,a,sizeof relative);
    static XLOPER12 state_cells[6]; static XLOPER12 cov_cells[36]; static XLOPER12 normal_cells[1024];
    static XLOPER12 state; static XLOPER12 cov; static XLOPER12 normal;
    state = operand(a,6,state_cells); cov = operand(a+6,36,cov_cells);
    normal = operand(a+44,argc-44,normal_cells);
    rm_conjunction_monte_carlo out = {0};
    *status = rm_conjunction_pc_monte_carlo(&relative,a+6,a[42],a+44,argc-44,a[43],&out,NULL);
    native[0] = (double)out.hits; native[1] = (double)out.samples; native[2] = out.pc; native[3] = out.lo; native[4] = out.hi;
    return call(&state,&cov,a[42],&normal,a[43]);
}
#define TEST_MONTE(name)
#define UDF(name,id,shape,args,help) TEST_##shape(name)
#include "udf_list.h"
#undef UDF
static const struct { const char *name; XLOPER12 *(*invoke)(XllProc,const double *,XllSize,double *,int32_t *); } replay_udfs[] = {
#define UDF(name,id,shape,args,help) {#name,invoke_##name},
#include "udf_list.h"
#undef UDF
};
static XllSize decode(char *text, double *values, XllSize capacity) {
    XllSize n = 0; char *end = text;
    if (strcmp(text,"-") == 0 || *text == '\0') { return 0; }
    while (*text != '\0' && n < capacity) {
        uint64_t bits = strtoull(text,&end,16);
        if (end - text != 16 || (*end != ' ' && *end != '\0')) { return capacity + 1; }
        memcpy(&values[n],&bits,sizeof bits); ++n; text = *end == ' ' ? end + 1 : end;
    }
    return *text == '\0' ? n : capacity + 1;
}
static int result_matches(const XLOPER12 *v, const double *expected, XllSize n, int32_t status) {
    if (v == NULL) { return 0; }
    if (status != 0) {
        int32_t kind = status & 255;
        return v->xltype == xltypeErr && v->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue);
    }
    if (n == 1) { return v->xltype == xltypeNum && same_bits(v->val.num,expected[0]); }
    if (v->xltype != xltypeMulti || v->val.array.rows != 1 || v->val.array.columns != (int32_t)n || v->val.array.lparray == NULL) { return 0; }
    for (XllSize i = 0; i < n; ++i) {
        if (v->val.array.lparray[i].xltype != xltypeNum || !same_bits(v->val.array.lparray[i].val.num,expected[i])) { return 0; }
    }
    return n > 0;
}
static unsigned replay_record(XllModule dll, char **fields, unsigned *skipped, unsigned *valid) {
    if (strcmp(fields[1],"f32") == 0) { return 0; }
    unsigned long id = strtoul(fields[2],NULL,10);
    if (strcmp(fields[1],"f64") != 0) { return 1; }
    /* Functions that the C library does not offer yet (the 3D miss distance) are not replayed. */
    if (id >= sizeof fixture_functions / sizeof fixture_functions[0]) { ++*skipped; return 0; }
    XllSize row = 0;
    while (row < sizeof replay_udfs / sizeof replay_udfs[0] && strcmp(replay_udfs[row].name,fixture_functions[id]) != 0) { ++row; }
    if (row == sizeof replay_udfs / sizeof replay_udfs[0]) { ++*skipped; return 0; }
    char symbol[96]; (void)snprintf(symbol,sizeof symbol,"xll_%s",fixture_functions[id]);
    XllProc address = xll_symbol(dll,symbol);
    double args[24] = {0}; double expected[9] = {0}; double native[9] = {0};
    XllSize argc = decode(fields[4],args,24); XllSize n = decode(fields[5],expected,9);
    int32_t status = (int32_t)strtol(fields[6],NULL,10); int32_t native_status = 0;
    if (address == NULL || argc > 24 || n > 9) { return 1; }
    const XLOPER12 *actual = replay_udfs[row].invoke(address,args,argc,native,&native_status);
    if (status == 0) { ++valid[row]; }
    return !result_matches(actual,expected,n,status) || !result_matches(actual,native,n,native_status);
}
static unsigned export_coverage(void) {
    FILE *header = fopen("capi/include/ricemath_conjunction.h","r");
    if (header == NULL) { (void)printf("Missing C export header\n"); return 1; }
    unsigned errors = 0; char line[2048]; char name[96];
    while (fgets(line,sizeof line,header) != NULL) {
        if (sscanf(line,"int32_t rm_conjunction_%95[^(](",name) != 1 || strstr(name,"_f32") != NULL || strcmp(name,"error_kind") == 0) { continue; }
        XllSize row = 0;
        while (row < sizeof replay_udfs / sizeof replay_udfs[0] && strcmp(name,replay_udfs[row].name) != 0) { ++row; }
        if (row == sizeof replay_udfs / sizeof replay_udfs[0]) { (void)printf("Missing UDF row: rm_conjunction_%s\n",name); ++errors; }
    }
    errors += (unsigned)(ferror(header) != 0); (void)fclose(header); return errors;
}
static void strip_eol(char *line) {
    for (char *p = line; *p != '\0'; ++p) {
        if (*p == '\r' || *p == '\n') { *p = '\0'; break; }
    }
}
static XllSize split_record(char *line, char **fields) {
    strip_eol(line); fields[0] = line; XllSize columns = 1;
    for (char *p = line; *p != '\0'; ++p) { if (*p == '\t' && columns < 8) { *p = '\0'; fields[columns++] = p + 1; } }
    return columns;
}
static unsigned monte_case(XllModule dll, char **fields) {
    double args[1024] = {0}; XllSize count = 0; const char *cursor = fields[2];
    while (*cursor != '\0' && count < 1024) {
        char *end = NULL; args[count] = strtod(cursor,&end);
        if (end == cursor) { return 1; }
        ++count; cursor = end; while (*cursor == ' ') { ++cursor; }
    }
    if (*cursor != '\0' || count < 50) { return 1; }
    XllSize index;
    if (strcmp(fields[1],"hits") == 0) { index = 0; }
    else if (strcmp(fields[1],"pc") == 0) { index = 2; }
    else if (strcmp(fields[1],"low") == 0) { index = 3; }
    else if (strcmp(fields[1],"high") == 0) { index = 4; }
    else { return 1; }
    XllProc address = xll_symbol(dll,"xll_pc_monte_carlo");
    if (address == NULL) { return 1; }
    double native[5] = {0}; int32_t status = 0;
    const XLOPER12 *actual = invoke_pc_monte_carlo(address,args,count,native,&status);
    double expected = strtod(fields[4],NULL);
    if (status != 0 || !result_matches(actual,native,5,status) ||
        fabs(native[index]-expected) > (index == 0 ? 0 : 64 * DBL_EPSILON)) { return 1; }
    args[42] = 0;
    actual = invoke_pc_monte_carlo(address,args,count,native,&status);
    return status == 0 || !result_matches(actual,NULL,0,status);
}
static unsigned monte_replay(XllModule dll, unsigned *valid) {
    FILE *file = fopen("tests/data/monte_carlo.tsv","r");
    if (file == NULL) { return 1; }
    char line[65536]; unsigned errors = 0; unsigned rows = 0;
    while (fgets(line,sizeof line,file) != NULL) {
        if (line[0] == '#' || strncmp(line,"function",8) == 0) { continue; }
        char *fields[8] = {0};
        if (split_record(line,fields) != 8) { ++errors; continue; }
        unsigned different = monte_case(dll,fields); errors += different; ++rows;
        if (different == 0) { ++*valid; }
    }
    errors += (unsigned)(ferror(file) != 0 || rows < 40); (void)fclose(file);
    (void)printf("XLL Monte Carlo replay: %u rows and invalid radii; %u differences\n",rows,errors);
    return errors;
}
static unsigned monte_example(XllModule dll) {
    XllProc address = xll_symbol(dll,"xll_pc_monte_carlo");
    if (address == NULL) { return 1; }
    double args[50] = {0}; args[42] = 1; args[43] = 0.05;
    double native[5] = {0}; int32_t status = 0;
    const XLOPER12 *actual = invoke_pc_monte_carlo(address,args,50,native,&status);
    if (status != 0 || !result_matches(actual,native,5,status)) { return 1; }
    char expected[160]; (void)snprintf(expected,sizeof expected,"PC_MONTE_CARLO zero covariance: %.12g %.12g %.12g %.12g %.12g",
        native[0],native[1],native[2],native[3],native[4]);
    (void)puts(expected);
    FILE *file = fopen("docs/excel-xll.md","r");
    if (file == NULL) { return 1; }
    char line[1024]; int found = 0;
    while (fgets(line,sizeof line,file) != NULL) { strip_eol(line); if (strcmp(line,expected) == 0) { found = 1; } }
    unsigned errors = (unsigned)(!found || ferror(file) != 0); (void)fclose(file);
    return errors;
}
static void monte_bad_draw(MonteCall call, XLOPER12 *state, XLOPER12 *cov, double value, uint32_t kind) {
    const double values[] = {value,0,0,0,0,0}; XLOPER12 draw_cells[6];
    XLOPER12 normal = operand(values,6,draw_cells); normal.val.array.lparray[0].xltype = kind;
    num_error(call(state,cov,1,&normal,0.05));
}
static void monte_shapes(XllModule dll) {
    XllProc address = xll_symbol(dll,"xll_pc_monte_carlo"); MonteCall call = NULL;
    memcpy((void *)&call,(const void *)&address,sizeof call);
    if (call == NULL) { check(0); return; }
    const double zero[36] = {0}; XLOPER12 state_cells[6]; XLOPER12 cov_cells[36]; XLOPER12 normal_cells[6];
    XLOPER12 state = operand(zero,6,state_cells); XLOPER12 cov = operand(zero,36,cov_cells);
    XLOPER12 normal = operand(zero,6,normal_cells);
    normal.val.array.rows = 2; normal.val.array.columns = 3;
    const XLOPER12 *out = call(&state,&cov,1,&normal,0.05);
    check(out != NULL && out->xltype == xltypeMulti && out->val.array.columns == 5);
    monte_bad_draw(call,&state,&cov,0,xltypeErr); monte_bad_draw(call,&state,&cov,NAN,xltypeNum);
    normal.val.array.rows = 1; normal.val.array.columns = 5; num_error(call(&state,&cov,1,&normal,0.05));
    normal.val.array.columns = 6; cov.val.array.columns = 35; num_error(call(&state,&cov,1,&normal,0.05));
}
static XllSize distance3_parse(const char *cursor, double *in) {
    XllSize count = 0;
    while (*cursor != '\0' && *cursor != '|' && count < 18) {
        char *end = NULL; in[count] = strtod(cursor,&end);
        if (end == cursor) { return 19; }
        ++count; cursor = end; while (*cursor == ' ') { ++cursor; }
    }
    return count;
}
static int distance3_expected(const char *result, double *o, double *scale) {
    char *end = NULL; if (strncmp(result,"- ",2) != 0) { return 0; }
    *o = strtod(result + 2,&end); const char *next = end;
    *scale = strtod(next,&end);
    return end != next;
}
static unsigned distance3_cell(XllModule dll, const char *name, XllSize row, const char *cell, unsigned *valid) {
    const char *bar = strchr(cell,'|'); if (bar == NULL) { return 1; }
    const char *result = bar + 1; double in[18] = {0};
    XllSize count = distance3_parse(cell,in); if (count > 18) { return 1; }
    char symbol[96]; (void)snprintf(symbol,sizeof symbol,"xll_%s",name);
    XllProc address = xll_symbol(dll,symbol); if (address == NULL) { return 1; }
    double args[18] = {0};
    if (strcmp(name,"mahalanobis_3d_combined") == 0) {
        if (count != 18) { return 1; }
        for (XllSize i = 0; i < 3; ++i) { args[i] = in[3+i] - in[i]; }
        for (XllSize i = 0; i < 6; ++i) { args[3+i] = in[6+i] + in[12+i]; }
    } else { memcpy(args,in,sizeof args); }
    double native[9] = {0}; int32_t status = 0;
    const XLOPER12 *actual = replay_udfs[row].invoke(address,args,count,native,&status);
    int matched = result_matches(actual,native,1,status);
    if (strncmp(result,"InvalidInput",12) == 0) { return status == 0 || !matched; }
    double o = 0; double scale = 1;
    if (!distance3_expected(result,&o,&scale) || status != 0 || !matched) { return 1; }
    if (fabs(native[0] - o) > 64 * DBL_EPSILON * scale * fabs(o) + DBL_MIN) { return 1; }
    ++*valid; return 0;
}
static unsigned distance3_replay(XllModule dll, unsigned *valid) {
    FILE *file = fopen("tests/data/distance3.tsv","r");
    if (file == NULL) { return 1; }
    static char line[262144]; unsigned errors = 0; unsigned rows = 0;
    while (fgets(line,sizeof line,file) != NULL) {
        if (line[0] == '#') { continue; }
        strip_eol(line); char *tab = strchr(line,'\t'); if (tab == NULL) { continue; }
        *tab = '\0'; XllSize row = 0;
        while (row < sizeof replay_udfs / sizeof replay_udfs[0] && strcmp(replay_udfs[row].name,line) != 0) { ++row; }
        if (row == sizeof replay_udfs / sizeof replay_udfs[0]) { continue; }
        char *cell = tab + 1;
        while (cell != NULL) {
            char *next = strchr(cell,'\t'); if (next != NULL) { *next = '\0'; ++next; }
            errors += distance3_cell(dll,replay_udfs[row].name,row,cell,&valid[row]); ++rows; cell = next;
        }
    }
    errors += (unsigned)(ferror(file) != 0 || rows < 100); (void)fclose(file);
    (void)printf("XLL distance3 replay: %u cases; %u differences\n",rows,errors);
    return errors;
}
static unsigned replay(XllModule dll, const char *path) {
    FILE *file = fopen(path,"r");
    if (file == NULL) { (void)printf("Missing results file: %s\n",path); return 1; }
    unsigned errors = export_coverage(); unsigned records = 0; unsigned skipped = 0; unsigned valid[sizeof replay_udfs / sizeof replay_udfs[0]] = {0}; unsigned f64 = 0;
    unsigned end = 0; int ended = 0; char line[4096];
    while (fgets(line,sizeof line,file) != NULL) {
        if (strncmp(line,"END ",4) == 0) { end = (unsigned)strtoul(line+4,NULL,10); errors += (unsigned)ended; ended = 1; continue; }
        char *fields[8] = {0}; XllSize columns = split_record(line,fields);
        unsigned different = 1;
        if (!ended && columns == 8 && strcmp(fields[0],"R") == 0) {
            ++records; if (strcmp(fields[1],"f64") == 0) { ++f64; }
            different = replay_record(dll,fields,&skipped,valid);
        }
        if (different != 0 && errors++ < 10) { (void)printf("Replay difference: %s\n",columns > 3 ? fields[3] : line); }
    }
    errors += (unsigned)(ferror(file) != 0 || !ended || records != end); (void)fclose(file);
    errors += monte_replay(dll,&valid[0]);
    errors += distance3_replay(dll,valid);
    errors += monte_example(dll); monte_shapes(dll);
    for (XllSize i = 0; i < sizeof replay_udfs / sizeof replay_udfs[0]; ++i) {
        if (valid[i] == 0) { (void)printf("Missing valid C comparison: %s\n",replay_udfs[i].name); ++errors; }
    }
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u total records; %u differences\n",f64,skipped,records,errors);
    return errors;
}
/* Documentation example checks (formerly included from docs.c). */
static int docs_scalar(char *line, XllSize capacity, const char *label, const XLOPER12 *value) {
    if (value == NULL || value->xltype != xltypeNum) {
        (void)printf("XLL example: %s did not return a number\n", label); return 0;
    }
    int length = snprintf(line, capacity, "%s: %.12g", label, value->val.num);
    return length >= 0 && (XllSize)length < capacity;
}
static int docs_example(XllModule dll, char lines[4][160]) {
    typedef XLOPER12 *(*Normal)(double, double);
    typedef XLOPER12 *(*Gap)(double, double, double, double);
    typedef XLOPER12 *(*Chan)(XLOPER12 *, double);
    Normal normal = NULL; Gap gap = NULL; Chan chan = NULL;
    XllProc address = xll_symbol(dll, "xll_normal_interval");
    _Static_assert(sizeof normal == sizeof address, "function pointer size");
    _Static_assert(sizeof gap == sizeof address, "function pointer size");
    _Static_assert(sizeof chan == sizeof address, "function pointer size");
    memcpy((void *)&normal, (const void *)&address, sizeof normal);
    address = xll_symbol(dll, "xll_apsis_gap");
    memcpy((void *)&gap, (const void *)&address, sizeof gap);
    address = xll_symbol(dll, "xll_pc_chan");
    memcpy((void *)&chan, (const void *)&address, sizeof chan);
    if (normal == NULL || gap == NULL || chan == NULL) { return 0; }
    const double values[] = {1, 0, 1, 0, 1}; XLOPER12 cells[5] = {0};
    XLOPER12 input = operand(values, 5, cells);
    if (!docs_scalar(lines[0], sizeof lines[0], "NORMAL_INTERVAL(-1,1)", normal(-1, 1)) ||
        !docs_scalar(lines[1], sizeof lines[1], "APSIS_GAP(10,0.1,20,0.2)", gap(10, 0.1, 20, 0.2)) ||
        !docs_scalar(lines[2], sizeof lines[2], "PC_CHAN({1,0,1,0,1},0.5)", chan(&input, 0.5))) { return 0; }
    const XLOPER12 *error = chan(&input, -1);
    if (error == NULL || error->xltype != xltypeErr || error->val.err != xlerrNum) { return 0; }
    (void)snprintf(lines[3], sizeof lines[3], "PC_CHAN invalid radius: #NUM!");
    for (XllSize i = 0; i < 4; ++i) { (void)puts(lines[i]); }
    return 1;
}
static int docs_line(FILE *file, char *line, XllSize capacity, unsigned *number) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    ++*number; strip_eol(line); return 1;
}
static int docs_equal(FILE *file, const char *expected, unsigned *number) {
    char line[1024] = {0};
    int present = docs_line(file, line, sizeof line, number);
    if (present && strcmp(line, expected) == 0) { return 1; }
    (void)printf("docs/excel-xll.md:%u: first differing line\nexpected: %s\nfound: %s\n",
                 *number + (present ? 0U : 1U), expected, present ? line : "<end of file>");
    return 0;
}
static int docs_names(FILE *file) {
    unsigned seen[sizeof names / sizeof names[0]] = {0};
    char line[1024]; unsigned number = 0;
    while (docs_line(file, line, sizeof line, &number)) {
        for (XllSize i = 0; i < sizeof names / sizeof names[0]; ++i) {
            char name[96]; (void)snprintf(name, sizeof name, "`CONJUNCTION.%s`", names[i]);
            if (strstr(line, name) != NULL) { seen[i] = 1; }
        }
    }
    for (XllSize i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (seen[i] == 0) { (void)printf("docs/excel-xll.md: missing CONJUNCTION.%s\n", names[i]); return 0; }
    }
    return ferror(file) == 0;
}
static int docs_output(FILE *file, char lines[4][160]) {
    const char *marker = "<!-- expected output of the XLL harness example -->";
    char line[1024]; unsigned number = 0;
    while (docs_line(file, line, sizeof line, &number)) {
        if (strcmp(line, marker) != 0) { continue; }
        if (!docs_equal(file, "```text", &number)) { return 0; }
        for (XllSize i = 0; i < 4; ++i) {
            if (!docs_equal(file, lines[i], &number)) { return 0; }
        }
        return docs_equal(file, "```", &number);
    }
    (void)printf("docs/excel-xll.md: missing example marker\n"); return 0;
}
static unsigned docs_check(XllModule dll) {
    char lines[4][160] = {{0}};
    if (!docs_example(dll, lines)) { (void)printf("XLL example calls failed\n"); return 1; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)printf("docs/excel-xll.md: cannot open document\n"); return 1; }
    int ok = docs_names(file);
    if (fseek(file, 0, SEEK_SET) != 0) { ok = 0; }
    if (ok) { ok = docs_output(file, lines); }
    if (fclose(file) != 0) { ok = 0; }
    return ok ? 0U : 1U;
}
#include "harness_u.h"
/* Given the loaded XLL, a no-argument call returns the C library's version text. */
static void version_checks(XllModule dll) {
    typedef XLOPER12 *(*Version)(void);
    Version version = NULL; XllProc address = xll_symbol(dll, "xll_version");
    _Static_assert(sizeof version == sizeof address, "function pointer size");
    memcpy((void *)&version, (const void *)&address, sizeof version);
    check(registered_version == 1 && version != NULL);
    if (version == NULL) { return; }
    const char *expected = rm_conjunction_version();
    check(expected != NULL && expected[0] != '\0');
    if (expected == NULL) { return; }
    const XLOPER12 *value = version();
    check(value != NULL && text_is(value, expected));
    value = version();
    check(value != NULL && text_is(value, expected));
}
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
    version_checks(dll);
    if (argc == 3 && strcmp(argv[2], "--version") == 0) {
        check(xll_unload(dll) != 0);
        (void)printf("XLL version: %u failures\n", failures);
        return failures == 0 ? 0 : 1;
    }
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
    for (XllSize i = 0; i < sizeof uncertain_udfs / sizeof uncertain_udfs[0]; ++i) { check(registered_u[i] == 1); }
    uncertain_checks(dll); failures += uncertain_replay(dll);
    failures += docs_check(dll);
    check(argc > 2); if (argc > 2) { failures += replay(dll, argv[2]); }
    check(freed > 0); check(xll_unload(dll) != 0);
    (void)printf("XLL: version, 34 plain and 18 uncertain registrations, bit comparisons and invalid inputs; %u failures\n", failures);
    return failures == 0 ? 0 : 1;
}
